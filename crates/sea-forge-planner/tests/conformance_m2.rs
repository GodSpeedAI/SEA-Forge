use sea_forge_core::types::*;
use sea_forge_planner::case_engine::*;
use std::collections::HashSet;

fn sentry(source: &str, event: &str) -> Sentry {
    Sentry {
        on: SentryTrigger {
            source: source.into(),
            event: event.into(),
        },
        if_predicate: None,
    }
}

fn milestone_item(id: &str, entry: Vec<Sentry>) -> PlanItem {
    PlanItem {
        external_ref: None,
        plan_item_id: id.into(),
        name: id.into(),
        operations: vec![],
        entry_criteria: entry,
        entry_criteria_mode: Default::default(),
        exit_criteria: vec![],
        settlement_criteria: SettlementCriteria {
            require_exit_zero: false,
            required_artifacts: vec![],
            stdout_must_contain: None,
            ..Default::default()
        },
        settlement_criteria_ref: None,
        item_kind: ItemKind::Milestone,
        sandbox_class: None,
        parent_stage: None,
        markers: ItemMarkers {
            required: false,
            repetition: false,
            manual_activation: false,
            review: false,
        },
        max_instances: 1,
        depends_on: vec![],
        environment: None,
        proposed_by: None,
    }
}

fn task_item(id: &str, required: bool, entry: Vec<Sentry>, max_instances: u32) -> PlanItem {
    PlanItem {
        external_ref: None,
        plan_item_id: id.into(),
        name: id.into(),
        operations: vec![Operation::WriteFile {
            path: format!("out/{id}.txt"),
            content_hint: "x".into(),
        }],
        entry_criteria: entry,
        entry_criteria_mode: Default::default(),
        exit_criteria: vec![],
        settlement_criteria: SettlementCriteria {
            require_exit_zero: true,
            required_artifacts: vec![],
            stdout_must_contain: None,
            ..Default::default()
        },
        settlement_criteria_ref: None,
        item_kind: ItemKind::SandboxedTask,
        sandbox_class: Some("local".into()),
        parent_stage: None,
        markers: ItemMarkers {
            required,
            repetition: max_instances > 1,
            manual_activation: false,
            review: false,
        },
        max_instances,
        depends_on: vec![],
        environment: None,
        proposed_by: None,
    }
}

fn trace_event(
    kind: TraceKind,
    plan_item_id: Option<&str>,
    payload: serde_json::Value,
) -> TraceEvent {
    TraceEvent {
        version: "0.2".into(),
        event_id: format!("evt_{}", kind_to_str(&kind)),
        run_id: "run_test".into(),
        plan_item_id: plan_item_id.map(Into::into),
        kind,
        actor_id: "test".into(),
        timestamp: "2026-07-13T00:00:00Z".into(),
        payload,
        cell_id: None,
    }
}

fn kind_to_str(kind: &TraceKind) -> String {
    format!("{:?}", kind).to_lowercase()
}

#[test]
fn conformance_m2_sentry_scenario_a_b_rep_c_m() {
    // Plan: A (required, no entry), B (required, on A milestone, rep max 2),
    //       C (on B milestone), M (milestone on C milestone)
    let items = vec![
        task_item("A", true, vec![], 1),
        task_item("B", true, vec![sentry("A", "milestone_achieved")], 2),
        task_item("C", false, vec![sentry("B", "milestone_achieved")], 1),
        milestone_item("M", vec![sentry("C", "milestone_achieved")]),
    ];

    // Static satisfiability check
    check_satisfiability(&items).unwrap();

    // Simulate trace events:
    // 1. A settles accepted → milestone for A
    // 2. B instance 1 settles rejected
    // 3. B instance 2 settles rejected → B failed (max reached)
    let events = vec![
        trace_event(
            TraceKind::SettlementRecorded,
            Some("A"),
            serde_json::json!({"status": "accepted"}),
        ),
        trace_event(
            TraceKind::MilestoneAchieved,
            Some("A"),
            serde_json::json!({}),
        ),
        trace_event(
            TraceKind::SettlementRecorded,
            Some("B"),
            serde_json::json!({"status": "rejected"}),
        ),
        trace_event(
            TraceKind::SettlementRecorded,
            Some("B"),
            serde_json::json!({"status": "rejected"}),
        ),
    ];

    let workspace_files = HashSet::new();

    // After A's milestone, B should be activated
    let activated_after_a = evaluate_sentries(&items, &events[..2], &workspace_files);
    assert!(activated_after_a.contains(&"B".to_string()));
    assert!(!activated_after_a.contains(&"C".to_string()));

    // After B's first rejection (no milestone), C should NOT be activated
    let activated_after_b1 = evaluate_sentries(&items, &events[..3], &workspace_files);
    assert!(!activated_after_b1.contains(&"C".to_string()));

    // After B's second rejection (no milestone), C should NOT be activated
    let activated_after_b2 = evaluate_sentries(&items, &events, &workspace_files);
    assert!(!activated_after_b2.contains(&"C".to_string()));
}

#[test]
fn conformance_m2_ledger_replay_reproduces_activations() {
    let items = vec![
        task_item("A", true, vec![], 1),
        task_item("B", true, vec![sentry("A", "milestone_achieved")], 2),
        task_item("C", false, vec![sentry("B", "milestone_achieved")], 1),
        milestone_item("M", vec![sentry("C", "milestone_achieved")]),
    ];

    let events = vec![
        trace_event(
            TraceKind::SettlementRecorded,
            Some("A"),
            serde_json::json!({"status": "accepted"}),
        ),
        trace_event(
            TraceKind::MilestoneAchieved,
            Some("A"),
            serde_json::json!({}),
        ),
        trace_event(
            TraceKind::SettlementRecorded,
            Some("B"),
            serde_json::json!({"status": "rejected"}),
        ),
    ];

    // Replay should produce the same activation sequence
    let replay = replay_activations(&items, &events);

    // After event 1 (A milestone), B should be activated
    let (_, activated_1) = &replay[1];
    assert!(activated_1.contains(&"B".to_string()));

    // After event 2 (B rejected), C should NOT be activated
    let (_, activated_2) = &replay[2];
    assert!(!activated_2.contains(&"C".to_string()));

    // Injecting a synthetic event changes the output (teeth)
    let mut modified_events = events.clone();
    modified_events.insert(
        1,
        trace_event(
            TraceKind::MilestoneAchieved,
            Some("B"),
            serde_json::json!({}),
        ),
    );
    let modified_replay = replay_activations(&items, &modified_events);
    let (_, modified_activated) = &modified_replay[2];
    assert!(
        modified_activated.contains(&"C".to_string()),
        "injected B milestone should activate C — proves replay isn't a stub"
    );
}

#[test]
fn conformance_m2_required_item_failure_terminates_case() {
    let items = vec![
        task_item("A", true, vec![], 1),
        task_item("B", true, vec![sentry("A", "milestone_achieved")], 2),
    ];

    let states = vec![
        ItemState {
            item_id: "A".into(),
            status: ItemStatus::Completed,
            instances: 1,
            failed_instances: 0,
        },
        ItemState {
            item_id: "B".into(),
            status: ItemStatus::Failed,
            instances: 2,
            failed_instances: 2,
        },
    ];

    let failed = required_item_failed(&states, &items);
    assert_eq!(failed, Some("B".to_string()));

    // Case cannot auto-complete
    assert!(!can_auto_complete(&states, &items));
}

#[test]
fn conformance_m2_parked_case_is_not_failure() {
    let items = vec![
        task_item("A", true, vec![], 1),
        task_item("B", false, vec![sentry("A", "milestone_achieved")], 1),
    ];

    // A completed, B available but not yet activated (waiting for sentry)
    let states = vec![
        ItemState {
            item_id: "A".into(),
            status: ItemStatus::Completed,
            instances: 1,
            failed_instances: 0,
        },
        ItemState {
            item_id: "B".into(),
            status: ItemStatus::Available,
            instances: 0,
            failed_instances: 0,
        },
    ];

    // No required item failed
    assert!(required_item_failed(&states, &items).is_none());

    // Case cannot auto-complete yet (B is non-required but still available)
    // But this is a parked state, not a failure
    // The case is still active
}

#[test]
fn conformance_m2_unsatisfiable_sentry_rejected() {
    // Sentry cycle: A depends on B, B depends on A
    let items = vec![
        task_item("A", true, vec![sentry("B", "milestone_achieved")], 1),
        task_item("B", true, vec![sentry("A", "milestone_achieved")], 1),
    ];

    let result = check_satisfiability(&items);
    assert!(result.is_err());
}

#[test]
fn conformance_m2_empty_entry_criteria_activates_immediately() {
    let items = vec![task_item("A", true, vec![], 1)];

    let events: Vec<TraceEvent> = vec![];
    let workspace_files = HashSet::new();

    let activated = evaluate_sentries(&items, &events, &workspace_files);
    assert!(activated.contains(&"A".to_string()));
}

#[test]
fn conformance_m2_reducer_retries_then_terminates_required_item() {
    let items = vec![
        task_item("A", true, vec![], 1),
        task_item("B", true, vec![sentry("A", "milestone_achieved")], 2),
    ];
    let mut events = vec![];
    assert_eq!(
        next_case_actions(&items, &events),
        [CaseAction::Activate("A".into())]
    );
    events.extend([
        trace_event(TraceKind::ItemActivated, Some("A"), serde_json::json!({})),
        trace_event(TraceKind::ItemCompleted, Some("A"), serde_json::json!({})),
        trace_event(
            TraceKind::MilestoneAchieved,
            Some("A"),
            serde_json::json!({}),
        ),
    ]);
    assert_eq!(
        next_case_actions(&items, &events),
        [CaseAction::Activate("B".into())]
    );
    events.extend([
        trace_event(
            TraceKind::ItemActivated,
            Some("B"),
            serde_json::json!({"instance": 1}),
        ),
        trace_event(
            TraceKind::ItemFailed,
            Some("B"),
            serde_json::json!({"instance": 1}),
        ),
    ]);
    assert_eq!(
        next_case_actions(&items, &events),
        [CaseAction::Activate("B".into())]
    );
    events.extend([
        trace_event(
            TraceKind::ItemActivated,
            Some("B"),
            serde_json::json!({"instance": 2}),
        ),
        trace_event(
            TraceKind::ItemFailed,
            Some("B"),
            serde_json::json!({"instance": 2}),
        ),
    ]);
    assert_eq!(
        next_case_actions(&items, &events),
        [CaseAction::TerminateCase {
            blocking_item: "B".into()
        }]
    );
    assert_eq!(
        replay_case(&items, &events).activation_sequence,
        ["A", "B", "B"]
    );
}

#[test]
fn conformance_m2_proposal_validation_compiles_depends_on_and_rejects_bad_paths() {
    let mut plan = CasePlan {
        version: "0.2".into(),
        plan_id: "plan_01".into(),
        case_id: "case_01".into(),
        run_id: "run_01".into(),
        intent_id: "int_01".into(),
        items: vec![task_item("A", true, vec![], 1), {
            let mut item = task_item("B", true, vec![], 1);
            item.depends_on = vec!["A".into()];
            item
        }],
        template_ref: None,
        job_contract_ref: None,
    };
    validate_proposal(&mut plan).unwrap();
    assert!(plan.items[1].depends_on.is_empty());
    assert_eq!(plan.items[1].entry_criteria[0].on.source, "A");

    let mut bad = plan.clone();
    bad.items[0].operations = vec![Operation::WriteFile {
        path: "../outside".into(),
        content_hint: "bad".into(),
    }];
    let error = validate_proposal(&mut bad).unwrap_err();
    assert_eq!(error.class(), "plan_schema_error");
}

// ── M10 (§7.5): source-bound sentry semantics ──

fn settlement_sentry(source: &str, status: &str) -> Sentry {
    Sentry {
        on: SentryTrigger {
            source: source.into(),
            event: "settlement_status".into(),
        },
        if_predicate: Some(SentryPredicate::SettlementStatus {
            status: status.into(),
        }),
    }
}

#[test]
fn m10_rejection_from_a_cannot_activate_sentry_bound_to_b() {
    // Item C has a sentry: on A settlement_status, if rejected.
    // Item D has a sentry: on B settlement_status, if rejected.
    let items = vec![
        task_item("A", true, vec![], 1),
        task_item("B", true, vec![], 1),
        task_item("C", false, vec![settlement_sentry("A", "rejected")], 1),
        task_item("D", false, vec![settlement_sentry("B", "rejected")], 1),
    ];
    let events = vec![
        trace_event(
            TraceKind::SettlementRecorded,
            Some("A"),
            serde_json::json!({"status": "accepted"}),
        ),
        trace_event(
            TraceKind::SettlementRecorded,
            Some("B"),
            serde_json::json!({"status": "rejected"}),
        ),
    ];
    let ws = HashSet::new();
    // After both events: B was rejected, but C's sentry is bound to A (which was accepted).
    let activated = evaluate_sentries(&items, &events, &ws);
    assert!(
        !activated.contains(&"C".to_string()),
        "C must not activate: its sentry is on A, which was accepted, not rejected"
    );
    assert!(
        activated.contains(&"D".to_string()),
        "D must activate: B was rejected"
    );
}

#[test]
fn m10_repeated_rejection_reactivates_only_intended_successor() {
    // Design has a repetition sentry: on Sim settlement_status, if rejected.
    let items = vec![
        task_item("Sim", true, vec![], 1),
        task_item(
            "Design",
            false,
            vec![settlement_sentry("Sim", "rejected")],
            3, // repetition
        ),
    ];
    let events = vec![
        trace_event(
            TraceKind::SettlementRecorded,
            Some("Sim"),
            serde_json::json!({"status": "rejected"}),
        ),
        trace_event(
            TraceKind::SettlementRecorded,
            Some("Sim"),
            serde_json::json!({"status": "rejected"}),
        ),
        trace_event(
            TraceKind::SettlementRecorded,
            Some("Sim"),
            serde_json::json!({"status": "accepted"}),
        ),
    ];
    let ws = HashSet::new();
    // After first rejection: Design should be activated.
    let a1 = evaluate_sentries(&items, &events[..1], &ws);
    assert!(a1.contains(&"Design".to_string()));
    // After second rejection: Design still satisfies sentry.
    let a2 = evaluate_sentries(&items, &events[..2], &ws);
    assert!(a2.contains(&"Design".to_string()));
    // Replay produces same activation sequence each run.
    let r1 = replay_activations(&items, &events);
    let r2 = replay_activations(&items, &events);
    assert_eq!(r1, r2);
}

#[test]
fn m10_or_of_sentries_behavior_unchanged() {
    // Multiple entry criteria (OR): any satisfied activates.
    let items = vec![
        task_item("A", true, vec![], 1),
        task_item("B", true, vec![], 1),
        task_item(
            "C",
            false,
            vec![
                sentry("A", "milestone_achieved"),
                sentry("B", "milestone_achieved"),
            ],
            1,
        ),
    ];
    let events = vec![trace_event(
        TraceKind::MilestoneAchieved,
        Some("A"),
        serde_json::json!({}),
    )];
    let ws = HashSet::new();
    let activated = evaluate_sentries(&items, &events, &ws);
    assert!(activated.contains(&"C".to_string()));
}

// ── F-25.m: plan bounds — size cap, empty-ops rejection, iterative cycles ──

fn linear_chain_plan(length: usize) -> CasePlan {
    let items: Vec<PlanItem> = (0..length)
        .map(|i| PlanItem {
            external_ref: None,
            plan_item_id: format!("item_{i:06}"),
            name: format!("item {i}"),
            operations: vec![Operation::WriteFile {
                path: format!("out/{i}.txt"),
                content_hint: "x".into(),
            }],
            entry_criteria: vec![],
            entry_criteria_mode: Default::default(),
            exit_criteria: vec![],
            settlement_criteria: SettlementCriteria {
                require_exit_zero: true,
                ..SettlementCriteria::default()
            },
            settlement_criteria_ref: None,
            item_kind: ItemKind::SandboxedTask,
            sandbox_class: Some("local".into()),
            parent_stage: None,
            markers: ItemMarkers {
                required: true,
                ..Default::default()
            },
            max_instances: 1,
            depends_on: i
                .checked_sub(1)
                .map(|p| vec![format!("item_{p:06}")])
                .unwrap_or_default(),
            environment: None,
            proposed_by: None,
        })
        .collect();
    CasePlan {
        version: "0.2".into(),
        plan_id: "plan_chain".into(),
        case_id: "case_placeholder".into(),
        run_id: "run_placeholder".into(),
        intent_id: "int_chain".into(),
        template_ref: None,
        job_contract_ref: None,
        items,
    }
}

#[test]
fn deep_linear_dependency_chain_validates_without_stack_overflow() {
    // 100k nodes would overflow the old recursive has_cycle.
    let mut plan = linear_chain_plan(100_000);
    let error = validate_proposal(&mut plan).expect_err("over the cap");
    assert!(error.to_string().contains("maximum item count"), "{error}");

    // Under the cap, the same chain shape validates cleanly (iterative DFS).
    let mut small = linear_chain_plan(sea_forge_planner::case_engine::MAX_PLAN_ITEMS);
    validate_proposal(&mut small).expect("cap-sized linear chain must validate");
}

#[test]
fn sandboxed_task_without_operations_is_rejected() {
    let mut plan = linear_chain_plan(1);
    plan.items[0].operations.clear();
    let error = validate_proposal(&mut plan).expect_err("no ops");
    assert!(
        error
            .to_string()
            .contains("must declare at least one operation"),
        "{error}"
    );
}

/// #168: the refusal lives in shared proposal validation, so every caller
/// (CLI and server) refuses a criterion-less item with the same error.
#[test]
fn validate_proposal_refuses_an_item_with_no_criterion() {
    let mut item = task_item("A", true, vec![], 1);
    item.settlement_criteria = SettlementCriteria::default();
    let mut plan = CasePlan {
        version: "0.2".into(),
        plan_id: "plan_01".into(),
        case_id: "case_01".into(),
        run_id: "run_01".into(),
        intent_id: "int_01".into(),
        items: vec![item],
        template_ref: None,
        job_contract_ref: None,
    };
    let error = validate_proposal(&mut plan).expect_err("no criterion must be refused");
    assert_eq!(error.class(), "no_criterion");
    assert!(error
        .to_string()
        .contains("declares no settlement criterion"));

    // A criterion-bearing item and a structural stage stay valid.
    let mut stage = task_item("S", true, vec![], 1);
    stage.item_kind = ItemKind::Stage;
    stage.operations = vec![];
    stage.settlement_criteria = SettlementCriteria::default();
    let mut ok = CasePlan {
        items: vec![task_item("A", true, vec![], 1), stage],
        ..plan
    };
    validate_proposal(&mut ok).expect("criterion-bearing and structural items are valid");
}
