//! M8 CLI cutover tests (IP-2): prove `sea-forge artifact` routes exclusively
//! through `sea-forge-server` SFWP verbs with no direct-ledger CLI fallback and
//! rejects caller-supplied governance fields before any side effects.

use std::fs;
use std::process::Command;

#[test]
fn conformance_m8_cli_rejects_caller_governance_refs_before_side_effects() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    let input_path = temp.path().join("hostile.json");
    fs::write(
        &input_path,
        serde_json::json!({
            "transition_token_id": "tok_hostile",
            "transition_kind": "synthesize",
            "mode": "promote",
            "from_stage": "cognitive",
            "to_stage": "intellectual",
            "source_artifact_ids": ["art_model"],
            "result_artifact_id": "art_model",
            "derived_from": [],
            "input_content_identities": ["sha256:content"],
            "output_content_identity": "sha256:content",
            "parent_transition_token_ids": [],
            "gate_profile_ref": "synthesize@1",
            "gate_profile_hash": "sha256:profile",
            "value_evidence_refs": [],
            "value_evidence": [],
            "rights_profile_ref": null,
            "semantic_refs": [],
            "semantic_model_ref": null,
            "identity_status_before": "pre_mint",
            "identity_status_after": "pre_mint",
            "attestation_ref": null,
            "degraded_controls": [],
            "criteria_ref": "caller-controlled"
        })
        .to_string(),
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_sea-forge"))
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "synthesize",
            input_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        !root.exists(),
        "schema rejection must precede all state effects"
    );
}

#[test]
fn conformance_m8_cli_artifact_commands_require_server_without_direct_fallback() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    fs::create_dir_all(&root).unwrap();

    let reg_path = temp.path().join("register.json");
    fs::write(
        &reg_path,
        serde_json::json!({
            "evidence_id": "evi_missing_server",
            "name": "model.sea",
            "version": "1",
            "rights_profile_ref": "rights@1",
            "case_id": "case_source",
            "derived_from": []
        })
        .to_string(),
    )
    .unwrap();

    let prop_path = temp.path().join("proposal.json");
    fs::write(
        &prop_path,
        serde_json::json!({
            "transition_token_id": "tok_no_server",
            "transition_kind": "synthesize",
            "mode": "promote",
            "from_stage": "cognitive",
            "to_stage": "intellectual",
            "source_artifact_ids": ["art_model"],
            "result_artifact_id": "art_model",
            "derived_from": [],
            "input_content_identities": ["sha256:content"],
            "output_content_identity": "sha256:content",
            "parent_transition_token_ids": [],
            "gate_profile_ref": "synthesize@1",
            "gate_profile_hash": "sha256:profile",
            "value_evidence_refs": [],
            "value_evidence": [],
            "rights_profile_ref": null,
            "semantic_refs": [],
            "semantic_model_ref": null,
            "identity_status_before": "pre_mint",
            "identity_status_after": "pre_mint",
            "attestation_ref": null,
            "degraded_controls": []
        })
        .to_string(),
    )
    .unwrap();

    let bin = env!("CARGO_BIN_EXE_sea-forge");
    let invocations: Vec<Vec<&str>> = vec![
        vec![
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "register",
            reg_path.to_str().unwrap(),
        ],
        vec![
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "synthesize",
            prop_path.to_str().unwrap(),
        ],
        vec!["artifact", "--root", root.to_str().unwrap(), "verify"],
        vec![
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "attest",
            "art_model",
        ],
    ];

    for args in invocations {
        let out = Command::new(bin).args(&args).output().unwrap();
        assert!(
            !out.status.success(),
            "expected refusal without sea-forge-server for {args:?}"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("connect to sea-forge-server"),
            "expected server connection refusal for {args:?}, got: {stderr}"
        );
    }

    assert!(
        !root.join("ledgers").exists(),
        "no direct-ledger write allowed"
    );
    assert!(
        !root.join("cases").exists(),
        "no direct case creation allowed"
    );
}
