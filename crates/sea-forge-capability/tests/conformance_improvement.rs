//! Capability improvement from settled varied comparisons (#230, SPEC #201, Q30/Q37/Q40).
//!
//! An experiment Task's rounds are settled by `sea-forge-settlement` (#228) into one comparison
//! settlement per eligible comparison. `sea-forge-capability` alone records improvement from those
//! settlements: it requires at least three supporting settlements from separate independent units
//! (each unit contributing at most one), a rate of qualifying settlements over eligible comparisons
//! of at least 0.70 under Q37 accounting, quotes the contributing settlements and the rule, and
//! reports the outcome breakdown and uncertainty at the level the sample supports. It reproduces the
//! same record for the same evidence, recomputes standing from the remaining evidence after a linked
//! loss of qualification without rewriting history, and adds no promotion gate from uncertainty.

use std::collections::BTreeMap;

use sea_forge_authority::evidence_chain::{
    ClaimedDigest, DigestSource, LinkQualification, RecordRef, CANONICAL_ENCODING, DIGEST_ALGORITHM,
};
use sea_forge_authority::qualification::{LossState, QualificationFact, QualificationLoss};
use sea_forge_capability::improvement::assess_improvement;
use sea_forge_capability::promotion::{
    build_capability_record_with_improvement, default_v02_policy, parse_fixed,
};
use sea_forge_core::types::*;
use sea_forge_settlement::comparison::{
    ComparisonExclusion, ComparisonOutcome, ComparisonSettlement, ExclusionReason,
    COMPARISON_SETTLEMENT_VERSION,
};
use sea_forge_settlement::experiment_rules::RuleDecision;

const CAP: &str = "generate_and_validate_sea_model";

fn href(ch: char) -> String {
    std::iter::repeat_n(ch, 64).collect()
}

fn reference(identity: &str) -> RecordRef {
    RecordRef {
        owner: "sea-forge".into(),
        kind: "comparison".into(),
        identity: identity.into(),
        revision: "rev-1".into(),
        qualification: LinkQualification::Qualified,
    }
}

fn digest(ch: char) -> ClaimedDigest {
    ClaimedDigest {
        algorithm: DIGEST_ALGORITHM.into(),
        encoding: CANONICAL_ENCODING.into(),
        sha256: href(ch),
        source: Some(DigestSource {
            owner: "sea-forge".into(),
            kind: "experiment_declaration".into(),
            identity: "comparison:loop-1".into(),
            revision: "rev-1".into(),
        }),
    }
}

fn decision_for(outcome: ComparisonOutcome) -> RuleDecision {
    match outcome {
        ComparisonOutcome::Supported => RuleDecision::Supported,
        ComparisonOutcome::Contradicted => RuleDecision::Contradicted,
        _ => RuleDecision::Unresolved { missing: vec![] },
    }
}

/// One authoritative comparison settlement, built directly so each accounting case can be stated
/// exactly (the record shape is public; the evaluator that produces it is #228's).
fn settled(
    identity: &str,
    unit: &str,
    outcome: ComparisonOutcome,
    eligible: bool,
    exclusions: Vec<ComparisonExclusion>,
) -> ComparisonSettlement {
    ComparisonSettlement {
        version: COMPARISON_SETTLEMENT_VERSION.into(),
        comparison: reference(identity),
        task: RecordRef {
            owner: "cognate-workbench".into(),
            kind: "task".into(),
            identity: identity.into(),
            revision: "rev-1".into(),
            qualification: LinkQualification::Qualified,
        },
        contract: RecordRef {
            owner: "cognate-workbench".into(),
            kind: "contract".into(),
            identity: identity.into(),
            revision: "rev-1".into(),
            qualification: LinkQualification::Qualified,
        },
        declaration_digest: digest('a'),
        criterion_digest: digest('b'),
        rule: "paired_noninferiority".into(),
        decision: decision_for(outcome),
        basis: vec!["frozen rule".into()],
        report: vec![],
        independent_unit: unit.into(),
        eligible,
        outcome,
        lineage: vec![],
        exclusions,
        unresolved: vec![],
        settlement_id: format!("comparison-settlement:{identity}"),
    }
}

fn excluded(opportunity: &str, unit: &str, reason: ExclusionReason) -> ComparisonExclusion {
    ComparisonExclusion {
        opportunity: opportunity.into(),
        unit: unit.into(),
        reason,
        detail: "recorded under the frozen eligibility rule".into(),
    }
}

fn loss_for(identity: &str) -> QualificationFact {
    QualificationFact {
        loss: QualificationLoss::new(
            reference(identity),
            LossState::Invalid,
            "supporting evidence later failed independent verification",
        ),
        loss_ref: "loss_0001".into(),
    }
}

// ── 1. Fewer than three separate supporting units does not promote ──

#[test]
fn fewer_than_three_supporting_units_does_not_promote() {
    let two = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
    ];
    let improvement = assess_improvement(&two, &[]);
    assert!(!improvement.promoted);
    assert_eq!(improvement.denominator, 2);
    assert_eq!(improvement.supporting, 2);
    assert!(improvement
        .reasons
        .iter()
        .any(|r| r == "fewer_than_three_supporting_units"));
}

#[test]
fn three_supporting_units_at_or_above_the_rate_promote() {
    // 3 supported + 1 contradicted => 3/4 = 0.75 >= 0.70 with three units.
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
        settled(
            "c4",
            "unit-4",
            ComparisonOutcome::Contradicted,
            true,
            vec![],
        ),
    ];
    let improvement = assess_improvement(&set, &[]);
    assert!(
        improvement.promoted,
        "expected promotion, reasons {:?}",
        improvement.reasons
    );
    assert_eq!(improvement.denominator, 4);
    assert_eq!(improvement.supporting, 3);
    assert_eq!(parse_fixed(&improvement.rate), 750_000);
    assert!(improvement.reasons.is_empty());
}

// ── 2. Repeated success on the same opportunity adds no coverage and no unit ──

#[test]
fn repeated_success_on_the_same_opportunity_adds_no_coverage_and_no_unit() {
    // The same comparison identity delivered twice (a retry) plus two distinct units.
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
    ];
    let improvement = assess_improvement(&set, &[]);
    assert_eq!(improvement.denominator, 2, "a retry is one comparison");
    assert_eq!(improvement.supporting, 2);
    assert_eq!(improvement.supporting_units.len(), 2);
    assert_eq!(improvement.contributing.len(), 2);
}

#[test]
fn two_supported_opportunities_in_one_unit_count_once_toward_the_floor() {
    // Two distinct supporting comparisons that declare the SAME independent unit: at most one counts.
    let set = vec![
        settled("c1", "family-a", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "family-a", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "family-b", ComparisonOutcome::Supported, true, vec![]),
    ];
    let improvement = assess_improvement(&set, &[]);
    assert_eq!(improvement.denominator, 3);
    assert_eq!(improvement.supporting, 3);
    assert_eq!(improvement.supporting_units.len(), 2, "one unit, one entry");
    assert!(!improvement.promoted);
}

// ── 3. Refused, failed, incomplete and inconclusive stay in the denominator ──

#[test]
fn refused_failed_incomplete_and_inconclusive_stay_in_the_denominator() {
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
        settled("c4", "unit-4", ComparisonOutcome::Refused, true, vec![]),
        settled("c5", "unit-5", ComparisonOutcome::Failed, true, vec![]),
        settled("c6", "unit-6", ComparisonOutcome::Incomplete, true, vec![]),
        settled(
            "c7",
            "unit-7",
            ComparisonOutcome::Inconclusive,
            true,
            vec![],
        ),
    ];
    let improvement = assess_improvement(&set, &[]);
    assert_eq!(improvement.denominator, 7);
    assert_eq!(
        improvement.supporting, 3,
        "only supportive settlements count"
    );
    for outcome in ["refused", "failed", "incomplete", "inconclusive"] {
        assert_eq!(
            improvement.outcome_counts.get(outcome).copied(),
            Some(1),
            "outcome {outcome} must remain in the breakdown"
        );
    }
    // 3/7 < 0.70, so it does not promote.
    assert!(!improvement.promoted);
    assert!(improvement
        .reasons
        .iter()
        .any(|r| r == "rate_below_threshold"));
}

// ── 4. A rate below 0.70 does not promote; exclusions need a recorded reason ──

#[test]
fn a_rate_below_threshold_does_not_promote() {
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
        settled(
            "c4",
            "unit-4",
            ComparisonOutcome::Contradicted,
            true,
            vec![],
        ),
        settled("c5", "unit-5", ComparisonOutcome::Unresolved, true, vec![]),
    ];
    let improvement = assess_improvement(&set, &[]);
    assert_eq!(improvement.denominator, 5);
    assert_eq!(parse_fixed(&improvement.rate), 600_000);
    assert!(!improvement.promoted);
    assert!(improvement
        .reasons
        .iter()
        .any(|r| r == "rate_below_threshold"));
}

#[test]
fn an_ineligible_comparison_is_excluded_only_with_a_recorded_reason() {
    // An ineligible comparison carrying a recorded reason is excluded from the denominator.
    let with_reason = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
        settled(
            "c4",
            "unit-4",
            ComparisonOutcome::Ineligible,
            false,
            vec![excluded("c4", "unit-4", ExclusionReason::Ineligible)],
        ),
    ];
    let improvement = assess_improvement(&with_reason, &[]);
    assert_eq!(
        improvement.denominator, 3,
        "a recorded exclusion leaves the denominator"
    );
    assert!(improvement.promoted);
    assert_eq!(improvement.exclusions.len(), 1);
    assert_eq!(improvement.exclusions[0].reason, "ineligible");

    // An ineligible comparison with NO recorded reason cannot be silently dropped: it stays in the
    // denominator and blocks promotion.
    let without_reason = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
        settled("c4", "unit-4", ComparisonOutcome::Ineligible, false, vec![]),
    ];
    let improvement = assess_improvement(&without_reason, &[]);
    assert_eq!(improvement.denominator, 4);
    assert!(!improvement.promoted);
    assert!(improvement
        .reasons
        .iter()
        .any(|r| r == "ineligible_without_recorded_reason"));
}

// ── 5. The record quotes its contributing settlements and the rule ──

#[test]
fn the_record_quotes_its_contributing_settlements_and_the_rule() {
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
    ];
    let improvement = assess_improvement(&set, &[]);
    assert_eq!(improvement.rules, vec!["paired_noninferiority".to_string()]);
    assert_eq!(improvement.contributing.len(), 3);
    for contribution in &improvement.contributing {
        assert!(contribution
            .settlement_id
            .starts_with("comparison-settlement:c"));
        assert!(contribution.comparison.contains("sea-forge:comparison:"));
        assert_eq!(contribution.rule, "paired_noninferiority");
        assert_eq!(contribution.outcome, "supported");
    }
}

// ── 6. Uncertainty names the unit and is reported at the level the sample supports ──

#[test]
fn independent_comparisons_report_a_binomial_interval() {
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
        settled(
            "c4",
            "unit-4",
            ComparisonOutcome::Contradicted,
            true,
            vec![],
        ),
    ];
    let improvement = assess_improvement(&set, &[]);
    let u = &improvement.uncertainty;
    assert_eq!(
        u.method,
        ImprovementUncertaintyMethod::Binomial,
        "each comparison is its own independent unit"
    );
    assert!(u.unit.contains("unit-"), "the unit is named: {}", u.unit);
    assert_eq!(u.observations, 4);
    let lower = u
        .lower
        .as_ref()
        .expect("binomial interval has a lower bound");
    let upper = u
        .upper
        .as_ref()
        .expect("binomial interval has an upper bound");
    assert!(parse_fixed(lower) <= parse_fixed(&u.estimate));
    assert!(parse_fixed(&u.estimate) <= parse_fixed(upper));
    assert!(!u.adds_promotion_gate);
}

#[test]
fn a_small_unanimous_sample_reports_no_falsely_precise_interval() {
    // Three supported comparisons in separate units: a 1.0 rate with zero observed variance must not
    // report a [1.0, 1.0] interval. The observed counts and the limitation are reported instead.
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
    ];
    let improvement = assess_improvement(&set, &[]);
    let u = &improvement.uncertainty;
    assert_eq!(u.method, ImprovementUncertaintyMethod::Uninformative);
    assert!(u.lower.is_none() && u.upper.is_none());
    assert_eq!(u.observations, 3);
    assert!(u.limitation.is_some());
    assert!(!u.adds_promotion_gate);
    // The reporting is separate from promotion: three units at 1.0 still promote.
    assert!(improvement.promoted);

    // None supported, in separate units: also uninformative, never [0, 0].
    let none = vec![
        settled(
            "c1",
            "unit-1",
            ComparisonOutcome::Contradicted,
            true,
            vec![],
        ),
        settled(
            "c2",
            "unit-2",
            ComparisonOutcome::Contradicted,
            true,
            vec![],
        ),
        settled(
            "c3",
            "unit-3",
            ComparisonOutcome::Contradicted,
            true,
            vec![],
        ),
    ];
    let improvement = assess_improvement(&none, &[]);
    let u = &improvement.uncertainty;
    assert_eq!(u.method, ImprovementUncertaintyMethod::Uninformative);
    assert!(u.lower.is_none() && u.upper.is_none());
    assert!(u.limitation.is_some());
}

#[test]
fn shared_conditions_are_kept_as_whole_groups_with_the_group_count() {
    // Four comparisons in two declared units: whole groups are preserved and no interval is claimed.
    let set = vec![
        settled("c1", "family-a", ComparisonOutcome::Supported, true, vec![]),
        settled(
            "c2",
            "family-a",
            ComparisonOutcome::Contradicted,
            true,
            vec![],
        ),
        settled("c3", "family-b", ComparisonOutcome::Supported, true, vec![]),
        settled("c4", "family-b", ComparisonOutcome::Supported, true, vec![]),
    ];
    let improvement = assess_improvement(&set, &[]);
    let u = &improvement.uncertainty;
    assert_eq!(u.method, ImprovementUncertaintyMethod::WholeGroups);
    assert_eq!(u.groups, 2, "the number of independent groups is reported");
    assert!(u.lower.is_none() && u.upper.is_none());
    assert!(u.limitation.is_some());
}

#[test]
fn an_uninformative_sample_shows_counts_and_the_limitation() {
    let set = vec![settled(
        "c1",
        "unit-1",
        ComparisonOutcome::Supported,
        true,
        vec![],
    )];
    let improvement = assess_improvement(&set, &[]);
    let u = &improvement.uncertainty;
    assert_eq!(u.method, ImprovementUncertaintyMethod::Uninformative);
    assert_eq!(u.observations, 1);
    assert!(u.lower.is_none() && u.upper.is_none());
    assert!(u.limitation.is_some());
}

#[test]
fn uncertainty_adds_no_promotion_gate() {
    // Two sets with the same promotion outcome but different uncertainty methods.
    let independent = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
        settled(
            "c4",
            "unit-4",
            ComparisonOutcome::Contradicted,
            true,
            vec![],
        ),
    ];
    let grouped = vec![
        settled("c1", "family-a", ComparisonOutcome::Supported, true, vec![]),
        settled(
            "c2",
            "family-a",
            ComparisonOutcome::Contradicted,
            true,
            vec![],
        ),
        settled("c3", "family-b", ComparisonOutcome::Supported, true, vec![]),
        settled("c4", "family-c", ComparisonOutcome::Supported, true, vec![]),
    ];
    let a = assess_improvement(&independent, &[]);
    let b = assess_improvement(&grouped, &[]);
    assert_eq!(a.promoted, b.promoted);
    assert_ne!(a.uncertainty.method, b.uncertainty.method);
    assert!(a.promoted);
}

// ── 7. A linked loss of qualification recomputes standing from the remaining evidence ──

#[test]
fn a_linked_loss_of_qualification_recomputes_standing() {
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
    ];
    let before = assess_improvement(&set, &[]);
    assert!(before.promoted);
    let history = before.clone();

    // A loss names one contributing settlement's comparison reference: current standing is recomputed
    // from the remaining evidence.
    let after = assess_improvement(&set, &[loss_for("c1")]);
    assert!(!after.promoted);
    assert_eq!(after.denominator, 2);
    assert_eq!(after.supporting, 2);
    assert_eq!(
        before, history,
        "the prior record is unchanged; history is never rewritten"
    );
}

// ── 8. A rebuild is byte-identical apart from the rebuild time ──

#[test]
fn a_rebuild_is_byte_identical_apart_from_the_rebuild_time() {
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
    ];
    let improvement = assess_improvement(&set, &[]);
    let policy = default_v02_policy();
    let envelopes: Vec<SemanticEnvelope> = vec![];
    let declarations: Vec<SettlementDeclaration> = vec![];

    let r1 = build_capability_record_with_improvement(
        CAP,
        &envelopes,
        &declarations,
        Some(&improvement),
        &policy,
        "2026-12-09T12:00:00Z",
    )
    .unwrap();
    let r2 = build_capability_record_with_improvement(
        CAP,
        &envelopes,
        &declarations,
        Some(&improvement),
        &policy,
        "2026-12-09T12:00:00Z",
    )
    .unwrap();
    assert_eq!(
        serde_json::to_string(&r1).unwrap(),
        serde_json::to_string(&r2).unwrap(),
        "same inputs and rebuild time reproduce the same bytes"
    );

    let r3 = build_capability_record_with_improvement(
        CAP,
        &envelopes,
        &declarations,
        Some(&improvement),
        &policy,
        "2026-12-09T13:00:00Z",
    )
    .unwrap();
    assert_ne!(r1.rebuilt_at, r3.rebuilt_at);
    assert_eq!(r1.improvement, r3.improvement);
    assert_eq!(r1.status, r3.status);
}

// ── 9. Producer authority: a self-declared or local claim cannot promote ──

fn declaration_with(
    strength: SettlementStrength,
    qualifies: bool,
    author: Option<&str>,
) -> SettlementDeclaration {
    SettlementDeclaration {
        version: "0.2".into(),
        declaration_id: "decl_improvement".into(),
        settlement_ref: "set_improvement".into(),
        run_id: "run_improvement".into(),
        case_id: "case_improvement".into(),
        plan_item_id: CAP.into(),
        claim_manifest_sha256: "sha256:claim".into(),
        status: DeclarationStatus::Accepted,
        strength,
        qualifies_for_capability: qualifies,
        criteria_ref: "crit_improvement".into(),
        criteria_sha256: "sha256:criteria".into(),
        criteria_record_hash: "sha256:criteria-record".into(),
        criteria_declared_at: "2026-12-08T00:00:00Z".into(),
        job_contract_ref: None,
        origin_refs: vec![],
        verifier_ref: "swe_seed@1".into(),
        verifier_sha256: "sha256:verifier".into(),
        verification_evidence_refs: vec!["evi_gate".into()],
        declarer: Declarer {
            actor_id: "entity_acting".into(),
            authority_ref: "swe_seed".into(),
            role: "R-AA".into(),
            standing_basis: "external_verification".into(),
        },
        independence: DeclarationIndependence {
            acting_entity_id: "entity_acting".into(),
            independent: true,
            basis: "external_declarer_differs_from_actor".into(),
        },
        reliability: DeclarationReliability {
            feedback_delay_ms: 0,
            attribution_confidence: "1.000000".into(),
            gaming_exposure: "0.000000".into(),
            hidden_debt_blindness: "0.000000".into(),
            weight: "1.000000".into(),
            basis: "swe_seed_adapter".into(),
        },
        variation_tags: BTreeMap::new(),
        disruption_tags: vec![],
        orchestration_burden: None,
        issued_at: "2026-12-08T00:00:00Z".into(),
        source_evidence_refs: vec!["evi_gate".into()],
        adapter_attestation_ref: Some("attestation:swe-seed:1".into()),
        authored_by: author.map(String::from),
        authorization_ref: None,
        authorization_request_sha256: None,
        authorization_content_sha256: None,
        declaration_hash: String::new(),
    }
}

fn promoted_improvement() -> CapabilityImprovement {
    let set = vec![
        settled("c1", "unit-1", ComparisonOutcome::Supported, true, vec![]),
        settled("c2", "unit-2", ComparisonOutcome::Supported, true, vec![]),
        settled("c3", "unit-3", ComparisonOutcome::Supported, true, vec![]),
    ];
    let improvement = assess_improvement(&set, &[]);
    assert!(improvement.promoted);
    improvement
}

#[test]
fn a_local_claim_cannot_promote_even_with_promoted_improvement() {
    let policy = default_v02_policy();
    let local = declaration_with(SettlementStrength::Local, false, None);
    let record = build_capability_record_with_improvement(
        CAP,
        &[],
        &[local],
        Some(&promoted_improvement()),
        &policy,
        "2026-12-09T12:00:00Z",
    )
    .unwrap();
    assert_eq!(record.qualifying.declaration_count, 0);
    assert_ne!(record.status, CapabilityStatus::Proven);
}

#[test]
fn a_self_declared_claim_cannot_promote_even_with_promoted_improvement() {
    let policy = default_v02_policy();
    // Authored by the same actor that declared it (self-declared): the SoD re-check refuses it.
    let self_declared = declaration_with(SettlementStrength::Strong, false, Some("entity_acting"));
    let record = build_capability_record_with_improvement(
        CAP,
        &[],
        &[self_declared],
        Some(&promoted_improvement()),
        &policy,
        "2026-12-09T12:00:00Z",
    )
    .unwrap();
    assert_eq!(record.qualifying.declaration_count, 0);
    assert_ne!(record.status, CapabilityStatus::Proven);
}
