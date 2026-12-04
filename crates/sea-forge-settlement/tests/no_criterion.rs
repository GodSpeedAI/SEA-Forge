//! #160: a run whose criteria declare nothing is held, never accepted.
use sea_forge_core::{types::*, RECORD_VERSION};
use sea_forge_settlement::{settle, settle_with_captured_criteria, CapturedCriteria};
use std::{collections::BTreeMap, path::Path};

fn completed(exit: i64) -> ExecutionResult {
    ExecutionResult {
        status: ExecutionStatus::Completed,
        exit_code: Some(exit),
        stdout_path: "stdout.txt".into(),
        stderr_path: "stderr.txt".into(),
        started_at: "start".into(),
        finished_at: "finish".into(),
        lifecycle_containment: LifecycleContainment::NoProcess,
    }
}

fn claim(criteria: SettlementCriteria) -> SettlementClaim {
    SettlementClaim {
        run_id: "run".into(),
        plan_item_id: "item_01".into(),
        criteria_ref: Some("crit_abcdef".into()),
        criteria,
        execution: Some(completed(0)),
        authority_verdicts: vec![Verdict::Allow],
        evaluator_scores: BTreeMap::new(),
        batch: None,
        write_only: false,
    }
}

fn assert_held(event: &SettlementEvent) {
    assert_eq!(event.status, SettlementStatus::Escalated);
    assert!(
        event.basis.contains(&"no_criterion".to_string()),
        "{:?}",
        event.basis
    );
    assert!(event.review_required);
}

#[test]
fn empty_criteria_completed_run_is_held_not_accepted() {
    let event = settle(
        &claim(SettlementCriteria::default()),
        Path::new("."),
        Path::new("."),
    )
    .unwrap();
    assert_held(&event);
    assert_eq!(event.basis, vec!["authority_allow", "no_criterion"]);
}

#[test]
fn empty_criteria_through_captured_entry_point_is_held() {
    let artifacts = BTreeMap::new();
    let captured = CapturedCriteria {
        stdout: None,
        artifacts: &artifacts,
    };
    let event = settle_with_captured_criteria(
        &claim(SettlementCriteria::default()),
        Path::new("."),
        Path::new("."),
        captured,
    )
    .unwrap();
    assert_held(&event);
}

#[test]
fn write_only_with_no_required_artifacts_is_held() {
    let mut c = claim(SettlementCriteria::default());
    c.execution = None;
    c.write_only = true;
    assert_held(&settle(&c, Path::new("."), Path::new(".")).unwrap());
}

#[test]
fn each_single_criterion_field_alone_is_judged_as_before() {
    let cases: Vec<(&str, SettlementCriteria)> = vec![
        (
            "exit",
            SettlementCriteria {
                require_exit_zero: true,
                ..Default::default()
            },
        ),
        (
            "artifacts",
            SettlementCriteria {
                required_artifacts: vec!["x".into()],
                ..Default::default()
            },
        ),
        (
            "stdout",
            SettlementCriteria {
                stdout_must_contain: Some("zzz".into()),
                ..Default::default()
            },
        ),
        (
            "agent",
            SettlementCriteria {
                agent_output_must_contain: Some("a".into()),
                ..Default::default()
            },
        ),
        (
            "approval",
            SettlementCriteria {
                require_approval: true,
                ..Default::default()
            },
        ),
        (
            "evaluator",
            SettlementCriteria {
                evaluator: Some("env.n".into()),
                ..Default::default()
            },
        ),
        (
            "records",
            SettlementCriteria {
                records: Some("r.jsonl".into()),
                ..Default::default()
            },
        ),
    ];
    for (name, criteria) in cases {
        assert!(criteria.declares_criterion(), "{name}");
        let artifacts = BTreeMap::from([("x".to_string(), true)]);
        let mut stdout: &[u8] = b"hello";
        let captured = CapturedCriteria {
            stdout: Some(&mut stdout),
            artifacts: &artifacts,
        };
        let event = settle_with_captured_criteria(
            &claim(criteria),
            Path::new("."),
            Path::new("."),
            captured,
        )
        .unwrap();
        assert!(!event.basis.contains(&"no_criterion".to_string()), "{name}");
        let expected = if name == "stdout" {
            SettlementStatus::Rejected
        } else {
            SettlementStatus::Accepted
        };
        assert_eq!(event.status, expected, "{name}: {:?}", event.basis);
    }
    assert!(!SettlementCriteria::default().declares_criterion());
}

#[test]
fn authority_deny_still_wins() {
    let mut c = claim(SettlementCriteria::default());
    c.authority_verdicts = vec![Verdict::Deny];
    let event = settle(&c, Path::new("."), Path::new(".")).unwrap();
    assert_eq!(event.status, SettlementStatus::Rejected);
    assert!(!event.basis.contains(&"no_criterion".to_string()));
    let _ = RECORD_VERSION;
}
