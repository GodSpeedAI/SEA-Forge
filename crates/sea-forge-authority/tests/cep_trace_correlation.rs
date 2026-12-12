//! Trace correlation on the CEP authority path (#142 S6): an optional `trace_id` (the 32-hex
//! trace-id part of a W3C `traceparent`) carried in the `godspeed.authority_request` extension is
//! recorded in the decision parameters beside `world_ref`/`scope` and echoed in the decision
//! envelope extension. A malformed value is ignored as absent and never fails the request.
//! Scoped case derivation (R3): when an admission binding is present, the evaluation `case_id`
//! is derived from the verified binding (verified-assignment identity first, then
//! `case_or_plan_item`); absent a usable binding case the legacy `"cognate"` record is unchanged.

use sea_forge_authority::cep::{CepAuthorityService, CepDecision};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::types::{Actor, ActorRole, AuthorityAction, Verdict};
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";
const TRACE_ID: &str = "0123456789abcdef0123456789abcdef";

const POLICY: &str = "version: \"0.1\"\nrules:\n  \
   - name: gate-crit\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n    resources: [\"crit.rt\"]\n    requires_approval: true\n  \
   - name: allow-actions\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n  \
   - name: evidence\n    verdict: allow\n    actor_role: service\n    operation_kind: evidence_mutation\n  \
   - name: settle\n    verdict: allow\n    actor_role: service\n    operation_kind: settlement_declaration\n  \
   - name: approvers\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n";

struct Cell {
    root: tempfile::TempDir,
    worlds: WorldRegistry,
    world: String,
}

fn cell() -> Cell {
    let mut worlds = WorldRegistry::new();
    let set = SeaSourceSet {
        entry_uri: "demo.sea".into(),
        files: vec![SourceFile {
            uri: "demo.sea".into(),
            sha256: hex::encode(Sha256::digest(SRC.as_bytes())),
            content: SRC.into(),
        }],
    };
    let world = worlds
        .register_source_set("demo", &set)
        .unwrap()
        .to_string();
    Cell {
        root: tempfile::tempdir().unwrap(),
        worlds,
        world,
    }
}

fn with<T>(c: &Cell, f: impl FnOnce(&CepAuthorityService<'_>) -> T) -> T {
    let bundle: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(POLICY).unwrap();
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    let service = CepAuthorityService {
        engine: &engine,
        bundle: &bundle,
        worlds: &c.worlds,
        root: c.root.path(),
        approval_ttl: time::Duration::hours(24),
        criteria: Default::default(),
    };
    f(&service)
}

fn svc() -> Actor {
    Actor {
        actor_id: "cognate-service".into(),
        role: ActorRole::Service,
    }
}

fn operator(id: &str) -> Actor {
    Actor {
        actor_id: id.into(),
        role: ActorRole::Operator,
    }
}

fn auth_request(world: &str, op: &str, resource: &str) -> Value {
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
        "references": [{"ref_id": "r1", "ref_type": "artifact_id", "target_uri_or_id": resource,
            "availability_status": "available", "integrity_status": "verifiable"}],
        "states": [{"state_id": "s1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": {"operation_id": op, "correlation_id": "corr-1",
                "operation_kind": "action", "operation_name": "run.start", "resource_id": resource}
        }
    })
}

const DIGEST_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const INSTRUMENT: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

fn admission_binding(op: &str, approval_ref: &str) -> Value {
    json!({
        "version": "cge.admission-binding.v1",
        "workspace": {"owner": "sea-forge", "kind": "workspace", "identity": "workspace:demo", "revision": "rev-1"},
        "task": {"owner": "cognate-workbench", "kind": "task", "identity": "task:config-migrate", "revision": "rev-1"},
        "criterion": {"owner": "cognate-workbench", "kind": "criterion", "identity": "crit:config-parses", "revision": "rev-1"},
        "approval_ref": approval_ref,
        "criterion_digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": DIGEST_A,
            "source": {"owner": "cognate-workbench", "kind": "approved_criterion_snapshot",
                "identity": "crit:config-parses", "revision": "rev-1"}},
        "instrument_digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": INSTRUMENT,
            "source": {"owner": "cognate-workbench", "kind": "instrument",
                "identity": "instrument:json-check", "revision": "rev-1"}},
        "invocation_id": op,
        "attempt_id": format!("attempt-{op}"),
        "principal": "cognate-service",
        "governing_context": "ctx:mode-governed"
    })
}

fn set_ext(req: &mut Value, key: &str, value: Value) {
    req["extensions"]["godspeed.authority_request"][key] = value;
}

fn decide(c: &Cell, request: &Value) -> CepDecision {
    with(c, |s| s.decide(request, &svc()).unwrap())
}

fn envelope_ext(d: &CepDecision) -> &Value {
    &d.envelope["extensions"]["godspeed.authority_decision"]
}

/// The recorded decision parameters (beside `world_ref`/`scope`).
fn parameters(d: &CepDecision) -> &Value {
    match &d.decision.operation {
        AuthorityAction::Reserved { parameters, .. } => parameters,
        other => panic!("expected a reserved action, got {other:?}"),
    }
}

fn audit_case(d: &CepDecision) -> Option<&str> {
    d.decision.audit_record.case_id.as_deref()
}

/// Create an approved escalation and return its approval id.
fn approved_escalation(c: &Cell, op: &str) -> String {
    let escalated = with(c, |s| {
        s.decide(&auth_request(&c.world, op, "crit.rt"), &svc())
    })
    .unwrap();
    let id = escalated.envelope["extensions"]["godspeed.authority_decision"]["approval_id"]
        .as_str()
        .expect("an approvable escalation issues an approval id")
        .to_string();
    with(c, |s| s.resolve_approval(&id, true, &operator("op-alice"))).unwrap();
    id
}

/// The gated request the approved `approval` licenses, carrying the given binding.
fn allow_with_binding(c: &Cell, op: &str, approval: &str, binding: Value) -> Value {
    let escalated_op = approval.strip_prefix("apr-").expect("approval id");
    let mut req = auth_request(&c.world, op, "crit.rt");
    set_ext(&mut req, "approval_id", json!(approval));
    req["lineage_refs"] = json!([format!("env-authority_request-{escalated_op}")]);
    set_ext(&mut req, "admission_binding", binding);
    req
}

fn verified_assignment(identity: &str) -> Value {
    json!({"owner": "sea-forge", "kind": "case_assignment",
           "identity": identity, "revision": "rev-1"})
}

#[test]
fn a_valid_trace_id_is_recorded_in_the_decision_and_echoed_in_the_envelope() {
    let c = cell();
    let mut req = auth_request(&c.world, "op-trace", "agent.echo");
    set_ext(&mut req, "trace_id", json!(TRACE_ID));

    let d = decide(&c, &req);
    assert_eq!(d.decision.verdict, Verdict::Allow);
    assert_eq!(parameters(&d)["trace_id"], TRACE_ID);
    assert_eq!(parameters(&d)["world_ref"], c.world);
    assert_eq!(envelope_ext(&d)["trace_id"], TRACE_ID);
    // No binding: the legacy case identity is unchanged.
    assert_eq!(audit_case(&d), Some("cognate"));
}

#[test]
fn an_uppercase_trace_id_is_normalized_to_the_lowercase_trace_id_part() {
    let c = cell();
    let mut req = auth_request(&c.world, "op-trace-upper", "agent.echo");
    set_ext(&mut req, "trace_id", json!(TRACE_ID.to_uppercase()));

    let d = decide(&c, &req);
    assert_eq!(d.decision.verdict, Verdict::Allow);
    assert_eq!(parameters(&d)["trace_id"], TRACE_ID);
    assert_eq!(envelope_ext(&d)["trace_id"], TRACE_ID);
}

#[test]
fn absent_trace_id_leaves_no_trace_keys_in_the_record_or_the_envelope() {
    let c = cell();
    let req = auth_request(&c.world, "op-no-trace", "agent.echo");

    let d = decide(&c, &req);
    assert_eq!(d.decision.verdict, Verdict::Allow);
    assert!(parameters(&d).get("trace_id").is_none());
    assert!(envelope_ext(&d).get("trace_id").is_none());
    assert_eq!(audit_case(&d), Some("cognate"));
}

#[test]
fn malformed_trace_ids_are_ignored_as_absent_and_never_fail_the_request() {
    for (op, bad) in [
        ("op-trace-text", json!("not-a-trace-id")),
        ("op-trace-short", json!("0123456789abcdef0123456789abcde")), // 31 hex
        ("op-trace-long", json!("0123456789abcdef0123456789abcdef0")), // 33 hex
        ("op-trace-nonhex", json!("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz")), // 32 non-hex
        ("op-trace-number", json!(1234567890)),
        ("op-trace-null", Value::Null),
        ("op-trace-object", json!({"trace_id": TRACE_ID})),
    ] {
        let c = cell();
        let mut req = auth_request(&c.world, op, "agent.echo");
        set_ext(&mut req, "trace_id", bad);

        let d = decide(&c, &req);
        assert_eq!(d.decision.verdict, Verdict::Allow, "{op}");
        assert!(
            parameters(&d).get("trace_id").is_none(),
            "{op}: a malformed trace_id records nothing"
        );
        assert!(envelope_ext(&d).get("trace_id").is_none(), "{op}");
        assert_eq!(audit_case(&d), Some("cognate"), "{op}");
    }
}

#[test]
fn a_replay_with_the_same_trace_id_returns_the_recorded_decision() {
    let c = cell();
    let mut req = auth_request(&c.world, "op-trace-replay", "agent.echo");
    set_ext(&mut req, "trace_id", json!(TRACE_ID));

    let first = decide(&c, &req);
    let second = decide(&c, &req);
    assert_eq!(first.committed.entry_ulid(), second.committed.entry_ulid());
    assert_eq!(envelope_ext(&second)["trace_id"], TRACE_ID);
    assert_eq!(parameters(&second)["trace_id"], TRACE_ID);
}

#[test]
fn the_verified_assignment_case_is_derived_and_wins_over_case_or_plan_item() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-va");
    let mut binding = admission_binding("op-va", &approval);
    binding["verified_assignment"] = verified_assignment("assign:case-7:step-1:2:1");
    binding["case_or_plan_item"] = json!("case-9/step-9");
    let req = allow_with_binding(&c, "op-va", &approval, binding);

    let d = decide(&c, &req);
    assert_eq!(
        d.decision.verdict,
        Verdict::Allow,
        "{:?}",
        d.decision.reason
    );
    assert_eq!(audit_case(&d), Some("case-7"));
}

#[test]
fn the_case_or_plan_item_case_is_derived_when_there_is_no_verified_assignment() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-copi");
    let mut binding = admission_binding("op-copi", &approval);
    binding["case_or_plan_item"] = json!("case-9/step-9");
    let req = allow_with_binding(&c, "op-copi", &approval, binding);

    let d = decide(&c, &req);
    assert_eq!(
        d.decision.verdict,
        Verdict::Allow,
        "{:?}",
        d.decision.reason
    );
    assert_eq!(audit_case(&d), Some("case-9"));
}

#[test]
fn a_binding_without_case_links_keeps_the_legacy_case() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-nocase");
    let binding = admission_binding("op-nocase", &approval);
    let req = allow_with_binding(&c, "op-nocase", &approval, binding);

    let d = decide(&c, &req);
    assert_eq!(
        d.decision.verdict,
        Verdict::Allow,
        "{:?}",
        d.decision.reason
    );
    assert_eq!(audit_case(&d), Some("cognate"));
}

#[test]
fn a_stale_verified_assignment_keeps_the_legacy_case_and_denies() {
    let c = cell();
    let mut binding = admission_binding("op-stale", "apr-does-not-exist");
    let mut assignment = verified_assignment("assign:case-7:step-1:2:1");
    assignment["qualification"] = json!("stale");
    binding["verified_assignment"] = assignment;
    let mut req = auth_request(&c.world, "op-stale", "agent.echo");
    set_ext(&mut req, "admission_binding", binding);

    let d = decide(&c, &req);
    // The binding fails validation before the (also unknown) approval is consulted.
    assert_eq!(d.decision.verdict, Verdict::Deny, "{:?}", d.decision.reason);
    assert_eq!(
        d.decision.reason_codes,
        vec!["admission_binding_invalid".to_string()]
    );
    // An unverified case claim never reaches the audit record.
    assert_eq!(audit_case(&d), Some("cognate"));
}

#[test]
fn trace_id_and_a_derived_case_are_recorded_together_on_a_bound_allow() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-both");
    let mut binding = admission_binding("op-both", &approval);
    binding["verified_assignment"] = verified_assignment("assign:case-7:step-1:2:1");
    let mut req = allow_with_binding(&c, "op-both", &approval, binding);
    set_ext(&mut req, "trace_id", json!(TRACE_ID));

    let d = decide(&c, &req);
    assert_eq!(
        d.decision.verdict,
        Verdict::Allow,
        "{:?}",
        d.decision.reason
    );
    assert_eq!(parameters(&d)["trace_id"], TRACE_ID);
    assert_eq!(envelope_ext(&d)["trace_id"], TRACE_ID);
    assert_eq!(audit_case(&d), Some("case-7"));
}
