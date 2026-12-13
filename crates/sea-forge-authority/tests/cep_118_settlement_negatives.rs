//! #118 criterion 4, blocking negative cases at the authority boundary. Each case prevents a successful
//! settlement (no settlement packet, no receipt) and leaves the genuine path intact.
//!
//! Already proven elsewhere (cited, not duplicated):
//! - contradictory / missing evidence: `cep_m0_ordinary_case.rs`.
//! - unknown world on decide: `cep_authority::unknown_world_is_refused_and_nothing_is_committed`;
//!   unknown and other-world evidence: `cep_settlement::a_broken_chain_is_refused`.
//! - changed criteria: `cep_settlement::settlement_is_judged_only_against_the_criteria_bound_at_allow_time`
//!   and `cep_criterion_binding::a_criterion_digest_that_changed_after_the_allow_makes_settlement_refuse`.
//! - request wrong kind/profile: `cep_authority::malformed_requests_fail_closed`.
//! - direction/reliability corroboration drift: `cep_settlement` c2..c5.
//! - interrupted server request cannot be re-executed: `sea-forge-server` `sfwp::correlation`
//!   `restart_settles_a_pending_record_as_interrupted_without_reexecuting_it`.

use sea_forge_authority::cep::{
    CepAuthorityError, CepAuthorityService, Corroboration, EvidenceSource, SettlementCriteria,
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

fn allow_only(c: &Cell, op: &str) {
    with(c, &full_policy(), criteria(), |s| {
        s.decide(&auth_request(&c.world, op), &svc()).unwrap();
    });
}

fn submit(c: &Cell, p: &Value) -> Result<(), CepAuthorityError> {
    with(c, &full_policy(), criteria(), |s| {
        s.submit_evidence(p, &svc()).map(|_| ())
    })
}

fn good_packet(c: &Cell, op: &str) -> Value {
    packet(
        &c.world,
        op,
        &format!("env-evidence_packet-{op}"),
        vec![item("ev-1", "supports", "high")],
    )
}

/// Nothing settled: no evidence was kept, so there is nothing to settle and no receipt.
fn assert_nothing_settles(c: &Cell, op: &str) {
    assert!(matches!(
        with(c, &full_policy(), criteria(), |s| s.settle(op, &svc())),
        Err(CepAuthorityError::Evidence(m)) if m.contains("no evidence")
    ));
    assert!(receipt(c, op).is_err());
}

#[test]
fn wrong_lineage_cross_operation_decision_ref_is_refused() {
    let c = cell();
    allow_only(&c, "op-a");
    allow_only(&c, "op-b");
    // Evidence for op-a that names op-b's committed decision.
    let mut p = good_packet(&c, "op-a");
    p["extensions"]["godspeed.evidence_packet"]["authority_decision_ref"] =
        json!("env-authority_decision-op-b");
    assert!(matches!(
        submit(&c, &p),
        Err(CepAuthorityError::Evidence(m)) if m.contains("does not name")
    ));
    assert_nothing_settles(&c, "op-a");
}

#[test]
fn wrong_lineage_trace_ref_missing_from_lineage_is_refused() {
    let c = cell();
    allow_only(&c, "op-l");
    let mut p = good_packet(&c, "op-l");
    p["extensions"]["godspeed.evidence_packet"]["execution_trace_ref"] =
        json!("env-execution_trace-another-op");
    assert!(matches!(
        submit(&c, &p),
        Err(CepAuthorityError::Evidence(m)) if m.contains("lineage")
    ));
    p["lineage_refs"] = json!([]);
    assert!(matches!(
        submit(&c, &p),
        Err(CepAuthorityError::Evidence(m)) if m.contains("lineage")
    ));
    assert_nothing_settles(&c, "op-l");
    submit(&c, &good_packet(&c, "op-l")).unwrap();
    assert!(receipt(&c, "op-l").is_ok());
}

#[test]
fn unsupported_profile_id_version_or_absence_is_refused() {
    let c = cell();
    allow_only(&c, "op-p");
    let good = good_packet(&c, "op-p");

    let mut future = good.clone();
    future["extensions"]["cep.profile"]["profile_version"] = json!("2.0.0");
    assert!(matches!(
        submit(&c, &future),
        Err(CepAuthorityError::WrongProfile(_))
    ));

    let mut foreign = good.clone();
    foreign["extensions"]["cep.profile"]["profile_id"] = json!("vendor.evidence_packet");
    assert!(matches!(
        submit(&c, &foreign),
        Err(CepAuthorityError::WrongProfile(_))
    ));

    let mut absent = good.clone();
    absent["extensions"]
        .as_object_mut()
        .unwrap()
        .remove("cep.profile");
    assert!(matches!(
        submit(&c, &absent),
        Err(CepAuthorityError::Malformed(_))
    ));

    // The same refusal holds at the authority ingress: no decision, so no operation to settle.
    let mut req = auth_request(&c.world, "op-p2");
    req["extensions"]["cep.profile"]["profile_version"] = json!("2.0.0");
    let err = with(&c, &full_policy(), criteria(), |s| {
        s.decide(&req, &svc()).unwrap_err()
    });
    assert!(matches!(err, CepAuthorityError::WrongProfile(_)), "{err:?}");

    assert_nothing_settles(&c, "op-p");
}

#[test]
fn unknown_world_on_evidence_settles_nothing() {
    let c = cell();
    allow_only(&c, "op-w");
    let mut p = good_packet(&c, "op-w");
    p["scope"]["world_ref"] = json!(format!("world:demo@sha256:{}", "d".repeat(64)));
    assert!(matches!(submit(&c, &p), Err(CepAuthorityError::World(_))));
    // A malformed world reference is refused too, never treated as "no world".
    p["scope"]["world_ref"] = json!("not-a-world");
    assert!(submit(&c, &p).is_err());
    assert_nothing_settles(&c, "op-w");
}

#[test]
fn a_registered_but_different_world_than_the_decision_settles_nothing() {
    let mut c = cell();
    let other = register(
        &mut c.worlds,
        "other",
        "@namespace \"t\"\nentity \"Pump\" { key id: uuid }\n",
    );
    assert_ne!(other, c.world);
    allow_only(&c, "op-m");
    let p = packet(
        &other,
        "op-m",
        "env-evidence_packet-op-m",
        vec![item("ev-1", "supports", "high")],
    );
    assert!(matches!(
        submit(&c, &p),
        Err(CepAuthorityError::Evidence(m)) if m.contains("different world")
    ));
    assert_nothing_settles(&c, "op-m");
}

#[test]
fn changed_criteria_refuse_the_receipt_path_too() {
    let c = cell();
    case(&c, "op-k", &good_packet(&c, "op-k"));
    let tightened = SettlementCriteria {
        min_supporting: 2,
        min_reliability: "high".into(),
    };
    let err = with(&c, &full_policy(), tightened, |s| {
        s.settle_for_receipt("op-k", &svc(), None)
    })
    .unwrap_err();
    assert!(
        matches!(&err, CepAuthorityError::Evidence(m) if m.contains("criteria changed")),
        "{err:?}"
    );
    // The bound criteria still settle it.
    assert_eq!(
        receipt(&c, "op-k").unwrap().criteria_sha256,
        criteria().sha256()
    );
}

struct Recorded(Vec<Value>);
impl EvidenceSource for Recorded {
    fn name(&self) -> &'static str {
        "realitytrace"
    }
    fn recorded_item(&self, item: &Value) -> Result<Value, String> {
        self.0
            .iter()
            .find(|r| r["evidence_id"] == item["evidence_id"])
            .cloned()
            .ok_or_else(|| "not in the ledger".to_string())
    }
}

fn sourced(id: &str) -> Value {
    let mut i = item(id, "supports", "high");
    i["source"] = json!("realitytrace");
    i["representation_ref"] = json!("rep-1");
    i["relevance"] = json!("direct");
    i
}

fn submit_corroborated(c: &Cell, p: &Value, recorded: &Recorded) -> Result<(), CepAuthorityError> {
    with(c, &full_policy(), criteria(), |s| {
        s.submit_evidence_with(
            p,
            &svc(),
            &Corroboration::Source {
                source: recorded,
                required: true,
            },
        )
        .map(|_| ())
    })
}

#[test]
fn corroboration_that_disagrees_on_any_recorded_field_is_inadequate() {
    let c = cell();
    allow_only(&c, "op-f");
    let recorded = Recorded(vec![sourced("ev-f")]);
    for (field, forged) in [
        ("evidence_type", json!("review")),
        ("question_ref", json!("q-other")),
        ("representation_ref", json!("rep-forged")),
        ("relevance", json!("tangential")),
    ] {
        let mut item = sourced("ev-f");
        item[field] = forged;
        let p = packet(&c.world, "op-f", "env-evidence_packet-f", vec![item]);
        let err = submit_corroborated(&c, &p, &recorded).unwrap_err();
        assert!(
            err.to_string().contains(&format!("{field} differs")),
            "{field}: {err}"
        );
    }
    // A field the source recorded but the packet dropped is also not what was recorded.
    let mut dropped = sourced("ev-f");
    dropped.as_object_mut().unwrap().remove("relevance");
    let p = packet(&c.world, "op-f", "env-evidence_packet-f", vec![dropped]);
    assert!(
        submit_corroborated(&c, &p, &recorded).is_err(),
        "a dropped recorded field must not corroborate"
    );
    assert_nothing_settles(&c, "op-f");
}

#[test]
fn a_source_record_missing_direction_or_reliability_cannot_corroborate() {
    let c = cell();
    allow_only(&c, "op-r");
    for missing in ["direction", "reliability"] {
        let mut rec = sourced("ev-r");
        rec.as_object_mut().unwrap().remove(missing);
        let p = packet(
            &c.world,
            "op-r",
            "env-evidence_packet-r",
            vec![sourced("ev-r")],
        );
        let err = submit_corroborated(&c, &p, &Recorded(vec![rec])).unwrap_err();
        assert!(err.to_string().contains(&format!("no {missing}")), "{err}");
    }
    assert_nothing_settles(&c, "op-r");
}

#[test]
fn an_interrupted_operation_with_no_outcome_cannot_be_retried_into_a_second_decision_or_settlement()
{
    let c = cell();
    // The allow committed (the effect may have started) and then the process died: no evidence, no outcome.
    let first = with(&c, &full_policy(), criteria(), |s| {
        s.decide(&auth_request(&c.world, "op-i"), &svc()).unwrap()
    });
    // It cannot be settled: effects are unresolved, so there is nothing to judge.
    assert_nothing_settles(&c, "op-i");
    // A retry of the same operation replays the committed decision; it is not a second admission.
    let again = with(&c, &full_policy(), criteria(), |s| {
        s.decide(&auth_request(&c.world, "op-i"), &svc()).unwrap()
    });
    assert_eq!(first.committed.entry_ulid(), again.committed.entry_ulid());
    assert_eq!(
        first.envelope_committed.entry_ulid(),
        again.envelope_committed.entry_ulid()
    );
    // A retry that changes what is asked under the same operation id is refused, never re-decided.
    let mut changed = auth_request(&c.world, "op-i");
    changed["extensions"]["godspeed.authority_request"]["resource_id"] = json!("agent.other");
    let err = with(&c, &full_policy(), criteria(), |s| {
        s.decide(&changed, &svc()).unwrap_err()
    });
    assert!(err.to_string().contains("different request"), "{err}");
    assert_nothing_settles(&c, "op-i");
}
