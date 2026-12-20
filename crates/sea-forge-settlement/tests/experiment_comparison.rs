//! Experiment comparison settlement and Q37 per-comparison accounting (#228, SPEC #201).
//!
//! An experiment is a Task whose frozen contract declares a pinned baseline, the intervention, the
//! scoring command, repeat/allocation rules, eligibility, the fixed rule and its parameters, the
//! observable property, the comparison conditions and the budget. SEA-Forge validates that declaration
//! at freeze with the existing canonical-digest and idempotent-ledger checks (a substitution is a new
//! approved revision) and evaluates the frozen rule ONCE over the linked settled rounds to emit one
//! authoritative comparison settlement with its lineage, exclusions and declared independent unit.
//!
//! These vectors pin each of the six frozen rules (#208) to a frozen experiment contract and drive it
//! through the comparison evaluator, so the same contract that decide() would see is the one settled.

use sea_forge_authority::evidence_chain::{
    ClaimedDigest, DigestSource, LinkQualification, RecordRef, CANONICAL_ENCODING, DIGEST_ALGORITHM,
};
use sea_forge_settlement::comparison::{
    account_comparisons, commit_comparison_settlement, evaluate_comparison,
    freeze_experiment_declaration, settle_comparison, ComparisonEvaluationError,
    ComparisonExclusion, ComparisonInputs, ComparisonOutcome, ComparisonRequest, ExclusionReason,
    ExperimentDeclaration, COMPARISON_SETTLEMENT_KIND, EXPERIMENT_DECLARATION_VERSION,
};
use sea_forge_settlement::experiment_rules::{
    HumanJudgment, PairedResult, RegressionTask, Rule, RuleDecision,
};
use serde_json::json;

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
            owner: "sea-forge".into(),
            kind: kind.into(),
            identity: identity.into(),
            revision: revision.into(),
        }),
    }
}

/// The frozen experiment contract: one declared comparison on the experiment Task.
fn declaration(rule: Rule) -> ExperimentDeclaration {
    ExperimentDeclaration {
        version: EXPERIMENT_DECLARATION_VERSION.into(),
        comparison: ref_("sea-forge", "comparison", "comparison:loop-1", "rev-1"),
        task: ref_("cognate-workbench", "task", "task:loop-1", "rev-1"),
        contract: ref_("cognate-workbench", "contract", "contract:loop-1", "rev-1"),
        baseline: "baseline:agent@rev-1".into(),
        intervention: "candidate:agent@rev-2".into(),
        scoring_command: "just score".into(),
        repeats: 3,
        allocation: "interleaved".into(),
        eligibility: "one eligible predeclared comparison per capability unit".into(),
        rule,
        observable_property: "task pass rate".into(),
        comparison_conditions: vec!["same frozen harness".into(), "held-out tasks".into()],
        budget: 120,
        independent_unit: "task-family:config-migrate".into(),
    }
}

fn fields_rule() -> Rule {
    Rule::FieldsPresent {
        required: vec!["claim_id".into(), "outcome".into()],
    }
}

fn request(decl: ExperimentDeclaration, inputs: ComparisonInputs) -> ComparisonRequest {
    let sha256 = decl.digest().expect("declaration digests");
    let identity = decl.comparison.identity.clone();
    let revision = decl.comparison.revision.clone();
    ComparisonRequest {
        declaration: decl,
        declaration_digest: ClaimedDigest {
            algorithm: DIGEST_ALGORITHM.into(),
            encoding: CANONICAL_ENCODING.into(),
            sha256,
            source: Some(DigestSource {
                owner: "sea-forge".into(),
                kind: "experiment_declaration".into(),
                identity,
                revision,
            }),
        },
        criterion_digest: digest("approved_criterion_snapshot", "crit:loop-1", "rev-1", 'a'),
        inputs,
        budget_exhausted: false,
        exclusions: Vec::new(),
        lineage: Vec::new(),
        eligible: true,
    }
}

fn admitted() -> ClaimedDigest {
    digest("approved_criterion_snapshot", "crit:loop-1", "rev-1", 'a')
}

fn tmp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

// ── Freeze: invalid declaration refused; substitution is a new revision ──

#[test]
fn an_invalid_rule_is_refused_at_freeze_and_a_substitution_is_a_new_revision() {
    let dir = tmp();
    let invalid = declaration(Rule::StaticRatio { max: 1.5 }); // out of scope
    assert!(invalid.validate().is_err());
    assert!(freeze_experiment_declaration(dir.path(), "settler", &invalid).is_err());

    // An empty required field is refused too.
    let mut empty = declaration(fields_rule());
    empty.scoring_command.clear();
    assert!(freeze_experiment_declaration(dir.path(), "settler", &empty).is_err());

    // A valid declaration freezes, and freezing the identical content is idempotent.
    let frozen = declaration(fields_rule());
    let first = freeze_experiment_declaration(dir.path(), "settler", &frozen).unwrap();
    let again = freeze_experiment_declaration(dir.path(), "settler", &frozen).unwrap();
    assert_eq!(first.entry_ulid(), again.entry_ulid());

    // A substitution at the same revision is refused: a changed rule is a new approved revision.
    let substituted = declaration(Rule::StaticRatio { max: 0.90 });
    assert!(freeze_experiment_declaration(dir.path(), "settler", &substituted).is_err());

    // The substituted declaration under a new revision is accepted.
    let mut new_revision = substituted;
    new_revision.comparison.revision = "rev-2".into();
    assert!(freeze_experiment_declaration(dir.path(), "settler", &new_revision).is_ok());
}

// ── Evaluate once over linked rounds; lineage and unit recorded ──

#[test]
fn a_comparison_is_evaluated_once_and_records_its_lineage_and_unit() {
    let mut req = request(
        declaration(fields_rule()),
        ComparisonInputs::Fields {
            document: Some(json!({"claim_id": "C1", "outcome": "accepted"})),
        },
    );
    req.lineage = vec![ref_("realitytrace", "criterion_decision", "cd:1", "rev-1")];
    let settlement = evaluate_comparison(&admitted(), &req).unwrap();

    assert_eq!(settlement.rule, "fields_present");
    assert_eq!(settlement.outcome, ComparisonOutcome::Supported);
    assert_eq!(settlement.independent_unit, "task-family:config-migrate");
    assert_eq!(settlement.lineage.len(), 1);
    assert_eq!(settlement.lineage[0].identity, "cd:1");
    assert!(settlement.unresolved.is_empty());
    // Exactly one denominator entry: the settlement identifies one comparison.
    assert!(settlement.eligible);
}

#[test]
fn a_mismatched_criterion_digest_is_refused() {
    let mut req = request(
        declaration(fields_rule()),
        ComparisonInputs::Fields {
            document: Some(json!({"claim_id": "C1", "outcome": "accepted"})),
        },
    );
    req.criterion_digest = digest("approved_criterion_snapshot", "crit:loop-1", "rev-1", 'd');
    assert_eq!(
        evaluate_comparison(&admitted(), &req),
        Err(ComparisonEvaluationError::CriterionDigestMismatch)
    );
}

#[test]
fn a_presented_declaration_that_does_not_match_its_digest_is_refused() {
    let req = request(
        declaration(fields_rule()),
        ComparisonInputs::Fields {
            document: Some(json!({"claim_id": "C1", "outcome": "accepted"})),
        },
    );
    // Re-present the declaration under a substituted rule but keep the old digest: refused.
    let mut substituted = req.clone();
    substituted.declaration.rule = Rule::StaticRatio { max: 0.90 };
    assert_eq!(
        evaluate_comparison(&admitted(), &substituted),
        Err(ComparisonEvaluationError::DeclarationDigestMismatch)
    );
}

// ── Missing pair, refused round and budget interruption follow the rule ──

#[test]
fn a_missing_pair_a_refused_round_and_a_budget_interruption_are_recorded() {
    let paired = || Rule::PairedNonInferiority {
        margin: 0.05,
        level: 0.90,
        seed: 12_345,
        resamples: 10_000,
        min_tasks: 2,
    };
    // A missing pair leaves the rule unresolved and names what is missing.
    let mut req = request(
        declaration(paired()),
        ComparisonInputs::Paired {
            pairs: vec![
                PairedResult {
                    task_id: "t1".into(),
                    repeats: 3,
                    baseline_passes: Some(3),
                    candidate_passes: Some(3),
                },
                PairedResult {
                    task_id: "t2".into(),
                    repeats: 3,
                    baseline_passes: Some(3),
                    candidate_passes: None,
                },
            ],
        },
    );
    req.exclusions = vec![ComparisonExclusion {
        opportunity: "t2".into(),
        unit: "task-family:config-migrate".into(),
        reason: ExclusionReason::MissingPair,
        detail: "candidate round refused".into(),
    }];
    let settlement = evaluate_comparison(&admitted(), &req).unwrap();
    assert_eq!(settlement.outcome, ComparisonOutcome::Unresolved);
    assert!(settlement.unresolved.iter().any(|r| r.contains("t2")));
    assert_eq!(settlement.exclusions.len(), 1);
    assert_eq!(
        settlement.exclusions[0].reason,
        ExclusionReason::MissingPair
    );

    // A refused round is recorded with its reason and the rule still governs the outcome.
    let mut refused = request(
        declaration(fields_rule()),
        ComparisonInputs::Fields {
            document: Some(json!({"claim_id": "C1", "outcome": "accepted"})),
        },
    );
    refused.exclusions = vec![ComparisonExclusion {
        opportunity: "t9".into(),
        unit: "task-family:config-migrate".into(),
        reason: ExclusionReason::Refused,
        detail: "authority refused the round".into(),
    }];
    let with_refusal = evaluate_comparison(&admitted(), &refused).unwrap();
    assert_eq!(with_refusal.outcome, ComparisonOutcome::Supported);
    assert_eq!(with_refusal.exclusions[0].reason, ExclusionReason::Refused);

    // The caller cannot dilute a loss with a repeat count the declaration did not freeze.
    let mut diluted = req.clone();
    if let ComparisonInputs::Paired { pairs } = &mut diluted.inputs {
        pairs[0].repeats = 100;
    }
    let refused = evaluate_comparison(&admitted(), &diluted).unwrap_err();
    assert!(refused.to_string().contains("froze 3"), "{refused}");

    // A budget interruption is the rule's own unresolved reason.
    let mut interrupted = request(
        declaration(paired()),
        ComparisonInputs::Paired {
            pairs: vec![PairedResult {
                task_id: "t1".into(),
                repeats: 3,
                baseline_passes: Some(3),
                candidate_passes: Some(3),
            }],
        },
    );
    interrupted.budget_exhausted = true;
    let budget = evaluate_comparison(&admitted(), &interrupted).unwrap();
    assert_eq!(budget.outcome, ComparisonOutcome::Unresolved);
    assert!(budget.unresolved.iter().any(|r| r.contains("budget")));
}

// ── One denominator entry per eligible comparison; retries stay within it ──

#[test]
fn each_eligible_comparison_is_one_denominator_entry_and_retries_stay_within_it() {
    let supported = evaluate_comparison(
        &admitted(),
        &request(
            declaration(fields_rule()),
            ComparisonInputs::Fields {
                document: Some(json!({"claim_id": "C1", "outcome": "accepted"})),
            },
        ),
    )
    .unwrap();

    // A retry of the same opportunity is the same comparison: same identity, same denominator entry.
    let mut retry = supported.clone();
    retry.settlement_id = format!("{}-retry", supported.settlement_id);

    let mut contradicted_decl = declaration(fields_rule());
    contradicted_decl.comparison.identity = "comparison:other".into();
    let contradicted = evaluate_comparison(
        &admitted(),
        &request(
            contradicted_decl,
            ComparisonInputs::Fields {
                document: Some(json!({"claim_id": "C1"})),
            },
        ),
    )
    .unwrap();
    assert_eq!(contradicted.outcome, ComparisonOutcome::Contradicted);

    let accounting = account_comparisons(&[supported.clone(), retry, contradicted]);
    assert_eq!(
        accounting.denominator, 2,
        "one entry per comparison identity"
    );
    assert_eq!(accounting.supporting, 1);
    assert_eq!(accounting.outcome_counts.get("supported"), Some(&1));
    assert_eq!(accounting.outcome_counts.get("contradicted"), Some(&1));
    assert_eq!(
        accounting.independent_units,
        vec!["task-family:config-migrate"]
    );
}

// ── Duplicate delivery and late evidence do not produce a second settlement ──

#[test]
fn a_duplicate_delivery_and_late_evidence_do_not_write_a_second_settlement() {
    let dir = tmp();
    let req = request(
        declaration(fields_rule()),
        ComparisonInputs::Fields {
            document: Some(json!({"claim_id": "C1", "outcome": "accepted"})),
        },
    );
    let settlement = evaluate_comparison(&admitted(), &req).unwrap();
    let first = commit_comparison_settlement(dir.path(), "settler", &settlement).unwrap();
    // A duplicate delivery returns the SAME committed settlement.
    let second = commit_comparison_settlement(dir.path(), "settler", &settlement).unwrap();
    assert_eq!(first.entry_ulid(), second.entry_ulid());
    assert_eq!(first.record_kind(), COMPARISON_SETTLEMENT_KIND);

    // Late evidence that changes the comparison is refused: no second settlement.
    let mut late = settlement.clone();
    late.outcome = ComparisonOutcome::Contradicted;
    late.decision = RuleDecision::Contradicted;
    assert!(commit_comparison_settlement(dir.path(), "settler", &late).is_err());
}

// ── Frozen declaration and linked rounds are resolved from durable state (#228, §7.2.4) ──

fn fields_input() -> ComparisonInputs {
    ComparisonInputs::Fields {
        document: Some(json!({"claim_id": "C1", "outcome": "accepted"})),
    }
}

/// The settlement resolves the frozen declaration from durable state: a declaration substituted at the
/// same revision after the freeze is refused, even though the caller presents its own consistent digest.
#[test]
fn a_substituted_declaration_at_the_same_revision_is_refused_by_settlement() {
    let dir = tmp();
    let admitted = admitted();
    freeze_experiment_declaration(dir.path(), "settler", &declaration(fields_rule())).unwrap();

    // The substituted declaration is self-consistent (it hashes to its own pinned digest) but it is not
    // the frozen one for this comparison revision.
    let substituted = declaration(Rule::StaticRatio { max: 0.90 });
    let req = request(substituted, fields_input());
    let err = settle_comparison(dir.path(), "settler", &admitted, &req).unwrap_err();
    assert!(
        err.to_string().contains("declaration_digest_mismatch"),
        "{err}"
    );
}

/// Freezing happens once: the first settlement freezes the declaration, identical deliveries stay
/// idempotent, and a later substitution at the same revision is refused.
#[test]
fn the_first_settlement_freezes_the_declaration_and_later_ones_must_match() {
    let dir = tmp();
    let admitted = admitted();
    let mut round_decl = declaration(fields_rule());
    round_decl.comparison.identity = "comparison:round-1".into();
    let round = evaluate_comparison(&admitted, &request(round_decl, fields_input())).unwrap();
    commit_comparison_settlement(dir.path(), "settler", &round).unwrap();

    let mut first = request(declaration(fields_rule()), fields_input());
    first.lineage = vec![ref_(
        "sea-forge",
        "comparison_settlement",
        &round.settlement_id,
        "rev-2",
    )];
    let settlement = settle_comparison(dir.path(), "settler", &admitted, &first).unwrap();
    assert_eq!(settlement.outcome, ComparisonOutcome::Supported);

    // A duplicate delivery of the identical comparison returns the same committed settlement.
    let again = settle_comparison(dir.path(), "settler", &admitted, &first).unwrap();
    assert_eq!(again.settlement_id, settlement.settlement_id);

    // A substitution at the same revision is refused after the first settlement froze the declaration.
    let substituted = declaration(Rule::StaticRatio { max: 0.90 });
    let mut changed = request(substituted, fields_input());
    changed.lineage = first.lineage.clone();
    let err = settle_comparison(dir.path(), "settler", &admitted, &changed).unwrap_err();
    assert!(
        err.to_string().contains("declaration_digest_mismatch"),
        "{err}"
    );
}

/// The linked settled rounds are resolved before the rule evaluates: empty or nonexistent lineage
/// cannot stand as support, while a committed round resolves even when its own outcome was unresolved.
#[test]
fn empty_or_unresolved_lineage_is_refused_before_evaluation() {
    let dir = tmp();
    let admitted = admitted();

    // A never-frozen declaration with empty lineage: the first settlement refuses unresolved lineage.
    let mut empty = request(declaration(fields_rule()), fields_input());
    empty.lineage = Vec::new();
    let err = settle_comparison(dir.path(), "settler", &admitted, &empty).unwrap_err();
    assert!(err.to_string().contains("unresolved_lineage"), "{err}");

    // A nonexistent round is refused too.
    let mut missing = request(declaration(fields_rule()), fields_input());
    missing.lineage = vec![ref_(
        "realitytrace",
        "criterion_decision",
        "cd:none",
        "rev-1",
    )];
    let err = settle_comparison(dir.path(), "settler", &admitted, &missing).unwrap_err();
    assert!(err.to_string().contains("unresolved_lineage"), "{err}");
}

// ── R6: all six rules applied to the same frozen comparison shape ──

#[test]
fn all_six_rules_are_pinned_to_frozen_contracts_and_settle_the_same_way() {
    let direct = |rule: &Rule, inputs: ComparisonInputs| {
        let request = request(declaration(rule.clone()), inputs);
        let through = evaluate_comparison(&admitted(), &request).unwrap();
        let direct_eval = rule
            .evaluate(&request.inputs.as_rule_input(false))
            .expect("valid rule and input");
        assert_eq!(
            through.decision,
            direct_eval.decision,
            "rule {}",
            rule.name()
        );
        (through, direct_eval)
    };

    let (paired, _) = direct(
        &Rule::PairedNonInferiority {
            margin: 0.05,
            level: 0.90,
            seed: 0x5EED_0001,
            resamples: 10_000,
            min_tasks: 30,
        },
        ComparisonInputs::Paired {
            pairs: (0..30)
                .map(|index| PairedResult {
                    task_id: format!("t{index}"),
                    repeats: 3,
                    baseline_passes: Some(3),
                    candidate_passes: Some(3),
                })
                .collect(),
        },
    );
    assert_eq!(paired.outcome, ComparisonOutcome::Supported);

    let (static_ratio, _) = direct(
        &Rule::StaticRatio { max: 0.90 },
        ComparisonInputs::Static {
            baseline: Some(100.0),
            candidate: Some(90.0),
        },
    );
    assert_eq!(static_ratio.outcome, ComparisonOutcome::Supported);

    let (regression, _) = direct(
        &Rule::RegressionMajority {
            min_passes: 2,
            repeats: 3,
        },
        ComparisonInputs::Regression {
            tasks: vec![RegressionTask {
                task_id: "r1".into(),
                passes: Some(2),
                repeats: Some(3),
            }],
        },
    );
    assert_eq!(regression.outcome, ComparisonOutcome::Supported);

    let (reference, _) = direct(
        &Rule::ReferenceMatch {
            source_sha256: "ab".repeat(32),
        },
        ComparisonInputs::Reference {
            quote: Some("policy".into()),
            document_utf8: None,
        },
    );
    // The document is missing, so the rule is unresolved and names it.
    assert_eq!(reference.outcome, ComparisonOutcome::Unresolved);

    let (fields, _) = direct(
        &fields_rule(),
        ComparisonInputs::Fields {
            document: Some(json!({"claim_id": "C1", "outcome": "accepted"})),
        },
    );
    assert_eq!(fields.outcome, ComparisonOutcome::Supported);

    let (human, _) = direct(
        &Rule::HumanJudgment {
            reviewer: "reviewer-alice".into(),
        },
        ComparisonInputs::Human {
            judgment: Some(HumanJudgment {
                reviewer: "reviewer-alice".into(),
                decision: RuleDecision::Supported,
            }),
        },
    );
    assert_eq!(human.outcome, ComparisonOutcome::Supported);

    // The frozen contract digest is pinned: two independent computations agree.
    let frozen = declaration(fields_rule());
    assert_eq!(frozen.digest().unwrap(), frozen.digest().unwrap());
    let mut substituted = frozen.clone();
    substituted.rule = Rule::StaticRatio { max: 0.90 };
    assert_ne!(frozen.digest().unwrap(), substituted.digest().unwrap());
}

#[test]
fn the_frozen_experiment_declaration_golden_vector_reproduces() {
    use sea_forge_authority::evidence_chain::canonical_record_bytes;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../contracts/convergent-governed-execution/experiment-declaration.v1.vectors.json",
    );
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        doc["record_version"].as_str().unwrap(),
        EXPERIMENT_DECLARATION_VERSION
    );
    assert_eq!(doc["cross_language"], serde_json::Value::Bool(true));
    for vector in doc["vectors"].as_array().unwrap() {
        let name = vector["name"].as_str().unwrap();
        let decl: ExperimentDeclaration = serde_json::from_value(vector["input"].clone()).unwrap();
        decl.validate()
            .unwrap_or_else(|e| panic!("{name} should validate: {e}"));
        let bytes = canonical_record_bytes(&decl).unwrap();
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            vector["canonical_utf8"].as_str().unwrap(),
            "canonical bytes for {name}"
        );
        assert_eq!(
            decl.digest().unwrap(),
            vector["sha256"].as_str().unwrap(),
            "digest for {name}"
        );
    }
}
