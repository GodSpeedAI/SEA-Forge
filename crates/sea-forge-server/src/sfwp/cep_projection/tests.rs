//! Unit tests for the CEP export projector (#231): re-emission and exclusion accounting,
//! synthesized-envelope determinism and scope joins, Q48-at-export exclusion, and the structural
//! profile validator. The socket-level journey lives in `tests/convergence_cep_export.rs`.

use super::*;
use sea_forge_authority::cep::LEDGER_ID;
use serde_json::json;

use sea_forge_ledger::LedgerRow;

const WORLD: &str =
    "world:demo@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const COMMITTED_AT: &str = "2026-12-09T12:00:00Z";

fn entry(
    ordinal: u64,
    record_kind: &str,
    idempotency_key: Option<&str>,
    subject_refs: Vec<String>,
    payload_hash: &str,
    committed_at: &str,
    payload: Value,
) -> LedgerEntry {
    LedgerRow {
        version: "1".into(),
        ledger_id: LEDGER_ID.into(),
        entry_ulid: format!("entry-{ordinal}"),
        record_ulid: format!("entry-{ordinal}"),
        append_ordinal: ordinal,
        record_kind: record_kind.into(),
        idempotency_key: idempotency_key.map(str::to_string),
        subject_refs,
        canonicalization: "jcs-nfc-v1".into(),
        hash_algorithm: "sha256".into(),
        payload_hash: payload_hash.into(),
        payload,
        previous_entry_hash: None,
        entry_hash: format!("sha256:entry-{ordinal}"),
        mmr_leaf_index: ordinal,
        committed_at: committed_at.into(),
        writer_identity_ref: "test".into(),
        authority_refs: vec![],
    }
    .into()
}

fn observation_ref(op: &str) -> Value {
    json!({"owner": "realitytrace", "kind": "observation",
        "identity": format!("obs:{op}"), "revision": "rev-1"})
}

fn record_ref(owner: &str, kind: &str, identity: &str, revision: &str) -> Value {
    json!({"owner": owner, "kind": kind, "identity": identity, "revision": revision})
}

fn digest(sha: &str, source: Value) -> Value {
    json!({"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": sha, "source": source})
}

/// A committed ALLOW decision row for `op`, in the exact shape `allowed_operation` reads.
fn allow_entry(ordinal: u64, op: &str, relies_on: Value) -> LedgerEntry {
    let payload = json!({
        "version": "1.0",
        "decision_id": format!("dec-{op}"),
        "run_id": "run-1",
        "plan_item_id": "item-1",
        "action_id": "act-1",
        "correlation_id": "corr-1",
        "operation": {"kind": "reserved", "resource_type": "x", "resource_id": "y", "parameters": {}},
        "outcome": "allow",
        "verdict": "allow",
        "normalized_disposition": "allow",
        "matched_rule": null,
        "reason_codes": [],
        "reason": "test",
        "policy_refs": [format!("settlement-criteria:{}", "e".repeat(64))],
        "required_next_steps": [],
        "identity_binding": {
            "principal": "cognate-service", "actor_type": "service",
            "binding_resolution": "exact", "identity_binding_source": "test"
        },
        "determinism": {
            "policy_bundle_hash": "h", "action_request_hash": "h", "identity_binding_hash": "h"
        },
        "action_request": {
            "schema_version": "1", "action_id": "act-1", "correlation_id": "corr-1",
            "timestamp_utc": COMMITTED_AT,
            "actor": {},
            "action": {
                "kind": "reserved", "resource_type": "x", "resource_id": op,
                "parameters": {
                    "operation_id": op,
                    "world_ref": WORLD,
                    "admission_binding": {
                        "relies_on": relies_on,
                        "criterion_digest": {"sha256": "a".repeat(64)}
                    }
                }
            },
            "context": {}, "evidence": {}
        },
        "audit_record": {
            "engine": "test", "disposition": "allow", "subject": op, "reason": "test",
            "evidence_refs": [], "recorded_at": COMMITTED_AT
        },
        "decided_at": COMMITTED_AT
    });
    entry(
        ordinal,
        "authority_decision",
        Some(&format!("cep:{op}")),
        vec!["cognate".into(), op.into()],
        &format!("sha256:{}", "1".repeat(64)),
        COMMITTED_AT,
        payload,
    )
}

fn criterion_payload(op: &str, outcome: &str) -> Value {
    json!({
        "version": "cge.criterion-decision.v1",
        "task": record_ref("cognate-workbench", "task", "task:loop-1", "rev-1"),
        "contract": record_ref("cognate-workbench", "contract", "contract:loop-1", "rev-2"),
        "criterion": record_ref("cognate-workbench", "criterion", "crit:loop-1", "rev-1"),
        "instrument_digest": digest(
            &"b".repeat(64),
            record_ref("cognate-workbench", "instrument", "instrument:json-check", "rev-1"),
        ),
        "attempt_id": format!("attempt-{op}"),
        "measured_material": {
            "identity": "material:config.json", "revision": "rev-1",
            "digest": digest(
                &"c".repeat(64),
                record_ref("realitytrace", "measured_material", "material:config.json", "rev-1"),
            )
        },
        "decision_id": format!("criterion-decision:crit:loop-1:attempt-{op}"),
        "outcome": outcome,
        "operation_receipts": [format!("env-authority_decision-{op}")],
        "observation": observation_ref(op),
        "reasons": [if outcome == "accepted" { "criterion satisfied on qualified evidence" } else { "qualified contradiction" }],
        "matching_showing": record_ref("cognate-runtime", "containment_showing", &format!("showing:{op}"), "rev-1"),
        "exclusions": []
    })
}

fn criterion_entry(ordinal: u64, op: &str, outcome: &str) -> LedgerEntry {
    entry(
        ordinal,
        "criterion_decision",
        Some(&format!("cge-criterion-decision:{op}:attempt-{op}")),
        vec!["cognate".into(), op.into()],
        &format!("sha256:{}", "f".repeat(64)),
        "2026-12-09T12:01:00Z",
        criterion_payload(op, outcome),
    )
}

fn packet_payload(op: &str, overall_status: &str, finality: bool) -> Value {
    json!({
        "envelope_id": format!("env-settlement_packet-{op}-abcdef012345"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "settlement_packet",
        "created_at": COMMITTED_AT, "created_by": "sea-forge-authority",
        "scope": {"evaluation_context": "godspeed-settlement_packet", "world_ref": WORLD},
        "boundary_record": {"scope": "s", "included_sections": ["evidence", "questions", "settlements"],
            "excluded_sections": [], "known_omissions": [], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal",
            "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-settle-{op}-abcdef012345")],
        "validation_status": "valid",
        "lineage_refs": [format!("env-evidence_packet-{op}")],
        "provenance": [{"provenance_id": format!("prov-settle-{op}-abcdef012345"),
            "source_system_refs": ["sea-forge"], "producer_refs": ["sea-forge-authority"],
            "production_method": "settlement_evaluation", "created_at": COMMITTED_AT}],
        "questions": [{"question_id": "q-1", "question_form": "Did it settle?"}],
        "evidence": [{"evidence_id": "ev-1", "evidence_type": "test_result", "question_ref": "q-1",
            "target_entity_ref": "concept:x", "direction": "supports", "reliability": "high"}],
        "settlements": [{"settlement_id": format!("set-{op}-abcdef012345"),
            "settlement_status": overall_status, "transformation_ref": format!("tr-{op}"),
            "question_ref": "q-1", "evidence_refs": ["ev-1"], "threshold_basis": "test"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.settlement_packet", "profile_version": "1.0.0"},
            "godspeed.settlement_packet": {
                "operation_id": op,
                "authority_decision_ref": format!("env-authority_decision-{op}"),
                "criteria_sha256": "e".repeat(64),
                "epistemic_status": "supported", "overall_status": overall_status,
                "final": finality, "declared_by": "cognate-service"
            }
        }
    })
}

fn packet_entry(ordinal: u64, op: &str, overall_status: &str, finality: bool) -> LedgerEntry {
    let key = if finality {
        format!("cep-settle-final:{op}")
    } else {
        format!("cep-settle:{op}:abc")
    };
    entry(
        ordinal,
        "settlement_packet",
        Some(&key),
        vec!["cognate".into(), op.into()],
        &format!("sha256:{}", "2".repeat(64)),
        COMMITTED_AT,
        packet_payload(op, overall_status, finality),
    )
}

fn loss_entry(ordinal: u64, evidence: Value, reason: &str) -> LedgerEntry {
    entry(
        ordinal,
        "qualification_loss",
        Some(&format!("cge-qualification-loss:loss-{ordinal}")),
        vec!["test".into()],
        &format!("sha256:{}", "3".repeat(64)),
        "2026-12-09T13:00:00Z",
        json!({
            "version": "cge.qualification-loss.v1",
            "evidence": evidence,
            "state": "invalid",
            "reason": reason
        }),
    )
}

#[test]
fn final_packets_reemit_as_is_and_nonfinal_and_contradicted_are_excluded_with_reasons() {
    let entries = vec![
        allow_entry(1, "op-1", json!([])),
        packet_entry(2, "op-1", "settled", true),
        allow_entry(3, "op-2", json!([])),
        packet_entry(4, "op-2", "unsettled", false),
        criterion_entry(5, "op-2", "contradicted"),
    ];
    let export = project_entries(&Entries::from(entries.clone()));
    assert_eq!(export.summary.exported_settlement_packets, 1, "{export:?}");
    assert_eq!(export.envelopes.len(), 1);
    // Re-emitted as-is (R1): the committed envelope, byte for byte.
    assert_eq!(export.envelopes[0], entries[1].payload);
    let reasons: Vec<(&str, &str)> = export
        .summary
        .excluded
        .iter()
        .map(|e| (e.record_kind.as_str(), e.reason.as_str()))
        .collect();
    assert_eq!(
        reasons,
        vec![
            ("settlement_packet", "receipt_nonfinal_refused"),
            ("criterion_decision", "contradicted_outcome_excluded"),
        ]
    );
    assert!(export.summary.excluded.iter().all(|e| !e.detail.is_empty()));
}

#[test]
fn accepted_criterion_synthesizes_a_deterministic_governed_envelope() {
    let entries = vec![
        allow_entry(1, "op-2", json!([])),
        criterion_entry(2, "op-2", "accepted"),
    ];
    let export = project_entries(&Entries::from(entries.clone()));
    assert_eq!(export.summary.exported_criterion_decisions, 1, "{export:?}");
    assert!(export.summary.excluded.is_empty(), "{export:?}");
    let envelope = &export.envelopes[0];
    // R8: id from the source payload_hash, created_at from the source committed_at — never now().
    assert_eq!(
        envelope["envelope_id"],
        format!("env-settlement_packet-op-2-{}", "f".repeat(12))
    );
    assert_eq!(envelope["created_at"], "2026-12-09T12:01:00Z");
    assert_eq!(envelope["scope"]["world_ref"], WORLD);
    let ext = &envelope["extensions"]["godspeed.settlement_packet"];
    assert_eq!(ext["operation_id"], "op-2");
    assert_eq!(ext["authority_decision_ref"], "env-authority_decision-op-2");
    assert_eq!(ext["source_record_kind"], "criterion_decision");
    assert_eq!(ext["source_entry_ulid"], "entry-2");
    assert_eq!(ext["criteria_sha256"], "e".repeat(64));
    assert!(validate_export_envelope(envelope).is_ok());
    // Deterministic: a second projection is byte-identical.
    let again = project_entries(&Entries::from(entries.clone()));
    assert_eq!(
        serde_json::to_vec(&export.envelopes).unwrap(),
        serde_json::to_vec(&again.envelopes).unwrap()
    );
    assert_eq!(export.summary, again.summary);
}

#[test]
fn accepted_criterion_without_governing_allow_is_excluded_never_fabricated() {
    let entries = vec![criterion_entry(1, "op-9", "accepted")];
    let export = project_entries(&Entries::from(entries.clone()));
    assert!(export.envelopes.is_empty());
    assert_eq!(export.summary.excluded.len(), 1);
    assert_eq!(export.summary.excluded[0].reason, "missing_governing_scope");
    assert!(export.summary.excluded[0].detail.contains("op-9"));
}

#[test]
fn q48_disqualification_at_export_excludes_criterion_and_relying_packet() {
    // The admission relies on obs:op-2; a loss recorded after settlement disqualifies it at export.
    let entries = vec![
        allow_entry(1, "op-2", json!([observation_ref("op-2")])),
        criterion_entry(2, "op-2", "accepted"),
        packet_entry(3, "op-2", "settled", true),
        loss_entry(
            4,
            observation_ref("op-2"),
            "observation withdrawn after settlement",
        ),
    ];
    let export = project_entries(&Entries::from(entries.clone()));
    assert!(export.envelopes.is_empty(), "{export:?}");
    assert_eq!(
        export.summary.excluded_count(),
        2,
        "criterion and packet both excluded, never silently dropped: {export:?}"
    );
    for excluded in &export.summary.excluded {
        assert_eq!(excluded.reason, "disqualified_at_export", "{excluded:?}");
        assert!(
            excluded.detail.contains("entry-4"),
            "loss named: {excluded:?}"
        );
        assert!(
            excluded.detail.contains("obs:op-2"),
            "dependency named: {excluded:?}"
        );
        assert!(
            excluded.detail.contains("invalid"),
            "state carried: {excluded:?}"
        );
    }
}

fn comparison_payload(op: &str, eligible: bool, outcome: &str) -> Value {
    json!({
        "version": "cge.comparison-settlement.v1",
        "comparison": record_ref("sea-forge", "comparison", "comparison:loop-1", "rev-1"),
        "task": record_ref("cognate-workbench", "task", "task:loop-1", "rev-1"),
        "contract": record_ref("cognate-workbench", "contract", "contract:loop-1", "rev-1"),
        "declaration_digest": digest(
            &"d".repeat(64),
            record_ref("sea-forge", "experiment_declaration", "comparison:loop-1", "rev-1"),
        ),
        "criterion_digest": digest(
            &"a".repeat(64),
            record_ref("cognate-workbench", "approved_criterion_snapshot", "crit:loop-1", "rev-1"),
        ),
        "rule": "fields_present",
        "decision": "supported",
        "basis": ["required fields present"],
        "report": [],
        "independent_unit": "task-family:config-migrate",
        "eligible": eligible,
        "outcome": outcome,
        "lineage": [record_ref(
            "sea-forge", "criterion_decision",
            &format!("criterion-decision:crit:loop-1:attempt-{op}"), "rev-1",
        )],
        "exclusions": [{
            "opportunity": "t9", "unit": "task-family:config-migrate",
            "reason": "refused", "detail": "authority refused the round"
        }],
        "unresolved": [],
        "settlement_id": "comparison-settlement:comparison:loop-1"
    })
}

#[test]
fn supported_comparison_synthesizes_and_ineligible_is_excluded() {
    let entries = vec![
        allow_entry(1, "op-2", json!([])),
        criterion_entry(2, "op-2", "accepted"),
        entry(
            3,
            "comparison_settlement",
            Some("cge-comparison-settlement:comparison:loop-1"),
            vec!["sea-forge".into(), "comparison:loop-1".into()],
            &format!("sha256:{}", "9".repeat(64)),
            "2026-12-09T12:02:00Z",
            comparison_payload("op-2", true, "supported"),
        ),
        entry(
            4,
            "comparison_settlement",
            Some("cge-comparison-settlement:comparison:other"),
            vec!["sea-forge".into(), "comparison:other".into()],
            &format!("sha256:{}", "8".repeat(64)),
            "2026-12-09T12:03:00Z",
            {
                let mut payload = comparison_payload("op-2", false, "ineligible");
                payload["settlement_id"] = json!("comparison-settlement:comparison:other");
                payload
            },
        ),
    ];
    let export = project_entries(&Entries::from(entries.clone()));
    assert_eq!(
        export.summary.exported_comparison_settlements, 1,
        "{export:?}"
    );
    assert_eq!(export.summary.exported_criterion_decisions, 1, "{export:?}");
    assert_eq!(export.summary.excluded.len(), 1, "{export:?}");
    assert_eq!(export.summary.excluded[0].reason, "ineligible_comparison");

    let envelope = export
        .envelopes
        .iter()
        .find(|e| {
            e["extensions"]["godspeed.settlement_packet"]["source_record_kind"]
                == "comparison_settlement"
        })
        .expect("comparison envelope");
    assert_eq!(
        envelope["envelope_id"],
        format!("env-settlement_packet-op-2-{}", "9".repeat(12))
    );
    assert_eq!(envelope["created_at"], "2026-12-09T12:02:00Z");
    assert_eq!(
        envelope["extensions"]["godspeed.settlement_packet"]["settlement_id"],
        "comparison-settlement:comparison:loop-1"
    );
    // AC3: the recorded exclusion rides as missing data, and limitations are populated.
    let missing = envelope["settlements"][0]["missing_evidence"]
        .as_array()
        .expect("missing_evidence");
    assert!(missing
        .iter()
        .filter_map(Value::as_str)
        .any(|m| m.contains("authority refused the round")));
    assert!(validate_export_envelope(envelope).is_ok());
}

#[test]
fn validator_rejects_wrong_profile_missing_lineage_and_unpinned_world() {
    let mut envelope = packet_payload("op-1", "settled", true);
    assert!(validate_export_envelope(&envelope).is_ok());

    let mut wrong_profile = envelope.clone();
    wrong_profile["extensions"]["cep.profile"]["profile_id"] = json!("godspeed.evidence_packet");
    let err = validate_export_envelope(&wrong_profile).unwrap_err();
    assert!(err.contains("profile"), "{err}");

    let mut no_lineage = envelope.clone();
    no_lineage["lineage_refs"] = json!([]);
    let err = validate_export_envelope(&no_lineage).unwrap_err();
    assert!(err.contains("lineage"), "{err}");

    let mut unpinned = envelope.clone();
    unpinned["scope"]["world_ref"] = json!("world:demo");
    let err = validate_export_envelope(&unpinned).unwrap_err();
    assert!(err.contains("world_ref"), "{err}");

    envelope["extensions"]["godspeed.settlement_packet"]["final"] = json!(false);
    let err = validate_export_envelope(&envelope).unwrap_err();
    assert!(err.contains("final"), "{err}");
}

#[test]
fn final_packet_missing_evidence_type_is_rejected_as_profile_invalid() {
    // Authority ingress does not require evidence_type and settlement copies the item unchanged;
    // the pinned CEP profile does, so the export must refuse the packet (profile_validation_failed)
    // instead of emitting an envelope a CEP validator rejects.
    let mut payload = packet_payload("op-1", "settled", true);
    payload["evidence"][0]
        .as_object_mut()
        .unwrap()
        .remove("evidence_type");
    let bad = entry(
        2,
        "settlement_packet",
        Some("cep-settle-final:op-1"),
        vec!["cognate".into(), "op-1".into()],
        &format!("sha256:{}", "2".repeat(64)),
        COMMITTED_AT,
        payload,
    );
    let entries = vec![allow_entry(1, "op-1", json!([])), bad];
    let export = project_entries(&Entries::from(entries.clone()));
    assert!(export.envelopes.is_empty(), "{export:?}");
    assert_eq!(export.summary.excluded.len(), 1, "{export:?}");
    assert_eq!(
        export.summary.excluded[0].reason,
        "profile_validation_failed"
    );
    assert!(
        export.summary.excluded[0].detail.contains("evidence_type"),
        "{export:?}"
    );
}

#[test]
fn validator_rejects_items_missing_profile_required_fields() {
    let envelope = packet_payload("op-1", "settled", true);

    let mut no_threshold = envelope.clone();
    no_threshold["settlements"][0]
        .as_object_mut()
        .unwrap()
        .remove("threshold_basis");
    let err = validate_export_envelope(&no_threshold).unwrap_err();
    assert!(err.contains("threshold"), "{err}");

    let mut no_question_form = envelope.clone();
    no_question_form["questions"][0]
        .as_object_mut()
        .unwrap()
        .remove("question_form");
    let err = validate_export_envelope(&no_question_form).unwrap_err();
    assert!(err.contains("question_form"), "{err}");

    let mut no_provenance_id = envelope.clone();
    no_provenance_id["provenance"][0]
        .as_object_mut()
        .unwrap()
        .remove("provenance_id");
    let err = validate_export_envelope(&no_provenance_id).unwrap_err();
    assert!(err.contains("provenance_id"), "{err}");

    let mut no_target = envelope.clone();
    no_target["evidence"][0]
        .as_object_mut()
        .unwrap()
        .remove("target_entity_ref");
    let err = validate_export_envelope(&no_target).unwrap_err();
    assert!(err.contains("target"), "{err}");
}

fn comparison_entry(ordinal: u64, payload: Value) -> LedgerEntry {
    let identity = payload["comparison"]["identity"]
        .as_str()
        .unwrap()
        .to_string();
    entry(
        ordinal,
        "comparison_settlement",
        Some(&format!("cge-comparison-settlement:{identity}")),
        vec!["sea-forge".into(), identity],
        &format!("sha256:{}", "9".repeat(64)),
        "2026-12-09T12:02:00Z",
        payload,
    )
}

#[test]
fn lineage_reference_with_wrong_kind_does_not_attach_scope() {
    // The lineage ref names a real criterion decision id but declares kind
    // comparison_settlement: settlement accepted it by identity, but export must resolve the
    // recorded kind exactly and exclude instead of attaching the criterion decision's scope.
    let mut payload = comparison_payload("op-2", true, "supported");
    payload["lineage"][0]["kind"] = json!("comparison_settlement");
    let entries = vec![
        allow_entry(1, "op-2", json!([])),
        criterion_entry(2, "op-2", "accepted"),
        comparison_entry(3, payload),
    ];
    let export = project_entries(&Entries::from(entries.clone()));
    assert_eq!(export.summary.exported_criterion_decisions, 1, "{export:?}");
    assert_eq!(
        export.summary.exported_comparison_settlements, 0,
        "{export:?}"
    );
    assert_eq!(export.summary.excluded.len(), 1, "{export:?}");
    assert_eq!(export.summary.excluded[0].reason, "missing_governing_scope");
    assert!(
        export.summary.excluded[0]
            .detail
            .contains("comparison_settlement"),
        "{export:?}"
    );
}

/// Comparison A links comparison B, which links op-2's criterion decision. `a_revision` is the
/// revision A's lineage ref declares for B.
fn nested_comparison_entries(a_revision: &str) -> Vec<LedgerEntry> {
    let mut b = comparison_payload("op-2", true, "supported");
    b["comparison"]["identity"] = json!("comparison:b");
    b["declaration_digest"]["source"]["identity"] = json!("comparison:b");
    b["settlement_id"] = json!("comparison-settlement:comparison:b");
    let mut a = comparison_payload("op-2", true, "supported");
    a["comparison"]["identity"] = json!("comparison:a");
    a["declaration_digest"]["source"]["identity"] = json!("comparison:a");
    a["settlement_id"] = json!("comparison-settlement:comparison:a");
    a["lineage"] = json!([{
        "owner": "sea-forge", "kind": "comparison_settlement",
        "identity": "comparison-settlement:comparison:b", "revision": a_revision
    }]);
    vec![
        allow_entry(1, "op-2", json!([])),
        criterion_entry(2, "op-2", "accepted"),
        comparison_entry(3, b),
        comparison_entry(4, a),
    ]
}

#[test]
fn nested_comparison_exports_when_qualified_and_revision_mismatch_excludes() {
    let qualified = project_entries(&Entries::from(nested_comparison_entries("rev-1")));
    assert_eq!(
        qualified.summary.exported_comparison_settlements, 2,
        "{qualified:?}"
    );
    assert!(qualified.summary.excluded.is_empty(), "{qualified:?}");

    // A's lineage ref declares a revision B's stored record does not establish.
    let mismatched = project_entries(&Entries::from(nested_comparison_entries("rev-9")));
    assert_eq!(
        mismatched.summary.exported_comparison_settlements, 1,
        "{mismatched:?}"
    );
    assert_eq!(mismatched.summary.excluded.len(), 1, "{mismatched:?}");
    assert_eq!(
        mismatched.summary.excluded[0].reason,
        "missing_governing_scope"
    );
}

#[test]
fn loss_on_nested_comparison_declaration_source_disqualifies_parent_and_child() {
    let mut entries = nested_comparison_entries("rev-1");
    entries.push(loss_entry(
        5,
        record_ref(
            "sea-forge",
            "experiment_declaration",
            "comparison:b",
            "rev-1",
        ),
        "frozen declaration withdrawn",
    ));
    let export = project_entries(&Entries::from(entries.clone()));
    assert_eq!(export.summary.exported_criterion_decisions, 1, "{export:?}");
    assert_eq!(
        export.summary.exported_comparison_settlements, 0,
        "{export:?}"
    );
    assert_eq!(export.summary.excluded.len(), 2, "{export:?}");
    for excluded in &export.summary.excluded {
        assert_eq!(excluded.reason, "disqualified_at_export", "{excluded:?}");
        assert!(
            excluded.detail.contains("entry-5"),
            "loss named: {excluded:?}"
        );
        assert!(excluded.detail.contains("comparison:b"), "{excluded:?}");
    }
}

#[test]
fn export_on_empty_root_fails_without_creating_ledger_directories() {
    let root = tempfile::tempdir().unwrap();
    let result = export_qualifying_settlements(root.path());
    assert!(
        result.is_err(),
        "an empty root has no verified ledger snapshot"
    );
    assert!(
        !root.path().join("ledgers").exists(),
        "opening for export must not create the ledger or quarantine directories"
    );
}
