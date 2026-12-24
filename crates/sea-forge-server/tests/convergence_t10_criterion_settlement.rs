#![cfg(unix)]
//! Convergence ticket #212 — settle a criterion on qualified evidence, at the SEA-Forge socket
//! seam (SPEC #201, Q39/Q47).
//!
//! Workbench submits evidence and settles over the same authenticated cell the #210 criterion
//! binding is admitted on. SEA-Forge then QUALIFIES the observation and writes a criterion decision
//! (`cge.criterion-decision.v1`) into the existing settlement ledger, linked to the operation receipts
//! and the qualifying observation. The minimal settlement receipt is unchanged; the decision is a
//! separate record.
//!
//! The cases: a fully linked observation yields an accepted decision; each broken link yields an
//! unsettled decision with a distinct reason and no accepted decision; a completed check that disagrees
//! is a qualified contradiction; an execution failure is distinguishable; and an operation with no
//! admitted criterion refuses rather than fabricating a decision.

use sea_forge_authority::cep::LEDGER_ID;
use sea_forge_authority::evidence_chain::{CriterionDecision, DecisionOutcome};
use sea_forge_core::types::ActorRole;
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use sea_forge_server::config::{CepAuthorityConfig, CepWorldConfig};
use sea_forge_server::identity::{IdentityBinding, IdentityBindings};
use sea_forge_server::ServerConfig;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

#[path = "support/authenticated.rs"]
mod authenticated;

use authenticated::Cell;

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";

/// One policy that admits the #210 escalation, the evidence path and the settlement path.
const POLICY: &str = "version: \"0.1\"\nrules:\n  - name: gated\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n    requires_approval: true\n  - name: approvers\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n  - name: evidence\n    verdict: allow\n    actor_role: service\n    operation_kind: evidence_mutation\n  - name: settle\n    verdict: allow\n    actor_role: service\n    operation_kind: settlement_declaration\n";

const CRITERION_DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const INSTRUMENT_DIGEST: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const MATERIAL_DIGEST: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

fn world_ref() -> String {
    let mut reg = WorldRegistry::new();
    let set = SeaSourceSet {
        entry_uri: "demo.sea".into(),
        files: vec![SourceFile {
            uri: "demo.sea".into(),
            sha256: hex::encode(Sha256::digest(SRC.as_bytes())),
            content: SRC.into(),
        }],
    };
    reg.register_source_set("demo", &set).unwrap().to_string()
}

fn fixture() -> (tempfile::TempDir, ServerConfig) {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("worlds")).unwrap();
    std::fs::write(root.path().join("worlds/demo.sea"), SRC).unwrap();
    std::fs::write(root.path().join("sea-forge-policy.yaml"), POLICY).unwrap();
    let socket = std::env::temp_dir().join(format!(
        "sf-crit-{}-{}.sock",
        std::process::id(),
        root.path().file_name().unwrap().to_string_lossy()
    ));
    let uid = sea_forge_server::identity::current_uid().expect("uid");
    let config = ServerConfig {
        socket_path: socket,
        root: root.path().to_path_buf(),
        identity: IdentityBindings {
            bindings: vec![
                IdentityBinding {
                    uid: Some(uid),
                    sid: None,
                    actor_id: "cognate-service".into(),
                    roles: vec![ActorRole::Service],
                },
                IdentityBinding {
                    uid: None,
                    sid: None,
                    actor_id: "op-alice".into(),
                    roles: vec![ActorRole::Operator],
                },
            ],
        },
        cep_authority: CepAuthorityConfig {
            enabled: true,
            pinned_baseline: Some("demo".into()),
            policy: "sea-forge-policy.yaml".into(),
            worlds: vec![CepWorldConfig {
                name: "demo".into(),
                base: "worlds".into(),
                entry: "demo.sea".into(),
                files: vec!["demo.sea".into()],
                prior_identities: Vec::new(),
            }],
            approval_ttl_hours: 24,
            realitytrace: None,
            settlement: Default::default(),
        },
        ..ServerConfig::default()
    };
    (root, config)
}

fn request(world: &str, op: &str, kind: &str, name: &str) -> Value {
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
        "references": [{"ref_id": "r1", "ref_type": "artifact_id", "target_uri_or_id": name,
            "availability_status": "available", "integrity_status": "verifiable"}],
        "states": [{"state_id": "s1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": {"operation_id": op, "correlation_id": "corr-1",
                "operation_kind": kind, "operation_name": name, "resource_id": name}
        }
    })
}

fn verb(envelope: Value, op: &str) -> Value {
    json!({"verb": "authority_request", "envelope": envelope, "request_id": op,
           "actor": {"actor_id": "cognate-service", "role": "service"}})
}

fn decision(response: &Value) -> &str {
    response["envelope"]["extensions"]["godspeed.authority_decision"]["decision"]
        .as_str()
        .unwrap_or("<none>")
}

fn as_actor(mut verb: Value, actor_id: &str, role: &str) -> Value {
    verb["actor"] = json!({"actor_id": actor_id, "role": role});
    verb
}

/// The admission binding a Workbench request carries (#210): an approved criterion for a Task.
fn admission_binding(op: &str, approval_ref: &str) -> Value {
    json!({
        "version": "cge.admission-binding.v1",
        "workspace": {"owner": "sea-forge", "kind": "workspace", "identity": "workspace:demo", "revision": "rev-1"},
        "task": {"owner": "cognate-workbench", "kind": "task", "identity": "task:config-migrate", "revision": "rev-1"},
        "criterion": {"owner": "cognate-workbench", "kind": "criterion", "identity": "crit:config-parses", "revision": "rev-1"},
        "approval_ref": approval_ref,
        "criterion_digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": CRITERION_DIGEST,
            "source": {"owner": "cognate-workbench", "kind": "approved_criterion_snapshot",
                "identity": "crit:config-parses", "revision": "rev-1"}},
        "instrument_digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": INSTRUMENT_DIGEST,
            "source": {"owner": "cognate-workbench", "kind": "instrument",
                "identity": "instrument:json-check", "revision": "rev-1"}},
        "invocation_id": op,
        "attempt_id": format!("attempt-{op}"),
        "principal": "cognate-service",
        "governing_context": "ctx:mode-governed"
    })
}

fn criterion_digest() -> Value {
    json!({"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": CRITERION_DIGEST,
        "source": {"owner": "cognate-workbench", "kind": "approved_criterion_snapshot",
            "identity": "crit:config-parses", "revision": "rev-1"}})
}

fn instrument_digest() -> Value {
    json!({"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": INSTRUMENT_DIGEST,
        "source": {"owner": "cognate-workbench", "kind": "instrument",
            "identity": "instrument:json-check", "revision": "rev-1"}})
}

fn containment_showing(op: &str) -> Value {
    json!({"owner": "cognate-runtime", "kind": "containment_showing",
        "identity": format!("showing:{op}"), "revision": "rev-1"})
}

/// The evidence chain for a fully linked observation of `op`.
fn evidence_chain(op: &str) -> Value {
    json!({
        "contract": {"owner": "cognate-workbench", "kind": "contract",
            "identity": "contract:config-migrate", "revision": "rev-2"},
        "criterion_digest": criterion_digest(),
        "instrument_digest": instrument_digest(),
        "attempt_id": format!("attempt-{op}"),
        "invocation_id": op,
        "observation": {"owner": "realitytrace", "kind": "observation",
            "identity": format!("obs:{op}"), "revision": "rev-1"},
        "measured_material": {"identity": "material:config.json", "revision": "rev-1",
            "digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": MATERIAL_DIGEST,
                "source": {"owner": "realitytrace", "kind": "measured_material",
                    "identity": "material:config.json", "revision": "rev-1"}}},
        "producer": {"principal": "realitytrace-verifier", "qualified": true},
        "containment_showing": containment_showing(op),
        "verifier": {"owner": "cognate-runtime", "kind": "verifier",
            "identity": "verifier:json-check", "revision": "rev-1"},
        "operation_receipts": [format!("env-authority_decision-{op}")],
        "check": "completed",
        "agrees": true
    })
}

fn evidence_packet(world: &str, op: &str, direction: &str) -> Value {
    json!({
        "envelope_id": format!("env-evidence_packet-{op}"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "evidence_packet",
        "created_at": "2026-12-09T12:05:00Z", "created_by": "cognate-realitytrace-adapter",
        "scope": {"evaluation_context": "godspeed-evidence_packet", "world_ref": world},
        "boundary_record": {"scope": "s", "included_sections": ["evidence"], "excluded_sections": [],
            "known_omissions": ["only RealityTrace evidence"], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": ["prov-e"], "validation_status": "valid",
        "lineage_refs": [format!("env-execution_trace-{op}")],
        "provenance": [{"provenance_id": "prov-e", "source_system_refs": ["realitytrace"],
            "producer_refs": ["cognate-realitytrace-adapter"], "production_method": "evidence_packaging", "created_at": "2026-12-09T12:05:00Z"}],
        "questions": [{"question_id": "q-1", "question_form": "Did the operation reach the declared state?"}],
        "evidence": [{"evidence_id": format!("ev-{op}"), "evidence_type": "test_result", "question_ref": "q-1",
            "target_entity_ref": "concept:runtime_execution", "direction": direction, "reliability": "high"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.evidence_packet", "profile_version": "1.0.0"},
            "godspeed.evidence_packet": {"operation_id": op,
                "authority_decision_ref": format!("env-authority_decision-{op}"),
                "execution_trace_ref": format!("env-execution_trace-{op}"),
                "criterion_digest": CRITERION_DIGEST}
        }
    })
}

/// Escalate one operation and have a different, authorized identity approve it; returns the approval id
/// and the approval-eligible request envelope.
async fn approve_one(cell: &mut Cell, world: &str, op: &str) -> String {
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let operator = authenticated::principal("op-alice", ActorRole::Operator);
    let initial = verb(request(world, op, "action", "run.start"), op);
    let mut requester = cell.connect_for(&service, &initial).await;
    let escalated = requester.call(initial).await;
    assert_eq!(decision(&escalated), "escalate", "{escalated}");
    let approval = escalated["envelope"]["extensions"]["godspeed.authority_decision"]
        ["approval_id"]
        .as_str()
        .expect("approval id")
        .to_string();
    let resolve = as_actor(
        json!({"verb": "authority_approval", "approval_id": approval, "resolution": "approved", "request_id": format!("r-{op}")}),
        "op-alice",
        "operator",
    );
    let resolved = cell.call_for(&operator, resolve).await;
    assert_eq!(resolved["ok"], true, "{resolved}");
    approval
}

/// Admit `op` on the evidence-eligible path: a request carrying the approved criterion binding.
async fn admit_with_criterion(
    cell: &mut Cell,
    world: &str,
    op: &str,
    approval: &str,
    prev_op: &str,
) {
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let mut admitted = request(world, op, "action", "run.start");
    admitted["extensions"]["godspeed.authority_request"]["approval_id"] = json!(approval);
    admitted["extensions"]["godspeed.authority_request"]["admission_binding"] =
        admission_binding(op, approval);
    admitted["lineage_refs"] = json!([format!("env-authority_request-{prev_op}")]);
    let allowed = cell.call_for(&service, verb(admitted, op)).await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    assert_eq!(
        allowed["envelope"]["extensions"]["godspeed.authority_decision"]["criterion_binding"]
            ["criterion_digest"]["sha256"],
        CRITERION_DIGEST
    );
}

async fn submit_evidence(cell: &mut Cell, world: &str, op: &str) {
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let acked = cell
        .call_for(
            &service,
            as_actor(
                json!({"verb": "authority_evidence", "envelope": evidence_packet(world, op, "supports"),
                    "request_id": format!("ev-{op}")}),
                "cognate-service",
                "service",
            ),
        )
        .await;
    assert_eq!(acked["ok"], true, "{acked}");
}

async fn settle(cell: &mut Cell, op: &str, criterion_evidence: Option<Value>) -> Value {
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let mut req = json!({"verb": "authority_settle", "operation_id": op, "request_id": format!("settle-{op}")});
    if let Some(chain) = criterion_evidence {
        req["criterion_evidence"] = chain;
    }
    cell.call_for(&service, as_actor(req, "cognate-service", "service"))
        .await
}

fn criterion_decisions(root: &Path) -> Vec<CriterionDecision> {
    sea_forge_ledger::LedgerStream::open(root, LEDGER_ID, "test")
        .unwrap()
        .read_entries()
        .unwrap()
        .iter()
        .filter(|e| e.record_kind == "criterion_decision")
        .map(|e| serde_json::from_value(e.payload.clone()).unwrap())
        .collect()
}

// --- Accepted decision over the real socket chain --------------------------------

#[tokio::test]
async fn a_fully_linked_observation_writes_an_accepted_criterion_decision() {
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();

    let approval = approve_one(&mut cell, &world, "op-1").await;
    admit_with_criterion(&mut cell, &world, "op-2", &approval, "op-1").await;
    submit_evidence(&mut cell, &world, "op-2").await;

    let settled = settle(&mut cell, "op-2", Some(evidence_chain("op-2"))).await;
    assert_eq!(settled["ok"], true, "{settled}");
    let decision = &settled["criterion_decision"];
    assert_eq!(decision["outcome"], "accepted", "{settled}");
    assert_eq!(decision["attempt_id"], "attempt-op-2");
    assert_eq!(
        decision["operation_receipts"],
        json!(["env-authority_decision-op-2"])
    );
    assert_eq!(decision["observation"]["identity"], "obs:op-2");

    // The decision is a SEPARATE ledger record, linked to the operation and the observation.
    let decisions = criterion_decisions(root.path());
    assert_eq!(decisions.len(), 1, "exactly one logical decision");
    let record = &decisions[0];
    assert_eq!(record.outcome, DecisionOutcome::Accepted);
    assert_eq!(record.attempt_id, "attempt-op-2");
    assert_eq!(
        record.operation_receipts,
        vec!["env-authority_decision-op-2"]
    );
    assert_eq!(record.observation.identity, "obs:op-2");
    assert_eq!(record.criterion.identity, "crit:config-parses");
    assert!(record.matching_showing.is_some());

    // Restart and duplicate delivery preserve ONE logical decision per attempt.
    let replay = settle(&mut cell, "op-2", Some(evidence_chain("op-2"))).await;
    assert_eq!(
        replay["criterion_decision"]["outcome"], "accepted",
        "{replay}"
    );
    assert_eq!(criterion_decisions(root.path()).len(), 1);

    cell.shutdown().await;
}

// --- A broken link yields an unsettled decision, never an acceptance ----------------

#[tokio::test]
async fn a_missing_containment_showing_yields_an_unsettled_decision() {
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();

    let approval = approve_one(&mut cell, &world, "op-a1").await;
    admit_with_criterion(&mut cell, &world, "op-a2", &approval, "op-a1").await;
    submit_evidence(&mut cell, &world, "op-a2").await;

    let mut chain = evidence_chain("op-a2");
    chain["containment_showing"] = Value::Null;
    let settled = settle(&mut cell, "op-a2", Some(chain)).await;
    assert_eq!(settled["ok"], true, "{settled}");
    let decision = &settled["criterion_decision"];
    assert_eq!(decision["outcome"], "inconclusive", "{settled}");
    assert_eq!(decision["reasons"], json!(["missing_containment_showing"]));

    // No accepted decision exists for this attempt; the diagnostic record is kept.
    let decisions = criterion_decisions(root.path());
    assert_eq!(decisions.len(), 1);
    assert_ne!(decisions[0].outcome, DecisionOutcome::Accepted);
    assert_eq!(decisions[0].reasons, vec!["missing_containment_showing"]);

    cell.shutdown().await;
}

#[tokio::test]
async fn a_completed_check_that_disagrees_is_a_qualified_contradiction() {
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();

    let approval = approve_one(&mut cell, &world, "op-b1").await;
    admit_with_criterion(&mut cell, &world, "op-b2", &approval, "op-b1").await;
    submit_evidence(&mut cell, &world, "op-b2").await;

    let mut chain = evidence_chain("op-b2");
    chain["agrees"] = json!(false);
    let settled = settle(&mut cell, "op-b2", Some(chain)).await;
    assert_eq!(
        settled["criterion_decision"]["outcome"], "contradicted",
        "{settled}"
    );
    assert_eq!(
        criterion_decisions(root.path())[0].outcome,
        DecisionOutcome::Contradicted
    );

    cell.shutdown().await;
}

#[tokio::test]
async fn an_execution_failure_is_distinguishable_from_a_contradiction() {
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();

    let approval = approve_one(&mut cell, &world, "op-c1").await;
    admit_with_criterion(&mut cell, &world, "op-c2", &approval, "op-c1").await;
    submit_evidence(&mut cell, &world, "op-c2").await;

    let mut chain = evidence_chain("op-c2");
    chain["check"] = json!("failed");
    let settled = settle(&mut cell, "op-c2", Some(chain)).await;
    assert_eq!(
        settled["criterion_decision"]["outcome"], "failed",
        "{settled}"
    );
    assert_eq!(
        criterion_decisions(root.path())[0].reasons,
        vec!["execution_failure"]
    );

    cell.shutdown().await;
}

#[tokio::test]
async fn an_operation_with_no_admitted_criterion_refuses_rather_than_fabricate_a_decision() {
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();

    // An allowed operation that carries no admission binding: not evidence-eligible.
    let approval = approve_one(&mut cell, &world, "op-plain-1").await;
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let mut plain = request(&world, "op-plain", "action", "run.start");
    plain["extensions"]["godspeed.authority_request"]["approval_id"] = json!(approval);
    plain["lineage_refs"] = json!(["env-authority_request-op-plain-1"]);
    let allowed = cell.call_for(&service, verb(plain, "op-plain")).await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    assert!(
        allowed["envelope"]["extensions"]["godspeed.authority_decision"]
            .get("criterion_binding")
            .is_none(),
        "{allowed}"
    );
    submit_evidence(&mut cell, &world, "op-plain").await;

    let settled = settle(&mut cell, "op-plain", Some(evidence_chain("op-plain"))).await;
    assert_eq!(settled["ok"], true, "{settled}");
    assert_eq!(
        settled["criterion_decision_refused"]["error_class"], "criterion_settlement_refused",
        "{settled}"
    );
    assert_eq!(criterion_decisions(root.path()).len(), 0);

    cell.shutdown().await;
}

// --- #213: the qualified measurement's references, verified through the RealityTrace bridge -------

/// The `observation.recorded` row the current RealityTrace revision writes for a qualified
/// measurement: the exact observation id, the recorded producer standing, and the recorded
/// correlation references.
fn observation_row(op: &str, obs_id: &str, standing: &str) -> Value {
    json!({"ledger_id": "rt-213", "append_ordinal": 1, "record_kind": "observation.recorded",
    "payload": {
        "observations": [{"observation_id": obs_id}],
        "extensions": {"sxr.observation_qualification": {
            "qualified": standing == "verified",
            "claimed_source": "cognate-runtime",
            "producer_standing": standing,
            "limitations": if standing == "verified" { json!([]) } else { json!(["unverified_source_identity"]) },
            "references": {
                "expectation": "question:q1",
                "criterion": "crit:config-parses",
                "run": "run:1",
                "instrument": "instrument:json-check",
                "invocation": op,
                "attempt": format!("attempt-{op}"),
                "showing": "showing:1"
            }
        }}
    }})
}

/// The evidence chain for `op`, with its observation reference pointing at the recorded row.
fn evidence_chain_pointing_at(op: &str, obs_id: &str) -> Value {
    let mut chain = evidence_chain(op);
    chain["observation"]["identity"] = json!(obs_id);
    chain
}

/// Drive an operation to settlement with a RealityTrace source configured and one observation row
/// placed. Returns the fixture root, the live stand-in source (kept alive for the socket), the live
/// cell and the observation id used.
async fn settlement_with_realitytrace(
    op: &str,
    obs_id: &str,
    standing: &str,
) -> (tempfile::TempDir, authenticated::RealityTrace, Cell) {
    settlement_with_realitytrace_row(op, op, obs_id, standing).await
}

/// Like [`settlement_with_realitytrace`], but the placed row records its correlation references for
/// `row_op` while the admitted operation is `admitted_op` — the two may differ.
async fn settlement_with_realitytrace_row(
    admitted_op: &str,
    row_op: &str,
    obs_id: &str,
    standing: &str,
) -> (tempfile::TempDir, authenticated::RealityTrace, Cell) {
    let (root, mut config) = fixture();
    let mut rt = authenticated::RealityTrace::new();
    rt.place_row(observation_row(row_op, obs_id, standing));
    config.cep_authority.realitytrace = Some(rt.config());
    let mut cell = Cell::start(config).await;
    let world = world_ref();
    let approval = approve_one(&mut cell, &world, &format!("{admitted_op}-a")).await;
    admit_with_criterion(
        &mut cell,
        &world,
        admitted_op,
        &approval,
        &format!("{admitted_op}-a"),
    )
    .await;
    submit_evidence(&mut cell, &world, admitted_op).await;
    (root, rt, cell)
}

#[tokio::test]
async fn a_verified_realitytrace_observation_is_correlated_and_accepted() {
    let (root, _rt, mut cell) =
        settlement_with_realitytrace("op-rt", "interaction:abc", "verified").await;
    let settled = settle(
        &mut cell,
        "op-rt",
        Some(evidence_chain_pointing_at("op-rt", "interaction:abc")),
    )
    .await;
    assert_eq!(settled["ok"], true, "{settled}");
    let decision = &settled["criterion_decision"];
    assert_eq!(decision["outcome"], "accepted", "{settled}");
    assert_eq!(decision["observation"]["identity"], "interaction:abc");
    // The separate decision record links the verified observation.
    let decisions = criterion_decisions(root.path());
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].observation.identity, "interaction:abc");

    cell.shutdown().await;
}

#[tokio::test]
async fn a_merely_claimed_realitytrace_producer_standing_refuses_the_decision() {
    // The recorded observation is unqualified: the producer identity was merely claimed.
    let (root, _rt, mut cell) =
        settlement_with_realitytrace("op-rt-unq", "interaction:unq", "unsigned").await;
    let settled = settle(
        &mut cell,
        "op-rt-unq",
        Some(evidence_chain_pointing_at("op-rt-unq", "interaction:unq")),
    )
    .await;
    assert_eq!(settled["ok"], true, "{settled}");
    assert!(
        settled["criterion_decision_refused"]["error"]
            .as_str()
            .is_some_and(|e| e.contains("unqualified")),
        "{settled}"
    );
    assert_eq!(
        criterion_decisions(root.path()).len(),
        0,
        "no decision is written"
    );

    cell.shutdown().await;
}

#[tokio::test]
async fn ip1_settle_registers_artifact_only_on_accepted_disposition() {
    use sea_forge_core::types::{
        ArtifactDescriptor, ArtifactProducer, ArtifactStage, ArtifactType, EvidenceKind,
        EvidenceRecord, ReviewStatus,
    };
    use std::collections::BTreeMap;

    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();
    let service = authenticated::principal("cognate-service", ActorRole::Service);

    let commit_art_ev = |id: &str, ev_id: &str| {
        let desc = ArtifactDescriptor {
            artifact_id: id.into(),
            artifact_type: ArtifactType::SeaModel,
            stage: Some(ArtifactStage::Intellectual),
            producer: ArtifactProducer {
                entity_id: "cognate-service".into(),
                process_id: "settlement".into(),
                run_id: "run_src".into(),
                plan_item_id: "item".into(),
            },
            owner: "cognate-service".into(),
            license: "internal".into(),
            review_status: ReviewStatus::Approved,
            source_refs: vec![],
            content_sha256: "abc123".into(),
            pre_mint_identity: "ifl:hash:legacy".into(),
        };
        let ev = EvidenceRecord {
            version: "0.2".into(),
            evidence_id: ev_id.into(),
            run_id: "run_src".into(),
            kind: EvidenceKind::Artifact,
            uri: "artifacts/model.sea".into(),
            sha256: Some("abc123".into()),
            source_event_id: "evt".into(),
            metadata: BTreeMap::from([("artifact".into(), serde_json::to_value(desc).unwrap())]),
            cell_id: None,
        };
        sea_forge_ledger::LedgerStream::open(root.path(), "artifact-ip", "cognate-service")
            .unwrap()
            .commit_typed(
                "artifact_evidence",
                vec![ev.evidence_id.clone()],
                &ev,
                vec![],
            )
            .unwrap();
    };

    // 1) Plain receipt settlement (no criterion/comparison acceptance) refuses registration (AN-C1 / IP-1).
    commit_art_ev("art_plain_refused", "evi_plain_refused");
    let apr_plain = approve_one(&mut cell, &world, "op-ip1-plain-apr").await;
    admit_with_criterion(
        &mut cell,
        &world,
        "op-ip1-plain",
        &apr_plain,
        "op-ip1-plain-apr",
    )
    .await;
    submit_evidence(&mut cell, &world, "op-ip1-plain").await;
    let plain_res = cell
        .call_for(
            &service,
            as_actor(
                json!({
                    "verb": "authority_settle",
                    "operation_id": "op-ip1-plain",
                    "request_id": "settle-op-ip1-plain",
                    "artifact_registration": {
                        "evidence_id": "evi_plain_refused",
                        "name": "plain.sea",
                        "version": "1",
                        "rights_profile_ref": "rights@1",
                        "case_id": "case_plain",
                        "derived_from": [],
                        "created_at": "now"
                    }
                }),
                "cognate-service",
                "service",
            ),
        )
        .await;
    assert_eq!(plain_res["ok"], true, "{plain_res}");
    assert_eq!(
        plain_res["artifact_registration_refused"]["error_class"],
        "artifact_registration_requires_accepted_disposition",
        "{plain_res}"
    );
    assert!(plain_res.get("artifact_registration").is_none());

    // 2) Accepted criterion disposition registers the artifact with its rights profile (IP-1).
    commit_art_ev("art_settled_ok", "evi_settled_ok");
    let apr_ok = approve_one(&mut cell, &world, "op-ip1-ok-apr").await;
    admit_with_criterion(&mut cell, &world, "op-ip1-ok", &apr_ok, "op-ip1-ok-apr").await;
    submit_evidence(&mut cell, &world, "op-ip1-ok").await;
    let accepted_res = cell
        .call_for(
            &service,
            as_actor(
                json!({
                    "verb": "authority_settle",
                    "operation_id": "op-ip1-ok",
                    "request_id": "settle-op-ip1-ok",
                    "criterion_evidence": evidence_chain("op-ip1-ok"),
                    "artifact_registration": {
                        "evidence_id": "evi_settled_ok",
                        "name": "accepted.sea",
                        "version": "1",
                        "rights_profile_ref": "rights@1",
                        "case_id": "case_accepted",
                        "derived_from": [],
                        "created_at": "now"
                    }
                }),
                "cognate-service",
                "service",
            ),
        )
        .await;
    assert_eq!(accepted_res["ok"], true, "{accepted_res}");
    assert_eq!(
        accepted_res["criterion_decision"]["outcome"], "accepted",
        "{accepted_res}"
    );
    assert_eq!(
        accepted_res["artifact_registration"]["artifact_id"], "art_settled_ok",
        "{accepted_res}"
    );

    let (registrations, _) =
        sea_forge_artifact_ip::load_ledger_records(root.path(), "test").unwrap();
    assert_eq!(registrations.len(), 1);
    assert_eq!(registrations[0].artifact_id, "art_settled_ok");

    cell.shutdown().await;
}

#[tokio::test]
async fn ip1_settle_registers_artifact_only_on_accepted_disposition() {
    use sea_forge_core::types::{
        ArtifactDescriptor, ArtifactProducer, ArtifactStage, ArtifactType, EvidenceKind,
        EvidenceRecord, ReviewStatus,
    };
    use std::collections::BTreeMap;

    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();
    let service = authenticated::principal("cognate-service", ActorRole::Service);

    let commit_art_ev = |id: &str, ev_id: &str| {
        let desc = ArtifactDescriptor {
            artifact_id: id.into(),
            artifact_type: ArtifactType::SeaModel,
            stage: Some(ArtifactStage::Intellectual),
            producer: ArtifactProducer {
                entity_id: "cognate-service".into(),
                process_id: "settlement".into(),
                run_id: "run_src".into(),
                plan_item_id: "item".into(),
            },
            owner: "cognate-service".into(),
            license: "internal".into(),
            review_status: ReviewStatus::Approved,
            source_refs: vec![],
            content_sha256: "abc123".into(),
            pre_mint_identity: "ifl:hash:legacy".into(),
        };
        let ev = EvidenceRecord {
            version: "0.2".into(),
            evidence_id: ev_id.into(),
            run_id: "run_src".into(),
            kind: EvidenceKind::Artifact,
            uri: "artifacts/model.sea".into(),
            sha256: Some("abc123".into()),
            source_event_id: "evt".into(),
            metadata: BTreeMap::from([("artifact".into(), serde_json::to_value(desc).unwrap())]),
            cell_id: None,
        };
        sea_forge_ledger::LedgerStream::open(root.path(), "artifact-ip", "cognate-service")
            .unwrap()
            .commit_typed(
                "artifact_evidence",
                vec![ev.evidence_id.clone()],
                &ev,
                vec![],
            )
            .unwrap();
    };

    // 1) Plain receipt settlement (no criterion/comparison acceptance) refuses registration (AN-C1 / IP-1).
    commit_art_ev("art_plain_refused", "evi_plain_refused");
    let apr_plain = approve_one(&mut cell, &world, "op-ip1-plain-apr").await;
    admit_with_criterion(
        &mut cell,
        &world,
        "op-ip1-plain",
        &apr_plain,
        "op-ip1-plain-apr",
    )
    .await;
    submit_evidence(&mut cell, &world, "op-ip1-plain").await;
    let plain_res = cell
        .call_for(
            &service,
            as_actor(
                json!({
                    "verb": "authority_settle",
                    "operation_id": "op-ip1-plain",
                    "request_id": "settle-op-ip1-plain",
                    "artifact_registration": {
                        "evidence_id": "evi_plain_refused",
                        "name": "plain.sea",
                        "version": "1",
                        "rights_profile_ref": "rights@1",
                        "case_id": "case_plain",
                        "derived_from": [],
                        "created_at": "now"
                    }
                }),
                "cognate-service",
                "service",
            ),
        )
        .await;
    assert_eq!(plain_res["ok"], true, "{plain_res}");
    assert_eq!(
        plain_res["artifact_registration_refused"]["error_class"],
        "artifact_registration_requires_accepted_disposition",
        "{plain_res}"
    );
    assert!(plain_res.get("artifact_registration").is_none());

    // 2) Accepted criterion disposition registers the artifact with its rights profile (IP-1).
    commit_art_ev("art_settled_ok", "evi_settled_ok");
    let apr_ok = approve_one(&mut cell, &world, "op-ip1-ok-apr").await;
    admit_with_criterion(&mut cell, &world, "op-ip1-ok", &apr_ok, "op-ip1-ok-apr").await;
    submit_evidence(&mut cell, &world, "op-ip1-ok").await;
    let accepted_res = cell
        .call_for(
            &service,
            as_actor(
                json!({
                    "verb": "authority_settle",
                    "operation_id": "op-ip1-ok",
                    "request_id": "settle-op-ip1-ok",
                    "criterion_evidence": evidence_chain("op-ip1-ok"),
                    "artifact_registration": {
                        "evidence_id": "evi_settled_ok",
                        "name": "accepted.sea",
                        "version": "1",
                        "rights_profile_ref": "rights@1",
                        "case_id": "case_accepted",
                        "derived_from": [],
                        "created_at": "now"
                    }
                }),
                "cognate-service",
                "service",
            ),
        )
        .await;
    assert_eq!(accepted_res["ok"], true, "{accepted_res}");
    assert_eq!(
        accepted_res["criterion_decision"]["outcome"], "accepted",
        "{accepted_res}"
    );
    assert_eq!(
        accepted_res["artifact_registration"]["artifact_id"], "art_settled_ok",
        "{accepted_res}"
    );

    let (registrations, _) =
        sea_forge_artifact_ip::load_ledger_records(root.path(), "test").unwrap();
    assert_eq!(registrations.len(), 1);
    assert_eq!(registrations[0].artifact_id, "art_settled_ok");

    cell.shutdown().await;
}

#[tokio::test]
async fn an_observation_that_does_not_correlate_refuses_the_decision() {
    // The recorded row names a different invocation: the exact-slot correlation fails.
    let (root, _rt, mut cell) =
        settlement_with_realitytrace("op-rt-cor", "interaction:cor", "verified").await;
    let mut chain = evidence_chain_pointing_at("op-rt-cor", "interaction:cor");
    chain["invocation_id"] = json!("op-somewhere-else");
    let settled = settle(&mut cell, "op-rt-cor", Some(chain)).await;
    assert_eq!(settled["ok"], true, "{settled}");
    assert!(
        settled["criterion_decision_refused"]["error"]
            .as_str()
            .is_some_and(|e| e.contains("correlate")),
        "{settled}"
    );
    assert_eq!(criterion_decisions(root.path()).len(), 0);

    cell.shutdown().await;
}

#[tokio::test]
async fn a_missing_realitytrace_observation_refuses_the_decision() {
    // No row for this observation id: the exact source row cannot be resolved.
    let (root, _rt, mut cell) =
        settlement_with_realitytrace("op-rt-miss", "interaction:present", "verified").await;
    let settled = settle(
        &mut cell,
        "op-rt-miss",
        Some(evidence_chain_pointing_at(
            "op-rt-miss",
            "interaction:absent",
        )),
    )
    .await;
    assert_eq!(settled["ok"], true, "{settled}");
    assert!(
        settled["criterion_decision_refused"]["error"]
            .as_str()
            .is_some_and(|e| e.contains("no RealityTrace ledger holds observation")),
        "{settled}"
    );
    assert_eq!(criterion_decisions(root.path()).len(), 0);

    cell.shutdown().await;
}

#[tokio::test]
async fn an_observation_for_another_operation_refuses_even_when_row_and_chain_agree() {
    // The recorded row and the presented chain agree with each other — both name
    // `op-rt-other-b` — but neither names the admitted operation `op-rt-other-a`.
    // Observation B must not settle operation A: refused, with no decision written
    // (an inconclusive decision under A would block a corrected submission).
    let (root, _rt, mut cell) = settlement_with_realitytrace_row(
        "op-rt-other-a",
        "op-rt-other-b",
        "interaction:other",
        "verified",
    )
    .await;
    let settled = settle(
        &mut cell,
        "op-rt-other-a",
        Some(evidence_chain_pointing_at(
            "op-rt-other-b",
            "interaction:other",
        )),
    )
    .await;
    assert_eq!(settled["ok"], true, "{settled}");
    assert!(
        settled["criterion_decision_refused"]["error"]
            .as_str()
            .is_some_and(|e| e.contains("correlate")),
        "{settled}"
    );
    assert_eq!(
        criterion_decisions(root.path()).len(),
        0,
        "no decision is written"
    );

    cell.shutdown().await;
}

#[tokio::test]
async fn ip1_settle_registers_artifact_only_on_accepted_disposition() {
    use sea_forge_core::types::{
        ArtifactDescriptor, ArtifactProducer, ArtifactStage, ArtifactType, EvidenceKind,
        EvidenceRecord, ReviewStatus,
    };
    use std::collections::BTreeMap;

    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();
    let service = authenticated::principal("cognate-service", ActorRole::Service);

    let commit_art_ev = |id: &str, ev_id: &str| {
        let desc = ArtifactDescriptor {
            artifact_id: id.into(),
            artifact_type: ArtifactType::SeaModel,
            stage: Some(ArtifactStage::Intellectual),
            producer: ArtifactProducer {
                entity_id: "cognate-service".into(),
                process_id: "settlement".into(),
                run_id: "run_src".into(),
                plan_item_id: "item".into(),
            },
            owner: "cognate-service".into(),
            license: "internal".into(),
            review_status: ReviewStatus::Approved,
            source_refs: vec![],
            content_sha256: "abc123".into(),
            pre_mint_identity: "ifl:hash:legacy".into(),
        };
        let ev = EvidenceRecord {
            version: "0.2".into(),
            evidence_id: ev_id.into(),
            run_id: "run_src".into(),
            kind: EvidenceKind::Artifact,
            uri: "artifacts/model.sea".into(),
            sha256: Some("abc123".into()),
            source_event_id: "evt".into(),
            metadata: BTreeMap::from([("artifact".into(), serde_json::to_value(desc).unwrap())]),
            cell_id: None,
        };
        sea_forge_ledger::LedgerStream::open(root.path(), "artifact-ip", "cognate-service")
            .unwrap()
            .commit_typed(
                "artifact_evidence",
                vec![ev.evidence_id.clone()],
                &ev,
                vec![],
            )
            .unwrap();
    };

    // 1) Plain receipt settlement (no criterion/comparison acceptance) refuses registration (AN-C1 / IP-1).
    commit_art_ev("art_plain_refused", "evi_plain_refused");
    let apr_plain = approve_one(&mut cell, &world, "op-ip1-plain-apr").await;
    admit_with_criterion(
        &mut cell,
        &world,
        "op-ip1-plain",
        &apr_plain,
        "op-ip1-plain-apr",
    )
    .await;
    submit_evidence(&mut cell, &world, "op-ip1-plain").await;
    let plain_res = cell
        .call_for(
            &service,
            as_actor(
                json!({
                    "verb": "authority_settle",
                    "operation_id": "op-ip1-plain",
                    "request_id": "settle-op-ip1-plain",
                    "artifact_registration": {
                        "evidence_id": "evi_plain_refused",
                        "name": "plain.sea",
                        "version": "1",
                        "rights_profile_ref": "rights@1",
                        "case_id": "case_plain",
                        "derived_from": [],
                        "created_at": "now"
                    }
                }),
                "cognate-service",
                "service",
            ),
        )
        .await;
    assert_eq!(plain_res["ok"], true, "{plain_res}");
    assert_eq!(
        plain_res["artifact_registration_refused"]["error_class"],
        "artifact_registration_requires_accepted_disposition",
        "{plain_res}"
    );
    assert!(plain_res.get("artifact_registration").is_none());

    // 2) Accepted criterion disposition registers the artifact with its rights profile (IP-1).
    commit_art_ev("art_settled_ok", "evi_settled_ok");
    let apr_ok = approve_one(&mut cell, &world, "op-ip1-ok-apr").await;
    admit_with_criterion(&mut cell, &world, "op-ip1-ok", &apr_ok, "op-ip1-ok-apr").await;
    submit_evidence(&mut cell, &world, "op-ip1-ok").await;
    let accepted_res = cell
        .call_for(
            &service,
            as_actor(
                json!({
                    "verb": "authority_settle",
                    "operation_id": "op-ip1-ok",
                    "request_id": "settle-op-ip1-ok",
                    "criterion_evidence": evidence_chain("op-ip1-ok"),
                    "artifact_registration": {
                        "evidence_id": "evi_settled_ok",
                        "name": "accepted.sea",
                        "version": "1",
                        "rights_profile_ref": "rights@1",
                        "case_id": "case_accepted",
                        "derived_from": [],
                        "created_at": "now"
                    }
                }),
                "cognate-service",
                "service",
            ),
        )
        .await;
    assert_eq!(accepted_res["ok"], true, "{accepted_res}");
    assert_eq!(
        accepted_res["criterion_decision"]["outcome"], "accepted",
        "{accepted_res}"
    );
    assert_eq!(
        accepted_res["artifact_registration"]["artifact_id"], "art_settled_ok",
        "{accepted_res}"
    );

    let (registrations, _) =
        sea_forge_artifact_ip::load_ledger_records(root.path(), "test").unwrap();
    assert_eq!(registrations.len(), 1);
    assert_eq!(registrations[0].artifact_id, "art_settled_ok");

    cell.shutdown().await;
}
