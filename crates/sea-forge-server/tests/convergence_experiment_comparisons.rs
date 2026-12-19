#![cfg(unix)]
//! Convergence ticket #228 — settle an experiment comparison and account per eligible comparison,
//! at the SEA-Forge socket seam (SPEC #201, Q37/Q40).
//!
//! An experiment is a Task whose frozen contract declares a comparison and a fixed decision rule. When
//! the rounds are settled, Workbench presents the frozen declaration, its pinned digest and the linked
//! settled rounds over the same authenticated cell. SEA-Forge evaluates the frozen rule ONCE, writes one
//! authoritative comparison settlement (`cge.comparison-settlement.v1`) with its lineage, exclusions and
//! declared independent unit, and refuses a comparison whose criterion digest is not the one bound at
//! allow. A duplicate delivery returns the same settlement; late evidence cannot write a second one.

use sea_forge_authority::cep::LEDGER_ID;
use sea_forge_authority::evidence_chain::{
    ClaimedDigest, DigestSource, RecordRef, CANONICAL_ENCODING, DIGEST_ALGORITHM,
};
use sea_forge_core::types::ActorRole;
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use sea_forge_server::config::{CepAuthorityConfig, CepWorldConfig};
use sea_forge_server::identity::{IdentityBinding, IdentityBindings};
use sea_forge_server::ServerConfig;
use sea_forge_settlement::experiment_rules::Rule;
use sea_forge_settlement::{
    ComparisonExclusion, ComparisonInputs, ComparisonRequest, ExclusionReason,
    ExperimentDeclaration, EXPERIMENT_DECLARATION_VERSION,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

#[path = "support/authenticated.rs"]
mod authenticated;

use authenticated::Cell;

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";

/// One policy that admits the #210 escalation, the evidence path, the settlement path and the
/// comparison's evidence chain.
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
        "sf-cmp-{}-{}.sock",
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

fn admission_binding(op: &str, approval_ref: &str) -> Value {
    json!({
        "version": "cge.admission-binding.v1",
        "workspace": {"owner": "sea-forge", "kind": "workspace", "identity": "workspace:demo", "revision": "rev-1"},
        "task": {"owner": "cognate-workbench", "kind": "task", "identity": "task:loop-1", "revision": "rev-1"},
        "criterion": {"owner": "cognate-workbench", "kind": "criterion", "identity": "crit:loop-1", "revision": "rev-1"},
        "approval_ref": approval_ref,
        "criterion_digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": CRITERION_DIGEST,
            "source": {"owner": "cognate-workbench", "kind": "approved_criterion_snapshot",
                "identity": "crit:loop-1", "revision": "rev-1"}},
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
            "identity": "crit:loop-1", "revision": "rev-1"}})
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

fn evidence_chain(op: &str) -> Value {
    json!({
        "contract": {"owner": "cognate-workbench", "kind": "contract",
            "identity": "contract:loop-1", "revision": "rev-2"},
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

async fn settle(
    cell: &mut Cell,
    op: &str,
    tag: &str,
    criterion_evidence: Option<Value>,
    comparison_evidence: Option<Value>,
) -> Value {
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let mut req = json!({"verb": "authority_settle", "operation_id": op, "request_id": format!("settle-{op}-{tag}")});
    if let Some(chain) = criterion_evidence {
        req["criterion_evidence"] = chain;
    }
    if let Some(comparison) = comparison_evidence {
        req["comparison_evidence"] = comparison;
    }
    cell.call_for(&service, as_actor(req, "cognate-service", "service"))
        .await
}

fn reference(owner: &str, kind: &str, identity: &str, revision: &str) -> RecordRef {
    RecordRef {
        owner: owner.into(),
        kind: kind.into(),
        identity: identity.into(),
        revision: revision.into(),
        qualification: Default::default(),
    }
}

fn claimed(kind: &str, source_identity: &str, sha256: &str) -> ClaimedDigest {
    ClaimedDigest {
        algorithm: DIGEST_ALGORITHM.into(),
        encoding: CANONICAL_ENCODING.into(),
        sha256: sha256.into(),
        source: Some(DigestSource {
            owner: "cognate-workbench".into(),
            kind: kind.into(),
            identity: source_identity.into(),
            revision: "rev-1".into(),
        }),
    }
}

fn declaration() -> ExperimentDeclaration {
    ExperimentDeclaration {
        version: EXPERIMENT_DECLARATION_VERSION.into(),
        comparison: reference("sea-forge", "comparison", "comparison:loop-1", "rev-1"),
        task: reference("cognate-workbench", "task", "task:loop-1", "rev-1"),
        contract: reference("cognate-workbench", "contract", "contract:loop-1", "rev-1"),
        baseline: "baseline:agent@rev-1".into(),
        intervention: "candidate:agent@rev-2".into(),
        scoring_command: "just score".into(),
        repeats: 3,
        allocation: "interleaved".into(),
        eligibility: "one eligible predeclared comparison per capability unit".into(),
        rule: Rule::FieldsPresent {
            required: vec!["claim_id".into(), "outcome".into()],
        },
        observable_property: "task pass rate".into(),
        comparison_conditions: vec!["same frozen harness".into(), "held-out tasks".into()],
        budget: 120,
        independent_unit: "task-family:config-migrate".into(),
    }
}

fn comparison_request(op: &str, document: Value, criterion_sha256: &str) -> Value {
    let declaration = declaration();
    let declaration_digest = declaration.digest().unwrap();
    let request = ComparisonRequest {
        declaration,
        declaration_digest: claimed(
            "experiment_declaration",
            "comparison:loop-1",
            &declaration_digest,
        ),
        criterion_digest: claimed(
            "approved_criterion_snapshot",
            "crit:loop-1",
            criterion_sha256,
        ),
        inputs: ComparisonInputs::Fields {
            document: Some(document),
        },
        budget_exhausted: false,
        exclusions: vec![ComparisonExclusion {
            opportunity: "t9".into(),
            unit: "task-family:config-migrate".into(),
            reason: ExclusionReason::Refused,
            detail: "authority refused the round".into(),
        }],
        // The comparison links the criterion decision committed for the settled round of `op`.
        lineage: vec![reference(
            "sea-forge",
            "criterion_decision",
            &format!("criterion-decision:crit:loop-1:attempt-{op}"),
            "rev-1",
        )],
        eligible: true,
    };
    serde_json::to_value(request).unwrap()
}

fn comparison_settlements(root: &Path) -> Vec<Value> {
    sea_forge_ledger::LedgerStream::open(root, LEDGER_ID, "test")
        .unwrap()
        .read_entries()
        .unwrap()
        .iter()
        .filter(|e| e.record_kind == "comparison_settlement")
        .cloned()
        .map(|e| e.payload)
        .collect()
}

/// Admit, settle the criterion, then settle the comparison over the same authenticated cell.
async fn admitted_and_observed(cell: &mut Cell, world: &str) -> &'static str {
    let approval = approve_one(cell, world, "op-1").await;
    admit_with_criterion(cell, world, "op-2", &approval, "op-1").await;
    submit_evidence(cell, world, "op-2").await;
    "op-2"
}

// --- Evaluated once over the linked rounds; lineage and unit recorded ------------------

#[tokio::test]
async fn a_comparison_is_evaluated_once_over_its_linked_rounds_through_the_socket() {
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();
    let op = admitted_and_observed(&mut cell, &world).await;

    let evidence = comparison_request(
        op,
        json!({"claim_id": "C1", "outcome": "accepted"}),
        CRITERION_DIGEST,
    );
    let settled = settle(
        &mut cell,
        op,
        "first",
        Some(evidence_chain(op)),
        Some(evidence.clone()),
    )
    .await;
    assert_eq!(settled["ok"], true, "{settled}");
    let settlement = &settled["comparison_settlement"];
    assert_eq!(settlement["outcome"], "supported", "{settled}");
    assert_eq!(settlement["rule"], "fields_present");
    assert_eq!(settlement["independent_unit"], "task-family:config-migrate");
    assert_eq!(settlement["eligible"], true);
    assert_eq!(
        settlement["lineage"][0]["identity"],
        format!("criterion-decision:crit:loop-1:attempt-{op}")
    );
    assert_eq!(settlement["exclusions"][0]["reason"], "refused");

    // Exactly one accounting entry per eligible comparison.
    let written = comparison_settlements(root.path());
    assert_eq!(
        written.len(),
        1,
        "one comparison settlement for one comparison"
    );

    // A duplicate delivery returns the same settlement and writes no second one.
    let again = settle(
        &mut cell,
        op,
        "first",
        Some(evidence_chain(op)),
        Some(evidence),
    )
    .await;
    assert_eq!(again["ok"], true, "{again}");
    assert_eq!(
        again["comparison_settlement"]["settlement_id"],
        settlement["settlement_id"]
    );
    assert_eq!(comparison_settlements(root.path()).len(), 1);
}

#[tokio::test]
async fn a_mismatched_criterion_digest_is_refused_through_the_socket() {
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();
    let op = admitted_and_observed(&mut cell, &world).await;

    let mismatched = "d".repeat(64);
    let evidence = comparison_request(
        op,
        json!({"claim_id": "C1", "outcome": "accepted"}),
        &mismatched,
    );
    let settled = settle(&mut cell, op, "first", None, Some(evidence)).await;
    let refusal = &settled["comparison_settlement_refused"];
    assert_eq!(
        refusal["error_class"], "comparison_settlement_refused",
        "{settled}"
    );
    assert!(
        refusal["error"]
            .as_str()
            .unwrap_or_default()
            .contains("criterion_digest_mismatch"),
        "{settled}"
    );
    assert!(comparison_settlements(root.path()).is_empty());
}

#[tokio::test]
async fn late_evidence_does_not_write_a_second_comparison_settlement() {
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();
    let op = admitted_and_observed(&mut cell, &world).await;

    let first = comparison_request(
        op,
        json!({"claim_id": "C1", "outcome": "accepted"}),
        CRITERION_DIGEST,
    );
    let settled = settle(
        &mut cell,
        op,
        "first",
        Some(evidence_chain(op)),
        Some(first),
    )
    .await;
    assert_eq!(settled["ok"], true, "{settled}");

    // A late observation that changes the comparison is refused, not recorded as a second settlement.
    let late = comparison_request(op, json!({"claim_id": "C1"}), CRITERION_DIGEST);
    let refused = settle(&mut cell, op, "late", None, Some(late)).await;
    assert_eq!(
        refused["comparison_settlement_refused"]["error_class"], "comparison_settlement_refused",
        "{refused}"
    );
    assert_eq!(comparison_settlements(root.path()).len(), 1);
}
