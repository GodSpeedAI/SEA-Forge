#![cfg(unix)]
//! #111 over a real Unix socket: the read-only `authority_preview` verb.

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
const POLICY: &str = "version: \"0.1\"\nrules:\n  - name: allow-actions\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n  - name: gate-capabilities\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_capability\n    requires_approval: true\n";

/// Same meaning as `SRC`, different bytes (a comment-only edit): a new world, the same semantic closure.
const EDITED: &str = "// reviewed\n@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";
/// A different model.
const CHANGED: &str =
    "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\nentity \"Pump\" { key id: uuid }\n";

fn world_ref() -> String {
    world_ref_of(SRC)
}

fn world_ref_of(src: &str) -> String {
    let mut reg = WorldRegistry::new();
    let set = SeaSourceSet {
        entry_uri: "demo.sea".into(),
        files: vec![SourceFile {
            uri: "demo.sea".into(),
            sha256: hex::encode(Sha256::digest(src.as_bytes())),
            content: src.into(),
        }],
    };
    reg.register_source_set("demo", &set).unwrap().to_string()
}

fn request(world: &str, op: &str, kind: &str, name: &str) -> Value {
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

async fn boot(enabled: bool) -> (tempfile::TempDir, Cell) {
    boot_with(enabled, POLICY).await
}

fn fixture(enabled: bool, policy: &str) -> (tempfile::TempDir, ServerConfig) {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("worlds")).unwrap();
    std::fs::write(root.path().join("worlds/demo.sea"), SRC).unwrap();
    // Same logical file name in other directories: a world's identity includes its logical URIs.
    for (dir, src) in [("worlds-edited", EDITED), ("worlds-changed", CHANGED)] {
        std::fs::create_dir_all(root.path().join(dir)).unwrap();
        std::fs::write(root.path().join(dir).join("demo.sea"), src).unwrap();
    }
    std::fs::write(root.path().join("sea-forge-policy.yaml"), policy).unwrap();
    let socket = std::env::temp_dir().join(format!(
        "sf-cep-{}-{}.sock",
        std::process::id(),
        root.path().file_name().unwrap().to_string_lossy()
    ));
    let uid = sea_forge_server::identity::current_uid().expect("uid");
    let config = ServerConfig {
        socket_path: socket.clone(),
        root: root.path().to_path_buf(),
        identity: IdentityBindings {
            bindings: vec![
                IdentityBinding {
                    uid: Some(uid),
                    sid: None,
                    actor_id: "cognate-service".into(),
                    roles: vec![ActorRole::Service],
                },
                // Migrated multi-actor controls establish these identities
                // with separate authority-issued private capabilities.
                IdentityBinding {
                    uid: None,
                    sid: None,
                    actor_id: "op-alice".into(),
                    roles: vec![ActorRole::Operator],
                },
            ],
        },
        cep_authority: CepAuthorityConfig {
            enabled,
            pinned_baseline: Some("demo".into()),
            policy: "sea-forge-policy.yaml".into(),
            worlds: vec![
                CepWorldConfig {
                    name: "demo".into(),
                    base: "worlds".into(),
                    entry: "demo.sea".into(),
                    files: vec!["demo.sea".into()],
                    prior_identities: Vec::new(),
                },
                CepWorldConfig {
                    name: "demo".into(),
                    base: "worlds-edited".into(),
                    entry: "demo.sea".into(),
                    files: vec!["demo.sea".into()],
                    prior_identities: Vec::new(),
                },
                CepWorldConfig {
                    name: "demo".into(),
                    base: "worlds-changed".into(),
                    entry: "demo.sea".into(),
                    files: vec!["demo.sea".into()],
                    prior_identities: Vec::new(),
                },
            ],
            approval_ttl_hours: 24,
            realitytrace: None,
            settlement: Default::default(),
        },
        ..ServerConfig::default()
    };
    (root, config)
}

async fn boot_with(enabled: bool, policy: &str) -> (tempfile::TempDir, Cell) {
    let (root, config) = fixture(enabled, policy);
    let cell = Cell::start_public(config).await;
    (root, cell)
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

const DENY_POLICY: &str = "version: \"0.1\"\nrules:\n  - name: allow-actions\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n";

fn preview_verb(envelope: Value) -> Value {
    json!({"verb": "authority_preview", "envelope": envelope,
           "actor": {"actor_id": "cognate-service", "role": "service"}})
}

fn outcome(response: &Value) -> &str {
    response["authority_preview"]["outcome"]
        .as_str()
        .unwrap_or("<none>")
}

/// Every path under `dir` with its bytes: any create, delete or write changes it.
fn snapshot(dir: &Path) -> Vec<(String, Option<Vec<u8>>)> {
    fn walk(dir: &Path, out: &mut Vec<String>) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                out.push(e.path().to_string_lossy().into_owned());
                if e.path().is_dir() {
                    walk(&e.path(), out);
                }
            }
        }
    }
    let mut paths = vec![];
    walk(dir, &mut paths);
    let mut all: Vec<_> = paths
        .into_iter()
        // The socket and its trust files live outside the root; nothing here is server-private scratch.
        .map(|p| {
            let bytes = std::fs::read(&p).ok();
            (p, bytes)
        })
        .collect();
    all.sort();
    all
}

#[tokio::test]
async fn an_actor_is_required_exactly_as_for_authority_request() {
    let (_root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let preview = c
        .call(json!({"verb": "authority_preview", "envelope": request(&world_ref(), "op-1", "action", "run.start")}))
        .await;
    let real = c
        .call(json!({"verb": "authority_request", "envelope": request(&world_ref(), "op-1", "action", "run.start"), "request_id": "op-1"}))
        .await;
    assert_eq!(preview["error_class"], "identity_required", "{preview}");
    assert_eq!(preview["error_class"], real["error_class"]);
    assert!(preview.get("authority_preview").is_none());
}

#[tokio::test]
async fn a_disabled_cell_never_previews_an_allow() {
    let (_root, cell) = boot(false).await;
    let mut c = cell.connect().await;
    let response = c
        .call(preview_verb(request(
            &world_ref(),
            "op-1",
            "action",
            "run.start",
        )))
        .await;
    assert_eq!(
        response["error_class"], "cep_authority_disabled",
        "{response}"
    );
    assert!(response.get("authority_preview").is_none());
}

#[tokio::test]
async fn preview_writes_nothing_and_says_it_is_not_a_claim() {
    let (root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    let before = snapshot(root.path());
    let allow = c
        .call(preview_verb(request(
            &world,
            "op-allow",
            "action",
            "run.start",
        )))
        .await;
    assert_eq!(outcome(&allow), "would_allow", "{allow}");
    assert_eq!(allow["authority_preview"]["authority_claim"], false);
    assert_eq!(allow["authority_preview"]["committed"], false);
    assert!(allow.get("envelope").is_none() && allow.get("ledger_entry").is_none());
    let gated = c
        .call(preview_verb(request(
            &world,
            "op-cap",
            "capability",
            "tool.ping",
        )))
        .await;
    assert_eq!(outcome(&gated), "requires_approval", "{gated}");
    assert_eq!(snapshot(root.path()), before, "preview changed the root");
    // Seed a real ledger, then preview again: still byte-identical.
    let real = c
        .call(verb(
            request(&world, "op-seed", "action", "run.start"),
            "op-seed",
        ))
        .await;
    assert_eq!(decision(&real), "allow", "{real}");
    let seeded = snapshot(root.path());
    for op in ["op-1", "op-2", "op-seed"] {
        c.call(preview_verb(request(&world, op, "action", "run.start")))
            .await;
        c.call(preview_verb(request(&world, op, "capability", "tool.ping")))
            .await;
    }
    assert_eq!(snapshot(root.path()), seeded, "preview changed the ledger");
}

#[tokio::test]
async fn preview_agrees_with_the_following_authority_request() {
    let (_root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    for (op, kind, name, preview_outcome, real) in [
        ("op-allow", "action", "run.start", "would_allow", "allow"),
        (
            "op-cap",
            "capability",
            "tool.ping",
            "requires_approval",
            "escalate",
        ),
    ] {
        let env = request(&world, op, kind, name);
        let preview = c.call(preview_verb(env.clone())).await;
        assert_eq!(outcome(&preview), preview_outcome, "{preview}");
        let actual = c.call(verb(env, op)).await;
        assert_eq!(decision(&actual), real, "{actual}");
    }
}

#[tokio::test]
async fn preview_agrees_with_a_denial() {
    let (_root, cell) = boot_with(true, DENY_POLICY).await;
    let mut c = cell.connect().await;
    let env = request(&world_ref(), "op-deny", "capability", "tool.ping");
    let preview = c.call(preview_verb(env.clone())).await;
    assert_eq!(outcome(&preview), "would_deny", "{preview}");
    let actual = c.call(verb(env, "op-deny")).await;
    assert_eq!(decision(&actual), "deny", "{actual}");
}

#[tokio::test]
async fn unknown_or_malformed_requests_are_never_would_allow() {
    let (root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let before = snapshot(root.path());
    let ghost = format!("world:demo@sha256:{}", "d".repeat(64));
    let mut malformed = request(&world_ref(), "op-m", "action", "run.start");
    malformed["extensions"]["godspeed.authority_request"]["operation_kind"] = json!("bogus");
    for env in [
        request(&ghost, "op-ghost", "action", "run.start"),
        malformed,
        json!({"hello": "world"}),
    ] {
        let response = c.call(preview_verb(env)).await;
        assert_ne!(outcome(&response), "would_allow", "{response}");
        let refused = response.get("error_class").is_some();
        assert!(
            refused || outcome(&response) == "indeterminate",
            "{response}"
        );
        assert_ne!(response["authority_preview"]["authority_claim"], true);
        assert_eq!(snapshot(root.path()), before, "a refused preview wrote");
    }
}

#[tokio::test]
async fn a_preview_response_is_not_accepted_as_authority_input() {
    // No verb takes a preview as input: a preview body offered as an authority_request envelope is
    // refused as malformed, and offered to settle/evidence it is refused, never allowed.
    let (root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let preview = c
        .call(preview_verb(request(
            &world_ref(),
            "op-allow",
            "action",
            "run.start",
        )))
        .await;
    assert_eq!(outcome(&preview), "would_allow");
    // The authority ledger (not request admission, which the real verb legitimately records).
    let authority = root.path().join("ledgers").join("cognate-authority");
    let before = snapshot(&authority);
    let as_request = c.call(verb(preview.clone(), "op-forged")).await;
    assert!(as_request.get("envelope").is_none(), "{as_request}");
    assert!(as_request.get("error").is_some(), "{as_request}");
    let as_settle = c
        .call(
            json!({"verb": "authority_settle", "operation_id": "op-allow",
                     "criterion_evidence": preview.clone(), "comparison_evidence": preview,
                     "request_id": "op-forged-settle",
                     "actor": {"actor_id": "cognate-service", "role": "service"}}),
        )
        .await;
    // A well-formed settle frame: it reaches settlement, which refuses the preview-derived evidence (no allow, no policy).
    assert!(as_settle.get("error").is_some(), "{as_settle}");
    assert_eq!(
        as_settle["error_class"], "cep_evidence_refused",
        "settlement must refuse on its own authority checks, not on frame shape: {as_settle}"
    );
    assert!(as_settle.get("envelope").is_none(), "{as_settle}");
    // Refusal is not enough: the refused calls must also have left storage as they found it.
    // Settlement audits its own refusal as a deny decision, so the ledger may grow; it must never gain
    // an allow or a settlement outcome from a preview body.
    let written = std::fs::read_to_string(authority.join("entries.jsonl")).unwrap_or_default();
    assert!(
        !written.contains("\"verdict\":\"allow\"") && !written.contains("settlement_packet"),
        "a refused call recorded an allow or a settlement: {written}"
    );
    assert!(before.is_empty(), "nothing had been decided before");
}

#[tokio::test]
async fn a_stray_request_id_on_a_preview_binds_nothing() {
    let (root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let before = snapshot(root.path());
    let mut frame = preview_verb(request(&world_ref(), "op-rid", "action", "run.start"));
    frame["request_id"] = json!("rid-1");
    let first = c.call(frame.clone()).await;
    assert_eq!(outcome(&first), "would_allow", "{first}");
    let second = c.call(frame).await;
    assert_eq!(outcome(&second), "would_allow", "{second}");
    assert_eq!(
        snapshot(root.path()),
        before,
        "a preview with a request_id wrote"
    );
}

#[tokio::test]
async fn a_workload_authenticated_preview_is_refused_before_its_grant_is_consumed() {
    let (root, config) = fixture(true, POLICY);
    let mut cell = Cell::start(config).await;
    let actor = authenticated::principal("cognate-service", ActorRole::Service);
    let evidence = root.path().join("ledgers").join("workload-authentication");

    let refused = cell
        .call_for(
            &actor,
            preview_verb(request(&world_ref(), "op-w", "action", "run.start")),
        )
        .await;
    assert_eq!(
        refused["error_class"], "authority_preview_refused_for_workload",
        "{refused}"
    );
    assert!(refused.get("authority_preview").is_none(), "{refused}");
    // The refusal came before the grant: nothing was appended to the workload authentication ledger.
    assert!(!evidence.exists(), "a refused preview consumed a grant");

    // A real call over its own grant still succeeds.
    let real = cell
        .call_for(
            &actor,
            verb(request(&world_ref(), "op-w", "action", "run.start"), "op-w"),
        )
        .await;
    assert_eq!(decision(&real), "allow", "{real}");
    assert!(
        evidence.exists(),
        "the real call is authenticated and audited"
    );
}
