//! `run.list` / `run.get` — SFWP **inspect** methods for the run record, the
//! join point every other governed view already references but none could
//! navigate to (Task 8, ADR-003 additive).
//!
//! # Why this is the linchpin view
//!
//! [`super::case_views::CaseOverview::run_ids`], [`super::case_views::HorizonItem::run_ids`],
//! [`super::case_views::RunSettlement::run_id`], and every [`TraceEvent::run_id`]
//! on the event stream are run ids. Before this module they were opaque strings:
//! the UI could display them but could not resolve them to anything, which left
//! epic invariant 4 — *every important status resolves to committed source
//! records* — unsatisfiable by construction. `run.get` is that resolution.
//!
//! # Contract
//!
//! Both methods are *read-only projections* over records the kernel already
//! committed. They introduce **no new truth**, mutate nothing, and create no
//! ledger entry:
//!
//! | View | Source of truth |
//! |---|---|
//! | `run.list` | `<root>/runs/*` cross-indexed against `<root>/cases/*/case.json` |
//! | `run.get` | `<root>/runs/<run_id>/{plan,criteria,authority,settlement,criterion-decision}.json`, `trace.jsonl`, `evidence.jsonl`, `declarations.jsonl` |
//!
//! # Execution termination is never settlement (epic 12.4)
//!
//! [`RunRecord::termination`] is read from the run's own trace — the
//! [`TraceKind::CommandFinished`] payload's `execution` object, or the halt/
//! failure event that ended the episode. [`RunRecord::settlement`] is read from
//! `settlement.json`. Neither is derived from the other, and they carry disjoint
//! vocabularies. A command that exited zero and a settlement that rejected the
//! work is a representable, correctly-rendered state; collapsing the two would
//! let an exit code define a governed outcome.
//!
//! # The criterion decision is projected, not re-judged (#216)
//!
//! [`RunRecord::criterion_decision`] carries the authoritative SEA-Forge
//! `cge.criterion-decision.v1` record (#212) for the run's attempt: its scope
//! (Task, contract, criterion, attempt, measured material), the qualifying
//! observation and the containment showing it was judged on, and the decision's
//! own outcome with its reasons and exclusions. It is a **shape-only
//! projection** of the record the settlement crate committed into the run
//! directory (`criterion-decision.json`): it decides nothing here, so it cannot
//! drift into a second settlement engine. A missing, malformed or oversized
//! record reads as *no decision* (unsettled), never an error and never a
//! fabricated outcome — the same stance the settlement record takes.
//!
//! # The criteria pairing reports the settlement's judgment, it does not re-judge
//!
//! Epic 12.3 asks for each immutable criterion paired with the evidence that
//! passed, failed, or remained unavailable. The temptation is to re-evaluate the
//! criteria here against the workspace. That would be a *second settlement
//! engine* — a competing authority over the same fact, guaranteed to drift from
//! `sea_forge_settlement::settle` the moment either changes.
//!
//! Instead the pairing is navigational: [`sea_forge_settlement::settle`] already
//! writes one basis token per criterion it evaluated (`exit_zero`/`exit_nonzero`,
//! `required_artifact_present:<path>`/`required_artifact_missing:<path>`,
//! `stdout_match`/`stdout_mismatch`, …). This module reads the declared criteria
//! from the plan, reads those tokens from the settlement record, and joins them.
//! A criterion whose deciding token is absent is [`CriterionStanding::Unavailable`]
//! — never assumed satisfied.
//!
//! # Evaluator scores are evidence, never standing
//!
//! Per spec §10.6 an evaluator score is recorded *as evidence* and never decides
//! acceptance on its own. Its criterion therefore reports
//! [`CriterionStanding::Recorded`] with the observed score rather than borrowing
//! the pass/fail vocabulary — the distinction the spec exists to protect.
//!
//! # Absence is reported, never inferred
//!
//! [`RunRecord::records`] lists every canonical run-record file with whether it
//! was actually present. A run missing `authority.json` renders as *that record
//! is not here*, which is an operator-actionable integrity signal, and is
//! distinct from a run whose authority decision denied the work. `unknown ≠
//! unavailable` holds throughout.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use sea_forge_authority::evidence_chain::{
    ClaimedDigest, CriterionDecision, LinkQualification, RecordRef,
};
use sea_forge_authority::qualification::{
    read_qualification_losses, resolve_qualification, Qualification, QualificationFact,
};
use sea_forge_core::types::{
    AuthorityDecision, Case, CasePlan, EvidenceRecord, SettlementCriteria,
    SettlementCriteriaRecord, SettlementDeclaration, SettlementEvent, TraceEvent, TraceKind,
};
use serde::{Deserialize, Serialize};

use super::case_views::{ExecutionStanding, SettlementStanding};
use super::{size_within_cap, MAX_JOURNAL_BYTES, MAX_RECORD_BYTES};

/// Canonical per-run record files, in the order an operator reads them:
/// what was planned, what it had to satisfy, what authorized it, what it did,
/// what it produced, and what judged it.
///
/// Shared with [`crate::sfwp::run_views::RunRecord::records`] so a newly-added
/// record file becomes visible in the UI by extending exactly one list.
const RUN_RECORD_FILES: &[&str] = &[
    "plan.json",
    "criteria.json",
    "authority.json",
    "trace.jsonl",
    "evidence.jsonl",
    "settlement.json",
    "criterion-decision.json",
    "declarations.jsonl",
    "semantic-envelope.json",
    "transcript-evidence.json",
];

/// How the *execution* episode ended. Deliberately disjoint from
/// [`SettlementStanding`]: this is the terminal fact about the process, not a
/// governed outcome (epic 12.4).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunTermination {
    /// The trace event kind that ended the episode — `command_finished`,
    /// `run_halted`, `item_failed`, `run_finished`, …
    pub trace_kind: String,
    /// Process exit code, when the terminating event carried an execution
    /// result. Absent for episodes that never spawned a process.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i64>,
    /// The kernel's `ExecutionStatus` for the episode (`completed`,
    /// `timed_out`, `spawn_failed`, `sandbox_violation`), when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_status: Option<String>,
    pub at: String,
}

/// One row of the run's trace, projected for display. The payload is carried
/// through verbatim rather than summarized: the trace *is* the explanation of
/// every state transition (epic 7.4), and a lossy summary would be a second
/// account of it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TraceRow {
    pub event_id: String,
    /// Snake-case `TraceKind`.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_item_id: Option<String>,
    pub actor_id: String,
    pub timestamp: String,
    pub payload: serde_json::Value,
}

/// One row of the run's evidence journal.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceRow {
    pub evidence_id: String,
    /// `artifact`, `authority_decision`, `execution_result`, `recall`.
    pub kind: String,
    pub uri: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// The trace event this evidence was captured from — the link back that
    /// makes evidence attributable rather than free-floating.
    pub source_event_id: String,
}

/// The authority decision that gated this run, projected from `authority.json`.
///
/// Reason codes, matched rule, and required next steps are carried through so a
/// denial renders as a governed outcome with a next lawful path (epic 2.6, 11.8)
/// rather than as a generic error.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityProjection {
    pub decision_id: String,
    /// `allow`, `deny`, `escalate`.
    pub verdict: String,
    /// `allow`, `deny`, `escalate`, `boundary`, `degraded`.
    pub normalized_disposition: String,
    pub reason: String,
    #[serde(default)]
    pub reason_codes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matched_rule: Option<String>,
    #[serde(default)]
    pub policy_refs: Vec<String>,
    #[serde(default)]
    pub required_next_steps: Vec<String>,
    pub decided_at: String,
}

/// Whether the settlement record judged a declared criterion satisfied.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CriterionStanding {
    /// The settlement record's basis contains this criterion's passing token.
    Satisfied,
    /// The settlement record's basis contains this criterion's failing token.
    Unsatisfied,
    /// Observed and recorded, but not a pass/fail input to acceptance —
    /// evaluator scores (§10.6). Kept out of the pass/fail vocabulary on
    /// purpose: an evaluator score is evidence, never standing.
    Recorded,
    /// No settlement record yet, or it recorded no token deciding this
    /// criterion. Never assumed satisfied.
    Unavailable,
}

/// One declared criterion paired with what the settlement record said about it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CriterionCheck {
    /// Stable machine key: `require_exit_zero`, `required_artifact`,
    /// `stdout_must_contain`, `agent_output_must_contain`, `require_approval`,
    /// `evaluator`, `batch`.
    pub criterion: String,
    /// The criterion's declared value, as committed in the plan.
    pub expected: String,
    pub standing: CriterionStanding,
    /// The exact basis token(s) from `settlement.json` that decided this row.
    /// Empty when `standing` is `unavailable` — the operator can then see the
    /// settlement said nothing about it, rather than inferring a verdict.
    #[serde(default)]
    pub basis: Vec<String>,
}

/// The settlement record, projected. Separate from [`RunRecord::termination`]
/// by construction (epic 12.4).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SettlementDetail {
    pub settlement_id: String,
    pub status: SettlementStanding,
    #[serde(default)]
    pub basis: Vec<String>,
    pub review_required: bool,
    pub settled_at: String,
    /// The immutable criteria record this settlement judged against. Absent on
    /// legacy runs, which the kernel marks with a `legacy_unattributed_criteria`
    /// basis token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_ref: Option<String>,
}

/// A reference to one immutable revision of another owner's material, projected
/// for the run view: owner namespace, material kind, stable identity, revision
/// (design "logical reference key"). The qualification is dropped on the way
/// out because only a qualified link ever reaches an accepted decision.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RecordRefProjection {
    pub owner: String,
    pub kind: String,
    pub identity: String,
    pub revision: String,
}

/// A digest as the criterion decision recorded it, with the authenticated
/// source it was computed from. A digest without its source proves nothing, so
/// the source travels with it (the same rule the frozen contract enforces).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DigestProjection {
    pub algorithm: String,
    pub encoding: String,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<RecordRefProjection>,
}

/// The measured material under test: the pinned identity and revision, and the
/// digest of exactly those bytes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MeasuredMaterialProjection {
    pub identity: String,
    pub revision: String,
    pub digest: DigestProjection,
}

/// The authoritative SEA-Forge criterion decision (`cge.criterion-decision.v1`,
/// #212) projected for the run view (convergent governed execution #216, Q39).
///
/// This is the READ side of the decision. It carries the decision's **scope**
/// (the approved Task, contract and criterion revisions, the attempt and the
/// measured material), the **qualifying observation** and the containment
/// **showing** it was judged on, and the decision's own **outcome** with its
/// reasons and exclusions. It projects the record SEA-Forge committed; it never
/// re-evaluates the criterion, so it cannot become a second settlement engine.
///
/// An `accepted` decision carries a `matching_showing`; `failed`, `inconclusive`
/// and `contradicted` decisions carry their own reasons and no showing. That is
/// what makes an accepted, a failed and an unqualified outcome read differently.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CriterionDecisionView {
    pub decision_id: String,
    /// `accepted`, `contradicted`, `failed`, `inconclusive`, `refused`.
    pub outcome: String,
    #[serde(default)]
    pub reasons: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclusions: Vec<String>,
    pub task: RecordRefProjection,
    pub contract: RecordRefProjection,
    pub criterion: RecordRefProjection,
    pub attempt_id: String,
    pub measured_material: MeasuredMaterialProjection,
    pub instrument_digest: DigestProjection,
    pub observation: RecordRefProjection,
    /// The execution-bound containment showing that qualified the measurement.
    /// Present only on an `accepted` or `contradicted` decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matching_showing: Option<RecordRefProjection>,
    pub operation_receipts: Vec<String>,
}

/// The loss that disqualified one dependency, projected for the run view (#223, Q44/Q48). It names
/// the authority ledger entry that carries the loss, so inspection can follow it back.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualificationLossView {
    /// The authority ledger entry that carries the loss.
    pub loss_ref: String,
    /// `stale`, `missing` or `invalid`.
    pub state: String,
    pub reason: String,
}

/// The **current** qualification of one evidence reference the run's criterion decision relies on,
/// resolved from the committed loss facts (#223, Q44/Q48). A disqualified dependency links the loss
/// that caused it, so a stale or invalid dependency reads differently from a qualified one.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualificationView {
    /// The evidence reference (owner, kind, identity, revision) this row reports on.
    pub evidence: RecordRefProjection,
    /// Whether the evidence is currently qualified for a new decision.
    pub qualified: bool,
    /// The loss that disqualified it, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loss: Option<QualificationLossView>,
}

/// One settlement declaration, projected for standing/reliability inspection
/// (epic 12.5). Weak and strong settlement must not look alike, so
/// `qualifies_for_capability` and the reliability weight travel with the row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DeclarationRow {
    pub declaration_id: String,
    /// `accepted`, `rejected`, … as recorded.
    pub status: String,
    pub strength: String,
    pub qualifies_for_capability: bool,
    pub declarer_actor_id: String,
    pub declarer_role: String,
    /// Whether the declarer is independent of the acting entity. Self-
    /// certification is visible here rather than silently weighted (epic 12.6).
    pub independent: bool,
    pub reliability_weight: String,
    pub issued_at: String,
}

/// Whether a canonical run-record file was present on disk.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RecordPresence {
    /// Filename relative to `<root>/runs/<run_id>/`.
    pub record: String,
    pub present: bool,
    /// Size in bytes when present — enough for an operator to tell an empty
    /// journal from a populated one without opening it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
}

/// One row of `run.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunSummary {
    pub run_id: String,
    /// The case whose `run_ids` contains this run. Absent for a run directory
    /// no case claims — an orphan, which epic 11.6 requires be *visible* rather
    /// than dropped from the list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_item_id: Option<String>,
    pub execution: ExecutionStanding,
    pub settlement: SettlementStanding,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    pub evidence_count: usize,
    /// The run's authoritative criterion decision outcome (`accepted`,
    /// `contradicted`, `failed`, `inconclusive`, `refused`), when the run has
    /// one (#216). Absent for a legacy record, or an attempt that settled no
    /// criterion — distinctly *no decision*, never a fabricated one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criterion_outcome: Option<String>,
}

/// `run.list` result body.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct RunListResult {
    /// Newest first.
    pub runs: Vec<RunSummary>,
    /// Run directories that exist but whose trace could not be read at all.
    /// Reported rather than dropped: an unreadable run is an integrity signal.
    #[serde(default)]
    pub unreadable: Vec<String>,
}

/// `run.get` result body — the single linked view of one run episode
/// (epic 12.1).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunRecord {
    pub run_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_item_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_item_name: Option<String>,
    /// `sandboxed_task`, `human_task`, `agent_task`, …
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_kind: Option<String>,
    pub execution: ExecutionStanding,
    pub settlement: SettlementStanding,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// How execution ended. Never conflated with `settlement` (epic 12.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub termination: Option<RunTermination>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authority: Option<AuthorityProjection>,
    /// The immutable criteria record id this run was committed against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_ref: Option<String>,
    /// Declared criteria paired with the settlement's own basis (epic 12.3).
    #[serde(default)]
    pub criteria: Vec<CriterionCheck>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement_record: Option<SettlementDetail>,
    /// The authoritative SEA-Forge criterion decision for this run's attempt
    /// (#216, `cge.criterion-decision.v1`). The read side both Workbench and
    /// Horizon consume. Absent when the run has no decision — a legacy record,
    /// or an attempt that never settled a criterion — which is distinctly *no
    /// decision*, never a fabricated one. Execution, termination and settlement
    /// stay separate facts; this joins none of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criterion_decision: Option<CriterionDecisionView>,
    /// The **current** qualification of each evidence reference the criterion decision relies on
    /// (#223, Q44/Q48), resolved from the committed loss facts. `Some` when there is a decision and
    /// the loss ledger was readable; `None` when there is no decision, or its standing cannot be
    /// resolved — distinct from "all qualified".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criterion_qualification: Option<Vec<QualificationView>>,
    #[serde(default)]
    pub declarations: Vec<DeclarationRow>,
    #[serde(default)]
    pub evidence: Vec<EvidenceRow>,
    #[serde(default)]
    pub trace: Vec<TraceRow>,
    /// Which canonical records exist for this run (epic 12.10). Absence is
    /// reported here rather than inferred from an empty panel.
    #[serde(default)]
    pub records: Vec<RecordPresence>,
}

/// Why a run view could not be produced. Mirrors
/// [`super::case_views::CaseViewError`] so both families map to the same
/// `error_class` wire vocabulary on the frontend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunViewError {
    NotFound(String),
    Unreadable(String),
}

impl RunViewError {
    pub fn class(&self) -> &'static str {
        match self {
            RunViewError::NotFound(_) => "not_found",
            RunViewError::Unreadable(_) => "record_unreadable",
        }
    }

    pub fn message(&self) -> String {
        match self {
            RunViewError::NotFound(id) => format!("no run record for {id}"),
            RunViewError::Unreadable(detail) => detail.clone(),
        }
    }
}

/// `run_id` values address a directory under `<root>/runs`, so a caller-supplied
/// id must never escape it. Ids are kernel-minted and alphanumeric-with-dashes;
/// anything else is refused before it reaches the filesystem. Same rule as
/// [`super::case_views`] — deliberately duplicated rather than shared, so
/// loosening one id's validation can never silently loosen the other's.
fn valid_run_id(run_id: &str) -> bool {
    !run_id.is_empty()
        && run_id.len() <= 128
        && run_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Where one run's records live.
///
/// Two layouts coexist by design. The minimum CLI writes `<root>/runs/<id>`;
/// a case episode writes `<root>/cases/<case>/runs/<id>` (spec-full.md:659).
/// Both stay readable forever (K-04), so this probes flat first — the older
/// layout, and the one `just proof` pins — then the case-owned one. It is a
/// read-time merge, never a dual write, and no id is ever re-keyed.
///
/// A valid id with no directory anywhere still yields the flat path rather
/// than `None`: callers read through it and treat an unreadable file as
/// absence, and returning `None` here would turn "no such run" into "malformed
/// run id" at every call site.
pub(super) fn locate_run(
    root: &Path,
    run_id: &str,
    snapshots: &RunCaseSnapshots,
) -> Option<PathBuf> {
    if !valid_run_id(run_id) {
        return None;
    }
    let flat = root.join("runs").join(run_id);
    if flat.is_dir() {
        return Some(flat);
    }
    Some(
        snapshots
            .cases
            .iter()
            .map(|(_, case)| case.join("runs").join(run_id))
            .find(|candidate| candidate.is_dir())
            .unwrap_or(flat),
    )
}

/// Resolve the case-owned run from the same generation as its case view.
/// Flat runs retain their precedence.
pub(crate) fn run_dir_in_snapshot(root: &Path, run_id: &str, snapshot: &Path) -> Option<PathBuf> {
    if !valid_run_id(run_id) {
        return None;
    }
    let flat = root.join("runs").join(run_id);
    Some(if flat.is_dir() {
        flat
    } else {
        snapshot.join("runs").join(run_id)
    })
}

/// Pin each case once for run resolution, ownership, and lifecycle.
pub(crate) struct RunCaseSnapshots {
    cases: Vec<(String, PathBuf)>,
    unreadable: Vec<String>,
    discovery_error: Option<super::case_views::CaseViewError>,
}

impl RunCaseSnapshots {
    pub(crate) fn open(root: &Path) -> Self {
        Self::with_pinned(root, None)
    }

    pub(super) fn with_pinned(root: &Path, pinned: Option<(&str, &Path)>) -> Self {
        let mut cases = Vec::new();
        let mut unreadable = Vec::new();
        let entries = match super::case_views::pinned_cases(root, pinned) {
            Ok(entries) => entries,
            Err(error) => {
                tracing::warn!(error = %error.message(), "cannot discover run case snapshots");
                return Self {
                    cases,
                    unreadable,
                    discovery_error: Some(error),
                };
            }
        };
        for (id, result) in entries {
            match result {
                Ok(dir) => cases.push((id, dir)),
                Err(error) => {
                    tracing::warn!(case_id = id, error = %error.message(), "case snapshot unreadable");
                    unreadable.push(id);
                }
            }
        }
        Self {
            cases,
            unreadable,
            discovery_error: None,
        }
    }

    pub(super) fn verify(&self) -> Result<(), RunViewError> {
        if let Some(error) = &self.discovery_error {
            return Err(RunViewError::Unreadable(error.message()));
        }
        if !self.unreadable.is_empty() {
            return Err(RunViewError::Unreadable(format!(
                "unreadable case snapshots: {}",
                self.unreadable.join(", ")
            )));
        }
        Ok(())
    }

    fn case_dir(&self, id: &str) -> Option<&Path> {
        self.cases
            .iter()
            .find(|(case_id, _)| case_id == id)
            .map(|(_, dir)| dir.as_path())
    }
}

/// Read one JSON record, treating any failure (absent, unreadable, malformed,
/// or above the read cap) as absence. Shared with [`crate::sfwp::assets`]
/// rather than copied: both projections must agree that a half-written record
/// is *not* a record — and, since SUP-09c, that a child-inflated one is not
/// either. The cap lives here so every caller inherits it without each having
/// to remember it.
pub(crate) fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    if !size_within_cap(path, MAX_RECORD_BYTES) {
        return None;
    }
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Read a JSONL journal, folding the well-formed prefix.
///
/// A truncated tail is the expected shape after a crash mid-append. Rendering
/// everything up to the crash serves an operator diagnosing that crash better
/// than failing the whole view — the same choice `case_views` makes for
/// `case-events.jsonl`, for the same reason. A journal above the journal cap
/// folds to nothing instead: it is append-only and child-inflatable, and
/// reading it would size the allocation from that influence (SUP-09c).
fn read_jsonl<T: serde::de::DeserializeOwned>(path: &Path) -> Vec<T> {
    if !size_within_cap(path, MAX_JOURNAL_BYTES) {
        return Vec::new();
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map_while(|line| serde_json::from_str::<T>(line).ok())
        .collect()
}

fn enum_str<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| "unknown".into())
}

/// Read the run's authoritative criterion decision, when the settlement path
/// wrote one.
///
/// The `cge.criterion-decision.v1` record is committed into the settlement
/// ledger (#212); a run-local `criterion-decision.json` is an optional
/// projection beside `settlement.json` and `authority.json`. The read side
/// prefers the run-local projection when present, and otherwise resolves the
/// run's operation from its recorded authority decision and reads the committed
/// ledger record back, so a run settled by the real settlement path exposes its
/// decision. Absence — no record, an unreadable one, a malformed one, or one
/// above the read cap — is *no decision*: the run stays unsettled. It is never
/// an error and never a fabricated outcome, exactly as a missing settlement
/// degrades (SUP-09c).
fn read_criterion_decision(dir: &Path, root: &Path) -> Option<CriterionDecision> {
    if let Some(decision) = read_json(&dir.join("criterion-decision.json")) {
        return Some(decision);
    }
    let operation_id = run_operation_id(dir)?;
    sea_forge_settlement::criterion::committed_criterion_decision(root, &operation_id)
        .ok()
        .flatten()
}

/// The operation a run's recorded authority decision governed, when
/// `authority.json` names one (as a single decision or an array of them). This
/// is the run-to-operation link the committed criterion-decision lookup uses; a
/// run with no such link reads *no decision* rather than guessing one.
fn run_operation_id(dir: &Path) -> Option<String> {
    let value: serde_json::Value = read_json(&dir.join("authority.json"))?;
    let decisions = match value {
        serde_json::Value::Array(items) => items,
        other => vec![other],
    };
    decisions.iter().find_map(|decision| {
        decision
            .pointer("/action_request/action/parameters/operation_id")
            .and_then(serde_json::Value::as_str)
            .filter(|id| !id.is_empty())
            .map(str::to_string)
    })
}

/// Project a reference to another owner's material, dropping the link
/// qualification (only a qualified link ever produced an accepted decision).
fn project_ref(reference: &RecordRef) -> RecordRefProjection {
    RecordRefProjection {
        owner: reference.owner.clone(),
        kind: reference.kind.clone(),
        identity: reference.identity.clone(),
        revision: reference.revision.clone(),
    }
}

fn project_digest(digest: &ClaimedDigest) -> DigestProjection {
    DigestProjection {
        algorithm: digest.algorithm.clone(),
        encoding: digest.encoding.clone(),
        sha256: digest.sha256.clone(),
        source: digest.source.as_ref().map(|source| RecordRefProjection {
            owner: source.owner.clone(),
            kind: source.kind.clone(),
            identity: source.identity.clone(),
            revision: source.revision.clone(),
        }),
    }
}

/// The evidence references one criterion decision relies on: the qualifying observation, the
/// containment showing that qualified it, the measured material's pinned revision and the instrument
/// the measurement was taken with. Each is a dependency a later loss of qualification can disqualify
/// (#223, Q44/Q48).
pub(super) fn decision_dependencies(decision: &CriterionDecision) -> Vec<RecordRef> {
    let mut deps = vec![decision.observation.clone()];
    if let Some(showing) = &decision.matching_showing {
        deps.push(showing.clone());
    }
    if let Some(source) = &decision.measured_material.digest.source {
        deps.push(RecordRef {
            owner: source.owner.clone(),
            kind: source.kind.clone(),
            identity: source.identity.clone(),
            revision: source.revision.clone(),
            qualification: LinkQualification::default(),
        });
    }
    if let Some(source) = &decision.instrument_digest.source {
        deps.push(RecordRef {
            owner: source.owner.clone(),
            kind: source.kind.clone(),
            identity: source.identity.clone(),
            revision: source.revision.clone(),
            qualification: LinkQualification::default(),
        });
    }
    deps
}

/// Resolve the current qualification of a decision's dependencies from the committed loss facts and
/// project each row for the run view. Nothing is re-judged: the loss records are the authority's own
/// fact, and a dependency with no loss is reported qualified.
fn project_qualification(
    decision: &CriterionDecision,
    facts: &[QualificationFact],
) -> Vec<QualificationView> {
    decision_dependencies(decision)
        .iter()
        .map(|reference| match resolve_qualification(facts, reference) {
            Qualification::Qualified => QualificationView {
                evidence: project_ref(reference),
                qualified: true,
                loss: None,
            },
            Qualification::Disqualified(fact) => QualificationView {
                evidence: project_ref(reference),
                qualified: false,
                loss: Some(QualificationLossView {
                    loss_ref: fact.loss_ref.clone(),
                    state: fact.loss.state.as_str().to_string(),
                    reason: fact.loss.reason.clone(),
                }),
            },
        })
        .collect()
}

/// Project the committed `cge.criterion-decision.v1` record for the run view.
/// A pure shape change: it adds no verdict and re-judges nothing.
fn project_criterion_decision(decision: &CriterionDecision) -> CriterionDecisionView {
    CriterionDecisionView {
        decision_id: decision.decision_id.clone(),
        outcome: enum_str(&decision.outcome),
        reasons: decision.reasons.clone(),
        exclusions: decision.exclusions.clone(),
        task: project_ref(&decision.task),
        contract: project_ref(&decision.contract),
        criterion: project_ref(&decision.criterion),
        attempt_id: decision.attempt_id.clone(),
        measured_material: MeasuredMaterialProjection {
            identity: decision.measured_material.identity.clone(),
            revision: decision.measured_material.revision.clone(),
            digest: project_digest(&decision.measured_material.digest),
        },
        instrument_digest: project_digest(&decision.instrument_digest),
        observation: project_ref(&decision.observation),
        matching_showing: decision.matching_showing.as_ref().map(project_ref),
        operation_receipts: decision.operation_receipts.clone(),
    }
}

/// Every readable run directory as `(run_id, path)`, sorted by id.
///
/// Shared with `crate::sfwp::assets` and `crate::sfwp::delegations` rather than
/// copied a third time: all three project different files out of the same
/// directory, and three hand-rolled walks would eventually disagree about what
/// counts as a run directory at all. Each caller keeps its own *readability*
/// policy — this decides only what to look at, never what to do with it.
pub(crate) fn run_dirs(root: &Path, snapshots: &RunCaseSnapshots) -> Vec<(String, PathBuf)> {
    // Both layouts, for the reason given on `run_dir`: a case episode's run is
    // as real as a CLI run, and a view that walked only `runs/` rendered every
    // case-dispatched run as if it did not exist.
    let mut cases: Vec<_> = snapshots.cases.iter().collect();
    // Sort by logical case ID to preserve duplicate resolution across layouts.
    cases.sort_by(|(left, _), (right, _)| left.cmp(right));

    let mut dirs: BTreeMap<String, PathBuf> = BTreeMap::new();
    // Case-owned first, then flat, so a flat run wins a duplicate id: it is
    // the older layout and the one existing proofs read.
    for runs in cases
        .into_iter()
        .map(|(_, dir)| dir.join("runs"))
        .chain([root.join("runs")])
    {
        let Ok(entries) = std::fs::read_dir(&runs) else {
            // No `runs/` yet is the normal state of a fresh cell or a case
            // whose first episode has not started, not a failure.
            continue;
        };
        for entry in entries.flatten().filter(|entry| entry.path().is_dir()) {
            if let Some(run_id) = entry.file_name().to_str() {
                dirs.insert(run_id.to_string(), entry.path());
            }
        }
    }
    dirs.into_iter().collect()
}

/// Map every run id a case claims back to that case. Built by one pass over
/// `<root>/cases/*/case.json`, which is also the only place that ownership is
/// recorded — a run does not name its own case.
///
/// Shared with `crate::sfwp::delegations`: "a run belongs to the case that
/// claims it" is a rule, and a second copy could let two views disagree about
/// who owns a run.
pub(crate) fn case_index(snapshots: &RunCaseSnapshots) -> BTreeMap<String, String> {
    let mut index = BTreeMap::new();
    for (_, dir) in &snapshots.cases {
        let path = dir.join("case.json");
        let Some(case) = read_json::<Case>(&path) else {
            continue;
        };
        for run_id in &case.run_ids {
            index.insert(run_id.clone(), case.case_id.clone());
        }
    }
    index
}

/// Fold a run's trace into execution standing, timestamps, and termination.
///
/// Only execution-domain events move execution standing; the settlement arm is
/// unreachable from here by construction, mirroring `case_views::get_horizon`.
struct TraceFold {
    execution: ExecutionStanding,
    plan_item_id: Option<String>,
    started_at: Option<String>,
    finished_at: Option<String>,
    termination: Option<RunTermination>,
}

fn fold_trace(events: &[TraceEvent]) -> TraceFold {
    let mut fold = TraceFold {
        execution: ExecutionStanding::Pending,
        plan_item_id: None,
        started_at: None,
        finished_at: None,
        termination: None,
    };

    for event in events {
        if fold.plan_item_id.is_none() {
            fold.plan_item_id.clone_from(&event.plan_item_id);
        }
        if fold.started_at.is_none() {
            fold.started_at = Some(event.timestamp.clone());
        }

        match event.kind {
            TraceKind::ItemEnabled => fold.execution = ExecutionStanding::Enabled,
            TraceKind::RunStarted | TraceKind::ItemActivated | TraceKind::CommandStarted => {
                fold.execution = ExecutionStanding::Active;
            }
            TraceKind::ItemCompleted | TraceKind::HumanTaskCompleted => {
                fold.execution = ExecutionStanding::Completed;
            }
            TraceKind::ItemFailed | TraceKind::InternalError => {
                fold.execution = ExecutionStanding::Failed;
            }
            TraceKind::ItemTerminated => fold.execution = ExecutionStanding::Terminated,
            _ => {}
        }

        // A terminating event also fixes how the episode ended. `CommandFinished`
        // carries the kernel's own `ExecutionResult` in its payload — read it
        // rather than re-deriving an exit status from anything else.
        match event.kind {
            TraceKind::CommandFinished => {
                let execution = event.payload.get("execution");
                fold.termination = Some(RunTermination {
                    trace_kind: enum_str(&event.kind),
                    exit_code: execution
                        .and_then(|e| e.get("exit_code"))
                        .and_then(serde_json::Value::as_i64),
                    execution_status: execution
                        .and_then(|e| e.get("status"))
                        .and_then(|s| s.as_str().map(str::to_string)),
                    at: event.timestamp.clone(),
                });
                // `CommandFinished` says the process ended, not that the item
                // completed — the runner appends `ItemCompleted`/`ItemFailed`
                // separately, and only that decides execution standing.
                if fold.execution == ExecutionStanding::Pending {
                    fold.execution = ExecutionStanding::Active;
                }
                fold.finished_at = Some(event.timestamp.clone());
            }
            TraceKind::RunHalted | TraceKind::ItemFailed | TraceKind::ItemTerminated => {
                fold.termination = Some(RunTermination {
                    trace_kind: enum_str(&event.kind),
                    exit_code: None,
                    execution_status: None,
                    at: event.timestamp.clone(),
                });
                fold.finished_at = Some(event.timestamp.clone());
            }
            TraceKind::RunFinished => fold.finished_at = Some(event.timestamp.clone()),
            _ => {}
        }
    }

    fold
}

/// Overlay the case engine's item lifecycle onto a case-owned run's folded standing.
///
/// A run's own `trace.jsonl` carries only the episode's governed work (authority, workspace,
/// commands, artifacts). The engine records the item's lifecycle (`item_activated`,
/// `item_completed`, `item_failed`, `item_terminated`) in the owning case's
/// `case-events.jsonl`, so folding the run trace alone leaves every case-dispatched run at
/// `pending` (write-only items) or `active` (command items) after it has completed. The episode is
/// matched to its lifecycle events exactly: `item_activated` names the run id and the instance, and
/// the terminal events for the same item and instance close it. Anything the run trace already
/// settled (a terminal standing) is left alone.
fn overlay_case_lifecycle(case_dir: &Path, run_id: &str, fold: &mut TraceFold) {
    let Some(item) = fold.plan_item_id.clone() else {
        return;
    };
    let events: Vec<TraceEvent> = read_jsonl(&case_dir.join("case-events.jsonl"));
    let Some(activated) = events.iter().position(|e| {
        e.kind == TraceKind::ItemActivated
            && e.plan_item_id.as_deref() == Some(item.as_str())
            && e.payload.get("run_id").and_then(serde_json::Value::as_str) == Some(run_id)
    }) else {
        return;
    };
    let instance = events[activated].payload.get("instance");
    let mut standing = ExecutionStanding::Active;
    let mut finished_at = None;
    for event in &events[activated + 1..] {
        if event.plan_item_id.as_deref() != Some(item.as_str())
            || event.payload.get("instance") != instance
        {
            continue;
        }
        standing = match event.kind {
            TraceKind::ItemCompleted => ExecutionStanding::Completed,
            TraceKind::ItemFailed => ExecutionStanding::Failed,
            TraceKind::ItemTerminated => ExecutionStanding::Terminated,
            _ => continue,
        };
        finished_at = Some(event.timestamp.clone());
        break;
    }
    if matches!(
        fold.execution,
        ExecutionStanding::Pending | ExecutionStanding::Enabled | ExecutionStanding::Active
    ) {
        fold.execution = standing;
        if fold.finished_at.is_none() {
            fold.finished_at = finished_at;
        }
    }
}

fn settlement_standing(event: &SettlementEvent) -> SettlementStanding {
    use sea_forge_core::types::SettlementStatus;
    match event.status {
        SettlementStatus::Accepted => SettlementStanding::Accepted,
        SettlementStatus::Rejected => SettlementStanding::Rejected,
        SettlementStatus::Escalated => SettlementStanding::Escalated,
    }
}

/// Join one declared criterion to the settlement basis token that decided it.
///
/// `pass` and `fail` name the exact tokens `sea_forge_settlement::settle`
/// appends. Neither present means the settlement recorded nothing about this
/// criterion, which is [`CriterionStanding::Unavailable`] — the honest answer,
/// and never an assumed pass.
fn join_basis(basis: &[String], pass: &str, fail: &str) -> (CriterionStanding, Vec<String>) {
    if basis.iter().any(|b| b == fail) {
        (CriterionStanding::Unsatisfied, vec![fail.to_string()])
    } else if basis.iter().any(|b| b == pass) {
        (CriterionStanding::Satisfied, vec![pass.to_string()])
    } else {
        (CriterionStanding::Unavailable, Vec::new())
    }
}

/// Pair the plan's declared criteria with the settlement record's basis.
///
/// See the module docs: this joins, it does not evaluate. The settlement engine
/// remains the only thing that decides whether a criterion was met.
fn pair_criteria(
    criteria: &SettlementCriteria,
    settlement: Option<&SettlementEvent>,
) -> Vec<CriterionCheck> {
    let basis: &[String] = settlement.map(|s| s.basis.as_slice()).unwrap_or(&[]);
    let mut checks = Vec::new();

    if criteria.require_exit_zero {
        let (standing, matched) = join_basis(basis, "exit_zero", "exit_nonzero");
        checks.push(CriterionCheck {
            criterion: "require_exit_zero".into(),
            expected: "process exits 0".into(),
            standing,
            basis: matched,
        });
    }

    for path in &criteria.required_artifacts {
        let (standing, matched) = join_basis(
            basis,
            &format!("required_artifact_present:{path}"),
            &format!("required_artifact_missing:{path}"),
        );
        checks.push(CriterionCheck {
            criterion: "required_artifact".into(),
            expected: path.clone(),
            standing,
            basis: matched,
        });
    }

    if let Some(needle) = &criteria.stdout_must_contain {
        let (standing, matched) = join_basis(basis, "stdout_match", "stdout_mismatch");
        checks.push(CriterionCheck {
            criterion: "stdout_must_contain".into(),
            expected: needle.clone(),
            standing,
            basis: matched,
        });
    }

    if let Some(needle) = &criteria.agent_output_must_contain {
        // The delegation path records a token only on *mismatch* — a matching
        // response is accepted silently. So a mismatch is decisive, an accepted
        // settlement implies the literal was found, and anything else is
        // genuinely unknown.
        let (standing, matched) = if basis.iter().any(|b| b == "agent_output_mismatch") {
            (
                CriterionStanding::Unsatisfied,
                vec!["agent_output_mismatch".to_string()],
            )
        } else if settlement.map(settlement_standing) == Some(SettlementStanding::Accepted) {
            (CriterionStanding::Satisfied, Vec::new())
        } else {
            (CriterionStanding::Unavailable, Vec::new())
        };
        checks.push(CriterionCheck {
            criterion: "agent_output_must_contain".into(),
            expected: needle.clone(),
            standing,
            basis: matched,
        });
    }

    if criteria.require_approval {
        // Approval is enforced upstream by the authority engine, so the
        // settlement's authority token is what reports it.
        let (standing, matched) = if basis.iter().any(|b| b == "authority_deny") {
            (
                CriterionStanding::Unsatisfied,
                vec!["authority_deny".to_string()],
            )
        } else if basis.iter().any(|b| b == "authority_escalate") {
            (
                CriterionStanding::Unavailable,
                vec!["authority_escalate".to_string()],
            )
        } else if basis.iter().any(|b| b == "authority_allow") {
            (
                CriterionStanding::Satisfied,
                vec!["authority_allow".to_string()],
            )
        } else {
            (CriterionStanding::Unavailable, Vec::new())
        };
        checks.push(CriterionCheck {
            criterion: "require_approval".into(),
            expected: "approval recorded before execution".into(),
            standing,
            basis: matched,
        });
    }

    if let Some(evaluator) = &criteria.evaluator {
        // §10.6: a score is evidence, never standing. It gets `Recorded`, not
        // a pass/fail — the whole point of the distinction.
        let matched: Vec<String> = basis
            .iter()
            .filter(|b| b.starts_with(&format!("evaluator_score:{evaluator}=")))
            .cloned()
            .collect();
        checks.push(CriterionCheck {
            criterion: "evaluator".into(),
            expected: evaluator.clone(),
            standing: if matched.is_empty() {
                CriterionStanding::Unavailable
            } else {
                CriterionStanding::Recorded
            },
            basis: matched,
        });
    }

    if let Some(min_ratio) = criteria.min_pass_ratio {
        let matched: Vec<String> = basis
            .iter()
            .filter(|b| b.starts_with("batch_"))
            .cloned()
            .collect();
        let standing = if basis.iter().any(|b| b == "batch_below_threshold") {
            CriterionStanding::Unsatisfied
        } else if matched.is_empty() {
            CriterionStanding::Unavailable
        } else {
            CriterionStanding::Satisfied
        };
        checks.push(CriterionCheck {
            criterion: "batch".into(),
            expected: format!("pass ratio >= {min_ratio}"),
            standing,
            basis: matched,
        });
    }

    // Fail-closed settlement (#160): the plan declared nothing to judge the
    // run against, so the kernel held it. Say so in words, never as a pass.
    if basis.iter().any(|b| b == "no_criterion") {
        checks.push(CriterionCheck {
            criterion: "no_criterion".into(),
            expected: "No criterion was declared; held for review".into(),
            standing: CriterionStanding::Unsatisfied,
            basis: vec!["no_criterion".to_string()],
        });
    }

    checks
}

/// Locate this run's plan item in the run-local `plan.json`.
fn plan_item<'a>(
    plan: &'a CasePlan,
    plan_item_id: Option<&str>,
) -> Option<&'a sea_forge_core::types::PlanItem> {
    match plan_item_id {
        // A run directory holds the plan it executed; when the trace names an
        // item, that is the authoritative selector.
        Some(id) => plan.items.iter().find(|i| i.plan_item_id == id),
        // A single-item plan is unambiguous. More than one item with no trace
        // to disambiguate is genuinely unknown — return nothing rather than
        // guessing which item's criteria to show.
        None if plan.items.len() == 1 => plan.items.first(),
        None => None,
    }
}

/// List every readable run directory, newest first.
pub fn list(root: &Path, case_id: Option<&str>) -> RunListResult {
    list_in(root, case_id, &RunCaseSnapshots::open(root))
}

pub(crate) fn checked_list(
    root: &Path,
    case_id: Option<&str>,
) -> Result<RunListResult, RunViewError> {
    let snapshots = RunCaseSnapshots::open(root);
    snapshots.verify()?;
    Ok(list_in(root, case_id, &snapshots))
}

fn list_in(root: &Path, case_id: Option<&str>, snapshots: &RunCaseSnapshots) -> RunListResult {
    let index = case_index(snapshots);
    let mut runs = Vec::new();
    let mut unreadable = Vec::new();

    for (run_id, dir) in run_dirs(root, snapshots) {
        let owner = index.get(&run_id).cloned();

        // Scoping to a case means "runs this case claims" — a run the case does
        // not list is not this case's, even if it sits in the same cell.
        if let Some(wanted) = case_id {
            if owner.as_deref() != Some(wanted) {
                continue;
            }
        }

        let events: Vec<TraceEvent> = read_jsonl(&dir.join("trace.jsonl"));
        let settlement: Option<SettlementEvent> = read_json(&dir.join("settlement.json"));
        let decision = read_criterion_decision(&dir, root);

        // A run directory with no readable trace *and* no settlement has
        // nothing to project. Report it rather than rendering an empty row that
        // looks like a run that simply has not started.
        if events.is_empty() && settlement.is_none() {
            unreadable.push(run_id);
            continue;
        }

        let mut fold = fold_trace(&events);
        if let Some(case_dir) = owner.as_deref().and_then(|id| snapshots.case_dir(id)) {
            overlay_case_lifecycle(case_dir, &run_id, &mut fold);
        }
        let evidence_count = read_jsonl::<EvidenceRecord>(&dir.join("evidence.jsonl")).len();

        runs.push(RunSummary {
            run_id,
            case_id: owner,
            plan_item_id: fold.plan_item_id,
            execution: fold.execution,
            settlement: settlement
                .as_ref()
                .map(settlement_standing)
                .unwrap_or(SettlementStanding::Unsettled),
            started_at: fold.started_at,
            finished_at: fold.finished_at,
            evidence_count,
            criterion_outcome: decision.as_ref().map(|d| enum_str(&d.outcome)),
        });
    }

    // Runs are ULID-prefixed and monotonic, but `started_at` is what an
    // operator reasons about; break ties by id for a total order so rows do not
    // reshuffle between polls.
    runs.sort_by(|a, b| {
        b.started_at
            .cmp(&a.started_at)
            .then_with(|| b.run_id.cmp(&a.run_id))
    });
    unreadable.sort();

    RunListResult { runs, unreadable }
}

/// Project one run's linked record from its committed files.
pub fn get(root: &Path, run_id: &str) -> Result<RunRecord, RunViewError> {
    if !valid_run_id(run_id) {
        return Err(RunViewError::NotFound(run_id.to_string()));
    }
    let snapshots = RunCaseSnapshots::open(root);
    snapshots.verify()?;
    let dir = locate_run(root, run_id, &snapshots)
        .ok_or_else(|| RunViewError::NotFound(run_id.to_string()))?;
    if !dir.is_dir() {
        return Err(RunViewError::NotFound(run_id.to_string()));
    }

    let events: Vec<TraceEvent> = read_jsonl(&dir.join("trace.jsonl"));
    let settlement: Option<SettlementEvent> = read_json(&dir.join("settlement.json"));
    let decision = read_criterion_decision(&dir, root);
    // #223, Q44/Q48: resolve the CURRENT qualification of the decision's dependencies from the
    // committed loss facts, so the view shows current qualification beside the historical decision
    // and links any loss to the affected dependency. A ledger that cannot be read reports no current
    // qualification (never a fabricated "qualified").
    let criterion_qualification = match &decision {
        None => None,
        Some(decision) => match read_qualification_losses(root) {
            Ok(facts) => Some(project_qualification(decision, &facts)),
            Err(error) => {
                tracing::warn!(
                    run_id,
                    error = %error,
                    "qualification-loss ledger unreadable; run view reports no current qualification"
                );
                None
            }
        },
    };
    let plan: Option<CasePlan> = read_json(&dir.join("plan.json"));
    let criteria_record: Option<SettlementCriteriaRecord> = read_json(&dir.join("criteria.json"));
    let authority: Option<AuthorityDecision> = read_json(&dir.join("authority.json"));

    // A directory that exists but holds none of the canonical records is a
    // half-created run, not a run we can project. That is an integrity signal,
    // distinct from `not_found`.
    if events.is_empty() && settlement.is_none() && plan.is_none() {
        return Err(RunViewError::Unreadable(format!(
            "run {run_id} directory exists but holds no readable trace, plan, or settlement record"
        )));
    }

    let owner = case_index(&snapshots).get(run_id).cloned();
    let mut fold = fold_trace(&events);
    if let Some(case_dir) = owner.as_deref().and_then(|id| snapshots.case_dir(id)) {
        overlay_case_lifecycle(case_dir, run_id, &mut fold);
    }
    let item = plan
        .as_ref()
        .and_then(|p| plan_item(p, fold.plan_item_id.as_deref()));

    // The criteria record is the immutable, attributable form; the plan item's
    // inline criteria are the fallback for runs committed before criteria
    // records existed. Prefer the record — it is the one with provenance.
    let criteria = criteria_record
        .as_ref()
        .map(|record| record.criteria.clone())
        .or_else(|| item.map(|i| i.settlement_criteria.clone()));

    let records = RUN_RECORD_FILES
        .iter()
        .map(|name| {
            let meta = std::fs::metadata(dir.join(name)).ok();
            RecordPresence {
                record: (*name).to_string(),
                present: meta.is_some(),
                bytes: meta.map(|m| m.len()),
            }
        })
        .collect();

    Ok(RunRecord {
        run_id: run_id.to_string(),
        case_id: owner,
        plan_item_id: fold.plan_item_id.clone(),
        plan_item_name: item.map(|i| i.name.clone()),
        item_kind: item.map(|i| enum_str(&i.item_kind)),
        execution: fold.execution,
        settlement: settlement
            .as_ref()
            .map(settlement_standing)
            .unwrap_or(SettlementStanding::Unsettled),
        started_at: fold.started_at,
        finished_at: fold.finished_at,
        termination: fold.termination,
        authority: authority.as_ref().map(|decision| AuthorityProjection {
            decision_id: decision.decision_id.clone(),
            verdict: enum_str(&decision.verdict),
            normalized_disposition: enum_str(&decision.normalized_disposition),
            reason: decision.reason.clone(),
            reason_codes: decision.reason_codes.clone(),
            matched_rule: decision.matched_rule.clone(),
            policy_refs: decision.policy_refs.clone(),
            required_next_steps: decision.required_next_steps.clone(),
            decided_at: decision.decided_at.clone(),
        }),
        criteria_ref: criteria_record
            .as_ref()
            .map(|r| r.criteria_id.clone())
            .or_else(|| settlement.as_ref().and_then(|s| s.criteria_ref.clone())),
        criteria: criteria
            .as_ref()
            .map(|c| pair_criteria(c, settlement.as_ref()))
            .unwrap_or_default(),
        settlement_record: settlement.as_ref().map(|event| SettlementDetail {
            settlement_id: event.settlement_id.clone(),
            status: settlement_standing(event),
            basis: event.basis.clone(),
            review_required: event.review_required,
            settled_at: event.settled_at.clone(),
            criteria_ref: event.criteria_ref.clone(),
        }),
        criterion_decision: decision.as_ref().map(project_criterion_decision),
        criterion_qualification,
        declarations: read_jsonl::<SettlementDeclaration>(&dir.join("declarations.jsonl"))
            .iter()
            .map(|d| DeclarationRow {
                declaration_id: d.declaration_id.clone(),
                status: enum_str(&d.status),
                strength: enum_str(&d.strength),
                qualifies_for_capability: d.qualifies_for_capability,
                declarer_actor_id: d.declarer.actor_id.clone(),
                declarer_role: d.declarer.role.clone(),
                independent: d.independence.independent,
                reliability_weight: d.reliability.weight.clone(),
                issued_at: d.issued_at.clone(),
            })
            .collect(),
        evidence: read_jsonl::<EvidenceRecord>(&dir.join("evidence.jsonl"))
            .iter()
            .map(|e| EvidenceRow {
                evidence_id: e.evidence_id.clone(),
                kind: enum_str(&e.kind),
                uri: e.uri.clone(),
                sha256: e.sha256.clone(),
                source_event_id: e.source_event_id.clone(),
            })
            .collect(),
        trace: events
            .iter()
            .map(|e| TraceRow {
                event_id: e.event_id.clone(),
                kind: enum_str(&e.kind),
                plan_item_id: e.plan_item_id.clone(),
                actor_id: e.actor_id.clone(),
                timestamp: e.timestamp.clone(),
                payload: e.payload.clone(),
            })
            .collect(),
        records,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_id_cannot_traverse_out_of_the_runs_directory() {
        assert!(!valid_run_id("../../etc/passwd"));
        assert!(!valid_run_id("a/b"));
        assert!(!valid_run_id(""));
        assert!(valid_run_id("run-01JABCDEF"));
    }

    #[test]
    fn listing_a_cell_with_no_runs_directory_is_an_empty_list_not_an_error() {
        let root = tempfile::tempdir().unwrap();
        let result = list(root.path(), None);
        assert!(result.runs.is_empty());
        assert!(result.unreadable.is_empty());
    }

    #[test]
    fn a_missing_run_is_not_found_rather_than_unreadable() {
        let root = tempfile::tempdir().unwrap();
        let error = get(root.path(), "run-nope").unwrap_err();
        assert_eq!(error.class(), "not_found");
    }

    #[test]
    fn invalid_storage_directory_reports_discovery_error() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join(".case-storage"), b"invalid").unwrap();
        assert_eq!(
            get(root.path(), "run-example").unwrap_err().class(),
            "record_unreadable"
        );
        assert_eq!(
            checked_list(root.path(), None).unwrap_err().class(),
            "record_unreadable"
        );
        assert!(super::super::case_views::checked_list(root.path()).is_err());
    }

    #[test]
    fn run_view_uses_the_selected_case_snapshot_and_keeps_flat_precedence() {
        use sea_forge_evidence::sha256_bytes;
        use std::fs;

        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let run_id = "run-example";
        let legacy = root.join("cases/case-example/runs").join(run_id);
        let flat = root.join("runs").join(run_id);
        let namespace = root.join(".case-storage/case-example");
        let generation = namespace.join("generations/1");
        let data = generation.join("data");
        let run = "cases/case-example/runs/run-example";
        let record = format!("{run}/settlement.json");
        let evidence_path = format!("{run}/evidence.jsonl");
        let artifact_path = format!("{run}/artifacts/stdout.txt");
        let index = ".case-index/case-example.json";

        let settlement = SettlementEvent {
            version: "0.1".into(),
            settlement_id: "set_01".into(),
            run_id: run_id.into(),
            status: sea_forge_core::types::SettlementStatus::Accepted,
            basis: vec![],
            review_required: false,
            settled_at: "2026-01-01T00:00:00Z".into(),
            criteria_ref: None,
        };
        let accepted = serde_json::to_vec(&settlement).unwrap();
        let rejected = serde_json::to_vec(&SettlementEvent {
            status: sea_forge_core::types::SettlementStatus::Rejected,
            ..settlement
        })
        .unwrap();
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join("settlement.json"), &rejected).unwrap();
        assert_eq!(
            get(root, run_id).unwrap().settlement,
            SettlementStanding::Rejected
        );

        fs::create_dir_all(data.join(run)).unwrap();
        fs::create_dir_all(data.join(".case-index")).unwrap();
        fs::write(data.join(&record), &accepted).unwrap();
        fs::write(data.join(index), b"{}").unwrap();
        let artifact = b"versioned artifact\n";
        let digest = sha256_bytes(artifact);
        let evidence = format!(
            "{}\n",
            serde_json::json!({
                "version": "0.1",
                "evidence_id": "evi_0001",
                "run_id": run_id,
                "kind": "artifact",
                "uri": "artifacts/stdout.txt",
                "sha256": digest,
                "source_event_id": "evt_0001",
            })
        );
        fs::create_dir_all(data.join(run).join("artifacts")).unwrap();
        fs::write(data.join(&artifact_path), artifact).unwrap();
        fs::write(data.join(&evidence_path), &evidence).unwrap();
        let manifest = serde_json::to_vec(&serde_json::json!({
            "version": 1,
            "case_id": "case-example",
            "generation": 1,
            "files": {
                (&record): sha256_bytes(&accepted),
                (index): sha256_bytes(b"{}"),
                (&evidence_path): sha256_bytes(evidence.as_bytes()),
                (&artifact_path): sha256_bytes(artifact),
            },
        }))
        .unwrap();
        fs::write(generation.join("manifest.json"), &manifest).unwrap();
        fs::write(
            namespace.join("current.json"),
            serde_json::to_vec(&serde_json::json!({
                "version": 1,
                "case_id": "case-example",
                "generation": 1,
                "manifest_sha256": sha256_bytes(&manifest),
            }))
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            get(root, run_id).unwrap().settlement,
            SettlementStanding::Accepted
        );
        assert_eq!(list(root, None).runs.len(), 1);
        let fetched = super::super::case_mutations::artifact_get(root, &digest).unwrap();
        assert_eq!(fetched.digest, digest);
        assert_eq!(fetched.run_id, run_id);
        assert_eq!(fetched.evidence_id, "evi_0001");
        assert_eq!(fetched.uri, "artifacts/stdout.txt");
        assert_eq!(fetched.content.as_deref().unwrap().as_bytes(), artifact);

        fs::create_dir_all(&flat).unwrap();
        fs::write(flat.join("settlement.json"), &rejected).unwrap();
        assert_eq!(
            get(root, run_id).unwrap().settlement,
            SettlementStanding::Rejected
        );

        fs::write(data.join(record), b"corrupt").unwrap();
        assert_eq!(get(root, run_id).unwrap_err().class(), "record_unreadable");
        assert_eq!(
            checked_list(root, None).unwrap_err().class(),
            "record_unreadable"
        );
    }

    #[test]
    fn a_no_criterion_settlement_reads_as_held_for_review() {
        let event = SettlementEvent {
            version: sea_forge_core::RECORD_VERSION.into(),
            settlement_id: "set_1".into(),
            run_id: "run".into(),
            status: sea_forge_core::types::SettlementStatus::Escalated,
            basis: vec!["authority_allow".into(), "no_criterion".into()],
            review_required: true,
            settled_at: "t".into(),
            criteria_ref: None,
        };
        let checks = pair_criteria(&SettlementCriteria::default(), Some(&event));
        assert_eq!(checks.len(), 1);
        assert_eq!(checks[0].criterion, "no_criterion");
        assert_eq!(
            checks[0].expected,
            "No criterion was declared; held for review"
        );
        assert_eq!(checks[0].basis, vec!["no_criterion".to_string()]);
    }

    /// The join reports what the settlement said — and says nothing when the
    /// settlement did not. An unsettled run must never render as passing.
    #[test]
    fn a_criterion_with_no_settlement_is_unavailable_not_satisfied() {
        let criteria = SettlementCriteria {
            require_exit_zero: true,
            ..Default::default()
        };
        let checks = pair_criteria(&criteria, None);
        assert_eq!(checks.len(), 1);
        assert_eq!(checks[0].standing, CriterionStanding::Unavailable);
        assert!(checks[0].basis.is_empty());
    }

    #[test]
    fn a_criterion_is_decided_by_the_settlements_own_basis_token() {
        let criteria = SettlementCriteria {
            require_exit_zero: true,
            required_artifacts: vec!["out/report.md".into()],
            ..Default::default()
        };
        let settled = SettlementEvent {
            version: "0.1".into(),
            settlement_id: "set_01".into(),
            run_id: "run-1".into(),
            status: sea_forge_core::types::SettlementStatus::Rejected,
            basis: vec![
                "authority_allow".into(),
                "exit_zero".into(),
                "required_artifact_missing:out/report.md".into(),
            ],
            review_required: false,
            settled_at: "2026-01-01T00:00:00Z".into(),
            criteria_ref: None,
        };
        let checks = pair_criteria(&criteria, Some(&settled));
        assert_eq!(checks[0].standing, CriterionStanding::Satisfied);
        assert_eq!(checks[1].standing, CriterionStanding::Unsatisfied);
        assert_eq!(
            checks[1].basis,
            vec!["required_artifact_missing:out/report.md"]
        );
    }

    /// §10.6 — an evaluator score is evidence, never standing. It must not
    /// borrow the pass/fail vocabulary even when the score is present.
    #[test]
    fn an_evaluator_score_is_recorded_never_satisfied() {
        let criteria = SettlementCriteria {
            evaluator: Some("py.pytest".into()),
            ..Default::default()
        };
        let settled = SettlementEvent {
            version: "0.1".into(),
            settlement_id: "set_01".into(),
            run_id: "run-1".into(),
            status: sea_forge_core::types::SettlementStatus::Accepted,
            basis: vec!["evaluator_score:py.pytest=1".into()],
            review_required: false,
            settled_at: "2026-01-01T00:00:00Z".into(),
            criteria_ref: None,
        };
        let checks = pair_criteria(&criteria, Some(&settled));
        assert_eq!(checks[0].standing, CriterionStanding::Recorded);
    }
}
