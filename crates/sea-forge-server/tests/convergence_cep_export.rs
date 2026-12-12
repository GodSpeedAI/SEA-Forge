#![cfg(unix)]
//! Convergence ticket #231 — export qualifying settlements through existing CEP profiles, at the
//! SEA-Forge socket seam's committed ledger (SPEC #201, Q7/Q42/Q48).
//!
//! The export is a read-only internal projector (`sfwp::cep_projection`) over the committed
//! `cognate-authority` ledger: final settlement packets are re-emitted as-is after
//! `packet_receipt_fields` revalidation, and Accepted criterion decisions + eligible Supported
//! comparisons are synthesized as `godspeed.settlement_packet@1.0.0` envelopes joined to their
//! governing ALLOW. Contradicted decisions and records disqualified at export time (Q48) are
//! excluded with reasons in the projector summary, never silently dropped. Projection is
//! deterministic and leaves source ledgers byte-unchanged.

use sea_forge_authority::cep::LEDGER_ID;
use sea_forge_authority::evidence_chain::{
    ClaimedDigest, DigestSource, LinkQualification, RecordRef, CANONICAL_ENCODING, DIGEST_ALGORITHM,
};
use sea_forge_authority::qualification::{record_qualification_loss, LossState, QualificationLoss};
use sea_forge_core::types::ActorRole;
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use sea_forge_server::config::{CepAuthorityConfig, CepWorldConfig};
use sea_forge_server::identity::{IdentityBinding, IdentityBindings};
use sea_forge_server::sfwp::cep_projection::export_qualifying_settlements;
use sea_forge_server::ServerConfig;
use sea_forge_settlement::experiment_rules::Rule;
use sea_forge_settlement::{
    ComparisonExclusion, ComparisonInputs, ComparisonRequest, ExclusionReason,
    ExperimentDeclaration, EXPERIMENT_DECLARATION_VERSION,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::Write as _;
use std::path::{Path, PathBuf};

#[path = "support/authenticated.rs"]
mod authenticated;

use authenticated::Cell;

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";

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
        "sf-cep-export-{}-{}.sock",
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

/// The evidence chain for a fully linked observation of `op` (agrees unless mutated by the caller).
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
        qualification: LinkQualification::Qualified,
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

/// Settle `op` (admitted under `prev`'s approval) with an accepted criterion and a supported
/// comparison, exactly as the #228 suite drives it. Returns the settle response.
async fn settle_accepted_with_comparison(
    cell: &mut Cell,
    world: &str,
    prev: &str,
    op: &str,
) -> Value {
    let approval = approve_one(cell, world, prev).await;
    admit_with_criterion(cell, world, op, &approval, prev).await;
    submit_evidence(cell, world, op).await;
    let evidence = comparison_request(
        op,
        json!({"claim_id": "C1", "outcome": "accepted"}),
        CRITERION_DIGEST,
    );
    let settled = settle(cell, op, "first", Some(evidence_chain(op)), Some(evidence)).await;
    assert_eq!(settled["ok"], true, "{settled}");
    assert_eq!(
        settled["criterion_decision"]["outcome"], "accepted",
        "{settled}"
    );
    assert_eq!(
        settled["comparison_settlement"]["outcome"], "supported",
        "{settled}"
    );
    settled
}

/// Settle `op` with a qualified contradiction (completed check that disagrees).
async fn settle_contradicted(cell: &mut Cell, world: &str, prev: &str, op: &str) -> Value {
    let approval = approve_one(cell, world, prev).await;
    admit_with_criterion(cell, world, op, &approval, prev).await;
    submit_evidence(cell, world, op).await;
    let mut chain = evidence_chain(op);
    chain["agrees"] = json!(false);
    let settled = settle(cell, op, "contra", Some(chain), None).await;
    assert_eq!(settled["ok"], true, "{settled}");
    assert_eq!(
        settled["criterion_decision"]["outcome"], "contradicted",
        "{settled}"
    );
    settled
}

fn ledger_snapshot(root: &Path) -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(PathBuf, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                let bytes = std::fs::read(&path).unwrap();
                out.push((
                    path.strip_prefix(base).unwrap().to_path_buf(),
                    hex::encode(Sha256::digest(&bytes)),
                ));
            }
        }
    }
    let dir = root.join("ledgers").join(LEDGER_ID);
    let mut out = Vec::new();
    walk(&dir, root, &mut out);
    out.sort();
    out
}

fn ext<'a>(envelope: &'a Value, key: &str) -> &'a Value {
    &envelope["extensions"]["godspeed.settlement_packet"][key]
}

fn synthesized<'a>(envelopes: &'a [Value], source_kind: &str) -> &'a Value {
    envelopes
        .iter()
        .find(|e| ext(e, "source_record_kind").as_str() == Some(source_kind))
        .unwrap_or_else(|| panic!("no synthesized {source_kind} envelope in {envelopes:?}"))
}

#[tokio::test]
async fn qualifying_settlements_export_deterministically_and_disqualified_ones_are_excluded_with_reasons(
) {
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();

    let settled_a = settle_accepted_with_comparison(&mut cell, &world, "op-1", "op-2").await;
    let settled_b = settle_contradicted(&mut cell, &world, "op-b1", "op-b2").await;
    let packet_a = settled_a["envelope"]["envelope_id"]
        .as_str()
        .expect("packet a")
        .to_string();
    let packet_b = settled_b["envelope"]["envelope_id"]
        .as_str()
        .expect("packet b")
        .to_string();
    cell.shutdown().await;

    let before = ledger_snapshot(root.path());
    let export = export_qualifying_settlements(root.path()).unwrap();

    // R1: both final packets re-emitted as-is, the Accepted criterion and the eligible Supported
    // comparison synthesized; the Contradicted criterion excluded with a reason.
    assert_eq!(export.summary.exported_settlement_packets, 2, "{export:?}");
    assert_eq!(export.summary.exported_criterion_decisions, 1, "{export:?}");
    assert_eq!(
        export.summary.exported_comparison_settlements, 1,
        "{export:?}"
    );
    assert_eq!(export.envelopes.len(), 4, "{export:?}");
    let excluded = &export.summary.excluded;
    assert_eq!(excluded.len(), 1, "{excluded:?}");
    assert_eq!(excluded[0].record_kind, "criterion_decision");
    assert_eq!(
        excluded[0].reason, "contradicted_outcome_excluded",
        "{excluded:?}"
    );
    assert!(
        excluded[0].source_ref.contains("attempt-op-b2"),
        "{excluded:?}"
    );

    // Every envelope is the one profile (R2), pinned to the governing world.
    for envelope in &export.envelopes {
        assert_eq!(envelope["envelope_kind"], "settlement_packet");
        assert_eq!(
            envelope["extensions"]["cep.profile"]["profile_id"],
            "godspeed.settlement_packet"
        );
        assert_eq!(
            envelope["extensions"]["cep.profile"]["profile_version"],
            "1.0.0"
        );
        assert_eq!(envelope["scope"]["world_ref"], world, "{envelope}");
    }

    // Re-emitted packets keep their committed envelope ids (zero synthesis).
    let packet_ids: Vec<&str> = export
        .envelopes
        .iter()
        .filter(|e| ext(e, "source_record_kind").is_null())
        .map(|e| e["envelope_id"].as_str().unwrap())
        .collect();
    assert!(packet_ids.contains(&packet_a.as_str()), "{packet_ids:?}");
    assert!(packet_ids.contains(&packet_b.as_str()), "{packet_ids:?}");

    // Synthesized envelopes: deterministic id from the source entry payload_hash, created_at from
    // the source entry committed_at, scope/references joined from the committed ALLOW.
    let entries = sea_forge_ledger::LedgerStream::open(root.path(), LEDGER_ID, "test")
        .unwrap()
        .read_entries()
        .unwrap();
    for (kind, record_kind) in [
        ("criterion_decision", "criterion_decision"),
        ("comparison_settlement", "comparison_settlement"),
    ] {
        let envelope = synthesized(&export.envelopes, kind);
        let source_entry_ulid = ext(envelope, "source_entry_ulid").as_str().unwrap();
        let entry = entries
            .iter()
            .find(|e| e.entry_ulid == source_entry_ulid && e.record_kind == record_kind)
            .unwrap_or_else(|| panic!("source entry for {kind}"));
        assert_eq!(envelope["created_at"], entry.committed_at, "{envelope}");
        let suffix: String = entry
            .payload_hash
            .strip_prefix("sha256:")
            .unwrap_or(&entry.payload_hash)
            .chars()
            .take(12)
            .collect();
        assert_eq!(
            envelope["envelope_id"],
            format!("env-settlement_packet-op-2-{suffix}"),
            "{envelope}"
        );
        assert_eq!(ext(envelope, "operation_id"), "op-2", "{envelope}");
        assert_eq!(
            ext(envelope, "authority_decision_ref"),
            "env-authority_decision-op-2",
            "{envelope}"
        );
        // R4: external references are carried as recorded, stated as a limitation.
        let limitations = envelope["boundary_record"]["limitations"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>();
        assert!(
            limitations
                .iter()
                .any(|l| l.contains("carried as recorded")),
            "{envelope}"
        );
    }

    // The comparison carries its recorded exclusion as missing data (AC3).
    let comparison = synthesized(&export.envelopes, "comparison_settlement");
    let missing = comparison["settlements"][0]["missing_evidence"]
        .as_array()
        .expect("missing_evidence");
    assert!(
        missing
            .iter()
            .filter_map(Value::as_str)
            .any(|m| m.contains("authority refused the round")),
        "{comparison}"
    );

    // Determinism + byte-unchanged ledgers (AC4).
    let again = export_qualifying_settlements(root.path()).unwrap();
    assert_eq!(
        serde_json::to_vec(&export.envelopes).unwrap(),
        serde_json::to_vec(&again.envelopes).unwrap()
    );
    assert_eq!(export.summary, again.summary);
    assert_eq!(
        ledger_snapshot(root.path()),
        before,
        "export must not change the ledger"
    );

    // Q48 at export (R3): disqualifying the observation after settlement downgrades the accepted
    // criterion, its comparison, and the settled packet that relies on it — each excluded with the
    // loss named. The contradicted operation's packet (no qualified reliance) still exports.
    let loss = QualificationLoss::new(
        reference("realitytrace", "observation", "obs:op-2", "rev-1"),
        LossState::Invalid,
        "export test: observation disqualified after settlement",
    );
    let committed = record_qualification_loss(root.path(), "test", &loss).unwrap();

    let after = export_qualifying_settlements(root.path()).unwrap();
    assert_eq!(after.summary.exported_settlement_packets, 1, "{after:?}");
    assert_eq!(after.summary.exported_criterion_decisions, 0, "{after:?}");
    assert_eq!(
        after.summary.exported_comparison_settlements, 0,
        "{after:?}"
    );
    assert_eq!(after.summary.excluded.len(), 4, "{after:?}");
    let disqualified: Vec<_> = after
        .summary
        .excluded
        .iter()
        .filter(|e| e.reason == "disqualified_at_export")
        .collect();
    assert_eq!(disqualified.len(), 3, "{after:?}");
    for exclusion in &disqualified {
        assert!(
            exclusion.detail.contains(committed.entry_ulid()),
            "loss named: {exclusion:?}"
        );
        assert!(
            exclusion.detail.contains("obs:op-2"),
            "dependency named: {exclusion:?}"
        );
        assert!(
            exclusion.detail.contains("disqualified after settlement"),
            "reason carried: {exclusion:?}"
        );
    }
    let remaining_packet = after.envelopes[0]["envelope_id"].as_str().unwrap();
    assert_eq!(remaining_packet, packet_b, "{after:?}");
}

// --- CEP conformance through the CEP repository's own validator (gated on CEP_REPO) --------------

fn cep_repo() -> Option<String> {
    match std::env::var("CEP_REPO") {
        Ok(path) if !path.is_empty() => Some(path),
        _ => {
            let require = std::env::var("REQUIRE_CEP").is_ok_and(|v| {
                let v = v.trim();
                !(v.is_empty() || v == "0" || v.eq_ignore_ascii_case("false"))
            });
            assert!(!require, "REQUIRE_CEP is set but CEP_REPO is not");
            eprintln!("CEP_REPO not set: skipping profile conformance");
            None
        }
    }
}

fn cep_errors(repo: &str, profile: &str, envelope: &Value) -> Vec<String> {
    let script = "import json,sys; from cep.godspeed import validate_profile, verify_semantics; \
                  e=json.load(sys.stdin); p=sys.argv[1]; \
                  print(json.dumps(validate_profile(e,p)+verify_semantics(e,p)))";
    let mut child = std::process::Command::new("uv")
        .args(["run", "--project", repo, "python", "-c", script, profile])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("uv is required when CEP_REPO is set");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(envelope.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "cep validator failed to run");
    serde_json::from_slice(&out.stdout).unwrap()
}

#[tokio::test]
async fn cep_repo_validates_every_exported_envelope() {
    let Some(repo) = cep_repo() else {
        return;
    };
    let (root, config) = fixture();
    let mut cell = Cell::start(config).await;
    let world = world_ref();
    settle_accepted_with_comparison(&mut cell, &world, "op-1", "op-2").await;
    cell.shutdown().await;

    let export = export_qualifying_settlements(root.path()).unwrap();
    assert!(!export.envelopes.is_empty());
    for envelope in &export.envelopes {
        assert_eq!(
            cep_errors(&repo, "settlement_packet", envelope),
            Vec::<String>::new(),
            "envelope {} must validate as godspeed.settlement_packet",
            envelope["envelope_id"]
        );
    }
}
