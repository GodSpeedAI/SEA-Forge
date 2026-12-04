#![cfg(unix)]
//! Cell Security Profiles & Hardened `server.sock` Mediation (T2 / #138).
//!
//! Verifies over real Unix-socket servers (`sea-forge-server`):
//! 1. Hardened Gateway Cell:
//!    - Publishes `server.sock` with mode `0o660`, group `socket_gid`, and zero world bits,
//!      defaulting `authority_profile` to `hardened` when `socket_gid`/gateway bindings are active.
//!    - Refuses any excluded UID (both unbound Workbench UIDs and non-gateway direct UIDs)
//!      attempting direct authority/settlement calls or forging `on_behalf_of` human approvals,
//!      leaving ledgers untouched (`no_side_effect: true`).
//!    - Mediates Horizon (`cognate-service`) `on_behalf_of` calls cleanly and preserves the
//!      12-key minimal receipt on `authority_settle_receipt` (including with `require_hardened: true`).
//! 2. Rootless Single-User Dev Cell:
//!    - Opt-in `authority_profile: rootless_dev` tags authority and settlement outputs
//!      (`authority_request`, `authority_evidence`, `authority_settle`, `authority_settle_receipt`)
//!      with `authority_profile: "rootless_dev"`.
//!    - Refuses calls carrying `require_hardened: true` with `authority_profile_refused` and
//!      `no_side_effect: true` before mutating the authority ledger.

use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use sea_forge_server::{identity, run, ServerConfig};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";
const POLICY: &str = "\
version: \"0.1\"
rules:
  - name: allow-actions
    verdict: allow
    actor_role: service
    operation_kind: cognate_action
  - name: approve-escalations
    verdict: allow
    actor_role: operator
    operation_kind: approval_resolution
  - name: allow-evidence
    verdict: allow
    actor_role: service
    operation_kind: evidence_mutation
  - name: allow-settlement
    verdict: allow
    actor_role: service
    operation_kind: settlement_declaration
";

fn test_uid() -> u32 {
    identity::current_uid().expect("invoking uid must be readable")
}

fn test_gid(dir: &Path) -> u32 {
    std::fs::metadata(dir).expect("dir metadata").gid()
}

fn excluded_uid() -> u32 {
    let uid = test_uid();
    if uid == 4242 {
        4243
    } else {
        4242
    }
}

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

fn cep_request(world: &str, op: &str) -> Value {
    json!({
        "envelope_id": format!("env-authority_request-{op}"),
        "cep_version": "1.0.0",
        "envelope_version": "1.0",
        "envelope_kind": "authority_request",
        "created_at": "2026-10-04T12:00:00Z",
        "created_by": "cognate",
        "scope": {"evaluation_context": "cognate-authority_request", "world_ref": world},
        "boundary_record": {
            "scope": "s",
            "included_sections": ["authority"],
            "excluded_sections": [],
            "known_omissions": ["payload not carried"],
            "unknowns": [],
            "redactions": [],
            "compression_notes": [],
            "out_of_scope_entities": [],
            "classification": "internal",
            "limitations": []
        },
        "completeness_status": "partial",
        "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}")],
        "validation_status": "valid",
        "lineage_refs": [],
        "provenance": [{
            "provenance_id": format!("prov-{op}"),
            "source_system_refs": ["cognate"],
            "producer_refs": ["cognate"],
            "production_method": "governed_operation",
            "created_at": "2026-10-04T12:00:00Z"
        }],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": "actor:operator"}],
        "transformations": [{"transformation_id": "tr-1", "transformation_type": "capability_invocation"}],
        "references": [{
            "ref_id": "r1",
            "ref_type": "artifact_id",
            "target_uri_or_id": "run.start",
            "availability_status": "available",
            "integrity_status": "verifiable"
        }],
        "states": [{"state_id": "s1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": {
                "operation_id": op,
                "correlation_id": "corr-1",
                "operation_kind": "action",
                "operation_name": "run.start",
                "resource_id": "run.start"
            }
        }
    })
}

fn cep_evidence(world: &str, op: &str) -> Value {
    json!({
        "envelope_id": format!("env-evidence_packet-{op}"),
        "cep_version": "1.0.0",
        "envelope_version": "1.0",
        "envelope_kind": "evidence_packet",
        "created_at": "2026-10-04T12:05:00Z",
        "created_by": "cognate-realitytrace-adapter",
        "scope": {"evaluation_context": "godspeed-evidence_packet", "world_ref": world},
        "boundary_record": {
            "scope": "s",
            "included_sections": ["evidence"],
            "excluded_sections": [],
            "known_omissions": ["only RealityTrace evidence"],
            "unknowns": [],
            "redactions": [],
            "compression_notes": [],
            "out_of_scope_entities": [],
            "classification": "internal",
            "limitations": []
        },
        "completeness_status": "partial",
        "omission_status": "marked",
        "provenance_refs": ["prov-e"],
        "validation_status": "valid",
        "lineage_refs": [format!("env-execution_trace-{op}")],
        "provenance": [{
            "provenance_id": "prov-e",
            "source_system_refs": ["realitytrace"],
            "producer_refs": ["cognate-realitytrace-adapter"],
            "production_method": "evidence_packaging",
            "created_at": "2026-10-04T12:05:00Z"
        }],
        "questions": [{"question_id": "q-1", "question_form": "Did the operation reach the declared state?"}],
        "evidence": [{
            "evidence_id": format!("ev-{op}"),
            "evidence_type": "test_result",
            "question_ref": "q-1",
            "target_entity_ref": "concept:runtime_execution",
            "direction": "supports",
            "reliability": "high"
        }],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.evidence_packet", "profile_version": "1.0.0"},
            "godspeed.evidence_packet": {
                "operation_id": op,
                "authority_decision_ref": format!("env-authority_decision-{op}"),
                "execution_trace_ref": format!("env-execution_trace-{op}")
            }
        }
    })
}

fn setup_cell_dir(server_yaml: &str) -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("worlds")).unwrap();
    std::fs::write(root.path().join("worlds/demo.sea"), SRC).unwrap();
    std::fs::write(root.path().join("sea-forge-policy.yaml"), POLICY).unwrap();
    std::fs::write(root.path().join("server.yaml"), server_yaml).unwrap();
    let socket = std::env::temp_dir().join(format!(
        "sf-t2-{}-{}.sock",
        std::process::id(),
        root.path().file_name().unwrap().to_string_lossy()
    ));
    (root, socket)
}

async fn boot_yaml(server_yaml: &str) -> (tempfile::TempDir, PathBuf) {
    let (root, socket) = setup_cell_dir(server_yaml);
    let mut config = ServerConfig::load(&root.path().join("server.yaml")).unwrap();
    config.root = root.path().to_path_buf();
    config.socket_path = socket.clone();
    tokio::spawn(async move {
        let _ = run(config).await;
    });
    for _ in 0..500 {
        if socket.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(socket.exists(), "server socket must be published");
    (root, socket)
}

async fn call(socket: &Path, request: Value) -> Value {
    let stream = UnixStream::connect(socket).await.unwrap();
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);
    writer
        .write_all(format!("{request}\n").as_bytes())
        .await
        .unwrap();
    writer.flush().await.unwrap();
    let mut line = String::new();
    let n = tokio::time::timeout(Duration::from_secs(15), reader.read_line(&mut line))
        .await
        .expect("server read timed out")
        .unwrap();
    assert!(n > 0, "server closed connection unexpectedly");
    serde_json::from_str(line.trim()).unwrap()
}

fn authority_ledger_len(root: &Path) -> usize {
    let entries = root.join("ledgers/cognate-authority/entries.jsonl");
    std::fs::read_to_string(entries)
        .map(|s| s.lines().count())
        .unwrap_or(0)
}

#[tokio::test]
async fn hardened_gateway_cell_publishes_0660_socket_and_preserves_hardened_receipt_projection() {
    let uid = test_uid();
    let probe = tempfile::tempdir().unwrap();
    let gid = test_gid(probe.path());
    let yaml = serde_json::to_string_pretty(&json!({
        "socket_gid": gid,
        "identity": {
            "bindings": [
                {"uid": uid, "actor_id": "cognate-service", "roles": ["service"]},
                {"actor_id": "operator", "roles": ["operator"]},
            ]
        },
        "gateway": {
            "uid": uid,
            "actor": "cognate-service",
            "delegable_actors": ["operator"]
        },
        "cep_authority": {
            "enabled": true,
            "pinned_baseline": "demo",
            "policy": "sea-forge-policy.yaml",
            "worlds": [{
                "name": "demo",
                "base": "worlds",
                "entry": "demo.sea",
                "files": ["demo.sea"]
            }]
        }
    }))
    .unwrap();
    let (_root, socket) = boot_yaml(&yaml).await;

    let meta = std::fs::metadata(&socket).unwrap();
    assert_eq!(
        meta.permissions().mode() & 0o777,
        0o660,
        "hardened socket with socket_gid must be 0o660 (owner + godspeed-sock only, zero world access)"
    );
    assert_eq!(meta.gid(), gid);

    let world = world_ref();
    let req = call(
        &socket,
        json!({
            "verb": "authority_request",
            "envelope": cep_request(&world, "op-hardened-1"),
            "request_id": "req-hardened-1",
            "require_hardened": true,
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(req["ok"], true, "{req}");
    assert_eq!(req["authority_profile"], "hardened", "{req}");

    let ev = call(
        &socket,
        json!({
            "verb": "authority_evidence",
            "envelope": cep_evidence(&world, "op-hardened-1"),
            "request_id": "ev-hardened-1",
            "require_hardened": true,
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(ev["ok"], true, "{ev}");
    assert_eq!(ev["authority_profile"], "hardened", "{ev}");

    let rc = call(
        &socket,
        json!({
            "verb": "authority_settle_receipt",
            "operation_id": "op-hardened-1",
            "request_id": "rc-hardened-1",
            "require_hardened": true,
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(rc["ok"], true, "{rc}");
    let receipt_obj = rc["receipt"].as_object().unwrap();
    assert_eq!(
        receipt_obj.len(),
        12,
        "hardened receipt preserves exact 12-key minimal projection for receipt-relay: {rc}"
    );
    assert!(!receipt_obj.contains_key("authority_profile"));
}

#[tokio::test]
async fn hardened_gateway_cell_rejects_excluded_workbench_uid_and_forged_on_behalf_of() {
    let gw_uid = excluded_uid();
    let probe = tempfile::tempdir().unwrap();
    let gid = test_gid(probe.path());
    // Horizon (`cognate-service`) sits at `gw_uid`; the test client's UID (representing
    // Workbench's excluded User UID) is NOT bound in `identity.bindings` or `gateway.uid`.
    let yaml = serde_json::to_string_pretty(&json!({
        "authority_profile": "hardened",
        "socket_gid": gid,
        "identity": {
            "bindings": [
                {"uid": gw_uid, "actor_id": "cognate-service", "roles": ["service"]},
                {"actor_id": "operator", "roles": ["operator"]},
            ]
        },
        "gateway": {
            "uid": gw_uid,
            "actor": "cognate-service",
            "delegable_actors": ["operator"]
        },
        "cep_authority": {
            "enabled": true,
            "pinned_baseline": "demo",
            "policy": "sea-forge-policy.yaml",
            "worlds": [{
                "name": "demo",
                "base": "worlds",
                "entry": "demo.sea",
                "files": ["demo.sea"]
            }]
        }
    }))
    .unwrap();
    let (root, socket) = boot_yaml(&yaml).await;
    let world = world_ref();
    let before = authority_ledger_len(root.path());

    // Excluded UID impersonating `cognate-service` directly is refused by SO_PEERCRED.
    let direct_spoof = call(
        &socket,
        json!({
            "verb": "authority_request",
            "envelope": cep_request(&world, "op-spoof-direct"),
            "request_id": "req-spoof-direct",
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(
        direct_spoof["error_class"], "identity_not_bound",
        "{direct_spoof}"
    );
    assert_eq!(direct_spoof["no_side_effect"], true, "{direct_spoof}");

    // Excluded UID forging `on_behalf_of` for human `operator` on authority/approval/settlement is refused.
    for forged in [
        json!({
            "verb": "authority_request",
            "envelope": cep_request(&world, "op-forged-obo"),
            "request_id": "req-forged-obo",
            "actor": {"actor_id": "cognate-service", "role": "service"},
            "on_behalf_of": {"actor_id": "operator", "role": "operator"}
        }),
        json!({
            "verb": "authority_approval",
            "approval_id": "apr-forged",
            "resolution": "approved",
            "request_id": "apr-forged-1",
            "actor": {"actor_id": "cognate-service", "role": "service"},
            "on_behalf_of": {"actor_id": "operator", "role": "operator"}
        }),
        json!({
            "verb": "authority_settle_receipt",
            "operation_id": "op-forged-settle",
            "request_id": "rc-forged-1",
            "actor": {"actor_id": "cognate-service", "role": "service"},
            "on_behalf_of": {"actor_id": "operator", "role": "operator"}
        }),
    ] {
        let res = call(&socket, forged).await;
        assert_eq!(res["error_class"], "identity_delegation_refused", "{res}");
        assert_eq!(res["no_side_effect"], true, "{res}");
    }

    assert_eq!(authority_ledger_len(root.path()), before);
    assert!(!root.path().join("ledgers/delegation-audit").exists());

    // Even when a non-gateway UID is legitimately bound (e.g. a local agent principal),
    // forging `on_behalf_of` human approvals is refused by SO_PEERCRED.
    let agent_uid = test_uid();
    let agent_bound_yaml = serde_json::to_string_pretty(&json!({
        "authority_profile": "hardened",
        "socket_gid": gid,
        "identity": {
            "bindings": [
                {"uid": gw_uid, "actor_id": "cognate-service", "roles": ["service"]},
                {"uid": agent_uid, "actor_id": "workbench-agent", "roles": ["service"]},
                {"actor_id": "operator", "roles": ["operator"]},
            ]
        },
        "gateway": {
            "uid": gw_uid,
            "actor": "cognate-service",
            "delegable_actors": ["operator"]
        },
        "cep_authority": {
            "enabled": true,
            "pinned_baseline": "demo",
            "policy": "sea-forge-policy.yaml",
            "worlds": [{
                "name": "demo",
                "base": "worlds",
                "entry": "demo.sea",
                "files": ["demo.sea"]
            }]
        }
    }))
    .unwrap();
    let (agent_root, agent_socket) = boot_yaml(&agent_bound_yaml).await;
    let agent_before = authority_ledger_len(agent_root.path());
    let agent_forged = call(
        &agent_socket,
        json!({
            "verb": "authority_approval",
            "approval_id": "apr-agent-forged",
            "resolution": "approved",
            "request_id": "apr-agent-forged-1",
            "actor": {"actor_id": "workbench-agent", "role": "service"},
            "on_behalf_of": {"actor_id": "operator", "role": "operator"}
        }),
    )
    .await;
    assert_eq!(
        agent_forged["error_class"], "identity_delegation_refused",
        "{agent_forged}"
    );
    assert_eq!(agent_forged["no_side_effect"], true, "{agent_forged}");
    assert_eq!(authority_ledger_len(agent_root.path()), agent_before);
}

#[tokio::test]
async fn rootless_dev_cell_tags_outputs_and_refuses_hardened_standing_requests() {
    let uid = test_uid();
    let yaml = serde_json::to_string_pretty(&json!({
        "authority_profile": "rootless_dev",
        "identity": {
            "bindings": [
                {"uid": uid, "actor_id": "cognate-service", "roles": ["service"]},
                {"actor_id": "operator", "roles": ["operator"]},
            ]
        },
        "gateway": {
            "uid": uid,
            "actor": "cognate-service",
            "delegable_actors": ["operator"]
        },
        "cep_authority": {
            "enabled": true,
            "pinned_baseline": "demo",
            "policy": "sea-forge-policy.yaml",
            "worlds": [{
                "name": "demo",
                "base": "worlds",
                "entry": "demo.sea",
                "files": ["demo.sea"]
            }]
        }
    }))
    .unwrap();
    let (root, socket) = boot_yaml(&yaml).await;
    let world = world_ref();

    let req = call(
        &socket,
        json!({
            "verb": "authority_request",
            "envelope": cep_request(&world, "op-dev-1"),
            "request_id": "req-dev-1",
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(req["ok"], true, "{req}");
    assert_eq!(req["authority_profile"], "rootless_dev", "{req}");

    let ev = call(
        &socket,
        json!({
            "verb": "authority_evidence",
            "envelope": cep_evidence(&world, "op-dev-1"),
            "request_id": "ev-dev-1",
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(ev["ok"], true, "{ev}");
    assert_eq!(ev["authority_profile"], "rootless_dev", "{ev}");

    let rc = call(
        &socket,
        json!({
            "verb": "authority_settle_receipt",
            "operation_id": "op-dev-1",
            "request_id": "rc-dev-1",
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(rc["ok"], true, "{rc}");
    assert_eq!(
        rc["receipt"]["authority_profile"], "rootless_dev",
        "rootless_dev receipt must be explicitly tagged: {rc}"
    );

    // Second operation settled with `authority_settle` also carries `authority_profile: rootless_dev`.
    let req2 = call(
        &socket,
        json!({
            "verb": "authority_request",
            "envelope": cep_request(&world, "op-dev-2"),
            "request_id": "req-dev-2",
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(req2["ok"], true, "{req2}");
    let ev2 = call(
        &socket,
        json!({
            "verb": "authority_evidence",
            "envelope": cep_evidence(&world, "op-dev-2"),
            "request_id": "ev-dev-2",
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(ev2["ok"], true, "{ev2}");
    let settled = call(
        &socket,
        json!({
            "verb": "authority_settle",
            "operation_id": "op-dev-2",
            "request_id": "set-dev-2",
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    )
    .await;
    assert_eq!(settled["ok"], true, "{settled}");
    assert_eq!(settled["authority_profile"], "rootless_dev", "{settled}");

    // Hardened/team standing requests against a rootless_dev cell are refused before mutating the ledger.
    let before = authority_ledger_len(root.path());
    for hardened_only in [
        json!({
            "verb": "authority_request",
            "envelope": cep_request(&world, "op-dev-hardened"),
            "request_id": "req-dev-hardened",
            "require_hardened": true,
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
        json!({
            "verb": "authority_settle",
            "operation_id": "op-dev-2",
            "request_id": "set-dev-hardened",
            "require_hardened": true,
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
        json!({
            "verb": "authority_settle_receipt",
            "operation_id": "op-dev-1",
            "request_id": "rc-dev-hardened",
            "require_hardened": true,
            "actor": {"actor_id": "cognate-service", "role": "service"}
        }),
    ] {
        let refused = call(&socket, hardened_only).await;
        assert_eq!(
            refused["error_class"], "authority_profile_refused",
            "{refused}"
        );
        assert_eq!(refused["authority_profile"], "rootless_dev", "{refused}");
        assert_eq!(refused["no_side_effect"], true, "{refused}");
    }
    assert_eq!(authority_ledger_len(root.path()), before);
}
