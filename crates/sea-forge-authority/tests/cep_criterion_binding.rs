//! Binding the approved criterion into a CEP allow (#210): an admitted, evidence-eligible request
//! carries the admission binding, SEA-Forge validates it and records the criterion digest beside the
//! existing contract and settlement-criteria bindings, the envelope exposes it, and settlement refuses
//! a criterion digest that changed after the allow.

use sea_forge_authority::cep::{CepAuthorityError, CepAuthorityService, CepDecision};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::types::{Actor, ActorRole, Verdict};
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";

/// A service may run actions; the `crit.rt` action needs an operator approval; operators resolve approvals.
/// The gated rule is first because the engine takes the first matching rule.
const CRITERION_POLICY: &str = "version: \"0.1\"\nrules:\n  \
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

fn with<T>(c: &Cell, policy: &str, f: impl FnOnce(&CepAuthorityService<'_>) -> T) -> T {
    let bundle: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(policy).unwrap();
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

/// A `criterion-binding:{digest}` policy ref, if the allow recorded one.
fn criterion_ref(d: &CepDecision) -> Option<&String> {
    d.decision
        .policy_refs
        .iter()
        .find(|r| r.starts_with("criterion-binding:"))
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
const DIGEST_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const INSTRUMENT: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

/// An admission binding for `op`, approved by `approval_ref`, claiming criterion digest `digest`.
fn admission_binding(op: &str, approval_ref: &str, digest: &str) -> Value {
    json!({
        "version": "cge.admission-binding.v1",
        "workspace": {"owner": "sea-forge", "kind": "workspace", "identity": "workspace:demo", "revision": "rev-1"},
        "task": {"owner": "cognate-workbench", "kind": "task", "identity": "task:config-migrate", "revision": "rev-1"},
        "criterion": {"owner": "cognate-workbench", "kind": "criterion", "identity": "crit:config-parses", "revision": "rev-1"},
        "approval_ref": approval_ref,
        "criterion_digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": digest,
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

fn bind(request: &mut Value, binding: Value) {
    request["extensions"]["godspeed.authority_request"]["admission_binding"] = binding;
}

/// Create an approved escalation and return its approval id.
fn approved_escalation(c: &Cell, op: &str) -> String {
    let escalated = with(c, CRITERION_POLICY, |s| {
        s.decide(&auth_request(&c.world, op, "crit.rt"), &svc())
    })
    .unwrap();
    let id = escalated.envelope["extensions"]["godspeed.authority_decision"]["approval_id"]
        .as_str()
        .expect("an approvable escalation issues an approval id")
        .to_string();
    with(c, CRITERION_POLICY, |s| {
        s.resolve_approval(&id, true, &operator("op-alice"))
    })
    .unwrap();
    id
}

/// The request the approved `approval` legitimately licenses: the SAME gated operation the binding
/// names, carrying the outer approval and the escalated request in its lineage.
fn allow_request(c: &Cell, op: &str, approval: &str, digest: &str) -> Value {
    let escalated_op = approval.strip_prefix("apr-").expect("approval id");
    let mut req = auth_request(&c.world, op, "crit.rt");
    req["extensions"]["godspeed.authority_request"]["approval_id"] = json!(approval);
    req["lineage_refs"] = json!([format!("env-authority_request-{escalated_op}")]);
    bind(&mut req, admission_binding(op, approval, digest));
    req
}

fn decide(c: &Cell, request: &Value) -> CepDecision {
    with(c, CRITERION_POLICY, |s| s.decide(request, &svc()).unwrap())
}

fn decide_result(c: &Cell, request: &Value) -> Result<CepDecision, CepAuthorityError> {
    with(c, CRITERION_POLICY, |s| s.decide(request, &svc()))
}

fn envelope_ext(d: &CepDecision) -> &Value {
    &d.envelope["extensions"]["godspeed.authority_decision"]
}

#[test]
fn an_allow_records_and_exposes_the_approved_criterion_binding() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-a");
    let req = allow_request(&c, "op-crit-a", &approval, DIGEST_A);

    let d = decide(&c, &req);
    assert_eq!(d.decision.verdict, Verdict::Allow);
    assert_eq!(
        criterion_ref(&d),
        Some(&format!("criterion-binding:{DIGEST_A}"))
    );
    // Beside the existing bindings.
    assert!(d
        .decision
        .policy_refs
        .iter()
        .any(|r| r.starts_with("settlement-criteria:")));

    // The envelope exposes the binding, exactly the one the request carried.
    let exposed = &envelope_ext(&d)["criterion_binding"];
    assert_eq!(exposed["criterion_digest"]["sha256"], DIGEST_A);
    assert_eq!(exposed["task"]["identity"], "task:config-migrate");
    assert_eq!(exposed["criterion"]["identity"], "crit:config-parses");
    assert_eq!(exposed["approval_ref"], approval);
    assert_eq!(exposed["principal"], "cognate-service");
}

#[test]
fn an_operation_without_an_admission_binding_is_unchanged() {
    let c = cell();
    let req = auth_request(&c.world, "op-plain", "agent.echo");
    let d = decide(&c, &req);
    assert_eq!(d.decision.verdict, Verdict::Allow);
    assert!(criterion_ref(&d).is_none());
    assert!(envelope_ext(&d).get("criterion_binding").is_none());
    // The existing settlement-criteria binding is still recorded.
    assert!(d
        .decision
        .policy_refs
        .iter()
        .any(|r| r.starts_with("settlement-criteria:")));
}

/// A refused binding is a committed deny with one distinct reason, and no criterion binding is recorded.
fn assert_refused(c: &Cell, op: &str, binding: Value, code: &str) {
    let mut req = auth_request(&c.world, op, "agent.echo");
    bind(&mut req, binding);
    let d = decide_result(c, &req).unwrap();
    assert_eq!(d.decision.verdict, Verdict::Deny, "{:?}", d.decision.reason);
    assert_eq!(d.decision.reason_codes, vec![code.to_string()]);
    assert!(criterion_ref(&d).is_none());
    assert!(envelope_ext(&d).get("criterion_binding").is_none());
    // Nothing but the refusal is appended for this operation: the deny decision and its envelope.
    let ledger =
        sea_forge_ledger::LedgerStream::open(c.root.path(), "cognate-authority", "test-observer")
            .unwrap();
    let entries: Vec<_> = ledger
        .read_entries()
        .unwrap()
        .iter()
        .filter(|e| e.subject_refs.get(1).map(String::as_str) == Some(op))
        .cloned()
        .collect();
    assert!(
        entries
            .iter()
            .all(|e| e.payload.to_string().find("criterion-binding:").is_none()),
        "a refusal records no criterion binding"
    );
}

#[test]
fn a_missing_required_link_is_refused() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-missing");
    let mut binding = admission_binding("op-missing", &approval, DIGEST_A);
    binding["principal"] = json!("");
    assert_refused(&c, "op-missing", binding, "admission_binding_invalid");
}

#[test]
fn a_wrong_claimed_digest_is_denied() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-wrong-digest");
    let mut binding = admission_binding("op-wrong-digest", &approval, DIGEST_A);
    // The claimed digest names a criterion the record does not: a wrong claimed digest.
    binding["criterion_digest"]["source"]["identity"] = json!("crit:some-other");
    assert_refused(&c, "op-wrong-digest", binding, "admission_binding_invalid");
}

#[test]
fn an_unknown_approval_reference_is_denied() {
    let c = cell();
    let binding = admission_binding("op-unknown-approval", "apr-does-not-exist", DIGEST_A);
    assert_refused(
        &c,
        "op-unknown-approval",
        binding,
        "admission_binding_unapproved",
    );
}

#[test]
fn an_unapproved_approval_reference_is_refused() {
    let c = cell();
    // An escalation that is still pending is not an approval.
    let pending = with(&c, CRITERION_POLICY, |s| {
        s.decide(&auth_request(&c.world, "esc-pending", "crit.rt"), &svc())
    })
    .unwrap();
    let id = pending.envelope["extensions"]["godspeed.authority_decision"]["approval_id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_refused(
        &c,
        "op-unapproved",
        admission_binding("op-unapproved", &id, DIGEST_A),
        "admission_binding_unapproved",
    );
}

#[test]
fn a_principal_that_is_not_the_caller_is_denied() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-principal");
    let mut binding = admission_binding("op-principal", &approval, DIGEST_A);
    binding["principal"] = json!("principal:someone-else");
    assert_refused(
        &c,
        "op-principal",
        binding,
        "admission_binding_principal_mismatch",
    );
}

fn item(id: &str) -> Value {
    json!({"evidence_id": id, "evidence_type": "test_result", "question_ref": "q-1",
           "target_entity_ref": "concept:runtime_execution", "direction": "supports", "reliability": "medium"})
}

/// An evidence packet for `op`, presenting `criterion_digest` as the admitted criterion digest.
fn packet(c: &Cell, op: &str, criterion_digest: &str) -> Value {
    json!({
        "envelope_id": format!("env-evidence_packet-{op}"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "evidence_packet",
        "created_at": "2026-10-04T12:05:00Z", "created_by": "cognate-realitytrace-adapter",
        "scope": {"evaluation_context": "godspeed-evidence_packet", "world_ref": c.world},
        "boundary_record": {"scope": "evidence for one operation", "included_sections": ["evidence", "questions"],
            "excluded_sections": [], "known_omissions": ["only RealityTrace-recorded evidence"], "unknowns": [],
            "redactions": [], "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}")], "validation_status": "valid",
        "lineage_refs": [format!("env-execution_trace-{op}")],
        "provenance": [{"provenance_id": format!("prov-{op}"), "source_system_refs": ["realitytrace"],
            "producer_refs": ["cognate-realitytrace-adapter"], "production_method": "evidence_packaging", "created_at": "2026-10-04T12:05:00Z"}],
        "questions": [{"question_id": "q-1", "question_form": "Did the operation reach the declared state?"}],
        "evidence": [item(&format!("ev-{op}"))],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.evidence_packet", "profile_version": "1.0.0"},
            "godspeed.evidence_packet": {"operation_id": op,
                "authority_decision_ref": format!("env-authority_decision-{op}"),
                "execution_trace_ref": format!("env-execution_trace-{op}"),
                "criterion_digest": criterion_digest}
        }
    })
}

fn submit(c: &Cell, p: &Value) {
    with(c, CRITERION_POLICY, |s| {
        s.submit_evidence(p, &svc()).map(|_| ())
    })
    .unwrap();
}

fn settle(
    c: &Cell,
    op: &str,
) -> Result<sea_forge_authority::cep::SettlementOutcome, CepAuthorityError> {
    with(c, CRITERION_POLICY, |s| s.settle(op, &svc()))
}

#[test]
fn a_criterion_digest_that_changed_after_the_allow_makes_settlement_refuse() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-settle");
    let req = allow_request(&c, "op-settle", &approval, DIGEST_A);
    decide(&c, &req);
    // The evidence presents a criterion digest that is not the one the allow bound: the allow and
    // settlement disagree on the criterion, so settlement refuses rather than judging a different one.
    submit(&c, &packet(&c, "op-settle", DIGEST_B));
    match settle(&c, "op-settle") {
        Err(CepAuthorityError::Evidence(m)) => {
            assert!(m.starts_with("criterion_digest_mismatch"), "{m}")
        }
        other => panic!("expected criterion_digest_mismatch, got {other:?}"),
    }
}

#[test]
fn the_bound_criterion_digest_settles_when_the_evidence_agrees() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-settle-ok");
    let req = allow_request(&c, "op-settle-ok", &approval, DIGEST_A);
    decide(&c, &req);
    submit(&c, &packet(&c, "op-settle-ok", DIGEST_A));
    let outcome = settle(&c, "op-settle-ok").unwrap();
    assert_eq!(outcome.status, "settled");
}

#[test]
fn the_same_operation_id_replays_the_recorded_decision_with_its_binding() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-replay");
    let req = allow_request(&c, "op-replay", &approval, DIGEST_A);
    let first = decide(&c, &req);
    let second = decide(&c, &req);
    assert_eq!(first.envelope, second.envelope);
    assert_eq!(first.committed.entry_ulid(), second.committed.entry_ulid());
    assert_eq!(
        second.envelope["extensions"]["godspeed.authority_decision"]["criterion_binding"]
            ["criterion_digest"]["sha256"],
        DIGEST_A
    );
}

#[test]
fn a_retry_is_a_fresh_attempt_in_the_same_approved_revision() {
    let c = cell();
    // Two attempts of the same approved criterion revision. Each attempt is separately gated and
    // carries its own approved escalation for the same operation scope: an approval is single-use,
    // but the retry stays within the one approved criterion revision and digest.
    let first_approval = approved_escalation(&c, "esc-retry-1");
    let second_approval = approved_escalation(&c, "esc-retry-2");
    let first = {
        let req = allow_request(&c, "op-attempt-1", &first_approval, DIGEST_A);
        decide(&c, &req)
    };
    let second = {
        let req = allow_request(&c, "op-attempt-2", &second_approval, DIGEST_A);
        decide(&c, &req)
    };
    assert_ne!(
        first.committed.entry_ulid(),
        second.committed.entry_ulid(),
        "a retry is a fresh authority record"
    );
    assert_eq!(
        criterion_ref(&second),
        Some(&format!("criterion-binding:{DIGEST_A}"))
    );
    assert_eq!(
        envelope_ext(&second)["criterion_binding"]["attempt_id"],
        "attempt-op-attempt-2"
    );
}

#[test]
fn a_binding_for_another_criterion_does_not_authorise_this_one() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-b-scope");
    // A binding for criterion digest B is a separate allow: it records B, never A.
    let req = allow_request(&c, "op-scope-b", &approval, DIGEST_B);
    let d = decide(&c, &req);
    assert_eq!(d.decision.verdict, Verdict::Allow);
    assert_eq!(
        criterion_ref(&d),
        Some(&format!("criterion-binding:{DIGEST_B}"))
    );
    assert_eq!(
        envelope_ext(&d)["criterion_binding"]["criterion_digest"]["sha256"],
        DIGEST_B
    );
}

/// An approved escalation for one operation never licenses a binding submitted for another: the
/// approval is resolved to its recorded scope before the binding is accepted, even when the outer
/// request carries no approval of its own.
#[test]
fn an_approval_for_another_operation_does_not_authorise_the_binding() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-other-op");
    // The request is for an operation policy allows outright and whose binding only claims the
    // approval for the gated `crit.rt` operation. The scopes disagree.
    let mut req = auth_request(&c.world, "op-other-op", "agent.echo");
    bind(
        &mut req,
        admission_binding("op-other-op", &approval, DIGEST_A),
    );
    let d = decide_result(&c, &req).unwrap();
    assert_eq!(d.decision.verdict, Verdict::Deny, "{:?}", d.decision.reason);
    assert_eq!(
        d.decision.reason_codes,
        vec!["admission_binding_scope_mismatch".to_string()]
    );
    assert!(criterion_ref(&d).is_none());
    assert!(envelope_ext(&d).get("criterion_binding").is_none());
}
