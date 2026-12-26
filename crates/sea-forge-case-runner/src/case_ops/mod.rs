//! Governed case mutation operations shared by the CLI and the SFWP server.
//!
//! These functions were extracted verbatim from the CLI (`sea-forge-cli`
//! `commands/case.rs` and `commands/approve.rs`) so that case mutations have
//! exactly one implementation: the CLI renders their results, the server calls
//! them in-process, and neither carries a private copy of a governed write.
//! The library performs no printing — callers render typed results.
//!
//! Every function that appends to `case-events.jsonl` comes in a `_with`
//! spelling that takes a notify callback invoked after each event is durably
//! appended. The callback is the host's event-sink: the async SFWP server
//! passes one that forwards to its event bus, so no append can land without a
//! frame being published, while this kernel crate stays free of any bus
//! dependency. The plain spellings delegate with a no-op sink.

/// Host callback invoked after a case trace event has been durably appended
/// to `case-events.jsonl` and the case ledger.
pub type CaseEventNotifier<'a> = &'a mut dyn FnMut(&TraceEvent);

fn noop_notifier(_: &TraceEvent) {}

pub mod advance;
pub mod authority_views;
pub mod case_guard;
pub mod contract;
pub mod field_guard;
pub mod mediation;
mod versioned_store;

use sea_forge_authority::AuthorityPolicyBundle;
use sea_forge_core::{
    errors::ForgeError,
    ids,
    types::{
        Actor, ActorRole, ApprovalRequest, ApprovalStatus, AuthorityAction, AuthorityDecision,
        Case, CasePlan, CaseState, ItemKind, NormalizedDisposition, PlanItem,
        SettlementCriteriaRecord, TraceEvent, TraceKind, Verdict,
    },
    RECORD_VERSION,
};
use sea_forge_ledger::LedgerStream;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn paths(
    root: &Path,
    case_id: &str,
) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    let dir = root.join("cases").join(case_id);
    (
        dir.join("case.json"),
        dir.join("plan.json"),
        dir.join("case-events.jsonl"),
    )
}

/// Resolve the immutable data tree for this read, or the legacy case directory
/// when there is no versioned namespace. Keep this path for every file read in
/// the same logical operation.
pub fn case_snapshot_dir(root: &Path, case_id: &str) -> Result<std::path::PathBuf, ForgeError> {
    versioned_store::open(root, case_id)
        .map(|selected| selected.unwrap_or_else(|| root.join("cases").join(case_id)))
        .map_err(|error| ForgeError::Plan {
            class: "STORE_INTEGRITY",
            message: format!("read Field Case snapshot: {error}"),
        })
}

/// A case view pinned to one selected snapshot, with lazy verified history.
pub struct CaseSnapshotHistory {
    selected: std::path::PathBuf,
    history: Option<versioned_store::History>,
}

impl CaseSnapshotHistory {
    pub fn selected(&self) -> &Path {
        &self.selected
    }

    /// Verify and advance to the immediate committed predecessor, if any.
    pub fn previous(&mut self) -> Result<Option<std::path::PathBuf>, ForgeError> {
        match &mut self.history {
            Some(history) => history
                .previous()
                .map(|path| path.map(Path::to_path_buf))
                .map_err(history_error),
            None => Ok(None),
        }
    }
}

fn history_error(error: versioned_store::StoreError) -> ForgeError {
    ForgeError::Plan {
        class: "STORE_INTEGRITY",
        message: format!("read Field Case history: {error}"),
    }
}

/// Pin the selected generation once, retaining its predecessor link for later reads.
pub fn case_snapshot_history(
    root: &Path,
    case_id: &str,
) -> Result<CaseSnapshotHistory, ForgeError> {
    let history = versioned_store::History::open(root, case_id).map_err(history_error)?;
    let selected = history.as_ref().map_or_else(
        || root.join("cases").join(case_id),
        |history| history.current().to_path_buf(),
    );
    Ok(CaseSnapshotHistory { selected, history })
}

/// Discover logical cases across both storage layouts. A versioned case is
/// listed even if its selector is corrupt, so the caller can report it.
pub fn case_ids(root: &Path) -> Result<Vec<String>, ForgeError> {
    let mut seen = std::collections::HashSet::new();
    let mut ids = Vec::new();
    let append = |entry: fs::DirEntry,
                  ids: &mut Vec<String>,
                  seen: &mut std::collections::HashSet<String>| {
        if let Ok(id) = entry.file_name().into_string() {
            if sea_forge_core::path::valid_id_segment(&id, 128) && seen.insert(id.clone()) {
                ids.push(id);
            }
        }
    };
    match fs::read_dir(root.join("cases")) {
        Ok(entries) => {
            for entry in entries.flatten().filter(|entry| entry.path().is_dir()) {
                append(entry, &mut ids, &mut seen);
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(ForgeError::io("read cases directory", error)),
    }
    let storage = versioned_store::storage_dir(root).map_err(|error| ForgeError::Plan {
        class: "STORE_INTEGRITY",
        message: format!("discover Field Case snapshots: {error}"),
    })?;
    if let Some(storage) = storage {
        let entries = fs::read_dir(storage)
            .map_err(|error| ForgeError::io("read Field Case storage directory", error))?;
        for entry in entries {
            let entry =
                entry.map_err(|error| ForgeError::io("read Field Case storage entry", error))?;
            append(entry, &mut ids, &mut seen);
        }
    }
    Ok(ids)
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, ForgeError> {
    serde_json::from_slice(
        &fs::read(path).map_err(|error| ForgeError::io("read case state", error))?,
    )
    .map_err(Into::into)
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), ForgeError> {
    // THE guard, then the token's write (see `crate::write_json`).
    crate::write_json(path, value)
}

pub fn append_case_event(
    root: &Path,
    case_id: &str,
    actor: &str,
    kind: TraceKind,
    item_id: Option<&str>,
    payload: serde_json::Value,
) -> Result<(), ForgeError> {
    append_case_event_with(
        root,
        case_id,
        actor,
        kind,
        item_id,
        payload,
        &mut noop_notifier,
    )
}

/// [`append_case_event`], notifying the host sink after the append is durable.
pub fn append_case_event_with(
    root: &Path,
    case_id: &str,
    actor: &str,
    kind: TraceKind,
    item_id: Option<&str>,
    payload: serde_json::Value,
    notify: CaseEventNotifier<'_>,
) -> Result<(), ForgeError> {
    commit_case_event(
        root, case_id, "case", actor, kind, item_id, payload, None, notify,
    )
}

/// [`append_case_event`] for an event of one run: the case horizon lists the
/// event's own `run_id` as a run of the item.
pub fn append_case_run_event(
    root: &Path,
    case_id: &str,
    run_id: &str,
    actor: &str,
    kind: TraceKind,
    item_id: &str,
    payload: serde_json::Value,
) -> Result<(), ForgeError> {
    commit_case_event(
        root,
        case_id,
        run_id,
        actor,
        kind,
        Some(item_id),
        payload,
        None,
        &mut noop_notifier,
    )
}

/// A caller's own write to order inside an event append, with its effect.
type ExtraWrite<'a> = (
    case_guard::Op,
    &'a mut dyn FnMut() -> Result<(), ForgeError>,
);

/// One case event as one guarded commit: the event (and `extra` ops that must
/// land with it, such as the plan a `PlanMutated` event announces) is decided
/// before anything is written; `before` (a ledger commit) runs after the
/// decision and before the write, all under the case lock.
#[allow(clippy::too_many_arguments)]
fn commit_case_event(
    root: &Path,
    case_id: &str,
    run_id: &str,
    actor: &str,
    kind: TraceKind,
    item_id: Option<&str>,
    payload: serde_json::Value,
    extra: Option<ExtraWrite<'_>>,
    notify: CaseEventNotifier<'_>,
) -> Result<(), ForgeError> {
    let (_, _, events_path) = paths(root, case_id);
    let case_dir = root.join("cases").join(case_id);
    let _lock =
        case_guard::CaseLock::acquire(&case_dir).map_err(field_guard::Refusal::into_error)?;
    let count = fs::read_to_string(&events_path)
        .map(|value| value.lines().count())
        .unwrap_or(0);
    let event = TraceEvent {
        version: RECORD_VERSION.into(),
        event_id: ids::seq_id("cev", 6, count + 1),
        run_id: run_id.into(),
        plan_item_id: item_id.map(str::to_owned),
        kind,
        actor_id: actor.into(),
        timestamp: sea_forge_core::timefmt::now_rfc3339(),
        payload,
        cell_id: None,
    };
    let mut batch = case_guard::Batch::new().with(case_guard::Op::Event(event.clone()));
    let mut before: Option<&mut dyn FnMut() -> Result<(), ForgeError>> = None;
    if let Some((op, hook)) = extra {
        batch.push(op);
        before = Some(hook);
    }
    case_guard::check(&case_dir, &batch).map_err(field_guard::Refusal::into_error)?;
    if let Some(hook) = before {
        hook()?;
    }
    LedgerStream::open(root, format!("case-{case_id}"), actor)?.commit_typed(
        "case_event",
        vec![case_id.into()],
        &event,
        vec![],
    )?;
    case_guard::commit(&case_dir, batch).map_err(field_guard::Refusal::into_error)?;
    notify(&event);
    Ok(())
}

pub fn reopen(root: &Path, policy: &Path, actor: &str, case_id: &str) -> Result<u8, ForgeError> {
    reopen_with(root, policy, actor, case_id, &mut noop_notifier)
}

/// [`reopen`], notifying the host sink of each appended event.
pub fn reopen_with(
    root: &Path,
    policy: &Path,
    actor: &str,
    case_id: &str,
    notify: CaseEventNotifier<'_>,
) -> Result<u8, ForgeError> {
    reopen_with_reason(root, policy, actor, case_id, None, notify)
}

/// [`reopen_with`], recording the requester's reason on the `CaseReopened` event. A blank reason
/// is recorded as absent (the event payload stays `{}`), never as an empty string.
pub fn reopen_with_reason(
    root: &Path,
    policy: &Path,
    actor: &str,
    case_id: &str,
    reason: Option<&str>,
    notify: CaseEventNotifier<'_>,
) -> Result<u8, ForgeError> {
    let reason = reason.map(str::trim).filter(|r| !r.is_empty());
    if !sea_forge_core::path::valid_id_segment(case_id, 128) {
        return Err(ForgeError::Input(format!("unsafe case id: {case_id}")));
    }
    // The cross-process case lock, held from the first read to the last write
    // (the guard inside the append nests under it).
    let _case_lock = case_guard::CaseLock::acquire(&root.join("cases").join(case_id))
        .map_err(field_guard::Refusal::into_error)?;
    let (case_path, _, _) = paths(root, case_id);
    let mut case: Case = read_json(&case_path)?;
    if !matches!(case.state, CaseState::Completed | CaseState::Terminated) {
        return Err(ForgeError::Input(
            "only closed cases can be reopened".into(),
        ));
    }
    mediation::authorize_read(
        root,
        policy,
        actor,
        &AuthorityAction::Reserved {
            resource_type: "case_reopen".into(),
            resource_id: case_id.into(),
            parameters: json!({}),
        },
    )?;
    append_case_event_with(
        root,
        case_id,
        actor,
        TraceKind::CaseReopened,
        None,
        match reason {
            Some(reason) => json!({"reason": reason, "requested_by": actor}),
            None => json!({}),
        },
        notify,
    )?;
    case.state = CaseState::Active;
    case.close_reason = None;
    case.closed_at = None;
    write_json(&case_path, &case)?;
    Ok(0)
}

/// Operator-requested lifecycle termination of an existing case: the same
/// terminal shape the case engine's own `TerminateCase` action produces
/// (state `Terminated`, a close reason, a `CaseTerminated` trace event), but
/// requested by a governed actor with a reason instead of forced by a failed
/// required item. No new trace kinds — `CaseTerminated` is the one the engine
/// already emits.
pub fn terminate(
    root: &Path,
    policy: &Path,
    actor: &str,
    case_id: &str,
    reason: &str,
) -> Result<u8, ForgeError> {
    terminate_with(root, policy, actor, case_id, reason, &mut noop_notifier)
}

/// [`terminate`], notifying the host sink of the appended event.
pub fn terminate_with(
    root: &Path,
    policy: &Path,
    actor: &str,
    case_id: &str,
    reason: &str,
    notify: CaseEventNotifier<'_>,
) -> Result<u8, ForgeError> {
    if !sea_forge_core::path::valid_id_segment(case_id, 128) {
        return Err(ForgeError::Input(format!("unsafe case id: {case_id}")));
    }
    // The cross-process case lock, held from the first read to the last write
    // (the guard inside the append nests under it).
    let _case_lock = case_guard::CaseLock::acquire(&root.join("cases").join(case_id))
        .map_err(field_guard::Refusal::into_error)?;
    let (case_path, _, _) = paths(root, case_id);
    let mut case: Case = read_json(&case_path)?;
    if !matches!(case.state, CaseState::Active | CaseState::AwaitingApproval) {
        return Err(ForgeError::Input(
            "only active cases can be terminated".into(),
        ));
    }
    mediation::authorize_read(
        root,
        policy,
        actor,
        &AuthorityAction::Reserved {
            resource_type: "case_terminate".into(),
            resource_id: case_id.into(),
            parameters: json!({"reason": reason}),
        },
    )?;
    append_case_event_with(
        root,
        case_id,
        actor,
        TraceKind::CaseTerminated,
        None,
        json!({"reason": reason, "requested_by": actor}),
        notify,
    )?;
    case.state = CaseState::Terminated;
    case.close_reason = Some(format!("operator_terminated:{reason}"));
    case.closed_at = Some(sea_forge_core::timefmt::now_rfc3339());
    write_json(&case_path, &case)?;
    Ok(0)
}

/// Append a discretionary item to a case's plan through the standard
/// authorized mutation path (§7.6, M15 slice 7.3) — the same path `add_task`
/// uses for a file-supplied item, reusable with an in-memory item (e.g. one
/// synthesized by the Thoth manager loop with `proposed_by` set).
pub fn propose_item(
    root: &Path,
    policy: &Path,
    actor: &str,
    case_id: &str,
    item: PlanItem,
) -> Result<u8, ForgeError> {
    propose_item_with(root, policy, actor, case_id, item, &mut noop_notifier)
}

/// The case's current plan (`plan.json`), after the same id-safety check every
/// case mutation makes.
pub fn read_case_plan(root: &Path, case_id: &str) -> Result<CasePlan, ForgeError> {
    if !sea_forge_core::path::valid_id_segment(case_id, 128) {
        return Err(ForgeError::Input(format!("unsafe case id: {case_id}")));
    }
    let dir = case_snapshot_dir(root, case_id)?;
    read_json(&dir.join("plan.json"))
}

/// `plan` with `item` appended, before any validation. This is the value a
/// `plan:<case_id>` precondition pins: it needs no validation to be computed,
/// so a changed plan can be reported as stale even when it would also fail
/// validation.
pub fn plan_with_item(plan: &CasePlan, item: &PlanItem) -> CasePlan {
    let mut candidate = plan.clone();
    candidate.items.push(item.clone());
    candidate
}

/// Validate a plan from [`plan_with_item`] and normalize it exactly as the
/// write would store it (default sandbox class, `depends_on` turned into
/// sentries, ...). Pure; writes nothing.
pub fn validate_staged_plan(candidate: &CasePlan) -> Result<CasePlan, ForgeError> {
    let mut plan = candidate.clone();
    sea_forge_planner::case_engine::validate_proposal(&mut plan)?;
    Ok(plan)
}

fn add_item_action(case_id: &str, item_id: &str) -> AuthorityAction {
    AuthorityAction::Reserved {
        resource_type: "discretionary_task_add".into(),
        resource_id: format!("{case_id}:{item_id}"),
        parameters: json!({"item": item_id}),
    }
}

/// The authority check for adding `item_id`, evaluated without recording
/// anything (see [`mediation::authorize_preview`]).
pub fn preview_add_item_authority(
    root: &Path,
    policy: &AuthorityPolicyBundle,
    actor: &str,
    case_id: &str,
    item_id: &str,
) -> Result<(), ForgeError> {
    mediation::authorize_preview(root, policy, actor, &add_item_action(case_id, item_id))
}

/// Authorize (recorded) and write an already validated plan that adds
/// `item_id`: the commit half of [`propose_item_with`]. The caller supplies the
/// plan it checked, so nothing is re-read between its check and this write.
pub fn commit_staged_plan(
    root: &Path,
    policy: &AuthorityPolicyBundle,
    actor: &str,
    case_id: &str,
    plan: &CasePlan,
    item_id: &str,
    notify: CaseEventNotifier<'_>,
) -> Result<u8, ForgeError> {
    let (_, plan_path, _) = paths(root, case_id);
    mediation::authorize_read_loaded(root, policy, actor, &add_item_action(case_id, item_id))?;
    // The plan and its `PlanMutated` event are ONE commit: the guard decides
    // both before either is written, and writes the plan file itself.
    let stream = LedgerStream::open(root, format!("case-{case_id}"), actor)?;
    let plan_value = serde_json::to_value(plan)?;
    let mut recorded = None;
    let mut ledger_commit = || -> Result<(), ForgeError> {
        recorded =
            Some(stream.commit_typed("case_plan_mutation", vec![case_id.into()], plan, vec![])?);
        Ok(())
    };
    commit_case_event(
        root,
        case_id,
        "case",
        actor,
        TraceKind::PlanMutated,
        Some(item_id),
        json!({"operation": "add_task"}),
        Some((case_guard::Op::Plan(plan_value), &mut ledger_commit)),
        notify,
    )?;
    if let Some(committed) = recorded {
        stream.record_written_view(&committed, &plan_path, &serde_json::to_vec_pretty(plan)?)?;
    }
    Ok(0)
}

/// Take the cross-process lock of a case, after its id is known to name one that
/// exists: the lock file's place comes from the id, so an unchecked id could
/// create a file outside the case store, and a case that does not exist gets no
/// file. A published (versioned) case cannot be written: this answers its
/// integrity refusal before any precondition is looked at, for a dry run as for
/// the real call. Nests on one thread.
pub fn lock_case(root: &Path, case_id: &str) -> Result<case_guard::CaseLock, ForgeError> {
    case_guard::CaseLock::acquire(&existing_case_dir(root, case_id)?)
        .map_err(field_guard::Refusal::into_error)
}

/// [`lock_case`] for resolving an approval, which writes approval records and
/// never the plan: a published (versioned) case is locked too.
pub fn lock_case_for_resolution(
    root: &Path,
    case_id: &str,
) -> Result<case_guard::CaseLock, ForgeError> {
    case_guard::CaseLock::acquire_for_resolution(&existing_case_dir(root, case_id)?)
        .map_err(field_guard::Refusal::into_error)
}

fn existing_case_dir(root: &Path, case_id: &str) -> Result<std::path::PathBuf, ForgeError> {
    if !sea_forge_core::path::valid_id_segment(case_id, 128) {
        return Err(ForgeError::Input(format!("unsafe case id: {case_id}")));
    }
    // A case is its plan; without one, refuse as reading it would.
    if !case_snapshot_dir(root, case_id)?.join("plan.json").exists() {
        read_case_plan(root, case_id)?;
    }
    Ok(root.join("cases").join(case_id))
}

/// [`propose_item`], notifying the host sink of the appended `PlanMutated`
/// event. The event is only appended after the ledger commit and the
/// `plan.json` view materialize, so a refused proposal notifies nothing.
pub fn propose_item_with(
    root: &Path,
    policy: &Path,
    actor: &str,
    case_id: &str,
    item: PlanItem,
    notify: CaseEventNotifier<'_>,
) -> Result<u8, ForgeError> {
    // The plan that is read and the policy that authorizes are those in force
    // once the lock is held, however long that took.
    let _case_lock = lock_case(root, case_id)?;
    let current = read_case_plan(root, case_id)?;
    let plan = validate_staged_plan(&plan_with_item(&current, &item))?;
    commit_staged_plan(
        root,
        &AuthorityPolicyBundle::load(policy)?,
        actor,
        case_id,
        &plan,
        &item.plan_item_id,
        notify,
    )
}

/// Complete a human-task item (moved verbatim from the CLI's `task complete`
/// so the server and the CLI share one implementation). The completion,
/// any milestones it unlocks, and a resulting case closure are all appended
/// through the governed mutation path and reported to the host sink.
///
/// Exit codes match the CLI contract: `0` when the case closed, `5` when the
/// item completed but the case still has work left.
pub fn complete_human_task(
    root: &Path,
    policy: &Path,
    actor: &str,
    case_id: &str,
    item_id: &str,
    note: Option<&str>,
) -> Result<u8, ForgeError> {
    // Loaded under the lock: a policy replaced while this waited is the one
    // that decides.
    let _case_lock = lock_case(root, case_id)?;
    complete_human_task_with(
        root,
        &AuthorityPolicyBundle::load(policy)?,
        actor,
        case_id,
        item_id,
        note,
        &mut noop_notifier,
    )
}

/// [`complete_human_task`], notifying the host sink of each appended event.
pub fn complete_human_task_with(
    root: &Path,
    policy: &AuthorityPolicyBundle,
    actor: &str,
    case_id: &str,
    item_id: &str,
    note: Option<&str>,
    notify: CaseEventNotifier<'_>,
) -> Result<u8, ForgeError> {
    // The cross-process case lock, held from the first read to the last write
    // (the guard inside the append nests under it).
    let _case_lock = lock_case(root, case_id)?;
    let (mut case, plan, mut events) = load_case_plan(root, case_id)?;
    let item = plan
        .items
        .iter()
        .find(|item| item.plan_item_id == item_id)
        .ok_or_else(|| ForgeError::Input("human task not found".into()))?;
    if item.item_kind != ItemKind::HumanTask {
        return Err(ForgeError::Input("item is not a human task".into()));
    }
    // One transaction: the whole consequence (the completion, the automatic
    // milestones it unlocks, the close it reaches) is computed and admitted
    // before anything is written, so a close refused by R11 leaves no
    // completion behind and a retry cannot append a second one.
    let case_dir = root.join("cases").join(case_id);
    let batch = case_guard::cascade_batch(
        &case_dir,
        &plan.items,
        &events,
        (TraceKind::HumanTaskCompleted, Some(item_id.to_string())),
    );
    case_guard::check(&case_dir, &case_guard::Batch::of_events(&batch))
        .map_err(field_guard::Refusal::into_error)?;
    mediation::authorize_read_loaded(
        root,
        policy,
        actor,
        &AuthorityAction::Reserved {
            resource_type: "human_task_completion".into(),
            resource_id: format!("{case_id}:{item_id}"),
            parameters: json!({"note": note}),
        },
    )?;
    append_case_event_with(
        root,
        case_id,
        actor,
        TraceKind::HumanTaskCompleted,
        Some(item_id),
        json!({"note": note}),
        notify,
    )?;
    events.push(TraceEvent {
        version: RECORD_VERSION.into(),
        event_id: "projection".into(),
        run_id: "case".into(),
        plan_item_id: Some(item_id.into()),
        kind: TraceKind::HumanTaskCompleted,
        actor_id: actor.into(),
        timestamp: sea_forge_core::timefmt::now_rfc3339(),
        payload: json!({"note": note}),
        cell_id: None,
    });
    loop {
        match sea_forge_planner::case_engine::next_case_actions(&plan.items, &events).as_slice() {
            [sea_forge_planner::case_engine::CaseAction::AchieveMilestone(id)] => {
                // An automatic milestone is no way around a gate: it is achieved
                // only on a passing assessment, read now, at the write.
                if field_guard::is_field_case(&root.join("cases").join(case_id))
                    && field_guard::gate_item_check(
                        &root.join("cases").join(case_id),
                        id,
                        "complete",
                    )
                    .is_err()
                {
                    return Ok(5);
                }
                append_case_event_with(
                    root,
                    case_id,
                    actor,
                    TraceKind::MilestoneAchieved,
                    Some(id),
                    json!({}),
                    notify,
                )?;
                events.push(TraceEvent {
                    version: RECORD_VERSION.into(),
                    event_id: "projection".into(),
                    run_id: "case".into(),
                    plan_item_id: Some(id.clone()),
                    kind: TraceKind::MilestoneAchieved,
                    actor_id: actor.into(),
                    timestamp: sea_forge_core::timefmt::now_rfc3339(),
                    payload: json!({}),
                    cell_id: None,
                });
            }
            [sea_forge_planner::case_engine::CaseAction::CompleteCase] => {
                append_case_event_with(
                    root,
                    case_id,
                    actor,
                    TraceKind::CaseClosed,
                    None,
                    json!({}),
                    notify,
                )?;
                case.state = CaseState::Completed;
                case.closed_at = Some(sea_forge_core::timefmt::now_rfc3339());
                save_case(root, case_id, &case)?;
                return Ok(0);
            }
            _ => return Ok(5),
        }
    }
}

pub fn load_case_plan(
    root: &Path,
    case_id: &str,
) -> Result<(Case, CasePlan, Vec<TraceEvent>), ForgeError> {
    let dir = case_snapshot_dir(root, case_id)?;
    let events = fs::read_to_string(dir.join("case-events.jsonl"))
        .map_err(|error| ForgeError::io("read case events", error))?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(serde_json::from_str)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| ForgeError::Serialization(error.to_string()))?;
    Ok((
        read_json(&dir.join("case.json"))?,
        read_json(&dir.join("plan.json"))?,
        events,
    ))
}

pub fn save_case(root: &Path, case_id: &str, case: &Case) -> Result<(), ForgeError> {
    let (path, _, _) = paths(root, case_id);
    write_json(&path, case)
}

/// Resolve an approval request (`approve`/`reject`), enforcing the same
/// ledger, separation-of-duty, criteria-binding and authority checks the CLI
/// enforces. Returns the resolved [`ApprovalRequest`] so the caller can render
/// the outcome; it performs no printing of its own.
pub fn resolve_approval(
    root: &Path,
    policy: &Path,
    case_id: &str,
    approval_id: &str,
    actor: &str,
    note: Option<&str>,
    approved: bool,
) -> Result<ApprovalRequest, ForgeError> {
    // Loaded under the lock, as for the other direct verbs.
    let _case_lock = lock_case_for_resolution(root, case_id)?;
    let policy = sea_forge_authority::AuthorityPolicyBundle::load(policy);
    resolve_approval_with(root, policy, case_id, approval_id, actor, note, approved)
}

/// [`resolve_approval`] authorized by the policy the caller already loaded, so a
/// check made against that value holds for the resolution. A policy that failed
/// to load is reported where authorization needs it.
pub fn resolve_approval_with(
    root: &Path,
    policy: Result<sea_forge_authority::AuthorityPolicyBundle, ForgeError>,
    case_id: &str,
    approval_id: &str,
    actor: &str,
    note: Option<&str>,
    approved: bool,
) -> Result<ApprovalRequest, ForgeError> {
    let _case_lock = lock_case_for_resolution(root, case_id)?;
    let stream = LedgerStream::open(root, format!("case-{case_id}"), actor)?;
    stream.verify()?;
    let entries = stream.read_entries()?;
    if entries.iter().any(|entry| {
        entry.record_kind == "approval_resolution"
            && entry.payload.get("approval_id").and_then(Value::as_str) == Some(approval_id)
    }) {
        return Err(ForgeError::Input(format!(
            "approval {approval_id} is already resolved — MUST NOT be re-resolved"
        )));
    }
    let latest: ApprovalRequest = entries
        .iter()
        .find(|entry| {
            entry.record_kind == "approval_request"
                && entry.payload.get("approval_id").and_then(Value::as_str) == Some(approval_id)
        })
        .ok_or_else(|| ForgeError::Input(format!("approval {approval_id} not found in ledger")))
        .and_then(|entry| serde_json::from_value(entry.payload.clone()).map_err(Into::into))?;
    if latest.case_id != case_id {
        return Err(ForgeError::Input(format!(
            "approval {approval_id} does not belong to case {case_id}"
        )));
    }
    if latest.status != ApprovalStatus::Pending {
        return Err(ForgeError::Input(format!(
            "approval {approval_id} is already {} — MUST NOT be re-resolved",
            serde_json::to_string(&latest.status)
                .unwrap_or_default()
                .trim_matches('"')
        )));
    }
    // SoD (§10.3, T15.4): the actor who proposed a discretionary item
    // cannot resolve settlement approval over that same item. `proposed_by`
    // is part of the plan's canonical hash — relabeling, copying, or
    // replaying the record cannot remove the binding.
    let (_, plan, _) = load_case_plan(root, case_id)?;
    if let Some(item) = plan
        .items
        .iter()
        .find(|item| item.plan_item_id == latest.plan_item_id)
    {
        if item.proposed_by.as_deref() == Some(actor) {
            return Err(ForgeError::Plan {
                class: "sod_violation",
                message: format!(
                    "actor '{actor}' cannot resolve an approval for item '{}' it proposed",
                    item.plan_item_id
                ),
            });
        }
    }
    let decision: AuthorityDecision = entries
        .iter()
        .find(|entry| {
            entry.record_kind == "authority_decision"
                && entry.payload.get("decision_id").and_then(Value::as_str)
                    == Some(latest.decision_id.as_str())
                && entry.payload.get("run_id").and_then(Value::as_str)
                    == Some(latest.run_id.as_str())
                && entry.payload.get("plan_item_id").and_then(Value::as_str)
                    == Some(latest.plan_item_id.as_str())
                && entry
                    .payload
                    .get("audit_record")
                    .and_then(|audit| audit.get("case_id"))
                    .and_then(Value::as_str)
                    == Some(case_id)
        })
        .ok_or_else(|| ForgeError::Input("approval authority decision is missing".into()))
        .and_then(|entry| serde_json::from_value(entry.payload.clone()).map_err(Into::into))?;
    let criteria_id = latest
        .criteria_ref
        .as_deref()
        .ok_or_else(|| ForgeError::Input("approval criteria reference is missing".into()))?;
    let criteria: SettlementCriteriaRecord = entries
        .iter()
        .find(|entry| {
            entry.record_kind == "settlement_criteria"
                && entry.payload.get("criteria_id").and_then(Value::as_str) == Some(criteria_id)
        })
        .ok_or_else(|| ForgeError::Input("approval criteria record is missing".into()))
        .and_then(|entry| serde_json::from_value(entry.payload.clone()).map_err(Into::into))?;
    let context = decision
        .action_request
        .context
        .as_object()
        .ok_or_else(|| ForgeError::Input("approval authority context is malformed".into()))?;
    let requester = decision
        .action_request
        .actor
        .get("actor_id")
        .and_then(Value::as_str)
        .ok_or_else(|| ForgeError::Input("approval requester is malformed".into()))?;
    if actor == requester {
        return Err(ForgeError::Input(
            "approval resolver must differ from requester".into(),
        ));
    }
    if decision.verdict != Verdict::Escalate
        || decision.normalized_disposition != NormalizedDisposition::Escalate
        || decision.run_id != latest.run_id
        || decision.plan_item_id != latest.plan_item_id
        || decision.audit_record.case_id.as_deref() != Some(case_id)
        || decision.audit_record.run_id.as_deref() != Some(latest.run_id.as_str())
        || context.get("run_id").and_then(Value::as_str) != Some(latest.run_id.as_str())
        || context.get("plan_item_id").and_then(Value::as_str) != Some(latest.plan_item_id.as_str())
        || decision.determinism.action_request_hash
            != sea_forge_ledger::types::hash_canonical(&decision.action_request)?
        || latest.criteria_sha256.as_deref() != Some(criteria.criteria_sha256.as_str())
        || latest.criteria_record_hash.as_deref() != Some(criteria.criteria_record_hash.as_str())
        || criteria.criteria_sha256
            != sea_forge_planner::compute_criteria_sha256(&criteria.criteria)?
        || criteria.criteria_record_hash != sea_forge_planner::compute_record_hash(&criteria)?
    {
        return Err(ForgeError::Input(
            "approval does not match its authority decision and criteria".into(),
        ));
    }
    authorize_resolution(
        &stream, root, &policy?, actor, case_id, &latest, &decision, &criteria, approved,
    )?;
    // Check TTL expiry before resolving.
    let now = sea_forge_core::timefmt::now();
    let expires_at = sea_forge_core::timefmt::parse_rfc3339(&latest.expires_at)
        .map_err(|_| ForgeError::Input("approval expiry is invalid".into()))?
        .to_offset(time::UtcOffset::UTC);
    let now_rfc3339 = sea_forge_core::timefmt::to_rfc3339(now);
    if expires_at <= now {
        let expired = ApprovalRequest {
            status: ApprovalStatus::Expired,
            resolved_by: None,
            resolved_at: Some(now_rfc3339.clone()),
            note: Some("ttl_expired".into()),
            ..latest
        };
        stream.commit_typed_once(
            "approval_resolution",
            approval_id,
            vec![case_id.into(), approval_id.into()],
            &expired,
            vec![expired.decision_id.clone()],
        )?;
        sea_forge_core::approvals::append(root, &expired)?;
        return Err(ForgeError::Input(format!(
            "approval {approval_id} expired before resolution"
        )));
    }
    let resolved = ApprovalRequest {
        status: if approved {
            ApprovalStatus::Approved
        } else {
            ApprovalStatus::Rejected
        },
        resolved_by: Some(actor.into()),
        resolved_at: Some(now_rfc3339),
        note: note.map(str::to_owned),
        ..latest
    };
    stream.commit_typed_once(
        "approval_resolution",
        approval_id,
        vec![case_id.into(), approval_id.into()],
        &resolved,
        vec![resolved.decision_id.clone()],
    )?;
    sea_forge_core::approvals::append(root, &resolved)?;
    Ok(resolved)
}

#[allow(clippy::too_many_arguments)]
fn authorize_resolution(
    stream: &LedgerStream,
    root: &Path,
    bundle: &sea_forge_authority::AuthorityPolicyBundle,
    actor_id: &str,
    case_id: &str,
    approval: &ApprovalRequest,
    original: &AuthorityDecision,
    criteria: &SettlementCriteriaRecord,
    approved: bool,
) -> Result<(), ForgeError> {
    let required_roles = original
        .required_next_steps
        .iter()
        .filter_map(|step| step.strip_prefix("approval-role:"))
        .map(|role| {
            serde_json::from_value::<ActorRole>(Value::String(role.into())).map_err(|_| {
                ForgeError::Input("approval authority decision has an invalid approver role".into())
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let role = if required_roles.is_empty() {
        bundle
            .identity_bindings
            .iter()
            .find(|binding| binding.principal == actor_id)
            .map(|binding| binding.role.clone())
            .unwrap_or(ActorRole::Operator)
    } else {
        bundle
            .identity_bindings
            .iter()
            .filter(|binding| binding.principal == actor_id)
            .find(|binding| required_roles.contains(&binding.role))
            .map(|binding| binding.role.clone())
            .ok_or_else(|| {
                ForgeError::Input("approval resolver lacks a required approver role".into())
            })?
    };
    let actor = Actor {
        actor_id: actor_id.into(),
        role: role.clone(),
    };
    let action = AuthorityAction::Reserved {
        resource_type: "approval_resolution".into(),
        resource_id: approval.approval_id.clone(),
        parameters: json!({
            "approval_id": approval.approval_id,
            "original_decision_id": original.decision_id,
            "original_operation": original.operation,
            "requester_id": original.action_request.actor.get("actor_id"),
            "required_approver_roles": required_roles,
            "resolution": if approved { "approved" } else { "rejected" },
            "criteria_ref": approval.criteria_ref,
            "criteria_sha256": approval.criteria_sha256,
            "criteria_record_hash": approval.criteria_record_hash,
            "committed_criteria_id": criteria.criteria_id,
            "committed_criteria_sha256": criteria.criteria_sha256,
            "committed_criteria_record_hash": criteria.criteria_record_hash,
        }),
    };
    let engine = sea_forge_authority::PolicyAuthorityEngine::new(bundle.clone())?;
    let policy_record = stream.commit_typed("authority_policy", vec![], &bundle, vec![])?;
    let evidence = stream.commit_typed(
        "authority_evidence",
        vec![approval.approval_id.clone()],
        &json!({"kind":"approval_resolution_authority_request", "action": action}),
        vec![policy_record.entry_ulid().into()],
    )?;
    // Derive the sequence from existing decisions so the approval-resolution
    // decision_id (auth_{sequence:02}) never collides with an earlier escalate
    // decision in the same case ledger.
    let sequence = stream
        .read_entries()?
        .iter()
        .filter(|entry| entry.record_kind == "authority_decision")
        .count()
        + 1;
    let decision = engine.evaluate(sea_forge_authority::AuthorityEvaluation {
        actor: &actor,
        binding: bundle.resolve_identity(actor_id, role),
        run_id: &approval.run_id,
        case_id,
        plan_item_id: &approval.plan_item_id,
        sequence,
        action: &action,
        workspace_root: root,
        evidence_refs: vec![evidence.entry_ulid().into(), original.decision_id.clone()],
        artifacts_root: None,
        timeout_secs: None,
        env_keys: Default::default(),
        opa_candidate: None,
        environment: None,
    })?;
    let decision_ref = stream.commit_typed(
        "authority_decision",
        vec![case_id.into(), approval.approval_id.clone()],
        &decision,
        vec![evidence.entry_ulid().into()],
    )?;
    if decision.verdict != Verdict::Allow {
        return Err(ForgeError::Input(
            "approval resolution is not authorized by policy".into(),
        ));
    }
    // The grant asks the policy file again: a right taken back since the load
    // resolves nothing.
    engine.grant(&decision, &decision_ref, &action, None)?;
    Ok(())
}
