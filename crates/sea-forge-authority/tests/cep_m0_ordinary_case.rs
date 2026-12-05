//! M0 (#161): one ordinary case, opened, allowed, evidenced and settled through the CEP path, judged
//! against a declared criterion. The receipt names the criterion and the evidence, and the outcome is one
//! of the four judge words. A mandatory claim with no evidence leaves the case unresolved and not accepted.

use sea_forge_authority::cep::{
    CepAuthorityError, CepAuthorityService, ReceiptRefusal, SettlementCriteria,
};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::types::{Actor, ActorRole};
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";

fn rule(name: &str, kind: &str) -> String {
    format!("  - name: {name}\n    verdict: allow\n    actor_role: service\n    operation_kind: {kind}\n")
}
fn policy(kinds: &[&str]) -> String {
    format!(
        "version: \"0.1\"\nrules:\n{}",
        kinds.iter().map(|k| rule(k, k)).collect::<String>()
    )
}
fn full_policy() -> String {
    policy(&[
        "cognate_action",
        "evidence_mutation",
        "settlement_declaration",
    ])
}

struct Cell {
    root: tempfile::TempDir,
    worlds: WorldRegistry,
    world: String,
}

fn register(worlds: &mut WorldRegistry, name: &str, src: &str) -> String {
    let set = SeaSourceSet {
        entry_uri: "demo.sea".into(),
        files: vec![SourceFile {
            uri: "demo.sea".into(),
            sha256: hex::encode(Sha256::digest(src.as_bytes())),
            content: src.into(),
        }],
    };
    worlds.register_source_set(name, &set).unwrap().to_string()
}

fn cell() -> Cell {
    let mut worlds = WorldRegistry::new();
    let world = register(&mut worlds, "demo", SRC);
    Cell {
        root: tempfile::tempdir().unwrap(),
        worlds,
        world,
    }
}

fn with<T>(
    c: &Cell,
    policy_yaml: &str,
    criteria: SettlementCriteria,
    f: impl FnOnce(&CepAuthorityService<'_>) -> T,
) -> T {
    let bundle: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(policy_yaml).unwrap();
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    let service = CepAuthorityService {
        engine: &engine,
        bundle: &bundle,
        worlds: &c.worlds,
        root: c.root.path(),
        approval_ttl: time::Duration::hours(24),
        criteria,
    };
    f(&service)
}

fn svc() -> Actor {
    Actor {
        actor_id: "cognate-service".into(),
        role: ActorRole::Service,
    }
}
fn auth_request(world: &str, op: &str) -> Value {
    json!({
        "envelope_id": format!("env-authority_request-{op}"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "authority_request",
        "created_at": "2026-10-04T12:00:00Z", "created_by": "cognate",
        "scope": {"evaluation_context": "cognate-authority_request", "world_ref": world},
        "boundary_record": {"scope": "s", "included_sections": ["authority"], "excluded_sections": [],
            "known_omissions": ["payload not carried"], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}")], "validation_status": "valid", "lineage_refs": [],
        "provenance": [{"provenance_id": format!("prov-{op}"), "source_system_refs": ["cognate"],
            "producer_refs": ["cognate"], "production_method": "governed_operation", "created_at": "2026-10-04T12:00:00Z"}],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": "actor:alice"}],
        "transformations": [{"transformation_id": format!("tr-{op}"), "transformation_type": "capability_invocation"}],
        "references": [{"ref_id": "r1", "ref_type": "artifact_id", "target_uri_or_id": "tool.ping",
            "availability_status": "available", "integrity_status": "verifiable"}],
        "states": [{"state_id": "s1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": {"operation_id": op, "correlation_id": "corr-1",
                "operation_kind": "action", "operation_name": "run.start", "resource_id": "agent.echo"}
        }
    })
}

fn item(id: &str, direction: &str, reliability: &str) -> Value {
    json!({"evidence_id": id, "evidence_type": "test_result", "question_ref": "q-1",
           "target_entity_ref": "concept:runtime_execution", "direction": direction, "reliability": reliability})
}

fn packet(world: &str, op: &str, envelope: &str, items: Vec<Value>) -> Value {
    json!({
        "envelope_id": envelope,
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "evidence_packet",
        "created_at": "2026-10-04T12:05:00Z", "created_by": "cognate-realitytrace-adapter",
        "scope": {"evaluation_context": "godspeed-evidence_packet", "world_ref": world},
        "boundary_record": {"scope": "evidence for one operation", "included_sections": ["evidence", "questions"],
            "excluded_sections": [], "known_omissions": ["only RealityTrace-recorded evidence"], "unknowns": [],
            "redactions": [], "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{envelope}")], "validation_status": "valid",
        "lineage_refs": [format!("env-execution_trace-{op}")],
        "provenance": [{"provenance_id": format!("prov-{envelope}"), "source_system_refs": ["realitytrace"],
            "producer_refs": ["cognate-realitytrace-adapter"], "production_method": "evidence_packaging", "created_at": "2026-10-04T12:05:00Z"}],
        "questions": [{"question_id": "q-1", "question_form": "Did the operation reach the declared state?"}],
        "evidence": items,
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.evidence_packet", "profile_version": "1.0.0"},
            "godspeed.evidence_packet": {"operation_id": op,
                "authority_decision_ref": format!("env-authority_decision-{op}"),
                "execution_trace_ref": format!("env-execution_trace-{op}")}
        }
    })
}

fn criteria() -> SettlementCriteria {
    SettlementCriteria {
        min_supporting: 1,
        min_reliability: "medium".into(),
    }
}

fn case(c: &Cell, op: &str, packet: &Value) {
    with(c, &full_policy(), criteria(), |s| {
        let d = s.decide(&auth_request(&c.world, op), &svc()).unwrap();
        assert_eq!(
            d.envelope["extensions"]["godspeed.authority_decision"]["decision"],
            "allow"
        );
        s.submit_evidence(packet, &svc()).unwrap();
    });
}

fn receipt(
    c: &Cell,
    op: &str,
) -> Result<sea_forge_authority::cep::SettlementReceipt, CepAuthorityError> {
    with(c, &full_policy(), criteria(), |s| {
        s.settle_for_receipt(op, &svc(), None)
    })
}

fn with_questions(mut p: Value, questions: Value) -> Value {
    p["questions"] = questions;
    p
}

fn item_for(id: &str, question: &str, direction: &str) -> Value {
    let mut i = item(id, direction, "high");
    i["question_ref"] = json!(question);
    i
}

#[test]
fn a_supported_case_settles_and_the_receipt_names_its_criterion_and_evidence() {
    let c = cell();
    let p = packet(
        &c.world,
        "op-m0",
        "env-evidence_packet-m0",
        vec![item("ev-1", "supports", "high")],
    );
    case(&c, "op-m0", &p);
    let r = receipt(&c, "op-m0").unwrap();
    assert_eq!((r.status.as_str(), r.final_status), ("settled", true));
    assert_eq!(r.epistemic_status, "supported");
    assert_eq!(r.evidence_refs, ["ev-1"]);
    assert_eq!(r.criteria_sha256, criteria().sha256());
    assert_eq!(r.world_ref, c.world);
}

#[test]
fn an_unevidenced_mandatory_claim_leaves_the_case_unresolved_and_not_accepted() {
    let c = cell();
    let p = with_questions(
        packet(
            &c.world,
            "op-m0",
            "env-evidence_packet-m0",
            vec![item("ev-1", "supports", "high")],
        ),
        json!([
            {"question_id": "q-1", "question_form": "Did the operation reach the declared state?"},
            {"question_id": "q-2", "question_form": "Was the result reviewed?"}
        ]),
    );
    case(&c, "op-m0", &p);
    // No receipt: the case is not final.
    assert!(matches!(
        receipt(&c, "op-m0"),
        Err(CepAuthorityError::Receipt(ReceiptRefusal::NonFinal))
    ));
    let o = with(&c, &full_policy(), criteria(), |s| {
        s.settle("op-m0", &svc())
    })
    .unwrap();
    assert_eq!((o.status, o.final_status), ("unsettled", false));
    let ext = &o.envelope["extensions"]["godspeed.settlement_packet"];
    assert_eq!(ext["epistemic_status"], "unresolved");
    let q2 = o.envelope["settlements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["question_ref"] == "q-2")
        .unwrap();
    assert_eq!(q2["settlement_status"], "unsettled");
    assert!(
        q2.get("epistemic_status").is_none(),
        "the CEP settlement record is closed"
    );
    assert_eq!(ext["question_epistemic"]["q-2"], "unresolved");
    assert_eq!(q2["evidence_refs"], json!([]));
}

#[test]
fn a_question_declared_not_mandatory_does_not_block_acceptance() {
    let c = cell();
    let p = with_questions(
        packet(
            &c.world,
            "op-m0",
            "env-evidence_packet-m0",
            vec![item("ev-1", "supports", "high")],
        ),
        json!([
            {"question_id": "q-1", "question_form": "Did the operation reach the declared state?"},
            {"question_id": "q-2", "question_form": "Optional note", "mandatory": false}
        ]),
    );
    case(&c, "op-m0", &p);
    assert_eq!(receipt(&c, "op-m0").unwrap().epistemic_status, "supported");
}

#[test]
fn contradicting_evidence_is_contradicted_and_rejected() {
    let c = cell();
    let p = packet(
        &c.world,
        "op-m0",
        "env-evidence_packet-m0",
        vec![item("ev-1", "contradicts", "high")],
    );
    case(&c, "op-m0", &p);
    let r = receipt(&c, "op-m0").unwrap();
    assert_eq!(
        (r.status.as_str(), r.epistemic_status.as_str()),
        ("rejected", "contradicted")
    );
}

#[test]
fn support_and_contradiction_on_one_question_are_inconsistent_and_never_accepted() {
    let c = cell();
    let p = packet(
        &c.world,
        "op-m0",
        "env-evidence_packet-m0",
        vec![
            item_for("ev-1", "q-1", "supports"),
            item_for("ev-2", "q-1", "contradicts"),
        ],
    );
    case(&c, "op-m0", &p);
    let r = receipt(&c, "op-m0").unwrap();
    assert_eq!(
        (r.status.as_str(), r.epistemic_status.as_str()),
        ("rejected", "inconsistent")
    );
    assert_eq!(r.evidence_refs, ["ev-1", "ev-2"]);
}

#[test]
fn a_case_with_no_evidence_at_all_is_refused_not_settled() {
    let c = cell();
    with(&c, &full_policy(), criteria(), |s| {
        s.decide(&auth_request(&c.world, "op-m0"), &svc()).unwrap();
    });
    assert!(receipt(&c, "op-m0").is_err());
}
