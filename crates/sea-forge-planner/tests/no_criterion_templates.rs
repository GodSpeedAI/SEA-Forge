//! #160: every built-in template yields items that declare a criterion, so a
//! new template cannot reintroduce empty criteria. Stages and milestones are
//! structural (never settled) and exempt, matching the planner warning.
use sea_forge_core::types::{ItemKind, PlanItem};
use sea_forge_planner::{
    adlc_case_template, fde_field_case_template, instantiate, no_criterion_warning,
    odi_adlc_case_template, plan_criteria_warnings, sea_model_demo_template,
    templates::{concurrent_agents_template, sequential_agents_template, PlanTemplate},
    DEFAULT_TOPOLOGY_ENDPOINT_REF,
};
use std::collections::BTreeMap;

fn built_ins() -> Vec<PlanTemplate> {
    vec![
        sea_model_demo_template(),
        adlc_case_template(),
        fde_field_case_template(),
        odi_adlc_case_template("model_ref", &"a".repeat(64)),
        sequential_agents_template(DEFAULT_TOPOLOGY_ENDPOINT_REF).unwrap(),
        concurrent_agents_template(DEFAULT_TOPOLOGY_ENDPOINT_REF).unwrap(),
    ]
}

fn params(template: &PlanTemplate) -> BTreeMap<String, String> {
    template
        .parameters
        .iter()
        .filter(|(_, def)| def.required && def.default.is_none())
        .map(|(name, _)| (name.clone(), "value".to_string()))
        .collect()
}

#[test]
fn every_built_in_template_declares_a_criterion_for_each_process_item() {
    for template in built_ins() {
        let plan = instantiate(&template, &params(&template), "case_t", "run_t", "int_t")
            .unwrap_or_else(|e| panic!("{}: {e:?}", template.name));
        assert!(!plan.items.is_empty(), "{}", template.name);
        for item in &plan.items {
            let structural = matches!(item.item_kind, ItemKind::Stage | ItemKind::Milestone);
            assert!(
                structural || item.settlement_criteria.declares_criterion(),
                "{}: item {} declares no criterion",
                template.name,
                item.plan_item_id
            );
        }
        assert!(
            plan_criteria_warnings(&plan).unwrap().is_empty(),
            "{}",
            template.name
        );
    }
}

#[test]
fn planner_refuses_no_criterion_for_an_empty_process_item() {
    let template = sea_model_demo_template();
    let plan = instantiate(&template, &params(&template), "case_t", "run_t", "int_t").unwrap();
    let mut item: PlanItem = plan.items[0].clone();
    item.item_kind = ItemKind::SandboxedTask;
    item.settlement_criteria = Default::default();
    let warning = no_criterion_warning(&item).expect("warning");
    assert_eq!(warning.class, "no_criterion");
    assert_eq!(warning.plan_item_id, item.plan_item_id);
    let mut plan = plan;
    plan.items = vec![item];
    // S6 refuses planning with no criterion.
    match plan_criteria_warnings(&plan) {
        Err(sea_forge_core::errors::ForgeError::Plan { class, .. }) => {
            assert_eq!(class, "no_criterion")
        }
        other => panic!("expected no_criterion refusal, got {other:?}"),
    }
}
