//! SFWP case mutation and execution verbs (T04, ADR-003 additive).
//!
//! Each verb is a thin envelope over the shared `case_ops` library — the same
//! governed implementation the CLI calls — executed on a blocking thread and
//! attributed to the actor the identity gate verified. Authority and
//! separation-of-duty therefore bind in the library, not in a server-local
//! copy: the `discretionary_task_add`, `case_reopen`, `case_terminate` and
//! `human_task_completion` reserved actions, the episode's own operation
//! authority decision, and the proposer-SoD refusal inside
//! `case_ops::resolve_approval`.
//!
//! # Event publishing (cannot-miss)
//!
//! Every append to a case's `case-events.jsonl` flows through exactly one of
//! two choke points: the `case_ops::*_with` functions (mutations) or
//! `CaseRunner::append_event` (the advance engine) — and both notify a host
//! sink *after* the append is durable. The server passes a sink that forwards
//! each event over an unbounded channel to a dedicated publisher task, which
//! appends one `case.trace.<kind>` frame to the durable events ledger and
//! fans it out on the broadcast bus. A frame therefore cannot be missed: the
//! set of published frames equals the set of appended events by construction,
//! the channel send can only fail after the receiver is gone (which happens
//! only once the last sender is dropped, i.e. after the mutation finished),
//! and ordering is preserved because the library appends sequentially and the
//! single publisher awaits each ledger append before the next.

use crate::ServerState;
use schemars::JsonSchema;
use sea_forge_authority::AuthorityPolicyBundle;
use sea_forge_case_runner::case_ops::advance::{advance_case, AdvanceOutcome, AdvanceScope};
use sea_forge_core::{
    errors::ForgeError,
    types::{ActorRole, PlanItem, TraceEvent},
};
use sea_forge_ledger::LedgerStream;
use serde::{Deserialize, Serialize};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Ceiling on the artifact bytes `artifact.get` will return (checked via
/// `fs::metadata` before the read). The response embeds the content, so the
/// bound also protects the NDJSON line size a client must parse.
pub(crate) const MAX_ARTIFACT_BYTES: u64 = 1024 * 1024;

/// `case.add_item` result body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CaseAddItemResult {
    pub ok: bool,
    pub case_id: String,
    pub plan_item_id: String,
    /// The actor the identity gate verified — the proposer of record. A
    /// client-supplied `proposed_by` is overwritten, never trusted.
    pub proposed_by: String,
    /// `true` only on a `dry_run` reply, where nothing was committed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dry_run: bool,
    /// `dry_run` only: `"would_add"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// `dry_run` only: the item as it would be stored (`proposed_by` set).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<serde_json::Value>,
    /// `dry_run` only: digest of the case's plan as it would be after the add
    /// (ref `plan:<case_id>`). Pass it as a precondition on the real call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_precondition: Option<crate::sfwp::precondition::RecordDigest>,
}

/// Resolves `plan:<case_id>` to the plan a `case.add_item` would leave behind.
struct ResultingPlan<'a> {
    case_id: &'a str,
    plan: &'a serde_json::Value,
    /// The policy the write is authorized under; `None` only when it could not
    /// be loaded and the request pins no digest of it.
    policy: Option<&'a AuthorityPolicyBundle>,
}

impl crate::sfwp::precondition::RecordResolver for ResultingPlan<'_> {
    fn resolve(&self, r#ref: &str) -> Result<Option<serde_json::Value>, ForgeError> {
        Ok((r#ref.strip_prefix("plan:") == Some(self.case_id)).then(|| self.plan.clone()))
    }

    fn active_policy_bundle_digest(&self) -> Result<Option<String>, ForgeError> {
        self.policy.map_or(Ok(None), crate::policy_bundle_digest_of)
    }
}

/// `case.reopen` result body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CaseReopenResult {
    pub ok: bool,
    pub case_id: String,
    pub case_state: String,
}

/// `case.terminate` result body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CaseTerminateResult {
    pub ok: bool,
    pub case_id: String,
    pub case_state: String,
    pub close_reason: String,
}

/// One executed episode reported by `case.advance` / `item.execute`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EpisodeSummary {
    pub item_id: String,
    pub run_id: String,
    /// Wire spelling of the settlement status (`accepted`, `rejected`, ...).
    pub settlement_status: String,
}

/// `case.advance` / `item.execute` result body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CaseAdvanceResult {
    pub ok: bool,
    pub case_id: String,
    /// Terminal standing of the pass: `completed`, `terminated`,
    /// `awaiting_approval`, `parked_human_task`, `idle`, `blocked`, or
    /// `episode_budget_reached`.
    pub state: String,
    pub episodes: Vec<EpisodeSummary>,
}

/// `human_task.complete` result body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HumanTaskCompleteResult {
    pub ok: bool,
    pub case_id: String,
    pub item_id: String,
    /// `0` when the completion closed the case, `5` when work remains — the
    /// CLI's historical exit-code contract, surfaced instead of invented.
    pub exit_code: u8,
}

/// `artifact.get` result body: the content-addressed artifact bytes plus the
/// evidence-record refs the kernel's own artifact store shapes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ArtifactView {
    pub digest: String,
    pub run_id: String,
    pub evidence_id: String,
    /// Run-relative evidence URI (e.g. `artifacts/stdout.txt`).
    pub uri: String,
    pub size_bytes: u64,
    /// The artifact content when it is valid UTF-8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Standard base64 (with padding) of the content when it is not UTF-8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_base64: Option<String>,
}

/// The snake_case wire spelling of a `TraceKind` (`PlanMutated` →
/// `plan_mutated`, `ItemActivated` → `item_activated`) used for
/// `case.trace.<kind>` event kinds. `{:?}` lowercased would concatenate
/// humps (`itemactivated`), which no consumer should have to guess at.
fn trace_kind_snake(kind: sea_forge_core::types::TraceKind) -> String {
    let debug = format!("{kind:?}");
    let mut out = String::with_capacity(debug.len() + 4);
    for (index, ch) in debug.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if index > 0 {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Run a synchronous case mutation on a blocking thread, publishing one
/// durable event frame for every case trace event the mutation appends.
///
/// The work closure receives the notify sink; it must forward every append
/// through it (the `case_ops` `_with` functions and the advance engine do).
/// See the module docs for the cannot-miss argument.
async fn run_case_mutation<T, F>(
    state: &Arc<ServerState>,
    case_id: &str,
    work: F,
) -> Result<T, ForgeError>
where
    F: FnOnce(&mut dyn FnMut(&TraceEvent)) -> Result<T, ForgeError> + Send + 'static,
    T: Send + 'static,
{
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<TraceEvent>();
    let state_for_publish = Arc::clone(state);
    let case_for_publish = case_id.to_string();
    let publisher = tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            let event_id = event.event_id.clone();
            let kind = format!("case.trace.{}", trace_kind_snake(event.kind.clone()));
            let detail = serde_json::to_value(&event)
                .unwrap_or_else(|_| serde_json::json!({"event_id": event_id}));
            if let Err(error) = state_for_publish
                .publish_event(&kind, Some(&case_for_publish), None, detail)
                .await
            {
                // A failed events-ledger append is logged loudly and consumes
                // the frame; the case ledger and jsonl remain the source of
                // truth, and `events.get_range` reads exactly what did land.
                tracing::error!(
                    case_id = %case_for_publish,
                    event_id = %event_id,
                    "case trace event publish failed: {error}"
                );
            }
        }
    });
    let result = tokio::task::spawn_blocking(move || {
        let mut notify = |event: &TraceEvent| {
            let _ = tx.send(event.clone());
        };
        work(&mut notify)
    })
    .await
    .map_err(|error| ForgeError::Internal(format!("case mutation task panic: {error}")))
    .and_then(|result| result);
    // The blocking task's closure owned the sender; its completion closed the
    // channel, so the publisher drains the remaining frames and exits.
    let _ = publisher.await;
    result
}

/// `case.add_item`: wrap `case_ops` plan staging and commit. The verified actor
/// is the proposer of record — a client cannot attribute discretionary work to
/// someone else.
///
/// The whole request is one critical section on one blocking thread, under the
/// case's keyed lock and the cross-process `CaseLock`: the plan is read once,
/// the `plan:<case_id>` precondition is evaluated against `plan + item` first
/// (so a changed plan is `rejected_as_stale` even if it would also fail
/// validation, and nothing durable has been written), then that same in-memory
/// plan is validated and committed without the lock being released. Neither
/// another request nor a concurrent CLI process can write between the check
/// and the commit (#268 review).
///
/// With `dry_run` the same checks run, the authority check is evaluated without
/// recording it, and the normalized item that would be stored is returned
/// with the digest; nothing is written.
pub(crate) async fn add_item(
    state: &Arc<ServerState>,
    actor: &str,
    case_id: &str,
    mut item: PlanItem,
    policy: &str,
    dry_run: bool,
    preconditions: Option<&crate::sfwp::precondition::Precondition>,
) -> Result<serde_json::Value, ForgeError> {
    let policy_path = crate::agent_probe::resolve_policy_path(&state.root, policy)?;
    item.proposed_by = Some(actor.to_string());
    let case_lock = state.acquire_case_lock(case_id).await;
    let result = add_item_locked(
        state,
        actor,
        case_id,
        item,
        policy_path,
        dry_run,
        preconditions.cloned(),
    )
    .await;
    drop(case_lock);
    state.prune_case_lock(case_id).await;
    result
}

async fn add_item_locked(
    state: &Arc<ServerState>,
    actor: &str,
    case_id: &str,
    item: PlanItem,
    policy_path: PathBuf,
    dry_run: bool,
    preconditions: Option<crate::sfwp::precondition::Precondition>,
) -> Result<serde_json::Value, ForgeError> {
    use sea_forge_case_runner::case_ops;
    let plan_item_id = item.plan_item_id.clone();
    let root = state.root.clone();
    let actor_owned = actor.to_string();
    let case_id_owned = case_id.to_string();
    let id_for_commit = plan_item_id;
    // The cross-process `CaseLock` of the guarded path is held through the
    // commit (the guard inside the commit nests under it on this thread), so the
    // plan that was checked is the plan that is written.
    run_case_mutation(state, case_id, move |notify| {
        let pinned = preconditions
            .as_ref()
            .is_some_and(|p| p.policy_bundle_digest.is_some());
        guarded_case_write(
            &root,
            &case_id_owned,
            &policy_path,
            sea_forge_case_runner::case_ops::lock_case,
            &crate::ADD_ITEM_PAUSES,
            pinned,
            |policy| {
                let current = case_ops::read_case_plan(&root, &case_id_owned)?;
                let candidate = case_ops::plan_with_item(&current, &item);
                let candidate_value = serde_json::to_value(&candidate)?;
                let rejected = match &preconditions {
                    Some(precondition) => crate::sfwp::precondition::evaluate(
                        precondition,
                        &ResultingPlan {
                            case_id: &case_id_owned,
                            plan: &candidate_value,
                            policy,
                        },
                    )?,
                    None => None,
                };
                Ok(unless_stale(rejected, (candidate, candidate_value)))
            },
            |(candidate, candidate_value), loaded| {
                let validated = case_ops::validate_staged_plan(&candidate)?;
                let policy = loaded?;
                if dry_run {
                    case_ops::preview_add_item_authority(
                        &root,
                        &policy,
                        &actor_owned,
                        &case_id_owned,
                        &item.plan_item_id,
                    )?;
                    let stored = validated
                        .items
                        .iter()
                        .rev()
                        .find(|stored| stored.plan_item_id == item.plan_item_id)
                        .unwrap_or(&item);
                    let result = CaseAddItemResult {
                        ok: true,
                        case_id: case_id_owned.clone(),
                        plan_item_id: item.plan_item_id.clone(),
                        proposed_by: actor_owned,
                        dry_run: true,
                        outcome: Some("would_add".into()),
                        item: Some(serde_json::to_value(stored)?),
                        plan_precondition: Some(crate::sfwp::precondition::RecordDigest {
                            r#ref: format!("plan:{case_id_owned}"),
                            expected_digest: crate::sfwp::precondition::digest_of(
                                &candidate_value,
                            )?,
                        }),
                    };
                    return Ok(serde_json::to_value(result)?);
                }
                case_ops::commit_staged_plan(
                    &root,
                    &policy,
                    &actor_owned,
                    &case_id_owned,
                    &validated,
                    &id_for_commit,
                    notify,
                )?;
                Ok(serde_json::to_value(CaseAddItemResult {
                    ok: true,
                    case_id: case_id_owned.clone(),
                    plan_item_id: id_for_commit,
                    proposed_by: actor_owned,
                    dry_run: false,
                    outcome: None,
                    item: None,
                    plan_precondition: None,
                })?)
            },
        )?
        .into_value()
    })
    .await
}

/// How the guarded path answered.
pub(crate) enum Guarded<T> {
    Stale(crate::sfwp::precondition::RejectedAsStale),
    Done(T),
}

impl Guarded<serde_json::Value> {
    fn into_value(self) -> Result<serde_json::Value, ForgeError> {
        match self {
            Guarded::Stale(rejected) => Ok(serde_json::to_value(rejected)?),
            Guarded::Done(value) => Ok(value),
        }
    }
}

/// How the guarded path locks a case: `case_ops::lock_case`, or
/// `lock_case_for_resolution` for a verb that does not write the case's plan.
pub(crate) type CaseLocker =
    fn(&Path, &str) -> Result<sea_forge_case_runner::case_ops::case_guard::CaseLock, ForgeError>;

/// The one path of a write verb that carries preconditions:
/// `human_task.complete`, `case.add_item`, `approval.approve` and
/// `approval.reject`. Call it on a blocking thread. In order:
///
/// 1. the case id is valid and names a case, then the cross-process case lock
///    (`lock_case`), then the append lock of the case ledger, which every writer
///    of the case takes, those that hold no case lock included;
/// 2. the policy is loaded, once;
/// 3. `check` compares the preconditions with the locked case and that value; a
///    stale request is answered here and nothing else happens;
/// 4. `write` admits, authorizes by that same value and writes.
///
/// A policy that failed to load is an error before `check` when the request pins
/// its digest (`pinned`); otherwise `write` gets the failure and reports it where
/// it needs the policy.
#[allow(clippy::too_many_arguments)]
pub(crate) fn guarded_case_write<C, T>(
    root: &std::path::Path,
    case_id: &str,
    policy_path: &std::path::Path,
    lock: CaseLocker,
    pauses: &std::sync::Mutex<Vec<(PathBuf, Arc<crate::AdmissionPause>)>>,
    pinned: bool,
    check: impl FnOnce(
        Option<&AuthorityPolicyBundle>,
    )
        -> Result<ControlFlow<crate::sfwp::precondition::RejectedAsStale, C>, ForgeError>,
    write: impl FnOnce(C, Result<AuthorityPolicyBundle, ForgeError>) -> Result<T, ForgeError>,
) -> Result<Guarded<T>, ForgeError> {
    let _case_lock = lock(root, case_id)?;
    // A case without a ledger is left without one: a stale request creates nothing.
    let ledger_id = format!("case-{case_id}");
    let _ledger = if root.join("ledgers").join(&ledger_id).is_dir() {
        Some(LedgerStream::open(root, ledger_id, "sea-forge-server")?.hold()?)
    } else {
        None
    };
    let loaded = AuthorityPolicyBundle::load(policy_path);
    // Test hook (#268 review). Unregistered cells never wait.
    crate::fire_pause_sync(pauses, root);
    let loaded = match loaded {
        Err(error) if pinned => return Err(error),
        loaded => loaded,
    };
    match check(loaded.as_ref().ok())? {
        ControlFlow::Break(rejected) => Ok(Guarded::Stale(rejected)),
        ControlFlow::Continue(checked) => {
            // Test hook. Unregistered cells never wait.
            crate::fire_pause_sync(&crate::CHECKED_PAUSES, root);
            write(checked, loaded).map(Guarded::Done)
        }
    }
}

/// The answer of a `check` that is a precondition evaluation.
pub(crate) fn unless_stale<C>(
    rejected: Option<crate::sfwp::precondition::RejectedAsStale>,
    checked: C,
) -> ControlFlow<crate::sfwp::precondition::RejectedAsStale, C> {
    match rejected {
        Some(rejected) => ControlFlow::Break(rejected),
        None => ControlFlow::Continue(checked),
    }
}

/// `case.reopen`: wrap `case_ops::reopen_with`.
pub(crate) async fn reopen(
    state: &Arc<ServerState>,
    actor: &str,
    case_id: &str,
    policy: &str,
    reason: Option<&str>,
) -> Result<CaseReopenResult, ForgeError> {
    let policy_path = crate::agent_probe::resolve_policy_path(&state.root, policy)?;
    let root = state.root.clone();
    let actor = actor.to_string();
    let case_id = case_id.to_string();
    let case_id_for_task = case_id.clone();
    let reason = reason.map(str::to_string);
    // Every case write is one critical section under the case's keyed lock.
    let case_lock = state.acquire_case_lock(&case_id).await;
    let result = run_case_mutation(state, &case_id, move |notify| {
        sea_forge_case_runner::case_ops::reopen_with_reason(
            &root,
            &policy_path,
            &actor,
            &case_id_for_task,
            reason.as_deref(),
            notify,
        )
    })
    .await;
    drop(case_lock);
    state.prune_case_lock(&case_id).await;
    result?;
    Ok(CaseReopenResult {
        ok: true,
        case_state: "active".into(),
        case_id,
    })
}

/// `case.terminate`: wrap `case_ops::terminate_with`.
pub(crate) async fn terminate(
    state: &Arc<ServerState>,
    actor: &str,
    case_id: &str,
    reason: &str,
    policy: &str,
) -> Result<CaseTerminateResult, ForgeError> {
    if reason.trim().is_empty() {
        return Err(ForgeError::Input(
            "case.terminate requires a non-empty reason".into(),
        ));
    }
    let policy_path = crate::agent_probe::resolve_policy_path(&state.root, policy)?;
    let root = state.root.clone();
    let actor = actor.to_string();
    let case_id = case_id.to_string();
    let reason = reason.to_string();
    let close_reason = format!("operator_terminated:{reason}");
    let case_id_for_task = case_id.clone();
    let case_lock = state.acquire_case_lock(&case_id).await;
    let result = run_case_mutation(state, &case_id, move |notify| {
        sea_forge_case_runner::case_ops::terminate_with(
            &root,
            &policy_path,
            &actor,
            &case_id_for_task,
            &reason,
            notify,
        )
    })
    .await;
    drop(case_lock);
    state.prune_case_lock(&case_id).await;
    result?;
    Ok(CaseTerminateResult {
        ok: true,
        case_state: "terminated".into(),
        close_reason,
        case_id,
    })
}

/// `human_task.complete`: wrap `case_ops::complete_human_task_with`. The
/// justification is mandatory at this boundary — a judgment with no recorded
/// reason is not a governed completion.
///
/// The order is that of [`guarded_case_write`]: stale (`preconditions`,
/// `expected_digest`, the policy pin), then admission (the execution gate), then
/// authorization, then write. There is no earlier check of any of these.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn human_task_complete(
    state: &Arc<ServerState>,
    actor: &str,
    case_id: &str,
    item_id: &str,
    justification: &str,
    policy: &str,
    preconditions: Option<&crate::sfwp::precondition::Precondition>,
    expected_digest: Option<&str>,
) -> Result<serde_json::Value, ForgeError> {
    if justification.trim().is_empty() {
        return Err(ForgeError::Input(
            "human_task.complete requires a non-empty justification".into(),
        ));
    }
    let policy_path = crate::agent_probe::resolve_policy_path(&state.root, policy)?;
    let root = state.root.clone();
    let actor = actor.to_string();
    let case_id = case_id.to_string();
    let item_id = item_id.to_string();
    let note = justification.to_string();
    let item_id_for_result = item_id.clone();
    let case_id_for_task = case_id.clone();
    let preconditions = preconditions.cloned().unwrap_or_default();
    let expected_digest = expected_digest.map(str::to_string);
    // A test may park the request here: whatever changes the case before the
    // lock is taken is what the checks and the write see.
    crate::admission_pause(&state.root).await;
    let case_lock = state.acquire_case_lock(&case_id).await;
    let outcome = run_case_mutation(state, &case_id, move |notify| {
        guarded_case_write(
            &root,
            &case_id_for_task,
            &policy_path,
            sea_forge_case_runner::case_ops::lock_case,
            &crate::HUMAN_TASK_PAUSES,
            preconditions.policy_bundle_digest.is_some(),
            |policy| {
                let rejected = crate::evaluate_case_preconditions(
                    &root,
                    &case_id_for_task,
                    &preconditions,
                    expected_digest.as_deref(),
                    policy,
                )?;
                Ok(unless_stale(rejected, ()))
            },
            |(), loaded| {
                if let Err(refusal) = crate::sfwp::episode_gate::recheck_human_completion(
                    &root,
                    &case_id_for_task,
                    &item_id,
                ) {
                    return Err(ForgeError::Plan {
                        class: "episode_gate_refused",
                        message: refusal.to_string(),
                    });
                }
                let policy = loaded?;
                let exit_code = sea_forge_case_runner::case_ops::complete_human_task_with(
                    &root,
                    &policy,
                    &actor,
                    &case_id_for_task,
                    &item_id,
                    Some(note.as_str()),
                    notify,
                )?;
                Ok(serde_json::to_value(HumanTaskCompleteResult {
                    ok: true,
                    case_id: case_id_for_task.clone(),
                    item_id: item_id_for_result,
                    exit_code,
                })?)
            },
        )?
        .into_value()
    })
    .await;
    drop(case_lock);
    state.prune_case_lock(&case_id).await;
    outcome
}

/// Render an [`AdvanceOutcome`] for the wire.
fn advance_result(case_id: &str, outcome: AdvanceOutcome) -> CaseAdvanceResult {
    CaseAdvanceResult {
        ok: true,
        case_id: case_id.to_string(),
        state: outcome.state.to_string(),
        episodes: outcome
            .episodes
            .into_iter()
            .map(|episode| EpisodeSummary {
                item_id: episode.item_id,
                run_id: episode.run_id,
                settlement_status: serde_json::to_value(&episode.status)
                    .ok()
                    .and_then(|value| value.as_str().map(str::to_owned))
                    .unwrap_or_default(),
            })
            .collect(),
    }
}

/// Who is running the shared advance engine. This selects the engine's
/// [`AdvanceScope`] — never a second code path: the verb and the opt-in
/// supervisor both run through [`advance`], so event publishing
/// (cannot-miss) and governed execution (`execute_sandbox`) are literally the
/// same code for both callers.
#[derive(Clone, Debug)]
pub(crate) enum AdvanceCaller {
    /// `case.advance` / `item.execute`: scope follows the identity-gated
    /// request — `All`, or exactly one `Item`.
    Verb { item: Option<String> },
    /// The server-internal case-advance supervisor (T04C): the strict
    /// `SandboxedTask`-only scope the engine defines for unattended passes.
    Supervisor,
}

/// `case.advance` / `item.execute` / supervisor pass: run the shared advance
/// engine in-process, executing each sandboxed episode through the same
/// governed path `case_dispatch` uses (`execute_sandbox`), so there is no
/// second authority/execution path. The caller acquires the run-semaphore
/// permit and it is held for the duration of the episodes (bounded
/// concurrency, §11.1).
///
/// # Per-case serialization (T04C)
///
/// The whole mutation runs under this case's keyed async lock (acquired
/// here, before any append, released after the last one), so a client-driven
/// advance and a supervisor pass on the same case can never interleave
/// `case-events.jsonl` appends. Different cases lock independently; the map
/// entry is pruned on release once no pass holds or awaits it, so the key
/// map cannot grow without bound.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn advance(
    state: &Arc<ServerState>,
    actor: &str,
    actor_role: ActorRole,
    case_id: &str,
    caller: AdvanceCaller,
    policy: &str,
    timeout: u64,
    permit: tokio::sync::OwnedSemaphorePermit,
) -> Result<CaseAdvanceResult, ForgeError> {
    // Resolve once here to prove the cell-relative spelling is valid, then
    // pass the spelling itself: `execute_sandbox` resolves it again under
    // the same F-16 rule (an absolute path would fail its validation).
    let _ = crate::agent_probe::resolve_policy_path(&state.root, policy)?;
    let config = state.config();
    let root = state.root.clone();
    let actor = actor.to_string();
    let case_id = case_id.to_string();
    let scope = match caller {
        AdvanceCaller::Verb {
            item: Some(item_id),
        } => AdvanceScope::Item(item_id),
        AdvanceCaller::Verb { item: None } => AdvanceScope::All,
        AdvanceCaller::Supervisor => AdvanceScope::Supervisor,
    };
    let policy_for_task = policy.to_string();
    let case_id_for_task = case_id.clone();
    let case_lock = state.acquire_case_lock(&case_id).await;
    // The check adjacent to the execution, under this same lock acquisition
    // (WP-21b review item 2): the admission released its lock before this point,
    // so a suspension may have landed since.
    let scope_item = match &scope {
        AdvanceScope::Item(item) => Some(item.as_str()),
        _ => None,
    };
    if let Err(refusal) = crate::sfwp::episode_gate::recheck_lifecycle(&root, &case_id, scope_item)
    {
        drop(case_lock);
        state.prune_case_lock(&case_id).await;
        return Err(ForgeError::Plan {
            class: "episode_gate_refused",
            message: refusal.to_string(),
        });
    }
    let result = run_case_mutation(state, &case_id, move |notify| {
        let mut execute_episode = |item: &PlanItem, run_id: &str| {
            // F-08: the episode's authority decision is evaluated for the
            // role the identity gate verified, exactly like a dispatched run.
            crate::case_dispatch::execute_sandbox(
                &config,
                item,
                &policy_for_task,
                &actor,
                "case_advance",
                &case_id_for_task,
                run_id,
                root.clone(),
                timeout,
                actor_role.clone(),
                None,
            )
        };
        advance_case(
            &root,
            &actor,
            &case_id_for_task,
            scope,
            notify,
            &mut execute_episode,
        )
    })
    .await;
    drop(case_lock);
    // Release-then-prune: the entry goes back to the map unlocked, then is
    // removed if no other pass holds or awaits it (strong_count == 1 is only
    // the map's own Arc). A task that fetched the Arc concurrently keeps the
    // count ≥ 2 and stays correctly serialized on the surviving mutex; the
    // last pass over a case prunes, so the key map tracks in-flight work,
    // not every case id ever seen.
    state.prune_case_lock(&case_id).await;
    let outcome = result?;
    drop(permit);
    Ok(advance_result(&case_id, outcome))
}

/// `artifact.get`: content-addressed fetch by SHA-256 digest over the
/// evidence records the kernel's artifact store already commits — no new
/// store, no new truth. Read-only. The returned bytes are re-hashed and must
/// equal the requested digest, or the read is an integrity error.
pub(crate) fn artifact_get(root: &Path, digest: &str) -> Result<ArtifactView, ForgeError> {
    let (record, bytes) = artifact_content(root, digest)?;
    let size_bytes = bytes.len() as u64;
    let (content, content_base64) = match String::from_utf8(bytes) {
        Ok(text) => (Some(text), None),
        Err(error) => (None, Some(base64_encode(error.as_bytes()))),
    };
    Ok(ArtifactView {
        digest: digest.to_string(),
        run_id: record.run_id,
        evidence_id: record.evidence_id,
        uri: record.uri,
        size_bytes,
        content,
        content_base64,
    })
}

/// The evidence record that carries a digest, and its bytes, re-hashed before they are returned.
pub(crate) fn artifact_content(root: &Path, digest: &str) -> Result<ArtifactContent, ForgeError> {
    if digest.len() != 64 || !digest.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ForgeError::Input(format!(
            "malformed artifact digest {digest:?}: expected a 64-character hex sha256"
        )));
    }
    let (dirs, mut histories, discovery_error) = candidate_run_dirs(root);
    if let Some(artifact) = find_artifact(dirs, digest)? {
        return Ok(artifact);
    }
    for history in &mut histories {
        while let Some(previous) = history.previous()? {
            let mut dirs = Vec::new();
            collect_run_dirs(&previous.join("runs"), &mut dirs);
            if let Some(artifact) = find_artifact(dirs, digest)? {
                return Ok(artifact);
            }
        }
    }
    if let Some(error) = discovery_error {
        return Err(error);
    }
    Err(ForgeError::Input(format!(
        "artifact_not_found: no evidence record in this cell carries digest {digest}"
    )))
}

type ArtifactContent = (sea_forge_core::types::EvidenceRecord, Vec<u8>);

fn find_artifact(dirs: Vec<PathBuf>, digest: &str) -> Result<Option<ArtifactContent>, ForgeError> {
    for run_dir in dirs {
        let evidence_path = run_dir.join("evidence.jsonl");
        if !crate::sfwp::size_within_cap(&evidence_path, crate::sfwp::MAX_JOURNAL_BYTES) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&evidence_path) else {
            continue;
        };
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let Ok(record) = serde_json::from_str::<sea_forge_core::types::EvidenceRecord>(line)
            else {
                continue;
            };
            if record.sha256.as_deref() != Some(digest) {
                continue;
            }
            sea_forge_core::path::validate_relative_path(&record.uri)?;
            let path = run_dir.join(&record.uri);
            let metadata =
                std::fs::metadata(&path).map_err(|error| ForgeError::io("stat artifact", error))?;
            if metadata.len() > MAX_ARTIFACT_BYTES {
                return Err(ForgeError::Input(format!(
                    "artifact {} is {} bytes, over the {}-byte artifact.get ceiling",
                    record.uri,
                    metadata.len(),
                    MAX_ARTIFACT_BYTES
                )));
            }
            let bytes =
                std::fs::read(&path).map_err(|error| ForgeError::io("read artifact", error))?;
            let actual = sea_forge_evidence::sha256_bytes(&bytes);
            if actual != digest {
                return Err(ForgeError::Internal(format!(
                    "artifact_integrity_error: content at {} hashes to {actual}, not {digest}",
                    record.uri
                )));
            }
            return Ok(Some((record, bytes)));
        }
    }
    Ok(None)
}

/// Every run directory this cell owns, deterministically ordered: standalone
/// `<root>/runs/*` and case-scoped `<root>/cases/*/runs/*`.
fn collect_run_dirs(runs: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(runs) {
        let mut found: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();
        found.sort();
        out.extend(found);
    }
}

fn candidate_run_dirs(
    root: &Path,
) -> (
    Vec<PathBuf>,
    Vec<sea_forge_case_runner::case_ops::CaseSnapshotHistory>,
    Option<ForgeError>,
) {
    let mut dirs = Vec::new();
    let mut histories = Vec::new();
    collect_run_dirs(&root.join("runs"), &mut dirs);
    collect_run_dirs(&root.join(crate::artifact_ip::SUBMISSIONS), &mut dirs);
    let mut cases = match sea_forge_case_runner::case_ops::case_ids(root) {
        Ok(cases) => cases,
        Err(error) => return (dirs, histories, Some(error)),
    };
    cases.sort();
    let mut discovery_error = None;
    for case_id in cases {
        match sea_forge_case_runner::case_ops::case_snapshot_history(root, &case_id) {
            Ok(history) => {
                collect_run_dirs(&history.selected().join("runs"), &mut dirs);
                histories.push(history);
            }
            Err(error) => {
                discovery_error.get_or_insert(error);
            }
        }
    }
    (dirs, histories, discovery_error)
}

/// Standard base64 (RFC 4648, with padding). Hand-rolled because adding the
/// `base64` crate to the server would be a new dependency for twenty lines of
/// encoding-only code, and dependency changes are ask-first here.
fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(triple >> 18) as usize & 0x3f] as char);
        out.push(ALPHABET[(triple >> 12) as usize & 0x3f] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(triple >> 6) as usize & 0x3f] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[triple as usize & 0x3f] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artifact_get_uses_only_verified_committed_history() {
        use sea_forge_evidence::sha256_bytes;
        use std::fs;

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let namespace = root.join(".case-storage/case-example");
        let run = "cases/case-example/runs/run-example";
        let evidence_path = format!("{run}/evidence.jsonl");
        let artifact_path = format!("{run}/artifacts/stdout.txt");
        let index = ".case-index/case-example.json";
        let artifact = b"historical artifact";
        let digest = sha256_bytes(artifact);
        let evidence = format!(
            "{}\n",
            serde_json::json!({
                "version":"0.1", "evidence_id":"evi_0001", "run_id":"run-example",
                "kind":"artifact", "uri":"artifacts/stdout.txt", "sha256":digest,
                "source_event_id":"evt_0001"
            })
        );
        let first = namespace.join("generations/1");
        let data = first.join("data");
        fs::create_dir_all(data.join(run).join("artifacts")).unwrap();
        fs::create_dir_all(data.join(".case-index")).unwrap();
        fs::write(data.join(&artifact_path), artifact).unwrap();
        fs::write(data.join(&evidence_path), &evidence).unwrap();
        fs::write(data.join(index), b"{}").unwrap();
        let first_manifest = serde_json::to_vec(&serde_json::json!({
            "version":1, "case_id":"case-example", "generation":1,
            "files": { (&artifact_path):sha256_bytes(artifact),
                (&evidence_path):sha256_bytes(evidence.as_bytes()), (index):sha256_bytes(b"{}") }
        }))
        .unwrap();
        fs::write(first.join("manifest.json"), &first_manifest).unwrap();

        // This complete, valid generation was never selected.
        let orphan = namespace.join("generations/2");
        let orphan_data = orphan.join("data");
        fs::create_dir_all(orphan_data.join(run).join("artifacts")).unwrap();
        fs::create_dir_all(orphan_data.join(".case-index")).unwrap();
        let orphan_bytes = b"orphan-only artifact";
        let orphan_digest = sha256_bytes(orphan_bytes);
        let orphan_evidence = evidence.replace(&digest, &orphan_digest);
        fs::write(orphan_data.join(&evidence_path), &orphan_evidence).unwrap();
        fs::write(orphan_data.join(&artifact_path), orphan_bytes).unwrap();
        fs::write(orphan_data.join(index), b"{}").unwrap();
        let orphan_manifest = serde_json::to_vec(&serde_json::json!({
            "version":2, "case_id":"case-example", "generation":2,
            "predecessor":{"generation":1,"manifest_sha256":sha256_bytes(&first_manifest)},
            "files":{(&artifact_path):sha256_bytes(orphan_bytes),
                (&evidence_path):sha256_bytes(orphan_evidence.as_bytes()), (index):sha256_bytes(b"{}")}
        })).unwrap();
        fs::write(orphan.join("manifest.json"), orphan_manifest).unwrap();

        let selected = namespace.join("generations/3");
        let selected_data = selected.join("data");
        fs::create_dir_all(selected_data.join(run).join("artifacts")).unwrap();
        fs::create_dir_all(selected_data.join(".case-index")).unwrap();
        let selected_bytes = b"selected artifact";
        let selected_digest = sha256_bytes(selected_bytes);
        let selected_evidence = evidence.replace(&digest, &selected_digest);
        fs::write(selected_data.join(&artifact_path), selected_bytes).unwrap();
        fs::write(selected_data.join(&evidence_path), &selected_evidence).unwrap();
        fs::write(selected_data.join(index), b"{}").unwrap();
        let manifest = serde_json::to_vec(&serde_json::json!({
            "version":2, "case_id":"case-example", "generation":3,
            "predecessor":{"generation":1,"manifest_sha256":sha256_bytes(&first_manifest)},
            "files":{(&artifact_path):sha256_bytes(selected_bytes),
                (&evidence_path):sha256_bytes(selected_evidence.as_bytes()), (index):sha256_bytes(b"{}")}
        })).unwrap();
        fs::write(selected.join("manifest.json"), &manifest).unwrap();
        fs::write(
            namespace.join("current.json"),
            serde_json::to_vec(&serde_json::json!({
                "version":1,"case_id":"case-example","generation":3,
                "manifest_sha256":sha256_bytes(&manifest)
            }))
            .unwrap(),
        )
        .unwrap();

        let fetched = artifact_get(root, &digest).unwrap();
        assert_eq!(fetched.digest, digest);
        assert_eq!(fetched.run_id, "run-example");
        assert_eq!(fetched.evidence_id, "evi_0001");
        assert_eq!(fetched.content.as_deref(), Some("historical artifact"));
        assert!(artifact_get(root, &orphan_digest)
            .unwrap_err()
            .to_string()
            .contains("artifact_not_found"));
        fs::write(first.join("manifest.json"), b"damaged").unwrap();
        assert_eq!(
            artifact_get(root, &selected_digest)
                .unwrap()
                .content
                .as_deref(),
            Some("selected artifact")
        );
        assert!(artifact_get(root, &digest)
            .unwrap_err()
            .to_string()
            .contains("manifest digest mismatch"));
    }

    #[test]
    fn base64_matches_known_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foob"), "Zm9vYg==");
        assert_eq!(base64_encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn a_malformed_digest_is_refused_without_touching_disk() {
        let error = artifact_get(Path::new("/nonexistent"), "not-a-digest").unwrap_err();
        assert!(error.to_string().contains("malformed artifact digest"));
    }

    #[test]
    fn an_unknown_digest_is_a_typed_not_found() {
        let error = artifact_get(Path::new("/nonexistent"), &"a".repeat(64)).unwrap_err();
        assert!(error.to_string().contains("artifact_not_found"));
    }
}
