//! Revalidate qualification at reliance (#223, Q44/Q48, SPEC #201).
//!
//! When evidence that supported a decision later loses qualification, NOTHING is rewritten: the loss
//! is an append-only fact recorded through the existing authority path, linked to the affected
//! evidence. At the next consequential admission that relies on that evidence, SEA-Forge resolves the
//! CURRENT qualification and refuses reliance when it is stale, missing or invalid, naming the loss.
//! With several qualifying inputs, invalidating ONE leaves the others usable, and an update delivered
//! twice has the same effect as once.

use sea_forge_authority::cep::{CepAuthorityError, CepAuthorityService, CepDecision};
use sea_forge_authority::evidence_chain::{LinkQualification, RecordRef};
use sea_forge_authority::qualification::{read_qualification_losses, LossState, Qualification};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::types::{Actor, ActorRole, Verdict};
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";

/// The gated rule is first so the engine takes the first matching rule. `qualification_loss` records
/// a loss; `approval_resolution` lets an operator approve the gated action.
const POLICY: &str = "version: \"0.1\"\nrules:\n  \
  - name: gate-crit\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n    resources: [\"crit.rt\"]\n    requires_approval: true\n  \
  - name: allow-actions\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n  \
  - name: qualify\n    verdict: allow\n    actor_role: service\n    operation_kind: qualification_loss\n  \
  - name: approvers\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n";

const DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const INSTRUMENT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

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

fn evidence(identity: &str) -> RecordRef {
    RecordRef {
        owner: "realitytrace".into(),
        kind: "observation".into(),
        identity: identity.into(),
        revision: "rev-1".into(),
        qualification: LinkQualification::Qualified,
    }
}

/// Record a loss of qualification through the authority path.
fn lose(c: &Cell, identity: &str, state: LossState, reason: &str) -> String {
    with(c, |s| {
        s.record_qualification_loss(&svc(), evidence(identity), state, reason)
    })
    .unwrap()
    .loss_ref
}

fn auth_request(world: &str, op: &str, resource: &str) -> Value {
    json!({
        "envelope_id": format!("env-authority_request-{op}"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "authority_request",
        "created_at": "2026-12-09T12:00:00Z", "created_by": "cognate",
        "scope": {"evaluation_context": "cognate-authority_request", "world_ref": world},
        "boundary_record": {"scope": "s", "included_sections": ["authority"], "excluded_sections": [],
            "known_omissions": ["payload not carried"], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}")], "validation_status": "valid", "lineage_refs": [],
        "provenance": [{"provenance_id": format!("prov-{op}"), "source_system_refs": ["cognate"],
            "producer_refs": ["cognate"], "production_method": "governed_operation", "created_at": "2026-12-09T12:00:00Z"}],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": "actor:alice"}],
        "transformations": [{"transformation_id": "tr-1", "transformation_type": "capability_invocation"}],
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

/// An admission binding for `op` that relies on the given evidence references.
fn admission_binding(op: &str, approval_ref: &str, relies_on: Value) -> Value {
    json!({
        "version": "cge.admission-binding.v1",
        "workspace": {"owner": "sea-forge", "kind": "workspace", "identity": "workspace:demo", "revision": "rev-1"},
        "task": {"owner": "cognate-workbench", "kind": "task", "identity": "task:config-migrate", "revision": "rev-1"},
        "criterion": {"owner": "cognate-workbench", "kind": "criterion", "identity": "crit:config-parses", "revision": "rev-1"},
        "approval_ref": approval_ref,
        "criterion_digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": DIGEST,
            "source": {"owner": "cognate-workbench", "kind": "approved_criterion_snapshot",
                "identity": "crit:config-parses", "revision": "rev-1"}},
        "instrument_digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": INSTRUMENT,
            "source": {"owner": "cognate-workbench", "kind": "instrument",
                "identity": "instrument:json-check", "revision": "rev-1"}},
        "invocation_id": op,
        "attempt_id": format!("attempt-{op}"),
        "principal": "cognate-service",
        "governing_context": "ctx:mode-governed",
        "relies_on": relies_on
    })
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

/// Admit `op` on the evidence-eligible path, relying on `relies_on`. The approval is the one for the
/// gated operation the binding names: the outer request carries it, and the binding references the
/// same approval, exactly as the production Workbench path submits them.
fn admit(c: &Cell, op: &str, approval: &str, relies_on: Value) -> CepDecision {
    let escalated_op = approval.strip_prefix("apr-").expect("approval id");
    let mut req = auth_request(&c.world, op, "crit.rt");
    req["extensions"]["godspeed.authority_request"]["approval_id"] = json!(approval);
    req["lineage_refs"] = json!([format!("env-authority_request-{escalated_op}")]);
    req["extensions"]["godspeed.authority_request"]["admission_binding"] =
        admission_binding(op, approval, relies_on);
    with(c, |s| s.decide(&req, &svc()).unwrap())
}

fn reason_codes(d: &CepDecision) -> Vec<String> {
    d.decision.reason_codes.clone()
}

#[test]
fn a_loss_of_qualification_is_appended_linked_and_idempotent() {
    let c = cell();
    let first = lose(&c, "obs:dq", LossState::Stale, "superseded by rev-2");
    // A duplicate delivery has the same effect as once: one committed fact.
    let again = lose(&c, "obs:dq", LossState::Stale, "superseded by rev-2");
    assert_eq!(first, again);

    let facts = read_qualification_losses(c.root.path()).unwrap();
    assert_eq!(
        facts.len(),
        1,
        "one logical loss for one update delivered twice"
    );
    assert_eq!(facts[0].loss_ref, first);
    assert_eq!(facts[0].loss.evidence.identity, "obs:dq");
    assert_eq!(facts[0].loss.state, LossState::Stale);
    assert_eq!(facts[0].loss.reason, "superseded by rev-2");
    assert_eq!(
        resolve_of(&facts, "obs:dq"),
        Qualification::Disqualified(facts[0].clone())
    );
    assert_eq!(resolve_of(&facts, "obs:other"), Qualification::Qualified);
}

fn resolve_of(
    facts: &[sea_forge_authority::qualification::QualificationFact],
    identity: &str,
) -> Qualification {
    sea_forge_authority::qualification::resolve_qualification(facts, &evidence(identity))
}

#[test]
fn reliance_on_disqualified_evidence_is_refused_naming_the_loss() {
    let c = cell();
    let approval = approved_escalation(&c, "esc-1");
    let loss_ref = lose(&c, "obs:dq", LossState::Stale, "superseded by rev-2");

    let denied = admit(
        &c,
        "op-rely-dq",
        &approval,
        json!([{"owner": "realitytrace", "kind": "observation", "identity": "obs:dq", "revision": "rev-1"}]),
    );
    assert_eq!(denied.decision.verdict, Verdict::Deny);
    assert_eq!(reason_codes(&denied), vec!["reliance_disqualified"]);
    assert!(
        denied.decision.reason.contains("obs:dq"),
        "the refusal names the evidence: {}",
        denied.decision.reason
    );
    assert!(
        denied.decision.reason.contains("stale"),
        "the refusal names the state: {}",
        denied.decision.reason
    );
    assert!(
        denied.decision.reason.contains(&loss_ref),
        "the refusal names the loss: {}",
        denied.decision.reason
    );
}

#[test]
fn invalidating_one_of_several_leaves_the_others_usable() {
    let c = cell();
    lose(&c, "obs:gone", LossState::Invalid, "producer revoked");

    // An admission that relies on the disqualified evidence (among others) is refused.
    let denied = admit(
        &c,
        "op-mixed",
        &approved_escalation(&c, "esc-mixed"),
        json!([
            {"owner": "realitytrace", "kind": "observation", "identity": "obs:gone", "revision": "rev-1"},
            {"owner": "realitytrace", "kind": "observation", "identity": "obs:sound", "revision": "rev-1"}
        ]),
    );
    assert_eq!(reason_codes(&denied), vec!["reliance_disqualified"]);
    assert!(denied.decision.reason.contains("obs:gone"));

    // A new decision after the loss relies only on currently qualified evidence: the same admission
    // relying on the still-qualified evidence alone is allowed.
    let allowed = admit(
        &c,
        "op-only-sound",
        &approved_escalation(&c, "esc-sound"),
        json!([{"owner": "realitytrace", "kind": "observation", "identity": "obs:sound", "revision": "rev-1"}]),
    );
    assert_eq!(allowed.decision.verdict, Verdict::Allow);
}

#[test]
fn the_loss_refuses_reliance_by_the_exact_revision_only() {
    let c = cell();
    lose(&c, "obs:rev1", LossState::Stale, "rev-1 superseded");

    // A different immutable revision of the same identity is not the disqualified evidence.
    let allowed = admit(
        &c,
        "op-next-rev",
        &approved_escalation(&c, "esc-next"),
        json!([{"owner": "realitytrace", "kind": "observation", "identity": "obs:rev1", "revision": "rev-2"}]),
    );
    assert_eq!(allowed.decision.verdict, Verdict::Allow);
}

#[test]
fn a_lost_qualification_through_the_authority_path_requires_authority() {
    let c = cell();
    // An actor with no policy rule for the surface cannot record a loss; nothing is written.
    let stranger = Actor {
        actor_id: "nobody".into(),
        role: ActorRole::RiskManager,
    };
    let refused = with(&c, |s| {
        s.record_qualification_loss(&stranger, evidence("obs:x"), LossState::Missing, "gone")
    });
    assert!(matches!(refused, Err(CepAuthorityError::Qualification(_))));
    assert!(read_qualification_losses(c.root.path()).unwrap().is_empty());
}
