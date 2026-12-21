//! Experiment comparison settlement and per-comparison accounting (convergent governed execution
//! #228, SPEC #201, Q37/Q40, ADR-018).
//!
//! An experiment is a Task whose frozen contract declares a pinned baseline, the intervention, the
//! scoring command, repeat/allocation rules, eligibility, the fixed rule and its parameters, the
//! observable property, the comparison conditions and the budget. This module owns two records:
//!
//! * the **experiment declaration** `cge.experiment-declaration.v1`, frozen once per comparison at
//!   its approved revision. Freezing validates the declaration (an invalid rule, threshold or scope
//!   is refused, not defaulted) and commits it idempotently, so a substitution at the same revision
//!   is refused and a substitution is a **new approved revision**; and
//! * the **comparison settlement** `cge.comparison-settlement.v1`, the authoritative result of
//!   evaluating the frozen rule ONCE over the linked settled rounds. It records the rule decision, its
//!   deterministic basis and report-only metrics, the comparison lineage, every exclusion with its
//!   reason (a missing pair, a refused round, a budget interruption, an ineligible comparison) and the
//!   declared independent unit.
//!
//! The six fixed rules are the closed 12-04 set implemented once in [`crate::experiment_rules`]; this
//! module never reimplements one. The frozen declaration's rule and its input shape must agree, and
//! the comparison evaluator is the only caller on a product path.
//!
//! Settlement is keyed per comparison identity, not per attempt: each eligible comparison yields
//! EXACTLY ONE settlement (the one denominator entry), retries stay within their original comparison,
//! and late evidence or a duplicate delivery cannot produce a second settlement. The accounting helper
//! [`account_comparisons`] counts each eligible comparison once and reports the outcome breakdown.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use sea_forge_authority::evidence_chain::{
    canonical_sha256, ClaimedDigest, DigestSource, LinkQualification, RecordRef,
    CANONICAL_ENCODING, DIGEST_ALGORITHM,
};
use sea_forge_core::errors::ForgeError;
use sea_forge_ledger::{CommittedRecordRef, LedgerStream};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::experiment_rules::{
    HumanJudgment, PairedResult, RegressionTask, ReportMetric, Rule, RuleDecision, RuleEvaluation,
    RuleInput, MAX_MIN_TASKS, MAX_REPEATS,
};

/// Version of the frozen experiment-declaration record shape.
pub const EXPERIMENT_DECLARATION_VERSION: &str = "cge.experiment-declaration.v1";
/// Version of the comparison-settlement record shape.
pub const COMPARISON_SETTLEMENT_VERSION: &str = "cge.comparison-settlement.v1";
/// The record kind of a frozen experiment declaration in the settlement ledger.
pub const EXPERIMENT_DECLARATION_KIND: &str = "experiment_declaration";
/// The record kind of a comparison settlement in the settlement ledger.
pub const COMPARISON_SETTLEMENT_KIND: &str = "comparison_settlement";

/// A declaration, or a settlement built from one, that fails the frozen contract. Every variant is a
/// fail-closed refusal, not a warning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidDeclaration(pub String);

impl fmt::Display for InvalidDeclaration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for InvalidDeclaration {}

fn invalid(message: impl Into<String>) -> InvalidDeclaration {
    InvalidDeclaration(message.into())
}

/// The frozen experiment declaration. Baselines, intervention, scoring command, repeat and allocation
/// rules, eligibility, the fixed rule and its parameters, the observable property, the comparison
/// conditions, the budget and the declared independent unit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExperimentDeclaration {
    pub version: String,
    /// The declared comparison: its stable identity is the settlement key.
    pub comparison: RecordRef,
    /// The experiment Task revision.
    pub task: RecordRef,
    /// The frozen contract revision.
    pub contract: RecordRef,
    pub baseline: String,
    pub intervention: String,
    pub scoring_command: String,
    pub repeats: u32,
    pub allocation: String,
    pub eligibility: String,
    /// The fixed rule and its approved parameters.
    pub rule: Rule,
    pub observable_property: String,
    pub comparison_conditions: Vec<String>,
    pub budget: u32,
    /// The declared independent unit of variation. Repeats and retries stay within it.
    pub independent_unit: String,
}

impl ExperimentDeclaration {
    /// Validate the declaration before it is frozen or evaluated. An invalid rule, threshold, bound,
    /// missing link or empty field is refused rather than defaulted.
    pub fn validate(&self) -> Result<(), InvalidDeclaration> {
        if self.version != EXPERIMENT_DECLARATION_VERSION {
            return Err(invalid(format!(
                "unsupported version {}, expected {EXPERIMENT_DECLARATION_VERSION}",
                self.version
            )));
        }
        require_ref("comparison", &self.comparison)?;
        require_ref("task", &self.task)?;
        require_ref("contract", &self.contract)?;
        require_text("baseline", &self.baseline)?;
        require_text("intervention", &self.intervention)?;
        require_text("scoring_command", &self.scoring_command)?;
        require_text("allocation", &self.allocation)?;
        require_text("eligibility", &self.eligibility)?;
        require_text("observable_property", &self.observable_property)?;
        require_text("independent_unit", &self.independent_unit)?;
        if self.comparison_conditions.is_empty() {
            return Err(invalid("comparison_conditions must not be empty"));
        }
        if self
            .comparison_conditions
            .iter()
            .any(|condition| condition.trim().is_empty())
        {
            return Err(invalid(
                "comparison_conditions must not contain empty conditions",
            ));
        }
        if self.repeats == 0 || self.repeats > MAX_REPEATS {
            return Err(invalid(format!(
                "repeats must be 1..={MAX_REPEATS}, got {}",
                self.repeats
            )));
        }
        if self.budget == 0 || self.budget > MAX_MIN_TASKS {
            return Err(invalid(format!(
                "budget must be 1..={MAX_MIN_TASKS}, got {}",
                self.budget
            )));
        }
        // An invalid rule, threshold or scope is refused here, at freeze: the frozen rule set owns it.
        self.rule
            .validate()
            .map_err(|error| invalid(error.to_string()))?;
        Ok(())
    }

    /// The canonical `jcs-nfc-v1` digest of exactly these declaration bytes. A substitution changes
    /// the bytes, so it cannot be presented under an earlier digest.
    pub fn digest(&self) -> Result<String, ForgeError> {
        canonical_sha256(self)
    }
}

/// The linked inputs a frozen rule evaluates. The variant must match the declared rule; a mismatch is
/// refused by the rule itself rather than coerced. Every shape mirrors [`RuleInput`] and is owned so
/// it can cross the settlement boundary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ComparisonInputs {
    Paired {
        pairs: Vec<PairedResult>,
    },
    Static {
        baseline: Option<f64>,
        candidate: Option<f64>,
    },
    Regression {
        tasks: Vec<RegressionTask>,
    },
    Reference {
        quote: Option<String>,
        document_utf8: Option<String>,
    },
    Fields {
        document: Option<Value>,
    },
    Human {
        judgment: Option<HumanJudgment>,
    },
}

impl ComparisonInputs {
    /// The borrowed [`RuleInput`] the frozen rule evaluates, so the rule is the only judge.
    pub fn as_rule_input(&self, budget_exhausted: bool) -> RuleInput<'_> {
        match self {
            Self::Paired { pairs } => RuleInput::Paired {
                pairs,
                budget_exhausted,
            },
            Self::Static {
                baseline,
                candidate,
            } => RuleInput::Static {
                baseline: *baseline,
                candidate: *candidate,
            },
            Self::Regression { tasks } => RuleInput::Regression { tasks },
            Self::Reference {
                quote,
                document_utf8,
            } => RuleInput::Reference {
                quote: quote.as_deref(),
                document: document_utf8.as_deref().map(str::as_bytes),
            },
            Self::Fields { document } => RuleInput::Fields {
                document: document.as_ref(),
            },
            Self::Human { judgment } => RuleInput::Human {
                judgment: judgment.as_ref(),
            },
        }
    }
}

/// Why one predeclared comparison opportunity is excluded from the rule's usable inputs. The reason is
/// recorded, never silently dropped, and the comparison still counts once in the denominator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExclusionReason {
    Refused,
    Failed,
    Incomplete,
    Inconclusive,
    MissingPair,
    BudgetExhausted,
    Ineligible,
}

/// One recorded exclusion: the opportunity, its declared unit, the reason and a bounded detail.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonExclusion {
    pub opportunity: String,
    pub unit: String,
    pub reason: ExclusionReason,
    pub detail: String,
}

/// The accounting outcome of one comparison. The rule's decision governs; refused, failed, incomplete
/// and inconclusive comparisons remain in the denominator with their recorded status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonOutcome {
    Supported,
    Contradicted,
    Unresolved,
    Refused,
    Failed,
    Incomplete,
    Inconclusive,
    Ineligible,
}

impl ComparisonOutcome {
    fn name(self) -> &'static str {
        match self {
            Self::Supported => "supported",
            Self::Contradicted => "contradicted",
            Self::Unresolved => "unresolved",
            Self::Refused => "refused",
            Self::Failed => "failed",
            Self::Incomplete => "incomplete",
            Self::Inconclusive => "inconclusive",
            Self::Ineligible => "ineligible",
        }
    }
}

/// The authoritative comparison settlement: the frozen rule evaluated once over the linked inputs,
/// with its lineage, exclusions, unresolved conditions and the declared independent unit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComparisonSettlement {
    pub version: String,
    pub comparison: RecordRef,
    pub task: RecordRef,
    pub contract: RecordRef,
    /// The digest of exactly the frozen declaration this settlement evaluated.
    pub declaration_digest: ClaimedDigest,
    /// The criterion digest the observation presented; equals the one bound at allow.
    pub criterion_digest: ClaimedDigest,
    pub rule: String,
    pub decision: RuleDecision,
    pub basis: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub report: Vec<ReportMetric>,
    pub independent_unit: String,
    pub eligible: bool,
    pub outcome: ComparisonOutcome,
    pub lineage: Vec<RecordRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclusions: Vec<ComparisonExclusion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<String>,
    /// One settlement per comparison: the stable identity that is the denominator key.
    pub settlement_id: String,
}

impl ComparisonSettlement {
    /// Validate the settlement against the frozen contract before it is committed.
    pub fn validate(&self) -> Result<(), InvalidDeclaration> {
        if self.version != COMPARISON_SETTLEMENT_VERSION {
            return Err(invalid(format!(
                "unsupported version {}, expected {COMPARISON_SETTLEMENT_VERSION}",
                self.version
            )));
        }
        require_ref("comparison", &self.comparison)?;
        require_ref("task", &self.task)?;
        require_ref("contract", &self.contract)?;
        if self.rule.trim().is_empty() {
            return Err(invalid("rule must not be empty"));
        }
        require_text("independent_unit", &self.independent_unit)?;
        if self.settlement_id.trim().is_empty() {
            return Err(invalid("settlement_id must not be empty"));
        }
        Ok(())
    }
}

/// What the server presents for one comparison: the frozen declaration, its pinned digest, the
/// criterion digest bound at allow, the linked rule inputs and any recorded exclusions and lineage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComparisonRequest {
    pub declaration: ExperimentDeclaration,
    /// The digest of the declaration as pinned at freeze. A changed declaration cannot present it.
    pub declaration_digest: ClaimedDigest,
    /// The criterion digest presented for the comparison. Must equal the one bound at allow.
    pub criterion_digest: ClaimedDigest,
    pub inputs: ComparisonInputs,
    #[serde(default)]
    pub budget_exhausted: bool,
    #[serde(default)]
    pub exclusions: Vec<ComparisonExclusion>,
    #[serde(default)]
    pub lineage: Vec<RecordRef>,
    /// Whether the comparison is an eligible predeclared one. An ineligible comparison is recorded
    /// but is excluded from the denominator with its reason.
    #[serde(default = "yes")]
    pub eligible: bool,
}

fn yes() -> bool {
    true
}

/// A structurally impossible comparison: the request cannot produce a valid settlement record at all.
/// A rule that finds its input missing is never this — it is an `Unresolved` decision with its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComparisonEvaluationError {
    /// The declaration failed the frozen contract (an unsupported version, a missing link, an invalid
    /// rule, threshold or scope).
    InvalidDeclaration(String),
    /// The presented declaration does not hash to the digest it was presented under.
    DeclarationDigestMismatch,
    /// The presented criterion digest is not the one bound at allow.
    CriterionDigestMismatch,
    /// The frozen rule refused the input shape or the parameters.
    RuleRefused(String),
}

impl fmt::Display for ComparisonEvaluationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDeclaration(reason) => {
                write!(formatter, "experiment declaration invalid: {reason}")
            }
            Self::DeclarationDigestMismatch => {
                write!(
                    formatter,
                    "declaration_digest_mismatch: the presented declaration changed"
                )
            }
            Self::CriterionDigestMismatch => {
                write!(
                    formatter,
                    "criterion_digest_mismatch: not the criterion bound at allow"
                )
            }
            Self::RuleRefused(reason) => {
                write!(formatter, "frozen rule refused the input: {reason}")
            }
        }
    }
}

impl std::error::Error for ComparisonEvaluationError {}

/// The fail-closed contract checks a comparison request must pass before anything is settled: the
/// declaration satisfies the frozen contract, the presented declaration hashes to its pinned digest,
/// and the criterion digest is the one bound at allow. Returns the computed declaration digest.
fn check_contract(
    admitted_criterion: &ClaimedDigest,
    request: &ComparisonRequest,
) -> Result<String, ComparisonEvaluationError> {
    request
        .declaration
        .validate()
        .map_err(|error| ComparisonEvaluationError::InvalidDeclaration(error.to_string()))?;
    let computed = request
        .declaration
        .digest()
        .map_err(|error| ComparisonEvaluationError::InvalidDeclaration(error.to_string()))?;
    if computed != request.declaration_digest.sha256 {
        return Err(ComparisonEvaluationError::DeclarationDigestMismatch);
    }
    if admitted_criterion.sha256 != request.criterion_digest.sha256 {
        return Err(ComparisonEvaluationError::CriterionDigestMismatch);
    }
    Ok(computed)
}

/// Evaluate the frozen rule ONCE over the linked inputs and build the authoritative settlement. Total
/// and fail-closed: every refusal is a distinct error and no settlement is produced for a declaration
/// that does not match its digest or a criterion that is not the one bound at allow.
pub fn evaluate_comparison(
    admitted_criterion: &ClaimedDigest,
    request: &ComparisonRequest,
) -> Result<ComparisonSettlement, ComparisonEvaluationError> {
    let computed = check_contract(admitted_criterion, request)?;
    // A pass share is only comparable over the frozen number of repeats.
    if let ComparisonInputs::Paired { pairs } = &request.inputs {
        let frozen = request.declaration.repeats;
        if let Some(pair) = pairs.iter().find(|pair| pair.repeats != frozen) {
            return Err(ComparisonEvaluationError::RuleRefused(format!(
                "task {} has {} repeats, the declaration froze {frozen}",
                pair.task_id, pair.repeats
            )));
        }
    }

    let input = request.inputs.as_rule_input(request.budget_exhausted);
    let evaluation: RuleEvaluation = request
        .declaration
        .rule
        .evaluate(&input)
        .map_err(|error| ComparisonEvaluationError::RuleRefused(error.to_string()))?;

    let outcome = if !request.eligible {
        ComparisonOutcome::Ineligible
    } else {
        match &evaluation.decision {
            RuleDecision::Supported => ComparisonOutcome::Supported,
            RuleDecision::Contradicted => ComparisonOutcome::Contradicted,
            RuleDecision::Unresolved { .. } => ComparisonOutcome::Unresolved,
        }
    };
    let unresolved = match &evaluation.decision {
        RuleDecision::Unresolved { missing } => missing.clone(),
        _ => Vec::new(),
    };

    let declaration = &request.declaration;
    let settlement = ComparisonSettlement {
        version: COMPARISON_SETTLEMENT_VERSION.into(),
        comparison: declaration.comparison.clone(),
        task: declaration.task.clone(),
        contract: declaration.contract.clone(),
        declaration_digest: ClaimedDigest {
            algorithm: DIGEST_ALGORITHM.into(),
            encoding: CANONICAL_ENCODING.into(),
            sha256: computed,
            source: Some(DigestSource {
                owner: "sea-forge".into(),
                kind: "experiment_declaration".into(),
                identity: declaration.comparison.identity.clone(),
                revision: declaration.comparison.revision.clone(),
            }),
        },
        criterion_digest: request.criterion_digest.clone(),
        rule: declaration.rule.name().into(),
        decision: evaluation.decision,
        basis: evaluation.basis,
        report: evaluation.report,
        independent_unit: declaration.independent_unit.clone(),
        eligible: request.eligible,
        outcome,
        lineage: request.lineage.clone(),
        exclusions: request.exclusions.clone(),
        unresolved,
        settlement_id: format!("comparison-settlement:{}", declaration.comparison.identity),
    };
    settlement
        .validate()
        .map_err(|error| ComparisonEvaluationError::InvalidDeclaration(error.to_string()))?;
    Ok(settlement)
}

/// Freeze one experiment declaration at its approved revision using the existing canonical-digest and
/// idempotent-ledger checks. An invalid declaration is refused; re-freezing identical content is
/// idempotent; a substitution at the same revision is refused, and a substitution is accepted only
/// under a new revision (a new approved revision).
pub fn freeze_experiment_declaration(
    root: &Path,
    actor: &str,
    declaration: &ExperimentDeclaration,
) -> Result<CommittedRecordRef, ForgeError> {
    declaration.validate().map_err(|error| ForgeError::Plan {
        class: "experiment_declaration_refused",
        message: error.to_string(),
    })?;
    let digest = declaration.digest()?;
    LedgerStream::open(root, sea_forge_authority::cep::LEDGER_ID, actor)?.commit_typed_once(
        EXPERIMENT_DECLARATION_KIND,
        format!(
            "cge-experiment-declaration:{}:{}",
            declaration.comparison.identity, declaration.comparison.revision
        ),
        vec!["sea-forge".into(), declaration.comparison.identity.clone()],
        declaration,
        vec![digest],
    )
}

/// Commit one comparison settlement, idempotently keyed per comparison identity so a duplicate
/// delivery preserves exactly one settlement and late evidence with a changed comparison is refused
/// rather than writing a second one.
pub fn commit_comparison_settlement(
    root: &Path,
    actor: &str,
    settlement: &ComparisonSettlement,
) -> Result<CommittedRecordRef, ForgeError> {
    settlement
        .validate()
        .map_err(|error| ForgeError::Internal(format!("comparison settlement invalid: {error}")))?;
    LedgerStream::open(root, sea_forge_authority::cep::LEDGER_ID, actor)?.commit_typed_once(
        COMPARISON_SETTLEMENT_KIND,
        format!(
            "cge-comparison-settlement:{}",
            settlement.comparison.identity
        ),
        vec![
            "sea-forge".to_string(),
            settlement.comparison.identity.clone(),
        ],
        settlement,
        vec![settlement.declaration_digest.sha256.clone()],
    )
}

/// The frozen experiment declaration committed at its approved revision, when one exists. The
/// comparison settlement resolves this from durable state rather than trusting the caller's copy, so a
/// substitution at the same revision cannot decide the settlement.
pub fn frozen_experiment_declaration(
    root: &Path,
    comparison: &RecordRef,
) -> Result<Option<ExperimentDeclaration>, ForgeError> {
    let ledger = LedgerStream::open(
        root,
        sea_forge_authority::cep::LEDGER_ID,
        "sea-forge-experiment-declaration-observer",
    )?;
    Ok(ledger
        .read_entries()?
        .iter()
        .filter(|entry| entry.record_kind == EXPERIMENT_DECLARATION_KIND)
        .filter_map(|entry| ExperimentDeclaration::deserialize(&entry.payload).ok())
        .find(|declaration| {
            declaration.comparison.identity == comparison.identity
                && declaration.comparison.revision == comparison.revision
        }))
}

/// Resolve the comparison's linked settled rounds from durable state before the frozen rule is
/// evaluated. A comparison cannot stand on empty or nonexistent lineage: every linked round must name
/// a committed criterion decision or comparison settlement, so caller-supplied inputs cannot invent
/// support that no settled round recorded. A refused, failed or unresolved round is still a recorded
/// round and resolves — only a round that was never settled is refused here.
fn resolve_settled_rounds(root: &Path, lineage: &[RecordRef]) -> Result<(), ForgeError> {
    if lineage.is_empty() {
        return Err(ForgeError::Plan {
            class: "comparison_settlement_refused",
            message: "unresolved_lineage: a comparison must link the settled rounds its inputs derive from"
                .into(),
        });
    }
    let entries = LedgerStream::open(
        root,
        sea_forge_authority::cep::LEDGER_ID,
        "sea-forge-comparison-lineage-observer",
    )?
    .read_entries()?;
    for reference in lineage {
        let resolved = entries.iter().any(|entry| {
            let id = match entry.record_kind.as_str() {
                "criterion_decision" => entry.payload.get("decision_id").and_then(Value::as_str),
                COMPARISON_SETTLEMENT_KIND => {
                    entry.payload.get("settlement_id").and_then(Value::as_str)
                }
                _ => None,
            };
            id == Some(reference.identity.as_str())
        });
        if !resolved {
            return Err(ForgeError::Plan {
                class: "comparison_settlement_refused",
                message: format!(
                    "unresolved_lineage: linked round {}:{}@{} has no committed record",
                    reference.kind, reference.identity, reference.revision
                ),
            });
        }
    }
    Ok(())
}

/// Evaluate and persist the comparison settlement for one comparison in a single step. The returned
/// settlement is the record written; its commitment is idempotent per comparison.
pub fn settle_comparison(
    root: &Path,
    actor: &str,
    admitted_criterion: &ClaimedDigest,
    request: &ComparisonRequest,
) -> Result<ComparisonSettlement, ForgeError> {
    // The fail-closed contract checks run first, so a mismatched declaration or criterion digest is
    // refused with its own distinct error regardless of the lineage.
    check_contract(admitted_criterion, request).map_err(|error| ForgeError::Plan {
        class: "comparison_settlement_refused",
        message: error.to_string(),
    })?;
    // The frozen rule, its threshold and its scope cannot change at the same revision once the
    // declaration is frozen (#228, §7.2.4). Resolve the frozen declaration from durable state: freeze
    // it on the first settlement, and refuse a presented declaration that differs from the frozen one.
    match frozen_experiment_declaration(root, &request.declaration.comparison)? {
        Some(frozen) if frozen != request.declaration => {
            return Err(ForgeError::Plan {
                class: "comparison_settlement_refused",
                message: format!(
                    "declaration_digest_mismatch: the presented declaration is not the frozen declaration for {}@{}",
                    request.declaration.comparison.identity, request.declaration.comparison.revision
                ),
            });
        }
        Some(_) => {}
        None => {
            freeze_experiment_declaration(root, actor, &request.declaration)?;
        }
    }
    // Resolve the linked settled rounds BEFORE the frozen rule evaluates the caller-supplied inputs.
    resolve_settled_rounds(root, &request.lineage)?;
    let settlement =
        evaluate_comparison(admitted_criterion, request).map_err(|error| ForgeError::Plan {
            class: "comparison_settlement_refused",
            message: error.to_string(),
        })?;
    commit_comparison_settlement(root, actor, &settlement)?;
    Ok(settlement)
}

/// The Q37 per-comparison accounting over a set of settlements: each **eligible** comparison counts
/// exactly once in the denominator regardless of how many retries produced it, only a `supported`
/// outcome contributes to the numerator, and the declared independent units are recorded once each.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonAccounting {
    /// Eligible comparisons, counted once per comparison identity.
    pub denominator: u64,
    /// Eligible comparisons whose outcome supports the capability claim.
    pub supporting: u64,
    pub outcome_counts: BTreeMap<String, u64>,
    /// The declared independent units, sorted and de-duplicated.
    pub independent_units: Vec<String>,
}

/// Tally the settlements using Q37's rules. An ineligible comparison is excluded; a retry (the same
/// comparison identity) does not add a second denominator entry.
pub fn account_comparisons(settlements: &[ComparisonSettlement]) -> ComparisonAccounting {
    let mut counted: BTreeMap<&str, &ComparisonSettlement> = BTreeMap::new();
    for settlement in settlements.iter().filter(|settlement| settlement.eligible) {
        counted
            .entry(settlement.comparison.identity.as_str())
            .or_insert(settlement);
    }
    let mut supporting = 0_u64;
    let mut outcome_counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut units: BTreeSet<&str> = BTreeSet::new();
    for settlement in counted.values() {
        *outcome_counts
            .entry(settlement.outcome.name().to_string())
            .or_insert(0) += 1;
        if settlement.outcome == ComparisonOutcome::Supported {
            supporting += 1;
        }
        units.insert(settlement.independent_unit.as_str());
    }
    ComparisonAccounting {
        denominator: counted.len() as u64,
        supporting,
        outcome_counts,
        independent_units: units.into_iter().map(str::to_string).collect(),
    }
}

fn require_text(field: &str, value: &str) -> Result<(), InvalidDeclaration> {
    if value.trim().is_empty() {
        Err(invalid(format!("{field} must not be empty")))
    } else {
        Ok(())
    }
}

fn require_ref(field: &str, reference: &RecordRef) -> Result<(), InvalidDeclaration> {
    if reference.owner.is_empty()
        || reference.kind.is_empty()
        || reference.identity.is_empty()
        || reference.revision.is_empty()
    {
        return Err(invalid(format!("missing required link {field}")));
    }
    match reference.qualification {
        LinkQualification::Qualified => Ok(()),
        LinkQualification::Stale => Err(invalid(format!("stale link {field}"))),
        LinkQualification::Unqualified => Err(invalid(format!("unqualified link {field}"))),
    }
}
