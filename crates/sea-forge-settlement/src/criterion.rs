//! Criterion-scoped settlement over a qualified observation (convergent governed execution #212,
//! SPEC #201, ADR-018, Q39/Q47).
//!
//! SEA Forge owns the criterion decision: the versioned record `cge.criterion-decision.v1` that says
//! whether the approved test for one Task revision was satisfied by one attempt's qualified evidence.
//! This module owns the *evaluation* — the settlement crate depends on `sea-forge-authority`, and the
//! server passes it the admitted criterion (the `cge.admission-binding.v1` recorded with the allow,
//! #210) plus the observation's evidence chain.
//!
//! The evaluation is fail-closed and total, exactly as the design's "Verify and settle" requires:
//!
//! * a **fully linked** observation (exact admitted invocation and attempt, matching criterion and
//!   instrument digests, a pinned measured-material revision, a producer with standing and a matching
//!   containment showing) that agrees yields [`DecisionOutcome::Accepted`];
//! * a completed check that disagrees yields a qualified [`DecisionOutcome::Contradicted`];
//! * an execution that failed yields [`DecisionOutcome::Failed`]; a check that cannot complete yields
//!   [`DecisionOutcome::Inconclusive`];
//! * each broken link yields an unsettled decision with a **distinct reason** and no accepted decision:
//!   `attempt_mismatch`, `stale_evidence`, `mismatched_instrument`, `unsupported_producer`,
//!   `missing_containment_showing`, `missing_verifier`.
//!
//! Exit zero alone, a `completed` status alone, or a partial attestation settles nothing: an accepted
//! decision requires the full link set *and* an agreeing completed check.
//!
//! The decision is a **separate record** from the minimal settlement receipt (ADR-016): the receipt is
//! unchanged and this record is persisted in the existing settlement ledger under its own record kind,
//! idempotently keyed per attempt so a restart or a duplicate delivery preserves one logical decision.

use std::path::Path;

use sea_forge_authority::evidence_chain::{
    validate_criterion_decision, AdmissionBinding, ClaimedDigest, CriterionDecision,
    DecisionOutcome, LinkQualification, MeasuredMaterial, RecordRef, CRITERION_DECISION_VERSION,
};
use sea_forge_core::errors::ForgeError;
use sea_forge_ledger::{CommittedRecordRef, LedgerStream};
use serde::Deserialize;

/// The record kind of a persisted criterion decision in the settlement ledger. Distinct from
/// `settlement_packet` (the operation-level settlement) so the minimal receipt is unaffected.
pub const CRITERION_DECISION_KIND: &str = "criterion_decision";

/// The producer of one observation, with the standing the authenticated boundary established.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct ProducerRef {
    /// The authenticated principal recorded as the observation's producer.
    pub principal: String,
    /// Whether the producer has standing to close a criterion. An actor whose claim is not backed by
    /// an independent, qualified producer is not supported (Q4).
    #[serde(default)]
    pub qualified: bool,
}

/// How the qualified check completed for the attempt.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheckResult {
    /// The check ran to completion; `agrees` says whether the observed property met the criterion.
    Completed,
    /// The admitted execution or verifier failed to complete as intended.
    Failed,
    /// The check could not complete (missing or unavailable measurement).
    Inconclusive,
}

/// The evidence chain the server passes to the settlement crate: the qualified observation plus the
/// links the frozen `cge.criterion-decision.v1` record joins on. Every field is data the trusted
/// observation boundary established; nothing here is authoritative on its own.
#[derive(Debug, Clone, Deserialize)]
pub struct CriterionEvidenceChain {
    /// The governed contract revision the criterion was declared under.
    pub contract: RecordRef,
    /// The criterion digest the attempt's evidence presents. Must equal the one bound at allow.
    pub criterion_digest: ClaimedDigest,
    /// The instrument digest the observation was measured with. Must equal the one bound at allow.
    pub instrument_digest: ClaimedDigest,
    /// The attempt this observation belongs to. Must equal the attempt admitted at allow.
    pub attempt_id: String,
    /// The invocation the observation was bound to at the execution boundary.
    pub invocation_id: String,
    /// The qualifying observation record whose measurement was presented.
    pub observation: RecordRef,
    /// Whether the presented evidence is stale (a superseded revision). The frozen
    /// `cge.criterion-decision.v1` contract never cites a stale observation link, so staleness is a
    /// recorded exclusion, not a link qualification.
    #[serde(default)]
    pub evidence_stale: bool,
    /// Whether the presented evidence has been disqualified by a recorded loss of qualification
    /// (#223, Q44/Q48). [`settle_criterion`] resolves this from the authority ledger, never from the
    /// caller: a disqualified observation cannot support a new accepted decision.
    #[serde(default)]
    pub disqualified: bool,
    /// The measured material, pinned to an immutable revision with the digest of those bytes.
    pub measured_material: MeasuredMaterial,
    /// The observation's producer and its standing.
    pub producer: ProducerRef,
    /// The execution-bound containment showing for the measured process, when one was produced.
    #[serde(default)]
    pub containment_showing: Option<RecordRef>,
    /// The verifier that evaluated the criterion, when one is recorded.
    #[serde(default)]
    pub verifier: Option<RecordRef>,
    /// The operation receipts the criterion decision links to (what happened to the invocation).
    pub operation_receipts: Vec<String>,
    /// How the check completed.
    pub check: CheckResult,
    /// For a completed check, whether the observed property met the approved criterion.
    #[serde(default)]
    pub agrees: Option<bool>,
}

/// A structurally impossible evaluation: the chain cannot produce a valid `cge.criterion-decision.v1`
/// record at all. A broken *link* is never this — it is an unsettled decision with a reason.
#[derive(Debug, PartialEq, Eq)]
pub enum CriterionEvaluationError {
    /// The chain named no operation receipt, so the decision could link to nothing.
    MissingOperationReceipts,
    /// The built decision did not satisfy the frozen `cge.criterion-decision.v1` contract.
    InvalidDecision(String),
}

impl std::fmt::Display for CriterionEvaluationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingOperationReceipts => {
                write!(f, "criterion evidence chain carries no operation receipts")
            }
            Self::InvalidDecision(reason) => {
                write!(f, "criterion decision is invalid: {reason}")
            }
        }
    }
}

impl std::error::Error for CriterionEvaluationError {}

fn decision_outcome_and_reason(
    admitted: &AdmissionBinding,
    chain: &CriterionEvidenceChain,
) -> (DecisionOutcome, String) {
    // An execution that failed did not complete the intended check: a failure, not a contradiction and
    // never an acceptance.
    if chain.check == CheckResult::Failed {
        return (DecisionOutcome::Failed, "execution_failure".into());
    }
    // Attempt mismatch: this evidence belongs to another attempt, so it cannot settle this one.
    if chain.attempt_id.trim().is_empty() || chain.attempt_id != admitted.attempt_id {
        return (DecisionOutcome::Inconclusive, "attempt_mismatch".into());
    }
    // Invocation mismatch: the decision accepts only the EXACT admitted invocation. An observation
    // bound to another invocation cannot settle this one even when the attempt id happens to agree.
    if chain.invocation_id.trim().is_empty() || chain.invocation_id != admitted.invocation_id {
        return (DecisionOutcome::Inconclusive, "invocation_mismatch".into());
    }
    // Stale evidence: a link superseded by a later revision cannot support a new decision.
    if chain.evidence_stale {
        return (DecisionOutcome::Inconclusive, "stale_evidence".into());
    }
    // Loss of qualification (#223, Q44/Q48): a later-recorded loss disqualifies the evidence, so a
    // new decision cannot rely on it. Distinct from staleness: the loss is the authority's own fact.
    if chain.disqualified {
        return (
            DecisionOutcome::Inconclusive,
            "disqualified_evidence".into(),
        );
    }
    if chain.observation.qualification != LinkQualification::Qualified {
        return (DecisionOutcome::Inconclusive, "unqualified_evidence".into());
    }
    // Mismatched instrument: measured with a different instrument than the approved one.
    if chain.instrument_digest.sha256 != admitted.instrument_digest.sha256 {
        return (
            DecisionOutcome::Inconclusive,
            "mismatched_instrument".into(),
        );
    }
    // Unsupported producer: the acting principal's own claim, or a producer without standing, cannot
    // close a criterion (Q4).
    if !chain.producer.qualified || chain.producer.principal == admitted.principal {
        return (DecisionOutcome::Inconclusive, "unsupported_producer".into());
    }
    // The criterion digest must be the one bound at allow: a digest that changed cannot be judged
    // against a different criterion.
    if chain.criterion_digest.sha256 != admitted.criterion_digest.sha256 {
        return (DecisionOutcome::Inconclusive, "mismatched_criterion".into());
    }
    // Missing containment showing: without an execution-bound showing the measurement is uncontained
    // and excluded from settlement (Q5).
    let Some(showing) = &chain.containment_showing else {
        return (
            DecisionOutcome::Inconclusive,
            "missing_containment_showing".into(),
        );
    };
    if showing.qualification != LinkQualification::Qualified {
        return (
            DecisionOutcome::Inconclusive,
            "unqualified_containment_showing".into(),
        );
    }
    // Missing verifier: no independent verifier evaluated the criterion. A verifier that is present
    // but empty or unqualified is not a recorded verifier either: validate identity, revision and
    // qualification here so the built decision cannot silently omit an invalid reference.
    match &chain.verifier {
        None => return (DecisionOutcome::Inconclusive, "missing_verifier".into()),
        Some(verifier)
            if verifier.owner.trim().is_empty()
                || verifier.kind.trim().is_empty()
                || verifier.identity.trim().is_empty()
                || verifier.revision.trim().is_empty()
                || verifier.qualification != LinkQualification::Qualified =>
        {
            return (DecisionOutcome::Inconclusive, "invalid_verifier".into())
        }
        Some(_) => {}
    }
    // The check itself. A completed check that agrees accepts; one that disagrees is a qualified
    // contradiction; a check that did not complete is inconclusive.
    match chain.check {
        CheckResult::Failed => unreachable!("handled above"),
        CheckResult::Inconclusive => (DecisionOutcome::Inconclusive, "check_inconclusive".into()),
        CheckResult::Completed => match chain.agrees {
            Some(true) => (
                DecisionOutcome::Accepted,
                "criterion satisfied on qualified evidence".into(),
            ),
            Some(false) => (
                DecisionOutcome::Contradicted,
                "qualified contradiction".into(),
            ),
            None => (DecisionOutcome::Inconclusive, "check_incomplete".into()),
        },
    }
}

/// Evaluate one attempt's qualified evidence against the criterion admitted at allow, producing the
/// frozen `cge.criterion-decision.v1` record. Total over the chain: every broken link yields an
/// unsettled decision with its distinct reason and no accepted decision.
pub fn evaluate_criterion(
    admitted: &AdmissionBinding,
    chain: &CriterionEvidenceChain,
) -> Result<CriterionDecision, CriterionEvaluationError> {
    if chain.operation_receipts.is_empty() {
        return Err(CriterionEvaluationError::MissingOperationReceipts);
    }
    let (outcome, reason) = decision_outcome_and_reason(admitted, chain);
    // A qualified contradiction carries the same showing as an acceptance; an unsettled decision
    // carries none (the frozen contract requires one only for `accepted`).
    let matching_showing = match outcome {
        DecisionOutcome::Accepted | DecisionOutcome::Contradicted => {
            chain.containment_showing.clone()
        }
        _ => None,
    };
    // An unsettled reading is preserved for diagnosis and excluded from criterion verification.
    let exclusions = if outcome == DecisionOutcome::Accepted {
        Vec::new()
    } else {
        vec![reason.clone()]
    };
    let decision = CriterionDecision {
        version: CRITERION_DECISION_VERSION.into(),
        task: admitted.task.clone(),
        contract: chain.contract.clone(),
        criterion: admitted.criterion.clone(),
        instrument_digest: admitted.instrument_digest.clone(),
        attempt_id: admitted.attempt_id.clone(),
        measured_material: chain.measured_material.clone(),
        decision_id: format!(
            "criterion-decision:{}:{}",
            admitted.criterion.identity, admitted.attempt_id
        ),
        outcome,
        operation_receipts: chain.operation_receipts.clone(),
        observation: chain.observation.clone(),
        reasons: vec![reason],
        matching_showing,
        exclusions,
    };
    validate_criterion_decision(&decision)
        .map_err(|e| CriterionEvaluationError::InvalidDecision(e.to_string()))?;
    Ok(decision)
}

/// Persist one criterion decision in the existing settlement ledger, idempotently keyed per attempt so
/// a restart or a duplicate delivery preserves exactly one logical decision. A conflicting
/// re-evaluation of the same attempt is refused by the ledger rather than overwriting the first.
pub fn commit_criterion_decision(
    root: &Path,
    actor: &str,
    operation_id: &str,
    decision: &CriterionDecision,
) -> Result<CommittedRecordRef, ForgeError> {
    validate_criterion_decision(decision)
        .map_err(|e| ForgeError::Internal(format!("criterion decision invalid: {e}")))?;
    let ledger = LedgerStream::open(root, sea_forge_authority::cep::LEDGER_ID, actor)?;
    ledger.commit_typed_once(
        CRITERION_DECISION_KIND,
        format!(
            "cge-criterion-decision:{operation_id}:{}",
            decision.attempt_id
        ),
        vec!["cognate".to_string(), operation_id.to_string()],
        decision,
        vec![decision.decision_id.clone()],
    )
}

/// The criterion decision committed for `operation_id`, when the settlement path wrote one. A
/// read-only lookup over the settlement ledger, keyed by the operation the decision was committed
/// for, so a run view can read the committed decision rather than relying on a run-local projection.
pub fn committed_criterion_decision(
    root: &Path,
    operation_id: &str,
) -> Result<Option<CriterionDecision>, ForgeError> {
    let prefix = format!("cge-criterion-decision:{operation_id}:");
    let ledger = LedgerStream::open(
        root,
        sea_forge_authority::cep::LEDGER_ID,
        "sea-forge-criterion-decision-observer",
    )?;
    Ok(ledger
        .read_entries()?
        .iter()
        .find(|entry| {
            entry.record_kind == CRITERION_DECISION_KIND
                && entry
                    .idempotency_key
                    .as_deref()
                    .is_some_and(|key| key.starts_with(&prefix))
        })
        .cloned()
        .and_then(|entry| serde_json::from_value(entry.payload).ok()))
}

/// Every supporting reference a new acceptance relies on: the qualifying observation, the
/// execution-bound containment showing and the measured material's pinned source. A recorded loss that
/// names any of them disqualifies a new decision (#223, Q44/Q48).
fn supporting_references(chain: &CriterionEvidenceChain) -> Vec<RecordRef> {
    let mut references = vec![chain.observation.clone()];
    if let Some(showing) = &chain.containment_showing {
        references.push(showing.clone());
    }
    if let Some(source) = &chain.measured_material.digest.source {
        references.push(RecordRef {
            owner: source.owner.clone(),
            kind: source.kind.clone(),
            identity: source.identity.clone(),
            revision: source.revision.clone(),
            qualification: LinkQualification::default(),
        });
    }
    references
}

/// Evaluate and persist the criterion decision for one operation in a single step. The returned
/// decision is the record written; its commitment is idempotent per attempt.
pub fn settle_criterion(
    root: &Path,
    actor: &str,
    operation_id: &str,
    admitted: &AdmissionBinding,
    chain: &CriterionEvidenceChain,
) -> Result<CriterionDecision, ForgeError> {
    // #223, Q44/Q48: a new criterion decision relies only on currently qualified evidence. Resolve
    // ALL the supporting evidence's current qualification from the recorded losses before evaluating,
    // not just the observation: the containment showing and the measured material are dependencies of
    // an acceptance too. A ledger that cannot be read fails closed: no decision is committed on
    // evidence whose standing is unknown.
    let facts = sea_forge_authority::qualification::read_qualification_losses(root)?;
    let disqualified = supporting_references(chain).iter().any(|reference| {
        matches!(
            sea_forge_authority::qualification::resolve_qualification(&facts, reference),
            sea_forge_authority::qualification::Qualification::Disqualified(_)
        )
    });
    let mut effective = chain.clone();
    effective.disqualified = disqualified;
    let decision = evaluate_criterion(admitted, &effective)
        .map_err(|e| ForgeError::Internal(format!("criterion evaluation failed: {e}")))?;
    commit_criterion_decision(root, actor, operation_id, &decision)?;
    Ok(decision)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_forge_authority::evidence_chain::{
        DigestSource, ADMISSION_BINDING_VERSION, CANONICAL_ENCODING, DIGEST_ALGORITHM,
    };

    fn href(ch: char) -> String {
        std::iter::repeat_n(ch, 64).collect()
    }

    fn ref_(owner: &str, kind: &str, identity: &str, revision: &str) -> RecordRef {
        RecordRef {
            owner: owner.into(),
            kind: kind.into(),
            identity: identity.into(),
            revision: revision.into(),
            qualification: LinkQualification::Qualified,
        }
    }

    fn digest(kind: &str, identity: &str, revision: &str, ch: char) -> ClaimedDigest {
        ClaimedDigest {
            algorithm: DIGEST_ALGORITHM.into(),
            encoding: CANONICAL_ENCODING.into(),
            sha256: href(ch),
            source: Some(DigestSource {
                owner: "cognate-workbench".into(),
                kind: kind.into(),
                identity: identity.into(),
                revision: revision.into(),
            }),
        }
    }

    fn admitted() -> AdmissionBinding {
        AdmissionBinding {
            version: ADMISSION_BINDING_VERSION.into(),
            workspace: ref_("sea-forge", "workspace", "workspace:demo", "rev-1"),
            task: ref_("cognate-workbench", "task", "task:config-migrate", "rev-1"),
            criterion: ref_(
                "cognate-workbench",
                "criterion",
                "crit:config-parses",
                "rev-1",
            ),
            approval_ref: "apr-1".into(),
            criterion_digest: digest(
                "approved_criterion_snapshot",
                "crit:config-parses",
                "rev-1",
                'a',
            ),
            instrument_digest: digest("instrument", "instrument:json-check", "rev-1", 'b'),
            invocation_id: "op-1".into(),
            attempt_id: "attempt-1".into(),
            principal: "cognate-service".into(),
            governing_context: "ctx:governed".into(),
            verified_assignment: None,
            case_or_plan_item: None,
            relies_on: Vec::new(),
        }
    }

    /// A fully linked, agreeing observation — the shape a qualified producer supplies.
    fn chain() -> CriterionEvidenceChain {
        CriterionEvidenceChain {
            contract: ref_(
                "cognate-workbench",
                "contract",
                "contract:config-migrate",
                "rev-2",
            ),
            criterion_digest: digest(
                "approved_criterion_snapshot",
                "crit:config-parses",
                "rev-1",
                'a',
            ),
            instrument_digest: digest("instrument", "instrument:json-check", "rev-1", 'b'),
            attempt_id: "attempt-1".into(),
            invocation_id: "op-1".into(),
            observation: ref_("realitytrace", "observation", "obs:1", "rev-1"),
            evidence_stale: false,
            disqualified: false,
            measured_material: MeasuredMaterial {
                identity: "material:config.json".into(),
                revision: "rev-1".into(),
                digest: digest("measured_material", "material:config.json", "rev-1", 'c'),
            },
            producer: ProducerRef {
                principal: "realitytrace-verifier".into(),
                qualified: true,
            },
            containment_showing: Some(ref_(
                "cognate-runtime",
                "containment_showing",
                "showing:1",
                "rev-1",
            )),
            verifier: Some(ref_(
                "cognate-runtime",
                "verifier",
                "verifier:json-check",
                "rev-1",
            )),
            operation_receipts: vec!["receipt:op-1".into()],
            check: CheckResult::Completed,
            agrees: Some(true),
        }
    }

    fn outcome_and_reasons(
        admitted: &AdmissionBinding,
        chain: &CriterionEvidenceChain,
    ) -> (DecisionOutcome, Vec<String>) {
        let decision = evaluate_criterion(admitted, chain).expect("decision is structurally valid");
        (decision.outcome, decision.reasons)
    }

    #[test]
    fn fully_linked_agreeing_observation_is_accepted_and_carries_the_showing() {
        let decision = evaluate_criterion(&admitted(), &chain()).unwrap();
        assert_eq!(decision.outcome, DecisionOutcome::Accepted);
        assert_eq!(decision.attempt_id, "attempt-1");
        assert_eq!(decision.operation_receipts, vec!["receipt:op-1"]);
        assert_eq!(decision.observation.identity, "obs:1");
        assert!(decision.matching_showing.is_some());
        assert_eq!(decision.task.identity, "task:config-migrate");
        assert_eq!(decision.criterion.identity, "crit:config-parses");
        validate_criterion_decision(&decision).expect("the record satisfies the frozen contract");
    }

    #[test]
    fn completed_check_that_disagrees_is_a_qualified_contradiction() {
        let mut c = chain();
        c.agrees = Some(false);
        let decision = evaluate_criterion(&admitted(), &c).unwrap();
        assert_eq!(decision.outcome, DecisionOutcome::Contradicted);
        assert!(decision.matching_showing.is_some());
        assert_eq!(decision.reasons, vec!["qualified contradiction"]);
    }

    #[test]
    fn execution_failure_and_inconclusive_are_distinct_from_a_contradiction() {
        let mut failed = chain();
        failed.check = CheckResult::Failed;
        let decision = evaluate_criterion(&admitted(), &failed).unwrap();
        assert_eq!(decision.outcome, DecisionOutcome::Failed);
        assert_eq!(decision.reasons, vec!["execution_failure"]);
        assert!(decision.matching_showing.is_none());

        let mut inconclusive = chain();
        inconclusive.check = CheckResult::Inconclusive;
        let decision = evaluate_criterion(&admitted(), &inconclusive).unwrap();
        assert_eq!(decision.outcome, DecisionOutcome::Inconclusive);
        assert_eq!(decision.reasons, vec!["check_inconclusive"]);

        let mut incomplete = chain();
        incomplete.agrees = None;
        let decision = evaluate_criterion(&admitted(), &incomplete).unwrap();
        assert_eq!(decision.outcome, DecisionOutcome::Inconclusive);
        assert_eq!(decision.reasons, vec!["check_incomplete"]);
    }

    #[test]
    fn each_broken_link_yields_an_unsettled_decision_with_a_distinct_reason() {
        // missing containment showing
        let mut missing_showing = chain();
        missing_showing.containment_showing = None;
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &missing_showing);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["missing_containment_showing"]);

        // stale evidence (the presented evidence was superseded)
        let mut stale = chain();
        stale.evidence_stale = true;
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &stale);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["stale_evidence"]);

        // mismatched instrument
        let mut instrument = chain();
        instrument.instrument_digest.sha256 = href('d');
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &instrument);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["mismatched_instrument"]);

        // unsupported producer (no standing)
        let mut unsupported = chain();
        unsupported.producer.qualified = false;
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &unsupported);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["unsupported_producer"]);

        // unsupported producer (the acting principal's own claim, Q4)
        let mut self_asserted = chain();
        self_asserted.producer.principal = "cognate-service".into();
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &self_asserted);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["unsupported_producer"]);

        // missing verifier
        let mut no_verifier = chain();
        no_verifier.verifier = None;
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &no_verifier);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["missing_verifier"]);

        // attempt mismatch
        let mut attempt = chain();
        attempt.attempt_id = "attempt-2".into();
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &attempt);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["attempt_mismatch"]);
    }

    /// #212: acceptance is judged against the EXACT admitted invocation as well as the attempt. An
    /// observation bound to another invocation is unsettled even when the attempt id agrees.
    #[test]
    fn an_observation_bound_to_another_invocation_is_unsettled() {
        let mut c = chain();
        c.invocation_id = "op-2".into();
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &c);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["invocation_mismatch"]);
    }

    /// #212: a verifier that is present but empty or unqualified is not a recorded verifier. The
    /// acceptance check reports its own diagnostic reason instead of omitting the reference.
    #[test]
    fn an_invalid_verifier_reference_is_unsettled() {
        let mut empty = chain();
        empty.verifier = Some(ref_("cognate-runtime", "verifier", "", "rev-1"));
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &empty);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["invalid_verifier"]);

        let mut unqualified = chain();
        let mut verifier = ref_(
            "cognate-runtime",
            "verifier",
            "verifier:json-check",
            "rev-1",
        );
        verifier.qualification = LinkQualification::Unqualified;
        unqualified.verifier = Some(verifier);
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &unqualified);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["invalid_verifier"]);
    }

    #[test]
    fn exit_zero_completed_status_and_partial_attestation_settle_nothing() {
        // A completed, agreeing check with no containment showing is not an acceptance.
        let mut completed_only = chain();
        completed_only.containment_showing = None;
        assert_ne!(
            evaluate_criterion(&admitted(), &completed_only)
                .unwrap()
                .outcome,
            DecisionOutcome::Accepted
        );

        // A completed status with no result at all is inconclusive.
        let mut status_only = chain();
        status_only.agrees = None;
        assert_eq!(
            evaluate_criterion(&admitted(), &status_only)
                .unwrap()
                .outcome,
            DecisionOutcome::Inconclusive
        );

        // A partial attestation (here: a missing verifier) is unsettled.
        let mut partial = chain();
        partial.verifier = None;
        assert_ne!(
            evaluate_criterion(&admitted(), &partial).unwrap().outcome,
            DecisionOutcome::Accepted
        );
    }

    #[test]
    fn a_chain_with_no_operation_receipts_is_structurally_refused() {
        let mut c = chain();
        c.operation_receipts.clear();
        assert_eq!(
            evaluate_criterion(&admitted(), &c),
            Err(CriterionEvaluationError::MissingOperationReceipts)
        );
    }

    #[test]
    fn a_disqualified_observation_is_unsettled_with_its_own_reason() {
        let mut c = chain();
        c.disqualified = true;
        let (outcome, reasons) = outcome_and_reasons(&admitted(), &c);
        assert_ne!(outcome, DecisionOutcome::Accepted);
        assert_eq!(reasons, vec!["disqualified_evidence"]);
    }

    /// #223, Q44/Q48: a loss of qualification recorded through the authority path leaves the prior
    /// decision readable (append-only) and makes a new decision for the same evidence unsettled: a new
    /// decision relies only on currently qualified evidence.
    #[test]
    fn a_recorded_loss_settles_a_new_decision_unsettled_and_keeps_the_prior_one_readable() {
        let dir = tempfile::tempdir().unwrap();
        let admitted = admitted();
        let chain = chain();

        let first = settle_criterion(dir.path(), "settler", "op-1", &admitted, &chain).unwrap();
        assert_eq!(first.outcome, DecisionOutcome::Accepted);

        sea_forge_authority::qualification::record_qualification_loss(
            dir.path(),
            "authority",
            &sea_forge_authority::qualification::QualificationLoss::new(
                chain.observation.clone(),
                sea_forge_authority::qualification::LossState::Stale,
                "superseded by rev-2",
            ),
        )
        .unwrap();

        let second = settle_criterion(dir.path(), "settler", "op-2", &admitted, &chain).unwrap();
        assert_eq!(second.outcome, DecisionOutcome::Inconclusive);
        assert_eq!(second.reasons, vec!["disqualified_evidence"]);

        // Append-only: the prior accepted decision is unchanged and still readable.
        let decisions: Vec<CriterionDecision> = sea_forge_ledger::LedgerStream::open(
            dir.path(),
            sea_forge_authority::cep::LEDGER_ID,
            "test",
        )
        .unwrap()
        .read_entries()
        .unwrap()
        .iter()
        .filter(|e| e.record_kind == CRITERION_DECISION_KIND)
        .cloned()
        .map(|e| serde_json::from_value(e.payload).unwrap())
        .collect();
        assert!(decisions
            .iter()
            .any(|d| d.outcome == DecisionOutcome::Accepted));
        assert!(decisions
            .iter()
            .any(|d| d.outcome == DecisionOutcome::Inconclusive));
    }

    /// #223, Q44/Q48: a loss recorded against ANY supporting evidence — not only the observation —
    /// disqualifies a new acceptance. The containment showing and the measured material are
    /// dependencies too.
    #[test]
    fn a_loss_on_any_supporting_evidence_disqualifies_a_new_decision() {
        use sea_forge_authority::qualification::{
            record_qualification_loss, LossState, QualificationLoss,
        };

        let admitted = admitted();

        // A loss on the containment showing.
        let dir = tempfile::tempdir().unwrap();
        record_qualification_loss(
            dir.path(),
            "authority",
            &QualificationLoss::new(
                ref_(
                    "cognate-runtime",
                    "containment_showing",
                    "showing:1",
                    "rev-1",
                ),
                LossState::Invalid,
                "the showing was withdrawn",
            ),
        )
        .unwrap();
        let decision =
            settle_criterion(dir.path(), "settler", "op-1", &admitted, &chain()).unwrap();
        assert_eq!(decision.outcome, DecisionOutcome::Inconclusive);
        assert_eq!(decision.reasons, vec!["disqualified_evidence"]);

        // A loss on the measured material's pinned source.
        let dir = tempfile::tempdir().unwrap();
        record_qualification_loss(
            dir.path(),
            "authority",
            &QualificationLoss::new(
                ref_(
                    "cognate-workbench",
                    "measured_material",
                    "material:config.json",
                    "rev-1",
                ),
                LossState::Stale,
                "the material was superseded",
            ),
        )
        .unwrap();
        let decision =
            settle_criterion(dir.path(), "settler", "op-1", &admitted, &chain()).unwrap();
        assert_eq!(decision.outcome, DecisionOutcome::Inconclusive);
        assert_eq!(decision.reasons, vec!["disqualified_evidence"]);
    }

    #[test]
    fn commit_is_idempotent_per_attempt_and_a_conflicting_re_evaluation_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let admitted = admitted();
        let chain = chain();
        let decision = evaluate_criterion(&admitted, &chain).unwrap();

        let first = commit_criterion_decision(dir.path(), "settler", "op-1", &decision).unwrap();
        // A duplicate delivery of the same attempt returns the SAME committed record.
        let second = commit_criterion_decision(dir.path(), "settler", "op-1", &decision).unwrap();
        assert_eq!(first.entry_ulid(), second.entry_ulid());

        // A conflicting re-evaluation of the same attempt is refused, never overwritten.
        let mut changed = chain.clone();
        changed.agrees = Some(false);
        let conflicting = evaluate_criterion(&admitted, &changed).unwrap();
        assert!(commit_criterion_decision(dir.path(), "settler", "op-1", &conflicting).is_err());
    }
}
