//! Golden vectors for the closed 12-04 decision-rule set.
//!
//! The rules are evaluated once in the settlement owner. Nothing calls them
//! from a product path yet; these vectors are the contract. Each vector names
//! the frozen parameters, the settled rounds, and the decision a consumer can
//! observe. Report-only metrics are asserted to be present and to never change
//! a decision.

use sea_forge_settlement::experiment_rules::{
    HumanJudgment, PairedResult, RegressionTask, ReportMetric, Rule, RuleDecision, RuleEvaluation,
    RuleInput,
};
use serde_json::json;

fn evaluate(rule: Rule, input: RuleInput<'_>) -> RuleEvaluation {
    rule.evaluate(&input)
        .unwrap_or_else(|error| panic!("valid rule refused: {error}"))
}

fn supported(evaluation: &RuleEvaluation) -> bool {
    matches!(evaluation.decision, RuleDecision::Supported)
}

fn contradicted(evaluation: &RuleEvaluation) -> bool {
    matches!(evaluation.decision, RuleDecision::Contradicted)
}

fn unresolved(evaluation: &RuleEvaluation) -> &[String] {
    match &evaluation.decision {
        RuleDecision::Unresolved { missing } => missing,
        other => panic!("expected unresolved, got {other:?}"),
    }
}

fn paired(task: &str, baseline: Option<bool>, candidate: Option<bool>) -> PairedResult {
    PairedResult {
        task_id: task.into(),
        repeats: 1,
        baseline_passes: baseline.map(u32::from),
        candidate_passes: candidate.map(u32::from),
    }
}

/// The documented parameters are examples in these vectors, never defaults. The
/// task floor is declared by the rule: 30 is the protocol value, and a vector
/// that is deliberately below protocol scale declares its own smaller floor.
fn paired_rule() -> Rule {
    paired_rule_with_min_tasks(30)
}

fn paired_rule_with_min_tasks(min_tasks: u32) -> Rule {
    Rule::PairedNonInferiority {
        margin: 0.05,
        level: 0.90,
        seed: 0x5EED_0001,
        resamples: 10_000,
        min_tasks,
    }
}

#[test]
fn paired_noninferiority_supports_a_candidate_that_does_not_drop_beyond_the_margin() {
    // Fifty paired tasks: the candidate gains five tasks the baseline loses and
    // loses none, so the observed difference is +0.1. The one-sided lower bound
    // is comfortably above -0.05 for this seed, so the rule supports.
    let mut pairs: Vec<PairedResult> = (0..45)
        .map(|index| paired(&format!("t{index}"), Some(true), Some(true)))
        .collect();
    pairs.extend((45..50).map(|index| paired(&format!("t{index}"), Some(false), Some(true))));
    let evaluation = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: false,
        },
    );

    assert!(supported(&evaluation), "{evaluation:?}");
    assert!(evaluation
        .basis
        .iter()
        .any(|line| line == &format!("bootstrap:seed={}", 0x5EED_0001_u64)));
    assert!(evaluation
        .basis
        .iter()
        .any(|line| line == "bootstrap:resamples=10000"));
    // McNemar is reported beside the decision, never inside it.
    assert!(evaluation
        .report
        .iter()
        .any(|metric| matches!(metric, ReportMetric::Mcnemar { .. })));
    assert!(evaluation
        .report
        .iter()
        .any(|metric| matches!(metric, ReportMetric::PairedDifference { .. })));
}

#[test]
fn paired_noninferiority_supports_an_all_tie_comparison() {
    let pairs: Vec<PairedResult> = (0..30)
        .map(|index| paired(&format!("t{index}"), Some(true), Some(true)))
        .collect();
    let evaluation = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: false,
        },
    );
    assert!(supported(&evaluation), "{evaluation:?}");
    assert!(evaluation
        .basis
        .iter()
        .any(|line| line == "estimate:0.000000"));
}

#[test]
fn paired_noninferiority_contradicts_a_candidate_that_drifts_past_the_margin() {
    let pairs: Vec<PairedResult> = (0..30)
        .map(|index| paired(&format!("t{index}"), Some(true), Some(false)))
        .collect();
    let evaluation = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: false,
        },
    );
    assert!(contradicted(&evaluation), "{evaluation:?}");
}

#[test]
fn paired_noninferiority_is_unresolved_when_a_pair_is_missing() {
    let pairs = [
        paired("t1", Some(true), Some(true)),
        paired("t2", Some(true), None),
    ];
    let evaluation = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: false,
        },
    );
    let missing = unresolved(&evaluation);
    assert!(
        missing.iter().any(|reason| reason.contains("t2")),
        "{missing:?}"
    );
}

#[test]
fn paired_noninferiority_is_unresolved_when_the_budget_is_exhausted() {
    let pairs = [paired("t1", Some(true), Some(true))];
    let evaluation = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: true,
        },
    );
    let missing = unresolved(&evaluation);
    assert!(
        missing.iter().any(|reason| reason.contains("budget")),
        "{missing:?}"
    );
}

#[test]
fn paired_noninferiority_is_unresolved_when_the_interval_cannot_decide() {
    // Four tasks with one loss: the bound straddles the margin either way. This
    // vector is deliberately below protocol scale, so it declares a floor of 4.
    let pairs = [
        paired("t1", Some(true), Some(true)),
        paired("t2", Some(true), Some(true)),
        paired("t3", Some(true), Some(true)),
        paired("t4", Some(true), Some(false)),
    ];
    let evaluation = evaluate(
        paired_rule_with_min_tasks(4),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: false,
        },
    );
    let missing = unresolved(&evaluation);
    assert!(
        missing.iter().any(|reason| reason.contains("decisive")),
        "{missing:?}"
    );
}

#[test]
fn paired_noninferiority_is_unresolved_below_the_declared_task_floor() {
    // Ten complete all-tie tasks would support, but the rule declares a floor of
    // 30 comparison tasks, so too few usable observations is unresolved.
    let pairs: Vec<PairedResult> = (0..10)
        .map(|index| paired(&format!("t{index}"), Some(true), Some(true)))
        .collect();
    let evaluation = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: false,
        },
    );
    let missing = unresolved(&evaluation);
    assert!(
        missing
            .iter()
            .any(|reason| reason.contains("comparison tasks") && reason.contains("min_tasks=30")),
        "{missing:?}"
    );
}

#[test]
fn paired_noninferiority_counts_each_task_id_once_and_a_repeated_row_cannot_reweight_it() {
    // Repeating one tie row must not change the reported task count or estimate.
    let ties: Vec<PairedResult> = (0..30)
        .map(|index| paired(&format!("t{index}"), Some(true), Some(true)))
        .collect();
    let mut ties_with_repeat = ties.clone();
    ties_with_repeat.push(paired("t0", Some(true), Some(true)));
    let once = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &ties,
            budget_exhausted: false,
        },
    );
    let twice = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &ties_with_repeat,
            budget_exhausted: false,
        },
    );
    assert!(
        once.basis.iter().any(|line| line == "paired_tasks:30"),
        "{:?}",
        once.basis
    );
    assert_eq!(once.basis, twice.basis);
    assert_eq!(once.report, twice.report);
    assert_eq!(once.decision, twice.decision);

    // Repeating a loss row is the case that materially changes the estimate when
    // the duplicate gets extra weight; it too must count the task once.
    let single: Vec<PairedResult> = (0..29)
        .map(|index| paired(&format!("t{index}"), Some(true), Some(true)))
        .chain(std::iter::once(paired("loss", Some(true), Some(false))))
        .collect();
    let mut single_with_repeat = single.clone();
    single_with_repeat.push(paired("loss", Some(true), Some(false)));
    let one_loss = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &single,
            budget_exhausted: false,
        },
    );
    let two_losses = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &single_with_repeat,
            budget_exhausted: false,
        },
    );
    assert!(
        one_loss.basis.iter().any(|line| line == "paired_tasks:30"),
        "{:?}",
        one_loss.basis
    );
    assert_eq!(one_loss.basis, two_losses.basis);
    assert_eq!(one_loss.report, two_losses.report);
}

#[test]
fn paired_noninferiority_is_unresolved_when_a_task_id_repeats_with_conflicting_results() {
    let pairs = [
        paired("t1", Some(true), Some(true)),
        paired("t1", Some(true), Some(false)),
    ];
    let evaluation = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: false,
        },
    );
    let missing = unresolved(&evaluation);
    assert!(
        missing
            .iter()
            .any(|reason| reason.contains("t1") && reason.contains("conflict")),
        "{missing:?}"
    );
}

#[test]
fn paired_noninferiority_is_reproducible_from_its_recorded_seed() {
    let pairs: Vec<PairedResult> = (0..30)
        .map(|index| {
            paired(
                &format!("t{index}"),
                Some(index % 3 != 0),
                Some(index % 4 != 0),
            )
        })
        .collect();
    let first = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: false,
        },
    );
    let second = evaluate(
        paired_rule(),
        RuleInput::Paired {
            pairs: &pairs,
            budget_exhausted: false,
        },
    );
    assert_eq!(first.decision, second.decision);
    assert_eq!(first.basis, second.basis);
    assert_eq!(first.report, second.report);
}

#[test]
fn static_ratio_supports_at_or_below_the_frozen_maximum() {
    let evaluation = evaluate(
        Rule::StaticRatio { max: 0.90 },
        RuleInput::Static {
            baseline: Some(100.0),
            candidate: Some(90.0),
        },
    );
    assert!(supported(&evaluation), "{evaluation:?}");

    let over = evaluate(
        Rule::StaticRatio { max: 0.90 },
        RuleInput::Static {
            baseline: Some(100.0),
            candidate: Some(91.0),
        },
    );
    assert!(contradicted(&over), "{over:?}");
}

#[test]
fn static_ratio_is_unresolved_when_an_input_or_a_nonzero_baseline_is_missing() {
    let absent = evaluate(
        Rule::StaticRatio { max: 0.90 },
        RuleInput::Static {
            baseline: None,
            candidate: Some(90.0),
        },
    );
    assert!(unresolved(&absent).iter().any(|r| r.contains("baseline")));

    let zero = evaluate(
        Rule::StaticRatio { max: 0.90 },
        RuleInput::Static {
            baseline: Some(0.0),
            candidate: Some(1.0),
        },
    );
    assert!(unresolved(&zero).iter().any(|r| r.contains("nonzero")));
}

#[test]
fn regression_majority_requires_every_task_to_reach_the_majority() {
    let tasks = [
        RegressionTask {
            task_id: "r1".into(),
            passes: Some(3),
            repeats: Some(3),
        },
        RegressionTask {
            task_id: "r2".into(),
            passes: Some(2),
            repeats: Some(3),
        },
    ];
    let evaluation = evaluate(
        Rule::RegressionMajority {
            min_passes: 2,
            repeats: 3,
        },
        RuleInput::Regression { tasks: &tasks },
    );
    assert!(supported(&evaluation), "{evaluation:?}");

    let failing = [
        RegressionTask {
            task_id: "r1".into(),
            passes: Some(3),
            repeats: Some(3),
        },
        RegressionTask {
            task_id: "r2".into(),
            passes: Some(1),
            repeats: Some(3),
        },
    ];
    let evaluation = evaluate(
        Rule::RegressionMajority {
            min_passes: 2,
            repeats: 3,
        },
        RuleInput::Regression { tasks: &failing },
    );
    assert!(contradicted(&evaluation), "{evaluation:?}");
    assert!(evaluation.basis.iter().any(|line| line.contains("r2")));
}

#[test]
fn regression_majority_is_unresolved_when_a_round_is_missing_or_exceeds_the_bound() {
    let short = [RegressionTask {
        task_id: "r1".into(),
        passes: Some(2),
        repeats: Some(2),
    }];
    let evaluation = evaluate(
        Rule::RegressionMajority {
            min_passes: 2,
            repeats: 3,
        },
        RuleInput::Regression { tasks: &short },
    );
    assert!(unresolved(&evaluation).iter().any(|r| r.contains("r1")));

    let over = [RegressionTask {
        task_id: "r2".into(),
        passes: Some(3),
        repeats: Some(4),
    }];
    let evaluation = evaluate(
        Rule::RegressionMajority {
            min_passes: 2,
            repeats: 3,
        },
        RuleInput::Regression { tasks: &over },
    );
    assert!(unresolved(&evaluation).iter().any(|r| r.contains("r2")));
}

#[test]
fn reference_match_binds_the_verbatim_quote_to_the_pinned_document() {
    // Golden digests, computed over the exact bytes below.
    let pinned = "1ac1e0ecd6750050814c00f40d3bf4ac3209a189acf9a0c962d645adbf6df699";
    let other = "19f3865fa8b6f05f14635fa8db39d4e40e57e8695a7b4ab244279f41db45245b";
    let document = b"The policy permits a narrow exception for read-only access.\n";
    let other_document = b"The policy forbids all exceptions.\n";
    let quote = "narrow exception for read-only access";

    let supported_eval = evaluate(
        Rule::ReferenceMatch {
            source_sha256: pinned.into(),
        },
        RuleInput::Reference {
            quote: Some(quote),
            document: Some(document),
        },
    );
    assert!(supported(&supported_eval), "{supported_eval:?}");

    // The pinned document is intact but does not contain the claimed clause.
    let absent_quote = evaluate(
        Rule::ReferenceMatch {
            source_sha256: other.into(),
        },
        RuleInput::Reference {
            quote: Some(quote),
            document: Some(other_document),
        },
    );
    assert!(contradicted(&absent_quote), "{absent_quote:?}");

    // A changed source digest contradicts even when the quote is present.
    let changed_digest = evaluate(
        Rule::ReferenceMatch {
            source_sha256: other.into(),
        },
        RuleInput::Reference {
            quote: Some(quote),
            document: Some(document),
        },
    );
    assert!(contradicted(&changed_digest), "{changed_digest:?}");

    // Missing input leaves the rule unresolved and names what was missing.
    let absent_quote_input = evaluate(
        Rule::ReferenceMatch {
            source_sha256: pinned.into(),
        },
        RuleInput::Reference {
            quote: None,
            document: Some(document),
        },
    );
    assert!(unresolved(&absent_quote_input)
        .iter()
        .any(|r| r.contains("quoted")));

    let absent_document = evaluate(
        Rule::ReferenceMatch {
            source_sha256: pinned.into(),
        },
        RuleInput::Reference {
            quote: Some(quote),
            document: None,
        },
    );
    assert!(unresolved(&absent_document)
        .iter()
        .any(|r| r.contains("document")));

    let empty_quote = evaluate(
        Rule::ReferenceMatch {
            source_sha256: pinned.into(),
        },
        RuleInput::Reference {
            quote: Some("  "),
            document: Some(document),
        },
    );
    assert!(unresolved(&empty_quote)
        .iter()
        .any(|r| r.contains("quoted")));
}

#[test]
fn fields_present_supports_only_when_every_required_field_is_present() {
    let rule = || Rule::FieldsPresent {
        required: vec!["claim_id".into(), "outcome".into()],
    };
    let present = evaluate(
        rule(),
        RuleInput::Fields {
            document: Some(&json!({"claim_id": "C1", "outcome": "accepted", "extra": 1})),
        },
    );
    assert!(supported(&present), "{present:?}");

    let missing = evaluate(
        rule(),
        RuleInput::Fields {
            document: Some(&json!({"claim_id": "C1"})),
        },
    );
    assert!(contradicted(&missing), "{missing:?}");
    assert!(missing.basis.iter().any(|line| line.contains("outcome")));

    let absent = evaluate(rule(), RuleInput::Fields { document: None });
    assert!(unresolved(&absent).iter().any(|r| r.contains("document")));
}

#[test]
fn fields_present_reads_dotted_paths_and_treats_null_as_absent() {
    let rule = || Rule::FieldsPresent {
        required: vec!["claim.id".into(), "outcome".into()],
    };
    let nested = evaluate(
        rule(),
        RuleInput::Fields {
            document: Some(&json!({"claim": {"id": "C1"}, "outcome": ""})),
        },
    );
    // An empty string is a present value; a null is not.
    assert!(supported(&nested), "{nested:?}");

    let nulled = evaluate(
        rule(),
        RuleInput::Fields {
            document: Some(&json!({"claim": {"id": null}, "outcome": "accepted"})),
        },
    );
    assert!(contradicted(&nulled), "{nulled:?}");
    assert!(nulled.basis.iter().any(|line| line.contains("claim.id")));
}

#[test]
fn human_judgment_defers_to_the_declared_reviewer_and_never_infers_one() {
    let rule = || Rule::HumanJudgment {
        reviewer: "reviewer-alice".into(),
    };
    let judgment = HumanJudgment {
        reviewer: "reviewer-alice".into(),
        decision: RuleDecision::Supported,
    };
    let evaluation = evaluate(
        rule(),
        RuleInput::Human {
            judgment: Some(&judgment),
        },
    );
    assert!(supported(&evaluation), "{evaluation:?}");

    let absent = evaluate(rule(), RuleInput::Human { judgment: None });
    assert!(unresolved(&absent).iter().any(|r| r.contains("judgment")));

    let wrong = HumanJudgment {
        reviewer: "someone-else".into(),
        decision: RuleDecision::Supported,
    };
    let evaluation = evaluate(
        rule(),
        RuleInput::Human {
            judgment: Some(&wrong),
        },
    );
    assert!(unresolved(&evaluation)
        .iter()
        .any(|r| r.contains("reviewer-alice")));
}

#[test]
fn invalid_parameters_are_refused_before_evaluation_rather_than_defaulted() {
    let cases = [
        Rule::PairedNonInferiority {
            margin: 0.0,
            level: 0.90,
            seed: 1,
            resamples: 10_000,
            min_tasks: 30,
        },
        Rule::PairedNonInferiority {
            margin: 0.05,
            level: 1.0,
            seed: 1,
            resamples: 10_000,
            min_tasks: 30,
        },
        Rule::PairedNonInferiority {
            margin: 0.05,
            level: 0.90,
            seed: 1,
            resamples: 0,
            min_tasks: 30,
        },
        Rule::PairedNonInferiority {
            margin: 0.05,
            level: 0.90,
            seed: 1,
            resamples: 1_000_001,
            min_tasks: 30,
        },
        Rule::PairedNonInferiority {
            margin: 0.05,
            level: 0.90,
            seed: 1,
            resamples: 10_000,
            min_tasks: 0,
        },
        Rule::PairedNonInferiority {
            margin: 0.05,
            level: 0.90,
            seed: 1,
            resamples: 10_000,
            min_tasks: 1_000_001,
        },
        Rule::StaticRatio { max: 0.0 },
        Rule::StaticRatio { max: 1.5 },
        Rule::RegressionMajority {
            min_passes: 0,
            repeats: 3,
        },
        Rule::RegressionMajority {
            min_passes: 4,
            repeats: 3,
        },
        Rule::RegressionMajority {
            min_passes: 1,
            repeats: 0,
        },
        Rule::RegressionMajority {
            min_passes: 2,
            repeats: 101,
        },
        Rule::ReferenceMatch {
            source_sha256: "not-a-digest".into(),
        },
        Rule::ReferenceMatch {
            source_sha256: "A".repeat(64),
        },
        Rule::FieldsPresent { required: vec![] },
        Rule::FieldsPresent {
            required: vec!["".into()],
        },
        Rule::HumanJudgment {
            reviewer: "  ".into(),
        },
    ];
    for rule in cases {
        assert!(
            rule.validate().is_err(),
            "{rule:?} must be refused, not defaulted"
        );
    }
}

#[test]
fn the_rule_set_is_closed_and_its_names_are_canonical() {
    let rules = [
        (paired_rule(), "paired_noninferiority"),
        (Rule::StaticRatio { max: 0.90 }, "static_ratio"),
        (
            Rule::RegressionMajority {
                min_passes: 2,
                repeats: 3,
            },
            "regression_majority",
        ),
        (
            Rule::ReferenceMatch {
                source_sha256: "a".repeat(64),
            },
            "reference_match",
        ),
        (
            Rule::FieldsPresent {
                required: vec!["claim_id".into()],
            },
            "fields_present",
        ),
        (
            Rule::HumanJudgment {
                reviewer: "reviewer-alice".into(),
            },
            "human_judgment",
        ),
    ];
    for (rule, name) in rules {
        assert_eq!(rule.name(), name);
        let encoded = serde_json::to_value(&rule).unwrap();
        assert_eq!(encoded["rule"], name);
        let decoded: Rule = serde_json::from_value(encoded).unwrap();
        assert_eq!(decoded, rule);
    }
    // A name outside the closed set is refused at deserialization (at freeze).
    assert!(serde_json::from_value::<Rule>(json!({"rule": "majority_vote"})).is_err());
}

#[test]
fn a_rule_refuses_an_input_of_the_wrong_shape() {
    let rule = Rule::StaticRatio { max: 0.90 };
    let result = rule.evaluate(&RuleInput::Fields {
        document: Some(&json!({})),
    });
    assert!(result.is_err());
}
