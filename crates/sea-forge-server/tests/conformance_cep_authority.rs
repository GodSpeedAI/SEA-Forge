#![cfg(unix)]
//! Stage 6 over a real Unix socket: the `authority_request` verb returns CEP
//! `authority_decision` envelopes from the real policy engine, commits them to
//! the cell's append-only ledger, and fails closed.

use sea_forge_core::types::ActorRole;
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use sea_forge_server::config::{CepAuthorityConfig, CepWorldConfig};
use sea_forge_server::identity::{IdentityBinding, IdentityBindings};
use sea_forge_server::ServerConfig;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[path = "support/authenticated.rs"]
mod authenticated;

use authenticated::{Cell, PublicClient};

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";
const POLICY: &str = "version: \"0.1\"\nrules:\n  - name: allow-actions\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n  - name: gate-capabilities\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_capability\n    requires_approval: true\n";

/// Same meaning as `SRC`, different bytes (a comment-only edit): a new world, the same semantic closure.
const EDITED: &str = "// reviewed\n@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";
/// A different model.
const CHANGED: &str =
    "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\nentity \"Pump\" { key id: uuid }\n";
const TRANSITION_POLICY: &str = "version: \"0.1\"\nrules:\n  - name: moves\n    verdict: allow\n    actor_role: service\n    operation_kind: world_transition\n  - name: approvers\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n";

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

#[tokio::test]
async fn an_actor_is_required() {
    let (_root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let req = json!({"verb": "authority_request", "envelope": request(&world_ref(), "op-1", "action", "run.start"), "request_id": "op-1"});
    let response = c.call(req).await;
    assert_eq!(response["error_class"], "identity_required", "{response}");
}

#[tokio::test]
async fn a_disabled_cell_refuses_every_request() {
    let (_root, cell) = boot(false).await;
    let mut c = cell.connect().await;
    let response = c
        .call(verb(
            request(&world_ref(), "op-1", "action", "run.start"),
            "op-1",
        ))
        .await;
    assert_eq!(
        response["error_class"], "cep_authority_disabled",
        "{response}"
    );
}

#[tokio::test]
async fn policy_decides_and_the_decision_is_a_cep_envelope() {
    let (_root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let world = world_ref();

    let allow = c
        .call(verb(
            request(&world, "op-allow", "action", "run.start"),
            "op-allow",
        ))
        .await;
    assert_eq!(decision(&allow), "allow", "{allow}");
    assert_eq!(allow["envelope"]["envelope_kind"], "authority_decision");
    assert_eq!(allow["envelope"]["scope"]["world_ref"], world);
    assert_eq!(
        allow["envelope"]["lineage_refs"],
        json!(["env-authority_request-op-allow"])
    );
    assert!(allow["ledger_entry"]
        .as_str()
        .is_some_and(|s| !s.is_empty()));

    let gated = c
        .call(verb(
            request(&world, "op-cap", "capability", "tool.ping"),
            "op-cap",
        ))
        .await;
    assert_eq!(decision(&gated), "escalate", "{gated}");
}

#[tokio::test]
async fn the_same_operation_id_replays_the_recorded_decision() {
    let (_root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let req = verb(
        request(&world_ref(), "op-replay", "action", "run.start"),
        "op-replay",
    );
    let first = c.call(req.clone()).await;
    let second = c.call(req).await;
    assert_eq!(
        first["ledger_entry"], second["ledger_entry"],
        "{first} / {second}"
    );
    assert_eq!(first["envelope"], second["envelope"]);
}

#[tokio::test]
async fn an_unregistered_world_is_refused() {
    let (_root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let ghost = format!("world:demo@sha256:{}", "d".repeat(64));
    let response = c
        .call(verb(
            request(&ghost, "op-ghost", "action", "run.start"),
            "op-ghost",
        ))
        .await;
    assert_eq!(response["error_class"], "cep_world_refused", "{response}");
    assert!(response.get("envelope").is_none());
}

/// Place a minimal run record so the run view has something to serve. A run
/// directory is readable once it carries a trace event or a settlement; the
/// `plan.json` alone is not consulted by the list projection.
fn seed_run(root: &Path, run_id: &str) {
    let dir = root.join("runs").join(run_id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("plan.json"),
        serde_json::to_vec_pretty(&json!({
            "version": "0.2",
            "plan_id": "plan-1",
            "case_id": "case-1",
            "run_id": run_id,
            "intent_id": "int-1",
            "items": [{
                "plan_item_id": "item-1",
                "name": "Restartable work",
                "settlement_criteria": {"require_exit_zero": true},
            }],
        }))
        .unwrap(),
    )
    .unwrap();
    let started = json!({
        "version": "0.1",
        "event_id": "evt-restart-1",
        "run_id": run_id,
        "plan_item_id": "item-1",
        "kind": "run_started",
        "actor_id": "operator_local",
        "timestamp": "2026-10-04T12:00:01Z",
        "payload": {},
    });
    std::fs::write(dir.join("trace.jsonl"), format!("{started}\n")).unwrap();
}

/// The driver boots one cell that serves the CEP authority route and the run
/// views over the same socket, and a restart on the same root serves the
/// recorded ledger and run records.
#[tokio::test]
async fn a_restarted_cell_serves_the_recorded_ledger_and_run_views() {
    let (root, mut cell) = boot_with(true, POLICY).await;
    let world = world_ref();

    let first = {
        let mut c = cell.connect().await;
        c.call(verb(
            request(&world, "op-restart", "action", "run.start"),
            "op-restart",
        ))
        .await
    };
    assert_eq!(decision(&first), "allow", "{first}");
    let entry = first["ledger_entry"].clone();
    assert!(entry.as_str().is_some_and(|s| !s.is_empty()), "{first}");

    // The same cell serves the run views, not just the authority route.
    seed_run(root.path(), "run-restart");
    let listed = {
        let mut c = cell.connect().await;
        c.call(json!({"verb": "run_list"})).await
    };
    assert_eq!(listed["runs"][0]["run_id"], "run-restart", "{listed}");

    let before = cell.generation();
    cell.restart().await;
    assert_eq!(
        cell.generation(),
        before + 1,
        "the server was actually stopped and started"
    );

    // After the restart the recorded decision replays from the ledger on disk,
    // and the run view is served from the same root.
    let replay = {
        let mut c = cell.connect().await;
        c.call(verb(
            request(&world, "op-restart", "action", "run.start"),
            "op-restart",
        ))
        .await
    };
    assert_eq!(replay["ledger_entry"], entry, "{replay}");
    assert_eq!(replay["envelope"], first["envelope"]);
    let listed_after = {
        let mut c = cell.connect().await;
        c.call(json!({"verb": "run_list"})).await
    };
    assert_eq!(
        listed_after["runs"][0]["run_id"], "run-restart",
        "{listed_after}"
    );
    cell.shutdown().await;
}

#[tokio::test]
async fn editing_a_world_file_never_serves_a_stale_cached_world() {
    let (root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let old = world_ref();
    let first = c
        .call(verb(
            request(&old, "op-before", "action", "run.start"),
            "op-before",
        ))
        .await;
    assert_eq!(decision(&first), "allow", "{first}");

    let edited = format!("// edited\n{SRC}");
    std::fs::write(root.path().join("worlds/demo.sea"), &edited).unwrap();

    // The world the request names no longer exists in this cell...
    let stale = c
        .call(verb(
            request(&old, "op-stale", "action", "run.start"),
            "op-stale",
        ))
        .await;
    assert_eq!(stale["error_class"], "cep_world_refused", "{stale}");
    // ...and the edited file is a new, valid world.
    let fresh = c
        .call(verb(
            request(&world_ref_of(&edited), "op-fresh", "action", "run.start"),
            "op-fresh",
        ))
        .await;
    assert_eq!(decision(&fresh), "allow", "{fresh}");
}

const GATED_POLICY: &str = "version: \"0.1\"\nrules:\n  - name: gated\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n    requires_approval: true\n  - name: approvers\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n";

fn as_actor(mut verb: Value, actor_id: &str, role: &str) -> Value {
    verb["actor"] = json!({"actor_id": actor_id, "role": role});
    verb
}

#[tokio::test]
async fn an_escalation_is_approved_by_someone_else_and_used_once_over_the_socket() {
    let (root, config) = fixture(true, GATED_POLICY);
    let mut cell = authenticated::Cell::start(config).await;
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let operator = authenticated::principal("op-alice", ActorRole::Operator);
    let mut c = cell.connect().await;
    let world = world_ref();

    let initial = verb(request(&world, "op-e1", "action", "run.start"), "op-e1");
    let mut requester = cell.connect_for(&service, &initial).await;
    let escalated = requester.call(initial).await;
    assert_eq!(decision(&escalated), "escalate", "{escalated}");
    let approval = escalated["envelope"]["extensions"]["godspeed.authority_decision"]
        ["approval_id"]
        .as_str()
        .expect("approval id")
        .to_string();

    let listed = c.call(json!({"verb": "authority_approvals"})).await;
    assert_eq!(listed["approvals"][0]["state"], "pending", "{listed}");
    assert_eq!(listed["approvals"][0]["approval_id"], approval);

    let revalidation = |op: &str| {
        let mut r = request(&world, op, "action", "run.start");
        r["extensions"]["godspeed.authority_request"]["approval_id"] = json!(approval);
        r["lineage_refs"] = json!(["env-authority_request-op-e1"]);
        verb(r, op)
    };

    // Not approved yet.
    let early = cell.call_for(&service, revalidation("op-e2")).await;
    assert_eq!(early["error_class"], "cep_approval_refused", "{early}");

    // The requester's own service identity may not resolve it.
    let self_approve = cell
        .call_for(&service, as_actor(
            json!({"verb": "authority_approval", "approval_id": approval, "resolution": "approved", "request_id": "r-self"}),
            "cognate-service",
            "service",
        ))
        .await;
    assert_eq!(
        self_approve["error_class"], "cep_approval_refused",
        "{self_approve}"
    );

    // A different, authorized identity can.
    let resolve = as_actor(
        json!({"verb": "authority_approval", "approval_id": approval, "resolution": "approved", "request_id": "r-ok"}),
        "op-alice",
        "operator",
    );
    let journal_path = root.path().join("ledgers/cognate-authority/entries.jsonl");
    let journal_before = std::fs::read(&journal_path).unwrap();
    let switched = requester.call(resolve.clone()).await;
    assert_eq!(switched["error_class"], "identity_authentication_refused");
    let mut forged = cell.connect().await;
    let impersonated = forged.call(resolve.clone()).await;
    assert_eq!(
        impersonated["error_class"],
        "identity_authentication_refused"
    );
    assert_eq!(std::fs::read(&journal_path).unwrap(), journal_before);
    let pending = c.call(json!({"verb":"authority_approvals"})).await;
    assert_eq!(pending["approvals"][0]["state"], "pending");
    let resolved = cell.call_for(&operator, resolve.clone()).await;
    assert_eq!(resolved["ok"], true, "{resolved}");
    assert_eq!(resolved["resolved_by"], "op-alice");
    let approved_journal = std::fs::read(&journal_path).unwrap();
    // The same resolution request id replays rather than resolving twice.
    assert_eq!(cell.call_for(&operator, resolve).await, resolved);
    assert_eq!(std::fs::read(&journal_path).unwrap(), approved_journal);

    let allowed = cell.call_for(&service, revalidation("op-e3")).await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    assert_eq!(
        allowed["envelope"]["extensions"]["godspeed.authority_decision"]["approval_used"],
        true
    );

    let again = cell.call_for(&service, revalidation("op-e4")).await;
    assert_eq!(again["error_class"], "cep_approval_refused", "{again}");
    assert!(again["error"].as_str().unwrap().contains("used"));
    sea_forge_ledger::LedgerStream::open(root.path(), "cognate-authority", "test-observer")
        .unwrap()
        .verify()
        .unwrap();
    cell.verify_authentication();
    println!(
        "MIGRATED_CEP_APPROVAL {}",
        json!({"resolved_by":resolved["resolved_by"],"same_connection_switch":switched["error_class"],"public_impersonation":impersonated["error_class"],"journal_verified":true,"replay_journal_unchanged":true})
    );
    cell.shutdown().await;
}

const CRITERION_DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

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
        "instrument_digest": {"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "source": {"owner": "cognate-workbench", "kind": "instrument",
                "identity": "instrument:json-check", "revision": "rev-1"}},
        "invocation_id": op,
        "attempt_id": format!("attempt-{op}"),
        "principal": "cognate-service",
        "governing_context": "ctx:mode-governed"
    })
}

#[tokio::test]
async fn an_admitted_request_binds_the_approved_criterion_over_the_socket() {
    let (_root, config) = fixture(true, GATED_POLICY);
    let mut cell = authenticated::Cell::start(config).await;
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let operator = authenticated::principal("op-alice", ActorRole::Operator);
    let world = world_ref();

    // Escalate one consequential operation and have someone else approve it.
    let initial = verb(request(&world, "op-cb-1", "action", "run.start"), "op-cb-1");
    let mut requester = cell.connect_for(&service, &initial).await;
    let escalated = requester.call(initial).await;
    assert_eq!(decision(&escalated), "escalate", "{escalated}");
    let approval = escalated["envelope"]["extensions"]["godspeed.authority_decision"]
        ["approval_id"]
        .as_str()
        .expect("approval id")
        .to_string();
    let resolve = as_actor(
        json!({"verb": "authority_approval", "approval_id": approval, "resolution": "approved", "request_id": "r-cb"}),
        "op-alice",
        "operator",
    );
    let resolved = cell.call_for(&operator, resolve).await;
    assert_eq!(resolved["ok"], true, "{resolved}");

    // An admitted operation carries the binding; the allow records and exposes the criterion digest.
    let mut admitted = request(&world, "op-cb-2", "action", "run.start");
    admitted["extensions"]["godspeed.authority_request"]["approval_id"] = json!(approval);
    admitted["extensions"]["godspeed.authority_request"]["admission_binding"] =
        admission_binding("op-cb-2", &approval);
    admitted["lineage_refs"] = json!(["env-authority_request-op-cb-1"]);
    let allowed = cell.call_for(&service, verb(admitted, "op-cb-2")).await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    let ext = &allowed["envelope"]["extensions"]["godspeed.authority_decision"];
    assert_eq!(
        ext["criterion_binding"]["criterion_digest"]["sha256"], CRITERION_DIGEST,
        "{allowed}"
    );
    assert_eq!(
        ext["criterion_binding"]["task"]["identity"],
        "task:config-migrate"
    );

    // A binding whose approval reference is unknown is refused before any governed effect.
    let mut bad = request(&world, "op-cb-3", "action", "run.start");
    bad["extensions"]["godspeed.authority_request"]["admission_binding"] =
        admission_binding("op-cb-3", "apr-does-not-exist");
    let refused = cell.call_for(&service, verb(bad, "op-cb-3")).await;
    assert_eq!(decision(&refused), "deny", "{refused}");
    assert!(
        refused["envelope"]["extensions"]["godspeed.authority_decision"]
            .get("criterion_binding")
            .is_none(),
        "{refused}"
    );

    cell.verify_authentication();
    cell.shutdown().await;
}

#[tokio::test]
async fn resolution_needs_a_verified_actor_and_a_valid_resolution() {
    let (root, config) = fixture(true, GATED_POLICY);
    let mut cell = authenticated::Cell::start(config).await;
    let operator = authenticated::principal("op-alice", ActorRole::Operator);
    let journal = root.path().join("ledgers/cognate-authority/entries.jsonl");
    assert_eq!(
        std::fs::read(&journal).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    let no_actor_request = json!({"verb": "authority_approval", "approval_id": "apr-x", "resolution": "approved", "request_id": "r1"});
    let no_actor = cell.call_for(&operator, no_actor_request.clone()).await;
    assert_eq!(no_actor["error_class"], "identity_required", "{no_actor}");
    let mut public = cell.connect().await;
    let unauthenticated = public.call(no_actor_request).await;
    assert_eq!(
        unauthenticated["error_class"],
        "identity_authentication_refused"
    );
    let bad_request = as_actor(
        json!({"verb": "authority_approval", "approval_id": "apr-x", "resolution": "maybe", "request_id": "r2"}),
        "op-alice",
        "operator",
    );
    let forged = public.call(bad_request.clone()).await;
    assert_eq!(forged["error_class"], "identity_authentication_refused");
    assert_eq!(
        std::fs::read(&journal).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    let bad = cell.call_for(&operator, bad_request).await;
    assert_eq!(bad["error_class"], "cep_request_invalid", "{bad}");
    cell.verify_authentication();
    cell.shutdown().await;
}

const EVIDENCE_POLICY: &str = "version: \"0.1\"\nrules:\n  - name: a\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n  - name: e\n    verdict: allow\n    actor_role: service\n    operation_kind: evidence_mutation\n  - name: s\n    verdict: allow\n    actor_role: service\n    operation_kind: settlement_declaration\n";

fn evidence_packet(world: &str, op: &str, direction: &str) -> Value {
    json!({
        "envelope_id": format!("env-evidence_packet-{op}"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "evidence_packet",
        "created_at": "2026-10-04T12:05:00Z", "created_by": "cognate-realitytrace-adapter",
        "scope": {"evaluation_context": "godspeed-evidence_packet", "world_ref": world},
        "boundary_record": {"scope": "s", "included_sections": ["evidence"], "excluded_sections": [],
            "known_omissions": ["only RealityTrace evidence"], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": ["prov-e"], "validation_status": "valid",
        "lineage_refs": [format!("env-execution_trace-{op}")],
        "provenance": [{"provenance_id": "prov-e", "source_system_refs": ["realitytrace"],
            "producer_refs": ["cognate-realitytrace-adapter"], "production_method": "evidence_packaging", "created_at": "2026-10-04T12:05:00Z"}],
        "questions": [{"question_id": "q-1", "question_form": "Did the operation reach the declared state?"}],
        "evidence": [{"evidence_id": format!("ev-{op}"), "evidence_type": "test_result", "question_ref": "q-1",
            "target_entity_ref": "concept:runtime_execution", "direction": direction, "reliability": "high"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.evidence_packet", "profile_version": "1.0.0"},
            "godspeed.evidence_packet": {"operation_id": op,
                "authority_decision_ref": format!("env-authority_decision-{op}"),
                "execution_trace_ref": format!("env-execution_trace-{op}")}
        }
    })
}

#[tokio::test]
async fn evidence_then_settlement_over_the_socket_and_completion_alone_settles_nothing() {
    let (_root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();

    // Execution without evidence: allowed, but there is nothing to settle.
    let allowed = c
        .call(verb(
            request(&world, "op-s1", "action", "run.start"),
            "op-s1",
        ))
        .await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    let none = c
        .call(
            json!({"verb": "authority_settle", "operation_id": "op-s1", "request_id": "settle-0",
                     "actor": {"actor_id": "cognate-service", "role": "service"}}),
        )
        .await;
    assert_eq!(none["error_class"], "cep_evidence_refused", "{none}");

    // An actor is required for both new verbs.
    let anon = c
        .call(json!({"verb": "authority_evidence", "envelope": evidence_packet(&world, "op-s1", "supports"), "request_id": "ev-anon"}))
        .await;
    assert_eq!(anon["error_class"], "identity_required", "{anon}");

    // Evidence for an operation nobody allowed is refused.
    let ghost = c
        .call(as_actor(
            json!({"verb": "authority_evidence", "envelope": evidence_packet(&world, "op-ghost", "supports"), "request_id": "ev-ghost"}),
            "cognate-service",
            "service",
        ))
        .await;
    assert_eq!(ghost["error_class"], "cep_evidence_refused", "{ghost}");

    let ev = as_actor(
        json!({"verb": "authority_evidence", "envelope": evidence_packet(&world, "op-s1", "supports"), "request_id": "ev-1"}),
        "cognate-service",
        "service",
    );
    let acked = c.call(ev.clone()).await;
    assert_eq!(acked["ok"], true, "{acked}");
    // The same request id replays rather than recording twice.
    assert_eq!(c.call(ev).await, acked);

    let settle = as_actor(
        json!({"verb": "authority_settle", "operation_id": "op-s1", "request_id": "settle-1"}),
        "cognate-service",
        "service",
    );
    let settled = c.call(settle.clone()).await;
    assert_eq!(settled["status"], "settled", "{settled}");
    assert_eq!(settled["final"], true);
    assert_eq!(settled["envelope"]["envelope_kind"], "settlement_packet");
    assert_eq!(c.call(settle).await, settled);

    // Contradicting evidence rejects.
    c.call(verb(
        request(&world, "op-s2", "action", "run.start"),
        "op-s2",
    ))
    .await;
    let bad = as_actor(
        json!({"verb": "authority_evidence", "envelope": evidence_packet(&world, "op-s2", "contradicts"), "request_id": "ev-2"}),
        "cognate-service",
        "service",
    );
    assert_eq!(c.call(bad).await["ok"], true);
    let rejected = c
        .call(as_actor(
            json!({"verb": "authority_settle", "operation_id": "op-s2", "request_id": "settle-2"}),
            "cognate-service",
            "service",
        ))
        .await;
    assert_eq!(rejected["status"], "rejected", "{rejected}");
}

/// Every ledger's entry count, ignoring the gate's own decision audit (a gate
/// call records its decision by design; it must not record anything else).
fn non_decision_entries(root: &Path) -> std::collections::BTreeMap<String, usize> {
    let mut counts = std::collections::BTreeMap::new();
    for dir in std::fs::read_dir(root.join("ledgers")).unwrap() {
        let id = dir.unwrap().file_name().to_string_lossy().into_owned();
        let ledger = sea_forge_ledger::LedgerStream::open(root, id.clone(), "test").unwrap();
        let n = ledger
            .read_entries()
            .unwrap()
            .iter()
            .filter(|e| e.record_kind != "authority_decision")
            .count();
        counts.insert(id, n);
    }
    counts
}

#[tokio::test]
async fn a_revoked_owner_gets_no_stored_settlement_by_replay_or_status() {
    let (root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    let allowed = c
        .call(verb(
            request(&world, "op-rv", "action", "run.start"),
            "op-rv",
        ))
        .await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    let ev = as_actor(
        json!({"verb": "authority_evidence", "envelope": evidence_packet(&world, "op-rv", "supports"), "request_id": "ev-rv"}),
        "cognate-service",
        "service",
    );
    assert_eq!(c.call(ev).await["ok"], true);
    let settle = as_actor(
        json!({"verb": "authority_settle", "operation_id": "op-rv", "request_id": "settle-rv"}),
        "cognate-service",
        "service",
    );
    let settled = c.call(settle.clone()).await;
    assert_eq!(settled["status"], "settled", "{settled}");
    let status = || {
        as_actor(
            json!({"verb": "request_get_status", "request_id": "settle-rv"}),
            "cognate-service",
            "service",
        )
    };
    // Still authorized: replay and status both return the stored packet.
    assert_eq!(c.call(settle.clone()).await, settled);
    assert_eq!(c.call(status()).await["outcome"], settled);

    // Revoke settlement_declaration from the owner.
    std::fs::write(
        root.path().join("sea-forge-policy.yaml"),
        EVIDENCE_POLICY.replace("settlement_declaration", "cognate_capability"),
    )
    .unwrap();
    let before = non_decision_entries(root.path());
    let correlation = std::fs::read(root.path().join(format!(
        "requests/{}.json",
        sea_forge_server::sfwp::correlation::request_scope_key("cognate-service", "settle-rv")
    )))
    .unwrap();
    let replay = c.call(settle).await;
    assert_eq!(replay["error_class"], "cep_evidence_refused", "{replay}");
    assert!(replay.get("envelope").is_none(), "{replay}");
    let polled = c.call(status()).await;
    assert_eq!(polled["error_class"], "cep_evidence_refused", "{polled}");
    assert!(polled.get("outcome").is_none(), "{polled}");
    assert_eq!(non_decision_entries(root.path()), before);
    assert_eq!(
        std::fs::read(root.path().join(format!(
            "requests/{}.json",
            sea_forge_server::sfwp::correlation::request_scope_key("cognate-service", "settle-rv")
        )))
        .unwrap(),
        correlation
    );
}

fn transition(source: &str, target: &str, op: &str, kind: &str) -> Value {
    let mut r = request(source, op, "world_transition", "transition");
    r["extensions"]["godspeed.authority_request"]["resource_id"] = json!(target);
    r["extensions"]["godspeed.world_transition"] = json!({
        "target_world_ref": target, "transition_kind": kind,
        "reason": "adopt the reviewed model", "compatibility": "compatible"
    });
    r
}

#[tokio::test]
async fn stage10_a_world_transition_is_decided_approved_and_listed_over_the_socket() {
    let (root, config) = fixture(true, TRANSITION_POLICY);
    let mut cell = authenticated::Cell::start(config).await;
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let operator = authenticated::principal("op-alice", ActorRole::Operator);
    let mut c = cell.connect().await;
    let (base, edited, changed) = (world_ref(), world_ref_of(EDITED), world_ref_of(CHANGED));

    // Nothing has moved yet.
    let none = c.call(json!({"verb": "authority_transitions"})).await;
    assert_eq!(none["transitions"], json!([]), "{none}");

    // A meaning-preserving move follows policy.
    let first_request = verb(
        transition(&base, &edited, "op-t1", "source_edit_only"),
        "op-t1",
    );
    let mut requester = cell.connect_for(&service, &first_request).await;
    let moved = requester.call(first_request).await;
    assert_eq!(decision(&moved), "allow", "{moved}");

    // A move across a semantic change is floored to an escalation although policy says allow.
    let esc = cell
        .call_for(
            &service,
            verb(
                transition(&base, &changed, "op-t2", "semantic_change"),
                "op-t2",
            ),
        )
        .await;
    assert_eq!(decision(&esc), "escalate", "{esc}");
    let approval = esc["envelope"]["extensions"]["godspeed.authority_decision"]["approval_id"]
        .as_str()
        .expect("approval id")
        .to_string();
    assert_eq!(
        c.call(json!({"verb": "authority_transitions"})).await["transitions"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "an escalation is not a move"
    );

    // The requester cannot approve; an operator can; the revalidated request is allowed.
    let denied = cell
        .call_for(&service, as_actor(
            json!({"verb": "authority_approval", "approval_id": approval, "resolution": "approved", "request_id": "r-self"}),
            "cognate-service",
            "service",
        ))
        .await;
    assert!(denied["error_class"].is_string(), "{denied}");
    let resolution = as_actor(
        json!({"verb": "authority_approval", "approval_id": approval, "resolution": "approved", "request_id": "r-ok"}),
        "op-alice",
        "operator",
    );
    let journal_path = root.path().join("ledgers/cognate-authority/entries.jsonl");
    let before = std::fs::read(&journal_path).unwrap();
    let switched = requester.call(resolution.clone()).await;
    assert_eq!(switched["error_class"], "identity_authentication_refused");
    let mut forged = cell.connect().await;
    let impersonated = forged.call(resolution.clone()).await;
    assert_eq!(
        impersonated["error_class"],
        "identity_authentication_refused"
    );
    assert_eq!(std::fs::read(&journal_path).unwrap(), before);
    let resolved = cell.call_for(&operator, resolution).await;
    assert_eq!(resolved["state"], "approved", "{resolved}");
    let mut again = transition(&base, &changed, "op-t2b", "semantic_change");
    again["extensions"]["godspeed.authority_request"]["approval_id"] = json!(approval);
    again["lineage_refs"] = json!(["env-authority_request-op-t2"]);
    let allowed = cell.call_for(&service, verb(again, "op-t2b")).await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");

    let listed = c.call(json!({"verb": "authority_transitions"})).await;
    let all = listed["transitions"].as_array().unwrap();
    assert_eq!(all.len(), 2, "{listed}");
    assert_eq!(all[0]["record"]["semantic_closure_equal"], true);
    assert_eq!(all[0]["approval_id"], Value::Null);
    assert_eq!(all[1]["record"]["semantic_closure_equal"], false);
    assert_eq!(all[1]["approval_id"], json!(approval));
    assert_eq!(all[1]["record"]["target_world_ref"], json!(changed));

    // A world SEA-Forge never registered fails closed with a stable class.
    let unknown = format!("world:demo@sha256:{}", "e".repeat(64));
    let r = cell
        .call_for(
            &service,
            verb(transition(&base, &unknown, "op-t3", "migration"), "op-t3"),
        )
        .await;
    assert_eq!(r["error_class"], "cep_transition_refused", "{r}");
    sea_forge_ledger::LedgerStream::open(root.path(), "cognate-authority", "test-observer")
        .unwrap()
        .verify()
        .unwrap();
    cell.verify_authentication();
    println!(
        "MIGRATED_CEP_TRANSITION {}",
        json!({"approved_state":resolved["state"],"source_only_allowed":decision(&moved),"semantic_change_allowed":decision(&allowed),"transitions":all.len(),"public_impersonation":impersonated["error_class"],"journal_verified":true})
    );
    cell.shutdown().await;
}

// --- compiler_upgrade lineage: a prior identity is host config, a transition source, never an action site ----

/// The real DomainForge 0.21.0 identity for `SRC` (the authority crate's fixture), as a prior identity.
const PRIOR_0_21_0: &str = include_str!(
    "../../sea-forge-authority/tests/fixtures/identities/demo-tank.domainforge-0.21.0.json"
);
const PRIOR_PATH: &str = "identities/demo.domainforge-0.21.0.json";
const OLD_REF: &str =
    "world:demo@sha256:c2d3978a06cad4f44b8f50ef4a9e570c4800f1ba6b7e4ac76a0128337e0f3439";
const NEW_REF: &str =
    "world:demo@sha256:e4df6ec8b46de82bc35a31110725295c2ef489acafafad6c384866597af2fb63";

/// The cell with one current world (`SRC`, DomainForge 0.23.0) and `prior_doc` written as its prior identity.
fn upgrade_fixture(prior_doc: &str) -> (tempfile::TempDir, ServerConfig) {
    let (root, mut config) = fixture(true, TRANSITION_POLICY);
    std::fs::create_dir_all(root.path().join("identities")).unwrap();
    std::fs::write(root.path().join(PRIOR_PATH), prior_doc).unwrap();
    config.cep_authority.worlds.truncate(1);
    config.cep_authority.worlds[0].prior_identities = vec![PRIOR_PATH.into()];
    (root, config)
}

#[tokio::test]
async fn a_prior_identity_boots_resolves_and_its_compiler_upgrade_is_allowed_and_listed_over_the_socket(
) {
    let (_root, config) = upgrade_fixture(PRIOR_0_21_0);
    let mut cell = authenticated::Cell::start(config).await;
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let mut c = cell.connect().await;
    assert_eq!(
        world_ref(),
        NEW_REF,
        "the current world is the 0.23.0 build"
    );

    // The prior ref resolves: it is the source of the transition.
    let up = verb(
        transition(OLD_REF, NEW_REF, "op-up", "compiler_upgrade"),
        "op-up",
    );
    let mut requester = cell.connect_for(&service, &up).await;
    let moved = requester.call(up).await;
    assert_eq!(decision(&moved), "allow", "{moved}");

    let listed = c.call(json!({"verb": "authority_transitions"})).await;
    let transitions = listed["transitions"].as_array().expect("transitions");
    assert_eq!(transitions.len(), 1, "{listed}");
    assert!(listed.to_string().contains("compiler_upgrade"), "{listed}");
    assert!(listed.to_string().contains(OLD_REF), "{listed}");
}

#[tokio::test]
async fn a_governed_action_in_a_prior_identity_is_refused_over_the_socket() {
    let (_root, config) = upgrade_fixture(PRIOR_0_21_0);
    let mut cell = authenticated::Cell::start(config).await;
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let act = verb(request(OLD_REF, "op-act", "action", "author"), "op-act");
    let refused = cell.call_for(&service, act).await;
    assert_eq!(refused["error_class"], "cep_world_refused", "{refused}");
    assert!(
        refused["error"]
            .as_str()
            .unwrap_or("")
            .contains("prior identity"),
        "{refused}"
    );
}

#[tokio::test]
async fn a_malformed_prior_identity_fails_closed_with_a_clear_error() {
    let (_root, config) = upgrade_fixture("{\"producer\": \"domainforge-core\", \"surprise\": 1}");
    let cell = authenticated::Cell::start(config).await;
    let mut c = cell.connect().await;
    let refused = c.call(json!({"verb": "authority_transitions"})).await;
    assert_eq!(refused["error_class"], "cep_world_config", "{refused}");
    let message = refused["error"].as_str().unwrap_or("");
    assert!(message.contains("prior identity"), "{refused}");
    assert!(message.contains(PRIOR_PATH), "{refused}");
    drop(cell);
}

const PROFILE_D1: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const PROFILE_D2: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";

fn profile_request(world: &str, op: &str, digest: Option<&str>) -> Value {
    let mut req = request(world, op, "capability", "invoke");
    req["extensions"]["godspeed.authority_request"]["resource_id"] = json!("cap.exec");
    if let Some(d) = digest {
        req["extensions"]["godspeed.authority_request"]["claims"] =
            json!({ "execution_profile_digest": d });
    }
    req
}

#[tokio::test]
async fn an_execution_profile_allow_is_spent_only_on_its_digest_over_the_socket() {
    let policy = format!(
        "version: \"0.1\"\nrules:\n  - name: broad\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_capability\n  - name: exec\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_capability\n    resources: [\"cap.exec\"]\n    disposition: boundary\n    boundary_constraints:\n      execution_profile: [\"{PROFILE_D1}\", \"{PROFILE_D2}\"]\n"
    );
    let (_root, cell) = boot_with(true, &policy).await;
    let mut c = cell.connect().await;
    let world = world_ref();

    let allowed = c
        .call(verb(
            profile_request(&world, "op-x1", Some(PROFILE_D2)),
            "op-x1",
        ))
        .await;
    assert_eq!(decision(&allowed), "boundary", "{allowed}");
    let constraints = allowed["envelope"]["constraints"].as_array().unwrap();
    assert_eq!(constraints.len(), 1, "{allowed}");
    assert_eq!(constraints[0]["constraint_type"], "execution_profile");
    assert_eq!(constraints[0]["description"], PROFILE_D2);

    for (op, digest) in [
        (
            "op-x2",
            Some("sha256:3333333333333333333333333333333333333333333333333333333333333333"),
        ),
        ("op-x3", None),
    ] {
        let denied = c.call(verb(profile_request(&world, op, digest), op)).await;
        assert_eq!(decision(&denied), "deny", "{denied}");
    }
}

// ---------------------------------------------------------------------------
// authority_settle_receipt: the first-call minimal receipt
// ---------------------------------------------------------------------------

const RECEIPT_KEYS: [&str; 12] = [
    "authority_decision_ref",
    "envelope_id",
    "final",
    "issuer",
    "ledger_entry",
    "ledger_id",
    "operation_id",
    "payload_hash",
    "representation",
    "status",
    "subject_refs",
    "world_ref",
];

fn service_call(verb: Value) -> Value {
    as_actor(verb, "cognate-service", "service")
}

/// An allowed operation with one evidence packet in the given direction.
async fn ready(c: &mut PublicClient, world: &str, op: &str, direction: &str) {
    let allowed = c
        .call(verb(request(world, op, "action", "run.start"), op))
        .await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    let acked = c
        .call(service_call(json!({"verb": "authority_evidence",
            "envelope": evidence_packet(world, op, direction), "request_id": format!("ev-{op}")})))
        .await;
    assert_eq!(acked["ok"], true, "{acked}");
}

async fn receipt(c: &mut PublicClient, op: &str, request_id: &str) -> Value {
    c.call(service_call(json!({"verb": "authority_settle_receipt",
        "operation_id": op, "request_id": request_id})))
        .await
}

fn authority_entries(root: &Path) -> Vec<sea_forge_ledger::LedgerEntry> {
    sea_forge_ledger::LedgerStream::open(root, sea_forge_authority::cep::LEDGER_ID, "test")
        .unwrap()
        .read_entries()
        .unwrap()
        .to_vec()
}

fn count_kind(root: &Path, kind: &str) -> usize {
    authority_entries(root)
        .iter()
        .filter(|e| e.record_kind == kind)
        .count()
}

fn entries_file(root: &Path) -> PathBuf {
    root.join("ledgers")
        .join(sea_forge_authority::cep::LEDGER_ID)
        .join("entries.jsonl")
}

/// Rewrite one ledger row's payload. With `rehash` the row's own payload and entry hashes are
/// recomputed so that the row is self-consistent; the chain after it is not touched.
fn tamper(root: &Path, kind: &str, edit: impl Fn(&mut Value), rehash: bool) {
    let path = entries_file(root);
    let text = std::fs::read_to_string(&path).unwrap();
    let mut out = Vec::new();
    let mut done = false;
    for line in text.lines() {
        let mut entry: sea_forge_ledger::LedgerEntry = serde_json::from_str(line).unwrap();
        if !done && entry.record_kind == kind {
            edit(&mut entry.payload);
            if rehash {
                entry.payload_hash = sea_forge_ledger::types::payload_hash(&entry.payload).unwrap();
                entry.entry_hash = sea_forge_ledger::types::entry_hash(&entry).unwrap();
            }
            done = true;
        }
        out.push(serde_json::to_string(&entry).unwrap());
    }
    assert!(done, "no {kind} row to tamper with");
    std::fs::write(&path, out.join("\n") + "\n").unwrap();
}

#[tokio::test]
async fn a_first_call_receipt_is_exactly_the_allowlist_for_settled_and_rejected() {
    let (root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    for (op, direction, status) in [
        ("op-r-settled", "supports", "settled"),
        ("op-r-rejected", "contradicts", "rejected"),
    ] {
        ready(&mut c, &world, op, direction).await;
        let got = receipt(&mut c, op, &format!("rc-{op}")).await;
        assert_eq!(got["ok"], true, "{got}");
        let r = got["receipt"].as_object().unwrap();
        let mut keys: Vec<&str> = r.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, RECEIPT_KEYS, "{got}");
        assert_eq!(r["operation_id"], op);
        assert_eq!(r["subject_refs"], json!(["cognate", op]));
        assert_eq!(r["world_ref"], world);
        assert_eq!(
            r["authority_decision_ref"],
            format!("env-authority_decision-{op}")
        );
        assert_eq!(r["issuer"], "sea-forge-authority");
        assert_eq!(r["status"], status);
        assert_eq!(r["final"], true);
        assert_eq!(r["representation"], "verified_projection");
        // Read back from the real committed row.
        let row = authority_entries(root.path())
            .into_iter()
            .find(|e| e.entry_ulid == r["ledger_entry"].as_str().unwrap())
            .expect("the receipt names a committed row");
        assert_eq!(row.record_kind, "settlement_packet");
        assert_eq!(r["payload_hash"], row.payload_hash);
        assert_eq!(r["ledger_id"], row.ledger_id);
        let text = got.to_string();
        assert!(got.get("envelope").is_none());
        assert!(!text.contains("Did the operation reach the declared state?"));
        assert!(!text.contains("\"evidence\""));
        assert!(!text.contains("prompt"));
        assert!(!text.contains("ev-op"));
    }
}

#[tokio::test]
async fn receipt_refusals_carry_distinct_codes_and_truthful_effect_flags() {
    let (root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();

    // A receipt after the legacy verb is a replay: refused, nothing but the gate's decision appended.
    ready(&mut c, &world, "op-legacy", "supports").await;
    let settled = c
        .call(service_call(json!({"verb": "authority_settle", "operation_id": "op-legacy", "request_id": "s-legacy"})))
        .await;
    assert_eq!(settled["status"], "settled", "{settled}");
    let packets = count_kind(root.path(), "settlement_packet");
    let replay = receipt(&mut c, "op-legacy", "rc-legacy").await;
    assert_eq!(replay["error_class"], "receipt_replay_refused", "{replay}");
    assert_eq!(replay["reason_code"], "receipt_replay_refused");
    assert_eq!(
        replay["no_side_effect"], false,
        "the gate recorded its decision: {replay}"
    );
    assert_eq!(count_kind(root.path(), "settlement_packet"), packets);

    // A nonfinal evaluation is refused before any settlement packet is committed.
    ready(&mut c, &world, "op-nonfinal", "unknown").await;
    let packets = count_kind(root.path(), "settlement_packet");
    let nonfinal = receipt(&mut c, "op-nonfinal", "rc-nonfinal").await;
    assert_eq!(
        nonfinal["error_class"], "receipt_nonfinal_refused",
        "{nonfinal}"
    );
    assert!(nonfinal.get("receipt").is_none());
    assert_eq!(count_kind(root.path(), "settlement_packet"), packets);

    // A same-request-id retry never returns the stored receipt, and status withholds it.
    ready(&mut c, &world, "op-once", "supports").await;
    let first = receipt(&mut c, "op-once", "rc-once").await;
    assert_eq!(first["ok"], true, "{first}");
    let retried = receipt(&mut c, "op-once", "rc-once").await;
    assert_eq!(
        retried["error_class"], "receipt_replay_refused",
        "{retried}"
    );
    assert!(retried.get("receipt").is_none());
    let status = c
        .call(service_call(
            json!({"verb": "request_get_status", "request_id": "rc-once"}),
        ))
        .await;
    // #117 D6: retrieval, not execution. The admitting actor gets the stored receipt back (with a fresh
    // proof or the reason there is none), and nothing is settled again.
    assert_eq!(status["status"], "completed", "{status}");
    assert_eq!(status["request_id"], "rc-once", "{status}");
    assert_eq!(status["outcome"]["ok"], true, "{status}");
    assert_eq!(status["outcome"]["receipt"], first["receipt"], "{status}");
    assert!(
        status["outcome"].get("proof").is_some()
            || status["outcome"].get("proof_unavailable").is_some(),
        "{status}"
    );
    assert!(status.get("outcome_withheld").is_none(), "{status}");
    assert_eq!(count_kind(root.path(), "settlement_packet"), packets + 1);
    let again = receipt(&mut c, "op-once", "rc-once").await;
    assert_eq!(again["error_class"], "receipt_replay_refused", "{again}");
    assert_eq!(count_kind(root.path(), "settlement_packet"), packets + 1);

    // A fixed public message: no caller-chosen id or stored text is echoed.
    let ghost = receipt(&mut c, "marker-op-never-decided", "rc-ghost").await;
    assert_eq!(ghost["error_class"], "cep_evidence_refused", "{ghost}");
    assert!(
        !ghost.to_string().contains("marker-op-never-decided"),
        "{ghost}"
    );

    // Settlement authority is revoked: no receipt for a fresh final outcome.
    ready(&mut c, &world, "op-revoked", "supports").await;
    std::fs::write(
        root.path().join("sea-forge-policy.yaml"),
        EVIDENCE_POLICY.replace("settlement_declaration", "cognate_capability"),
    )
    .unwrap();
    let denied = receipt(&mut c, "op-revoked", "rc-revoked").await;
    assert_eq!(denied["error_class"], "cep_evidence_refused", "{denied}");
    assert!(denied.get("receipt").is_none());
}

#[tokio::test]
async fn receipt_refuses_corrupt_history_and_a_clean_control_succeeds() {
    // (case, kind of the row to damage, rehash that row, does the damage precede the settlement commit?)
    for case in [
        "control",
        "evidence_edited",
        "evidence_edited_and_rehashed",
        "decision_edited",
        "decision_edited_and_rehashed",
    ] {
        let (root, cell) = boot_with(true, EVIDENCE_POLICY).await;
        let mut c = cell.connect().await;
        let world = world_ref();
        ready(&mut c, &world, "op-t", "supports").await;
        let edit_reason = |p: &mut Value| p["reason"] = json!("edited after the fact");
        let edit_direction = |p: &mut Value| p["evidence"][0]["direction"] = json!("contradicts");
        match case {
            "evidence_edited" => tamper(root.path(), "evidence_packet", edit_direction, false),
            "evidence_edited_and_rehashed" => {
                tamper(root.path(), "evidence_packet", edit_direction, true)
            }
            "decision_edited" => tamper(root.path(), "authority_decision", edit_reason, false),
            "decision_edited_and_rehashed" => {
                tamper(root.path(), "authority_decision", edit_reason, true)
            }
            _ => {}
        }
        let before = std::fs::metadata(entries_file(root.path())).unwrap().len();
        let got = receipt(&mut c, "op-t", "rc-t").await;
        let appended = std::fs::metadata(entries_file(root.path())).unwrap().len() != before;
        if case == "control" {
            assert_eq!(got["ok"], true, "{case}: {got}");
            continue;
        }
        assert_eq!(
            got["error_class"], "receipt_integrity_failed",
            "{case}: {got}"
        );
        assert!(got.get("receipt").is_none(), "{case}");
        // Truthful whatever the stage: the flag follows the ledger.
        assert_eq!(got["no_side_effect"], !appended, "{case}: {got}");
        // Contract change: the receipt preflight verifies the whole history BEFORE the settlement
        // commits, so damage older than the tail is now refused with nothing appended (previously the
        // settlement committed first and the verification caught it afterwards).
        assert!(!appended, "{case}: nothing is appended for damaged history");
        assert_eq!(got["no_side_effect"], true, "{case}: {got}");
    }
}

#[tokio::test]
async fn an_operation_named_like_a_marker_selects_only_its_own_records() {
    let (_root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    // Another operation is fully decided and has evidence.
    ready(&mut c, &world, "op-other", "supports").await;
    // `cognate` is the fixed marker on every record; it must not select op-other's.
    let probe = receipt(&mut c, "cognate", "rc-marker-1").await;
    assert_eq!(probe["error_class"], "cep_evidence_refused", "{probe}");
    // An operation that really is called `cognate` settles from its own records only.
    ready(&mut c, &world, "cognate", "contradicts").await;
    let own = receipt(&mut c, "cognate", "rc-marker-2").await;
    assert_eq!(own["ok"], true, "{own}");
    assert_eq!(own["receipt"]["operation_id"], "cognate");
    assert_eq!(own["receipt"]["status"], "rejected");
    assert_eq!(
        own["receipt"]["authority_decision_ref"],
        "env-authority_decision-cognate"
    );
    // The other operation was not consumed by it.
    let other = receipt(&mut c, "op-other", "rc-marker-3").await;
    assert_eq!(other["receipt"]["status"], "settled", "{other}");
}

#[tokio::test]
async fn every_accepted_operation_id_yields_a_projectable_receipt() {
    let (_root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    let longest = "o".repeat(sea_forge_authority::cep::MAX_OPERATION_ID_BYTES);
    ready(&mut c, &world, &longest, "supports").await;
    let got = receipt(&mut c, &longest, "rc-long").await;
    assert_eq!(got["ok"], true, "{got}");
    assert!(got["receipt"]["envelope_id"].as_str().unwrap().len() <= 256);
    // One byte more is refused at ingress, before anything is committed.
    let too_long = "o".repeat(sea_forge_authority::cep::MAX_OPERATION_ID_BYTES + 1);
    let refused = c
        .call(verb(
            request(&world, &too_long, "action", "run.start"),
            "rq-too-long",
        ))
        .await;
    assert_eq!(refused["error_class"], "cep_request_invalid", "{refused}");
}

#[tokio::test]
async fn a_durable_append_followed_by_an_mmr_failure_is_not_reported_as_no_effect() {
    let (root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    ready(&mut c, &world, "op-mmr", "supports").await;
    // The next append writes its JSONL row, then fails saving the MMR.
    std::fs::create_dir(
        root.path()
            .join("ledgers")
            .join(sea_forge_authority::cep::LEDGER_ID)
            .join("mmr.tmp"),
    )
    .unwrap();
    let before = std::fs::metadata(entries_file(root.path())).unwrap().len();
    let got = receipt(&mut c, "op-mmr", "rc-mmr").await;
    assert!(got.get("error").is_some(), "{got}");
    let after = std::fs::metadata(entries_file(root.path())).unwrap().len();
    assert!(after > before, "a row was appended");
    assert_eq!(got["no_side_effect"], false, "{got}");
}

// ---------------------------------------------------------------------------
// obligation receipts over the socket, with a stand-in RealityTrace binary
// ---------------------------------------------------------------------------

const RT_LEDGER: &str = "rt-ledger-1";

fn rt_argv() -> Vec<Value> {
    vec![
        json!("/pinned/verifier"),
        json!("--intent"),
        json!("11111111-1111-4111-8111-111111111111"),
    ]
}

fn rt_row(ordinal: u64, kind: &str, payload: Value) -> Value {
    json!({"ledger_id": RT_LEDGER, "append_ordinal": ordinal, "record_kind": kind, "payload": payload})
}

fn rt_observation(ordinal: u64, id: &str, started: time::OffsetDateTime, exit: i64) -> Value {
    let content = json!({
        "verifier_id": "command@1",
        "invocation": {"argv": rt_argv(), "launcher": [], "timeout_s": 30},
        "started_at": sea_forge_core::timefmt::to_rfc3339(started),
        "completed_at": sea_forge_core::timefmt::to_rfc3339(started + time::Duration::milliseconds(10)),
        "exit_code": exit,
        "crashed": false,
    });
    rt_row(
        ordinal,
        "observation.recorded",
        json!({"observations": [{"observation_id": id}], "representations": [{"inline_content": content}]}),
    )
}

/// An obligation that is allowed, has execution evidence, and whose window has closed with a recorded
/// closure: the next step is settlement.
async fn obligation_ready(
    op: &str,
    verification_exits: &[i64],
) -> (tempfile::TempDir, authenticated::RealityTrace, Cell) {
    let (root, mut config) = fixture(true, EVIDENCE_POLICY);
    let mut rt = authenticated::RealityTrace::new();
    config.cep_authority.realitytrace = Some(rt.config());
    let cell = Cell::start_public(config).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    let closes_at = sea_forge_core::timefmt::now() + time::Duration::milliseconds(2500);
    let mut envelope = request(&world, op, "action", "run.start");
    envelope["extensions"]["godspeed.authority_request"]["claims"] = json!({
        "modality": "obligation",
        "expectation_digest": format!("sha256:{}", "e".repeat(64)),
        "threshold_id": "thr-1",
        "threshold_ledger": RT_LEDGER,
        "threshold_position": 3,
        "window_closes_at": sea_forge_core::timefmt::to_rfc3339(closes_at),
        "close_grace_s": 30,
        "verifier_argv_digest": sea_forge_authority::cep::argv_digest(&rt_argv()),
    });
    let allowed = c.call(verb(envelope, op)).await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    let acked = c
        .call(service_call(json!({"verb": "authority_evidence",
            "envelope": evidence_packet(&world, op, "supports"), "request_id": format!("ev-{op}")})))
        .await;
    assert_eq!(acked["ok"], true, "{acked}");
    let floor = sea_forge_core::timefmt::now() + time::Duration::milliseconds(50);
    let mut rows = vec![
        rt_row(
            3,
            "threshold.declared",
            json!({"states": [{"state_id": "thr-1", "state_type": "settlement_threshold"}]}),
        ),
        rt_observation(
            5,
            "obs-d",
            sea_forge_core::timefmt::now() - time::Duration::seconds(5),
            1,
        ),
    ];
    let ids: Vec<String> = (0..verification_exits.len())
        .map(|i| format!("obs-v{i}"))
        .collect();
    for (i, exit) in verification_exits.iter().enumerate() {
        rows.push(rt_observation(
            7 + i as u64,
            &ids[i],
            floor + time::Duration::milliseconds(10),
            *exit,
        ));
    }
    for row in rows {
        rt.place_row(row);
    }
    let wait = (closes_at - sea_forge_core::timefmt::now())
        .whole_milliseconds()
        .max(0) as u64
        + 60;
    tokio::time::sleep(Duration::from_millis(wait)).await;
    let closed = c
        .call(service_call(
            json!({"verb": "authority_closure", "operation_id": op,
            "discrimination_observation_id": "obs-d", "verification_observation_ids": ids,
            "request_id": format!("close-{op}")}),
        ))
        .await;
    assert_eq!(closed["ok"], true, "{closed}");
    (root, rt, cell)
}

#[tokio::test]
async fn an_obligation_receipt_is_issued_over_the_socket() {
    let (_root, _rt, cell) = obligation_ready("op-obl", &[0]).await;
    let mut c = cell.connect().await;
    let got = receipt(&mut c, "op-obl", "rc-obl").await;
    assert_eq!(got["ok"], true, "{got}");
    let r = got["receipt"].as_object().unwrap();
    let mut keys: Vec<&str> = r.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, RECEIPT_KEYS, "{got}");
    assert_eq!(r["operation_id"], "op-obl");
    assert_eq!(r["status"], "settled");
    assert_eq!(r["final"], true);
    assert_eq!(r["authority_decision_ref"], "env-authority_decision-op-obl");
}

#[tokio::test]
async fn an_unprojectable_obligation_receipt_is_refused_before_the_settlement_commits() {
    let (root, _rt, cell) = obligation_ready("op-obl-bad", &[0]).await;
    // The committed ALLOW decision now names a malformed world, with the chain consistently rewritten.
    rewrite_consistently(root.path(), "authority_decision", |p| {
        if p.pointer("/action_request/action/parameters/operation_id") == Some(&json!("op-obl-bad"))
        {
            p["action_request"]["action"]["parameters"]["world_ref"] = json!("not-a-world");
        }
    });
    let packets = count_kind(root.path(), "settlement_packet");
    let decisions = count_kind(root.path(), "authority_decision");
    let mut c = cell.connect().await;
    let got = receipt(&mut c, "op-obl-bad", "rc-obl-bad").await;
    assert_eq!(got["error_class"], "receipt_reference_mismatch", "{got}");
    assert_eq!(got["no_side_effect"], true, "{got}");
    assert_eq!(count_kind(root.path(), "authority_decision"), decisions);
    assert_eq!(
        count_kind(root.path(), "settlement_packet"),
        packets,
        "the refusal came before the settlement committed"
    );
}

/// Rewrite every row of `kind` with `edit`, then recompute each row's hashes, the predecessor chain and the
/// MMR, so the stream stays internally consistent. (Without signatures that is undetectable by design.)
fn rewrite_consistently(root: &Path, kind: &str, edit: impl Fn(&mut Value)) {
    let path = entries_file(root);
    let text = std::fs::read_to_string(&path).unwrap();
    let mut out = Vec::new();
    let mut previous: Option<String> = None;
    let mut mmr = sea_forge_ledger::types::MmrState::empty();
    for line in text.lines() {
        let mut entry: sea_forge_ledger::LedgerEntry = serde_json::from_str(line).unwrap();
        if entry.record_kind == kind {
            edit(&mut entry.payload);
            entry.payload_hash = sea_forge_ledger::types::payload_hash(&entry.payload).unwrap();
        }
        entry.previous_entry_hash = previous.clone();
        entry.entry_hash = sea_forge_ledger::types::entry_hash(&entry).unwrap();
        previous = Some(entry.entry_hash.clone());
        mmr = mmr.append(&entry.entry_hash).unwrap();
        out.push(serde_json::to_string(&entry).unwrap());
    }
    std::fs::write(&path, out.join("\n") + "\n").unwrap();
    std::fs::write(
        path.with_file_name("mmr.json"),
        serde_json::to_vec(&mmr).unwrap(),
    )
    .unwrap();
}

#[tokio::test]
async fn an_obligation_receipt_covers_rejection_replay_and_an_inconsistent_run_set() {
    // Contradicted (every known run failed): a final rejected receipt.
    let (_root, _rt, cell) = obligation_ready("op-obl-rej", &[1]).await;
    let mut c = cell.connect().await;
    let rejected = receipt(&mut c, "op-obl-rej", "rc-rej-1").await;
    assert_eq!(rejected["ok"], true, "{rejected}");
    assert_eq!(rejected["receipt"]["status"], "rejected");
    assert_eq!(rejected["receipt"]["final"], true);
    // A second receipt for the same operation is a replay, refused.
    let again = receipt(&mut c, "op-obl-rej", "rc-rej-2").await;
    assert_eq!(again["error_class"], "receipt_replay_refused", "{again}");

    // Inconsistent (one pass and one fail judge "unsettled"): refused before the settlement commits.
    let (root, _rt, cell) = obligation_ready("op-obl-inc", &[0, 1]).await;
    let mut c = cell.connect().await;
    let packets = count_kind(root.path(), "settlement_packet");
    let decisions = count_kind(root.path(), "authority_decision");
    let inconsistent = receipt(&mut c, "op-obl-inc", "rc-inc-1").await;
    assert_eq!(inconsistent["no_side_effect"], true, "{inconsistent}");
    assert_eq!(
        count_kind(root.path(), "authority_decision"),
        decisions,
        "a refused receipt appends no decision row either"
    );
    assert_eq!(
        inconsistent["error_class"], "receipt_nonfinal_refused",
        "{inconsistent}"
    );
    assert_eq!(
        count_kind(root.path(), "settlement_packet"),
        packets,
        "nothing was committed for a settlement that could not be projected"
    );
    // Not burned: the same settlement is still available through the legacy verb.
    let legacy = c
        .call(service_call(json!({"verb": "authority_settle", "operation_id": "op-obl-inc", "request_id": "s-inc"})))
        .await;
    assert_eq!(legacy["final"], true, "{legacy}");
    assert_eq!(legacy["status"], "unsettled", "{legacy}");
}

#[tokio::test]
async fn an_unauthorized_caller_gets_the_same_refusal_on_every_obligation_path() {
    let (root, _rt, cell) = obligation_ready("op-obl-auth", &[0]).await;
    let mut c = cell.connect().await;
    std::fs::write(
        root.path().join("sea-forge-policy.yaml"),
        EVIDENCE_POLICY.replace("settlement_declaration", "cognate_capability"),
    )
    .unwrap();
    let real = receipt(&mut c, "op-obl-auth", "rc-auth-1").await;
    let ghost = receipt(&mut c, "op-never-decided-obl", "rc-auth-2").await;
    assert_eq!(real, ghost, "the refusal does not depend on the operation");
    assert_eq!(real["error_class"], "cep_evidence_refused", "{real}");
    for (op, rid) in [
        ("op-obl-auth", "cl-auth-1"),
        ("op-never-decided-obl", "cl-auth-2"),
    ] {
        let closure = c
            .call(service_call(json!({"verb": "authority_closure", "operation_id": op,
                "discrimination_observation_id": "obs-d", "verification_observation_ids": ["obs-v0"],
                "request_id": rid})))
            .await;
        assert_eq!(closure["error_class"], "cep_evidence_refused", "{closure}");
        assert!(
            closure["error"]
                .as_str()
                .unwrap()
                .contains("may not use settlement_declaration"),
            "{closure}"
        );
    }
}

#[tokio::test]
async fn a_denied_caller_gets_the_gate_refusal_before_obligation_configuration_and_malformed_ids_record_nothing(
) {
    // No RealityTrace is configured on this cell.
    let (root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    let mut envelope = request(&world, "op-needs-rt", "action", "run.start");
    envelope["extensions"]["godspeed.authority_request"]["claims"] = json!({
        "modality": "obligation",
        "expectation_digest": format!("sha256:{}", "e".repeat(64)),
        "threshold_id": "thr-1",
        "threshold_ledger": RT_LEDGER,
        "threshold_position": 3,
        "window_closes_at": sea_forge_core::timefmt::to_rfc3339(sea_forge_core::timefmt::now() + time::Duration::seconds(60)),
        "close_grace_s": 30,
        "verifier_argv_digest": sea_forge_authority::cep::argv_digest(&rt_argv()),
    });
    let allowed = c.call(verb(envelope, "op-needs-rt")).await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    std::fs::write(
        root.path().join("sea-forge-policy.yaml"),
        EVIDENCE_POLICY.replace("settlement_declaration", "cognate_capability"),
    )
    .unwrap();
    let denied = c
        .call(service_call(json!({"verb": "authority_settle", "operation_id": "op-needs-rt", "request_id": "s-nrt"})))
        .await;
    let text = denied["error"].as_str().unwrap();
    assert!(
        text.contains("may not use settlement_declaration"),
        "{denied}"
    );
    assert!(!text.contains("RealityTrace"), "{denied}");

    // Closure answers the same way: the gate, not "needs RealityTrace configured".
    let closure = c
        .call(service_call(
            json!({"verb": "authority_closure", "operation_id": "op-needs-rt",
            "discrimination_observation_id": "obs-d", "verification_observation_ids": ["obs-v0"],
            "request_id": "cl-nrt"}),
        ))
        .await;
    let text = closure["error"].as_str().unwrap();
    assert!(
        text.contains("may not use settlement_declaration"),
        "{closure}"
    );
    assert!(!text.contains("RealityTrace"), "{closure}");

    // A denial for a well-formed id is recorded; a malformed id writes nothing.
    let before = count_kind(root.path(), "authority_decision");
    let long = "o".repeat(sea_forge_authority::cep::MAX_OPERATION_ID_BYTES + 1);
    let malformed = c
        .call(service_call(
            json!({"verb": "authority_settle", "operation_id": long, "request_id": "s-long"}),
        ))
        .await;
    assert_eq!(
        malformed["error_class"], "cep_request_invalid",
        "{malformed}"
    );
    assert_eq!(count_kind(root.path(), "authority_decision"), before);
    let ghost = c
        .call(service_call(json!({"verb": "authority_settle", "operation_id": "op-ghost-denied", "request_id": "s-ghost"})))
        .await;
    assert_eq!(ghost["error_class"], "cep_evidence_refused", "{ghost}");
    assert_eq!(
        count_kind(root.path(), "authority_decision"),
        before + 1,
        "the denial is audited"
    );
}

#[tokio::test]
async fn the_same_edit_without_the_consistent_rewrite_is_caught_as_an_integrity_failure() {
    // Negative control for `rewrite_consistently`: identical edit, payload only, hashes and chain left alone.
    let (root, _rt, cell) = obligation_ready("op-obl-raw", &[0]).await;
    tamper(
        root.path(),
        "authority_decision",
        |p| {
            if p.pointer("/action_request/action/parameters/operation_id")
                == Some(&json!("op-obl-raw"))
            {
                p["action_request"]["action"]["parameters"]["world_ref"] = json!("not-a-world");
            }
        },
        false,
    );
    let packets = count_kind(root.path(), "settlement_packet");
    let mut c = cell.connect().await;
    let got = receipt(&mut c, "op-obl-raw", "rc-obl-raw").await;
    assert_eq!(got["error_class"], "receipt_integrity_failed", "{got}");
    assert_eq!(count_kind(root.path(), "settlement_packet"), packets);
}

// ---- #117: a governed attempt is not a receipt, and a receipt keeps what the committed row says ----

#[tokio::test]
async fn a_governed_attempt_without_a_settlement_is_not_a_receipt_and_the_genuine_one_is_distinguishable(
) {
    let (root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();

    // A governed attempt: the ALLOW decision is committed, no evidence and no settlement exists.
    let allowed = c
        .call(verb(
            request(&world, "op-attempt", "action", "run.start"),
            "op-attempt",
        ))
        .await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");
    let packets = count_kind(root.path(), "settlement_packet");
    let attempt = receipt(&mut c, "op-attempt", "rc-attempt").await;
    assert!(attempt.get("receipt").is_none(), "{attempt}");
    assert_ne!(attempt["ok"], true, "{attempt}");
    // No evidence at all: refused as unevidenced, with nothing appended.
    assert_eq!(attempt["error_class"], "cep_evidence_refused", "{attempt}");
    assert_eq!(attempt["no_side_effect"], true, "{attempt}");
    assert_eq!(
        count_kind(root.path(), "settlement_packet"),
        packets,
        "an attempt never mints a settlement row"
    );

    // The same operation, once evidence arrives, yields a genuine receipt over a committed row.
    let acked = c
        .call(service_call(json!({"verb": "authority_evidence",
            "envelope": evidence_packet(&world, "op-attempt", "supports"), "request_id": "ev-attempt"})))
        .await;
    assert_eq!(acked["ok"], true, "{acked}");
    let genuine = receipt(&mut c, "op-attempt", "rc-attempt-2").await;
    assert_eq!(genuine["ok"], true, "{genuine}");
    let r = &genuine["receipt"];
    let row = authority_entries(root.path())
        .into_iter()
        .find(|e| e.entry_ulid == r["ledger_entry"].as_str().unwrap())
        .expect("a genuine receipt names a committed row");
    assert_eq!(row.record_kind, "settlement_packet");
    assert_eq!(r["payload_hash"], row.payload_hash);
    assert_eq!(count_kind(root.path(), "settlement_packet"), packets + 1);
}

#[tokio::test]
async fn a_receipt_preserves_producer_subject_issuer_disposition_and_finality_of_the_committed_row()
{
    let (root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    for (op, direction, status) in [
        ("op-pres-s", "supports", "settled"),
        ("op-pres-r", "contradicts", "rejected"),
    ] {
        ready(&mut c, &world, op, direction).await;
        let got = receipt(&mut c, op, &format!("rc-{op}")).await;
        assert_eq!(got["ok"], true, "{got}");
        let r = &got["receipt"];
        let row = authority_entries(root.path())
            .into_iter()
            .find(|e| e.entry_ulid == r["ledger_entry"].as_str().unwrap())
            .unwrap();
        let ext = &row.payload["extensions"]["godspeed.settlement_packet"];
        // Producer and issuer: the committed packet, not the receipt, is the source of truth.
        assert_eq!(
            row.payload["provenance"][0]["producer_refs"],
            json!(["sea-forge-authority"])
        );
        assert_eq!(r["issuer"], row.payload["created_by"]);
        assert_eq!(r["issuer"], "sea-forge-authority");
        // Subject.
        assert_eq!(r["subject_refs"], json!(row.subject_refs));
        assert_eq!(r["operation_id"], ext["operation_id"]);
        // Disposition and finality.
        assert_eq!(r["status"], ext["overall_status"]);
        assert_eq!(r["status"], status);
        assert_eq!(r["final"], ext["final"]);
        assert_eq!(r["final"], true);
        assert_eq!(r["envelope_id"], row.payload["envelope_id"]);
    }
}

#[tokio::test]
async fn historical_decisions_missing_fields_cannot_be_reclassified_into_a_receipt() {
    // Each edit rewrites the stream consistently, as an old record shape would look: the chain is valid
    // but the ALLOW decision lacks, or contradicts, a field the receipt depends on.
    type Edit = fn(&mut Value);
    let cases: [(&str, Edit); 4] = [
        ("world_ref_absent", |p| {
            p["action_request"]["action"]["parameters"]
                .as_object_mut()
                .unwrap()
                .remove("world_ref");
        }),
        ("operation_id_absent", |p| {
            p["action_request"]["action"]["parameters"]
                .as_object_mut()
                .unwrap()
                .remove("operation_id");
        }),
        ("disposition_absent", |p| {
            p.as_object_mut().unwrap().remove("normalized_disposition");
        }),
        ("verdict_not_allow", |p| {
            p["verdict"] = json!("deny");
            p["outcome"] = json!("deny");
        }),
    ];
    for (name, edit) in cases {
        let (root, cell) = boot_with(true, EVIDENCE_POLICY).await;
        let mut c = cell.connect().await;
        let world = world_ref();
        ready(&mut c, &world, "op-hist", "supports").await;
        rewrite_consistently(root.path(), "authority_decision", |p| {
            if p.pointer("/action_request/action/parameters/operation_id")
                == Some(&json!("op-hist"))
            {
                edit(p);
            }
        });
        let packets = count_kind(root.path(), "settlement_packet");
        let got = receipt(&mut c, "op-hist", "rc-hist").await;
        assert!(got.get("receipt").is_none(), "{name}: {got}");
        assert!(
            matches!(
                got["error_class"].as_str(),
                Some("receipt_reference_mismatch" | "cep_evidence_refused")
            ),
            "{name}: {got}"
        );
        assert_eq!(got["no_side_effect"], true, "{name}: {got}");
        assert_eq!(
            count_kind(root.path(), "settlement_packet"),
            packets,
            "{name}: an old observation is never settled into a receipt"
        );
    }
}

/// Returns the socket directory too: the trust file is published beside the socket, so the signed fixture gets
/// a private directory that lives as long as the caller keeps it.
async fn boot_signed(key_dir: &Path) -> (tempfile::TempDir, tempfile::TempDir, ServerConfig) {
    boot_signed_with(key_dir, POLICY).await
}

async fn boot_signed_with(
    key_dir: &Path,
    policy: &str,
) -> (tempfile::TempDir, tempfile::TempDir, ServerConfig) {
    let (root, mut config) = fixture(true, policy);
    let socket_dir = tempfile::tempdir().unwrap();
    config.socket_path = socket_dir.path().join("sea-forge.sock");
    config.ledger_signing = Some(sea_forge_server::config::LedgerSigningConfig {
        key_dir: key_dir.to_path_buf(),
        key_id: "gateway-ledger-1".into(),
    });
    let socket = config.socket_path.clone();
    let run_config = config.clone();
    tokio::spawn(async move {
        let _ = sea_forge_server::run(run_config).await;
    });
    for _ in 0..500 {
        if socket.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    (root, socket_dir, config)
}

#[tokio::test]
async fn a_signed_decision_carries_a_proof_the_published_key_verifies() {
    use sea_forge_ledger::signing::{verify_signature, VerifyingKey};
    use sea_forge_ledger::types::verify_proof;
    use std::os::unix::fs::PermissionsExt;
    let keys = tempfile::tempdir().unwrap();
    let (_root, _socket_dir, config) = boot_signed(keys.path()).await;
    let mut c = PublicClient::connect(&config.socket_path).await;
    let response = c
        .call(verb(
            request(&world_ref(), "op-proof", "action", "run.start"),
            "op-proof",
        ))
        .await;
    assert_eq!(decision(&response), "allow", "{response}");
    assert!(response.get("proof_unavailable").is_none(), "{response}");

    let trust_path = config
        .socket_path
        .parent()
        .unwrap()
        .join("sea-forge.sock.ledger-trust.json");
    assert_eq!(
        std::fs::metadata(&trust_path).unwrap().permissions().mode() & 0o777,
        0o640
    );
    let trust: Value = serde_json::from_slice(&std::fs::read(&trust_path).unwrap()).unwrap();
    assert_eq!(trust["key_id"], "gateway-ledger-1");
    assert_eq!(trust["algorithm"], "ed25519");
    let public: [u8; 32] = hex::decode(trust["public_key"].as_str().unwrap())
        .unwrap()
        .try_into()
        .unwrap();
    let verifying = VerifyingKey::from_bytes(&public).unwrap();

    let proof = &response["proof"];
    let entry: sea_forge_ledger::LedgerEntry =
        serde_json::from_value(proof["entry"].clone()).unwrap();
    let checkpoint: sea_forge_ledger::LedgerCheckpoint =
        serde_json::from_value(proof["checkpoint"].clone()).unwrap();
    let inclusion: sea_forge_ledger::MerkleProof =
        serde_json::from_value(proof["inclusion"].clone()).unwrap();
    assert_eq!(entry.record_kind, "authority_decision_envelope");
    assert_eq!(entry.payload, response["envelope"]);
    assert_eq!(
        sea_forge_ledger::types::entry_hash(&entry).unwrap(),
        entry.entry_hash,
        "the entry hash is recomputed before the inclusion is trusted"
    );
    let mmr: sea_forge_ledger::types::MmrState =
        serde_json::from_value(proof["mmr"].clone()).unwrap();
    assert_eq!(
        sea_forge_ledger::types::stream_root(&mmr).unwrap(),
        checkpoint.mmr_root
    );
    assert!(mmr
        .peaks
        .iter()
        .any(|peak| verify_proof(&entry.entry_hash, peak, &inclusion)));
    let mut preimage = serde_json::to_value(&checkpoint).unwrap();
    preimage.as_object_mut().unwrap().remove("signature");
    preimage.as_object_mut().unwrap().remove("checkpoint_hash");
    let bytes = sea_forge_core::canonical::canonical_json(&preimage).unwrap();
    verify_signature(&verifying, &bytes, &checkpoint.signature).unwrap();

    // A re-delivery answers with the committed envelope and a fresh proof for it.
    let again = c
        .call(verb(
            request(&world_ref(), "op-proof", "action", "run.start"),
            "op-proof",
        ))
        .await;
    assert_eq!(again["envelope"], response["envelope"], "{again}");
    assert!(again["proof"]["entry"]["entry_hash"] == proof["entry"]["entry_hash"]);

    // A refusal (an unknown world is an error, not a decision) carries no proof.
    let refused = c
        .call(verb(
            request("world:unknown@sha256:00", "op-nope", "action", "run.start"),
            "op-nope",
        ))
        .await;
    assert!(refused.get("error_class").is_some(), "{refused}");
    assert!(refused.get("proof").is_none(), "{refused}");
}

/// #117 D1: a settlement receipt carries the same ledger proof a decision does, over the settlement's own
/// committed entry, and the proof binds the receipt (entry ulid, payload hash, envelope id).
#[tokio::test]
async fn a_signed_settlement_receipt_carries_a_proof_that_binds_it() {
    use sea_forge_ledger::signing::{verify_signature, VerifyingKey};
    use sea_forge_ledger::types::verify_proof;
    let keys = tempfile::tempdir().unwrap();
    let (root, _socket_dir, config) = boot_signed_with(keys.path(), EVIDENCE_POLICY).await;
    let mut c = PublicClient::connect(&config.socket_path).await;
    let world = world_ref();
    ready(&mut c, &world, "op-rp", "supports").await;
    let got = receipt(&mut c, "op-rp", "rc-op-rp").await;
    assert_eq!(got["ok"], true, "{got}");
    assert!(got.get("proof_unavailable").is_none(), "{got}");
    let trust: Value = serde_json::from_slice(
        &std::fs::read(
            config
                .socket_path
                .parent()
                .unwrap()
                .join("sea-forge.sock.ledger-trust.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let public: [u8; 32] = hex::decode(trust["public_key"].as_str().unwrap())
        .unwrap()
        .try_into()
        .unwrap();
    let verifying = VerifyingKey::from_bytes(&public).unwrap();
    let proof = &got["proof"];
    let entry: sea_forge_ledger::LedgerEntry =
        serde_json::from_value(proof["entry"].clone()).unwrap();
    let checkpoint: sea_forge_ledger::LedgerCheckpoint =
        serde_json::from_value(proof["checkpoint"].clone()).unwrap();
    let inclusion: sea_forge_ledger::MerkleProof =
        serde_json::from_value(proof["inclusion"].clone()).unwrap();
    let mmr: sea_forge_ledger::types::MmrState =
        serde_json::from_value(proof["mmr"].clone()).unwrap();
    // The proof binds the receipt to its committed settlement entry.
    let r = &got["receipt"];
    assert_eq!(
        sea_forge_ledger::types::entry_hash(&entry).unwrap(),
        entry.entry_hash
    );
    let committed = authority_entries(root.path())
        .into_iter()
        .find(|e| e.entry_ulid == entry.entry_ulid)
        .unwrap();
    assert_eq!(committed.entry_hash, entry.entry_hash);
    // Checkpoint signature and inclusion reach the signed root.
    assert_eq!(
        sea_forge_ledger::types::stream_root(&mmr).unwrap(),
        checkpoint.mmr_root
    );
    assert!(mmr
        .peaks
        .iter()
        .any(|peak| verify_proof(&entry.entry_hash, peak, &inclusion)));
    let mut preimage = serde_json::to_value(&checkpoint).unwrap();
    preimage.as_object_mut().unwrap().remove("signature");
    preimage.as_object_mut().unwrap().remove("checkpoint_hash");
    let bytes = sea_forge_core::canonical::canonical_json(&preimage).unwrap();
    verify_signature(&verifying, &bytes, &checkpoint.signature).unwrap();
    // D1': the proof discloses nothing of the settlement beyond the receipt projection itself.
    let proof_text = proof.to_string();
    for secret in [
        "Did the operation reach the declared state?",
        "ev-op-rp",
        "test_result",
        "concept:runtime_execution",
        "criteria",
        "evidence",
        "question",
    ] {
        assert!(
            !proof_text.contains(secret),
            "the proof leaks settlement content: {secret}"
        );
    }
    // The proven entry is the receipt attestation: its payload IS the receipt, nothing more.
    assert_eq!(entry.record_kind, "settlement_receipt");
    assert_eq!(&entry.payload, r);
    assert_eq!(entry.ledger_id, r["ledger_id"].as_str().unwrap());
    // A tampered receipt field no longer binds to the proven entry.
    let mut forged = r.clone();
    forged["payload_hash"] = json!(format!("sha256:{}", "0".repeat(64)));
    assert_ne!(entry.payload, forged);
    // Settlement stays first-call only: a second settle is still a replay, and carries no proof.
    let again = receipt(&mut c, "op-rp", "rc-op-rp-2").await;
    assert_eq!(again["error_class"], "receipt_replay_refused", "{again}");
    assert!(again.get("proof").is_none(), "{again}");
    // One attestation entry, however many settles were attempted.
    assert_eq!(count_kind(root.path(), "settlement_receipt"), 1);
}

#[tokio::test]
async fn without_ledger_signing_a_settlement_receipt_says_why_it_has_no_proof() {
    let (_root, cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    ready(&mut c, &world, "op-rnp", "supports").await;
    let got = receipt(&mut c, "op-rnp", "rc-op-rnp").await;
    assert_eq!(got["ok"], true, "{got}");
    assert!(got.get("proof").is_none(), "{got}");
    assert_eq!(got["proof_unavailable"], "ledger_signing_not_configured");
}

#[tokio::test]
async fn without_ledger_signing_the_answer_says_why_it_has_no_proof() {
    let (_root, cell) = boot(true).await;
    let mut c = cell.connect().await;
    let response = c
        .call(verb(
            request(&world_ref(), "op-noproof", "action", "run.start"),
            "op-noproof",
        ))
        .await;
    assert_eq!(decision(&response), "allow", "{response}");
    assert!(response.get("proof").is_none(), "{response}");
    assert_eq!(
        response["proof_unavailable"],
        "ledger_signing_not_configured"
    );
}

// ---------------------------------------------------------------------------
// #223 — revalidate qualification at reliance, over the socket
// ---------------------------------------------------------------------------

/// Gate every action (so the admission needs an approval), admit the loss surface, and approve.
const QUALIFICATION_POLICY: &str = "version: \"0.1\"\nrules:\n  - name: gated\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n    requires_approval: true\n  - name: qualify\n    verdict: allow\n    actor_role: service\n    operation_kind: qualification_loss\n  - name: approvers\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n";

/// Escalate one operation and have a different, authorized identity approve it; returns the approval id.
async fn approve_one(cell: &mut authenticated::Cell, world: &str, op: &str) -> String {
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
    let resolved = cell
        .call_for(
            &operator,
            as_actor(
                json!({"verb": "authority_approval", "approval_id": approval, "resolution": "approved", "request_id": format!("r-{op}")}),
                "op-alice",
                "operator",
            ),
        )
        .await;
    assert_eq!(resolved["ok"], true, "{resolved}");
    approval
}

/// Admit `op` on the evidence-eligible path, relying on `relies_on` prior evidence.
async fn admit_relying(
    cell: &mut authenticated::Cell,
    world: &str,
    op: &str,
    prev: &str,
    approval: &str,
    relies_on: Value,
) -> Value {
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let mut admitted = request(world, op, "action", "run.start");
    admitted["extensions"]["godspeed.authority_request"]["approval_id"] = json!(approval);
    let mut binding = admission_binding(op, approval);
    binding["relies_on"] = relies_on;
    admitted["extensions"]["godspeed.authority_request"]["admission_binding"] = binding;
    admitted["lineage_refs"] = json!([format!("env-authority_request-{prev}")]);
    cell.call_for(&service, verb(admitted, op)).await
}

#[tokio::test]
async fn a_loss_of_qualification_is_appended_and_refuses_reliance_over_the_socket() {
    let (root, config) = fixture(true, QUALIFICATION_POLICY);
    let mut cell = authenticated::Cell::start(config).await;
    let service = authenticated::principal("cognate-service", ActorRole::Service);
    let world = world_ref();

    // Chronicle a loss of qualification for one observation, through the authority path.
    let loss_verb = |request_id: &str| {
        json!({"verb": "authority_qualification_loss",
            "evidence": {"owner": "realitytrace", "kind": "observation", "identity": "obs:dq", "revision": "rev-1"},
            "state": "stale", "reason": "superseded by rev-2", "request_id": request_id})
    };
    let recorded = cell
        .call_for(
            &service,
            as_actor(loss_verb("loss-1"), "cognate-service", "service"),
        )
        .await;
    assert_eq!(recorded["ok"], true, "{recorded}");
    assert_eq!(recorded["state"], "stale");
    let loss_ref = recorded["loss_ref"].as_str().expect("loss_ref").to_string();
    // A duplicate delivery has the same effect as once.
    let again = cell
        .call_for(
            &service,
            as_actor(loss_verb("loss-2"), "cognate-service", "service"),
        )
        .await;
    assert_eq!(again["loss_ref"], json!(loss_ref), "{again}");
    assert_eq!(count_kind(root.path(), "qualification_loss"), 1);

    // An admission that relies on the disqualified evidence is refused, naming the loss.
    let approval = approve_one(&mut cell, &world, "op-q-esc").await;
    let denied = admit_relying(
        &mut cell,
        &world,
        "op-q-rely",
        "op-q-esc",
        &approval,
        json!([{"owner": "realitytrace", "kind": "observation", "identity": "obs:dq", "revision": "rev-1"}]),
    )
    .await;
    assert_eq!(decision(&denied), "deny", "{denied}");
    let stored = authority_entries(root.path())
        .into_iter()
        .filter(|e| e.record_kind == "authority_decision")
        .find(|e| {
            e.payload
                .pointer("/action_request/action/parameters/operation_id")
                == Some(&json!("op-q-rely"))
        })
        .expect("the refusal is committed");
    assert_eq!(
        stored.payload["reason_codes"],
        json!(["reliance_disqualified"]),
        "{stored:?}"
    );
    let reason = stored.payload["reason"].as_str().unwrap_or_default();
    assert!(reason.contains("obs:dq"), "{reason}");
    assert!(
        reason.contains(&loss_ref),
        "the refusal names the loss: {reason}"
    );

    // A new decision relies only on currently qualified evidence: relying on other evidence is allowed.
    let approval = approve_one(&mut cell, &world, "op-q-esc-ok").await;
    let allowed = admit_relying(
        &mut cell,
        &world,
        "op-q-ok",
        "op-q-esc-ok",
        &approval,
        json!([{"owner": "realitytrace", "kind": "observation", "identity": "obs:sound", "revision": "rev-1"}]),
    )
    .await;
    assert_eq!(decision(&allowed), "allow", "{allowed}");

    // No ledger row was rewritten: the loss is append-only and the decisions stay readable.
    sea_forge_ledger::LedgerStream::open(root.path(), sea_forge_authority::cep::LEDGER_ID, "test")
        .unwrap()
        .verify()
        .unwrap();
    cell.shutdown().await;
}

/// #117 D6 qualification at the server: the first call commits, its reply is lost before delivery (the relay
/// crash), and the admitting actor recovers the identical receipt, with a proof the published key verifies,
/// by status alone. The ledger holds exactly one settlement entry and a second settle is still a replay.
#[tokio::test]
async fn a_lost_receipt_is_recovered_by_status_with_a_verifying_proof_and_never_settles_twice() {
    use sea_forge_ledger::signing::{verify_signature, VerifyingKey};
    let keys = tempfile::tempdir().unwrap();
    let (root, _socket_dir, config) = boot_signed_with(keys.path(), EVIDENCE_POLICY).await;
    let mut c = PublicClient::connect(&config.socket_path).await;
    let world = world_ref();
    ready(&mut c, &world, "op-lost", "supports").await;
    let request_id = "settle:op-lost:0b9f6c1e-1111-4222-8333-444455556666";
    let before = count_kind(root.path(), "settlement_packet");
    // The relay "crashes" after this commits and before it delivers: nothing below uses the reply.
    let committed = receipt(&mut c, "op-lost", request_id).await;
    assert_eq!(committed["ok"], true, "{committed}");
    assert_eq!(count_kind(root.path(), "settlement_packet"), before + 1);

    let recovered = status_call(&mut c, request_id).await;
    assert_eq!(recovered["status"], "completed", "{recovered}");
    assert_eq!(recovered["request_id"], request_id);
    let outcome = &recovered["outcome"];
    assert_eq!(outcome["ok"], true, "{recovered}");
    assert_eq!(outcome["receipt"], committed["receipt"], "{recovered}");
    assert!(outcome.get("proof_unavailable").is_none(), "{recovered}");

    // The proof is a real one over the committed settlement entry and binds the recovered receipt.
    let rcpt = &outcome["receipt"];
    let proof = &outcome["proof"];
    let entry: sea_forge_ledger::LedgerEntry =
        serde_json::from_value(proof["entry"].clone()).unwrap();
    let checkpoint: sea_forge_ledger::LedgerCheckpoint =
        serde_json::from_value(proof["checkpoint"].clone()).unwrap();
    // The proven entry is the receipt attestation: its payload is exactly the receipt, and the settlement
    // content never rides in the proof.
    assert_eq!(entry.record_kind, "settlement_receipt");
    assert_eq!(&entry.payload, rcpt);
    assert_eq!(rcpt["ledger_id"], entry.ledger_id.as_str());
    let trust: Value = serde_json::from_slice(
        &std::fs::read(
            config
                .socket_path
                .parent()
                .unwrap()
                .join("sea-forge.sock.ledger-trust.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let public: [u8; 32] = hex::decode(trust["public_key"].as_str().unwrap())
        .unwrap()
        .try_into()
        .unwrap();
    let mut preimage = serde_json::to_value(&checkpoint).unwrap();
    preimage.as_object_mut().unwrap().remove("signature");
    preimage.as_object_mut().unwrap().remove("checkpoint_hash");
    verify_signature(
        &VerifyingKey::from_bytes(&public).unwrap(),
        &sea_forge_core::canonical::canonical_json(&preimage).unwrap(),
        &checkpoint.signature,
    )
    .unwrap();

    // Retrieval executed nothing: still one settlement entry, and a second settle is a replay.
    assert_eq!(count_kind(root.path(), "settlement_packet"), before + 1);
    let second = receipt(&mut c, "op-lost", request_id).await;
    assert_eq!(second["error_class"], "receipt_replay_refused", "{second}");
    assert_eq!(count_kind(root.path(), "settlement_packet"), before + 1);
    // Recovery is repeatable and the receipt never changes. It appends nothing: in particular no
    // authority_decision per call (#117 D6).
    let entries_after_first = authority_entries(root.path()).len();
    let decisions_after_first = count_kind(root.path(), "authority_decision");
    for _ in 0..3 {
        status_call(&mut c, request_id).await;
    }
    assert_eq!(authority_entries(root.path()).len(), entries_after_first);
    assert_eq!(
        count_kind(root.path(), "authority_decision"),
        decisions_after_first
    );
    assert_eq!(
        status_call(&mut c, request_id).await["outcome"]["receipt"],
        committed["receipt"]
    );
}

async fn status_call(c: &mut PublicClient, request_id: &str) -> Value {
    c.call(service_call(
        json!({"verb": "request_get_status", "request_id": request_id}),
    ))
    .await
}

/// #117 D6 owner ruling 5: the server dies after the settlement commits and before the outcome is stored.
/// After restart, status still returns the receipt to the admitting actor, from the ledger, appending nothing.
#[tokio::test]
async fn a_receipt_committed_before_a_crash_is_still_recoverable_through_status() {
    let (root, mut cell) = boot_with(true, EVIDENCE_POLICY).await;
    let mut c = cell.connect().await;
    let world = world_ref();
    ready(&mut c, &world, "op-crash", "supports").await;
    let request_id = "settle:op-crash:0b9f6c1e-2222-4222-8333-444455556666";
    let committed = receipt(&mut c, "op-crash", request_id).await;
    assert_eq!(committed["ok"], true, "{committed}");
    drop(c);
    // The crash: the correlation record never got its outcome.
    let file = root.path().join("requests").join(format!(
        "{}.json",
        sea_forge_server::sfwp::correlation::request_scope_key("cognate-service", request_id)
    ));
    let mut record: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    record["status"] = json!("pending");
    record["outcome"] = Value::Null;
    record["completed_at"] = Value::Null;
    std::fs::write(&file, serde_json::to_vec(&record).unwrap()).unwrap();
    cell.restart().await;
    let mut c = cell.connect().await;
    let entries = authority_entries(root.path()).len();
    let recovered = status_call(&mut c, request_id).await;
    assert_eq!(recovered["outcome"]["ok"], true, "{recovered}");
    assert_eq!(recovered["outcome"]["receipt"], committed["receipt"]);
    assert!(recovered.get("outcome_withheld").is_none(), "{recovered}");
    // Retrieval appended nothing, and a second settle is still a replay.
    assert_eq!(authority_entries(root.path()).len(), entries);
    let second = receipt(&mut c, "op-crash", request_id).await;
    assert_eq!(second["error_class"], "receipt_replay_refused", "{second}");
}

#[tokio::test]
async fn authority_settle_with_ledger_signing_attaches_verifiable_receipt_and_proof() {
    use sea_forge_ledger::signing::{verify_signature, VerifyingKey};
    use sea_forge_ledger::types::verify_proof;

    let keys = tempfile::tempdir().unwrap();
    let (root, mut config) = fixture(true, EVIDENCE_POLICY);
    // Also allow the test UID's service binding to authenticate with the `operator` role so the
    // policy-denial test passes identity verification and reaches settlement authorization.
    for binding in &mut config.identity.bindings {
        if binding.actor_id == "cognate-service" {
            binding
                .roles
                .push(sea_forge_core::types::ActorRole::Operator);
        }
    }
    let socket_dir = tempfile::tempdir().unwrap();
    config.socket_path = socket_dir.path().join("sea-forge.sock");
    config.ledger_signing = Some(sea_forge_server::config::LedgerSigningConfig {
        key_dir: keys.path().to_path_buf(),
        key_id: "gateway-ledger-1".into(),
    });
    let socket = config.socket_path.clone();
    let run_config = config.clone();
    tokio::spawn(async move {
        let _ = sea_forge_server::run(run_config).await;
    });
    for _ in 0..500 {
        if socket.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let mut c = PublicClient::connect(&config.socket_path).await;
    let world = world_ref();

    // Fresh cell with no authority history: lookup refuses without creating ledgers/cognate-authority.
    let authority_dir = root
        .path()
        .join("ledgers")
        .join(sea_forge_authority::cep::LEDGER_ID);
    assert!(
        !authority_dir.exists(),
        "fresh cell should have no authority ledger dir"
    );
    let fresh = c
        .call(service_call(json!({
            "verb": "settlement_proof_get",
            "operation_id": "op-never-seen"
        })))
        .await;
    assert_eq!(
        fresh["error_class"], "receipt_reference_mismatch",
        "{fresh}"
    );
    assert_eq!(fresh["no_side_effect"], true, "{fresh}");
    assert!(
        !authority_dir.exists(),
        "fresh-cell lookup must not create ledger directory"
    );

    let dec = c
        .call(verb(
            request(&world, "op-settle-proof", "action", "run.start"),
            "op-settle-proof",
        ))
        .await;
    assert_eq!(decision(&dec), "allow", "{dec}");
    assert!(dec.get("proof").is_some(), "{dec}");
    let ev = c
        .call(service_call(json!({
            "verb": "authority_evidence",
            "envelope": evidence_packet(&world, "op-settle-proof", "supports"),
            "request_id": "ev-op-settle-proof"
        })))
        .await;
    assert_eq!(ev["ok"], true, "{ev}");
    let ev_ulid = ev["ledger_entry"].as_str().unwrap();
    let settled = c
        .call(service_call(json!({
            "verb": "authority_settle",
            "operation_id": "op-settle-proof",
            "request_id": "st-op-settle-proof"
        })))
        .await;
    assert_eq!(settled["ok"], true, "{settled}");
    assert_eq!(settled["status"], "settled", "{settled}");
    assert_eq!(
        settled["envelope"]["extensions"]["godspeed.settlement_packet"]["evidence_ledger_entries"],
        json!([ev_ulid]),
        "{settled}"
    );
    assert_eq!(
        settled["receipt"]["ledger_entry"], settled["ledger_entry"],
        "{settled}"
    );
    assert!(settled.get("proof").is_some(), "{settled}");
    assert_eq!(
        settled["proof"]["entry"]["record_kind"], "settlement_receipt",
        "{settled}"
    );
    assert_eq!(
        settled["proof"]["entry"]["payload"], settled["receipt"],
        "{settled}"
    );

    let ledger_stream = sea_forge_ledger::LedgerStream::open(
        root.path(),
        sea_forge_authority::cep::LEDGER_ID,
        "test",
    )
    .unwrap();
    let entries_path = ledger_stream.entries_path().to_path_buf();
    let checkpoints_path = entries_path.with_file_name("checkpoints.jsonl");
    let durable_sizes = || {
        (
            std::fs::metadata(&entries_path)
                .map(|m| m.len())
                .unwrap_or(0),
            std::fs::metadata(&checkpoints_path)
                .map(|m| m.len())
                .unwrap_or(0),
        )
    };

    // Read-only settlement_proof_get returns a cryptographically verifiable receipt & proof
    // without appending any entry or checkpoint to durable ledger files.
    let before_read = durable_sizes();
    let fetched = c
        .call(service_call(json!({
            "verb": "settlement_proof_get",
            "operation_id": "op-settle-proof"
        })))
        .await;
    assert_eq!(
        durable_sizes(),
        before_read,
        "read-only lookup wrote durable state"
    );
    assert_eq!(fetched["ok"], true, "{fetched}");
    assert_eq!(fetched["receipt"], settled["receipt"], "{fetched}");
    let trust: Value = serde_json::from_slice(
        &std::fs::read(
            config
                .socket_path
                .parent()
                .unwrap()
                .join("sea-forge.sock.ledger-trust.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let public: [u8; 32] = hex::decode(trust["public_key"].as_str().unwrap())
        .unwrap()
        .try_into()
        .unwrap();
    let verifying = VerifyingKey::from_bytes(&public).unwrap();
    let proof = &fetched["proof"];
    let entry: sea_forge_ledger::LedgerEntry =
        serde_json::from_value(proof["entry"].clone()).unwrap();
    let checkpoint: sea_forge_ledger::LedgerCheckpoint =
        serde_json::from_value(proof["checkpoint"].clone()).unwrap();
    let inclusion: sea_forge_ledger::MerkleProof =
        serde_json::from_value(proof["inclusion"].clone()).unwrap();
    let mmr: sea_forge_ledger::types::MmrState =
        serde_json::from_value(proof["mmr"].clone()).unwrap();
    assert_eq!(entry.record_kind, "settlement_receipt");
    assert_eq!(entry.payload, settled["receipt"]);
    assert_eq!(
        sea_forge_ledger::types::entry_hash(&entry).unwrap(),
        entry.entry_hash
    );
    assert_eq!(
        sea_forge_ledger::types::stream_root(&mmr).unwrap(),
        checkpoint.mmr_root
    );
    assert!(mmr
        .peaks
        .iter()
        .any(|peak| verify_proof(&entry.entry_hash, peak, &inclusion)));
    let mut preimage = serde_json::to_value(&checkpoint).unwrap();
    preimage.as_object_mut().unwrap().remove("signature");
    preimage.as_object_mut().unwrap().remove("checkpoint_hash");
    let bytes = sea_forge_core::canonical::canonical_json(&preimage).unwrap();
    verify_signature(&verifying, &bytes, &checkpoint.signature).unwrap();

    // Read-only settlement_proof_get on an unsettled operation refuses and appends nothing.
    let dec2 = c
        .call(verb(
            request(&world, "op-unsettled-proof", "action", "run.start"),
            "op-unsettled-proof",
        ))
        .await;
    assert_eq!(decision(&dec2), "allow", "{dec2}");
    let ev2 = c
        .call(service_call(json!({
            "verb": "authority_evidence",
            "envelope": evidence_packet(&world, "op-unsettled-proof", "supports"),
            "request_id": "ev-op-unsettled-proof"
        })))
        .await;
    assert_eq!(ev2["ok"], true, "{ev2}");
    let before_unsettled = durable_sizes();
    let unsettled = c
        .call(service_call(json!({
            "verb": "settlement_proof_get",
            "operation_id": "op-unsettled-proof"
        })))
        .await;
    assert!(unsettled.get("error").is_some(), "{unsettled}");
    assert_eq!(durable_sizes(), before_unsettled);

    // Authenticated operator without settlement_declaration policy permission is refused at
    // settlement authorization (not identity resolution) and leaves durable files untouched.
    let before_denied = durable_sizes();
    let unauth = c
        .call(json!({
            "verb": "settlement_proof_get",
            "actor": { "actor_id": "cognate-service", "role": "operator" },
            "operation_id": "op-settle-proof"
        }))
        .await;
    assert_eq!(unauth["error_class"], "cep_evidence_refused", "{unauth}");
    assert_eq!(unauth["no_side_effect"], true, "{unauth}");
    assert_eq!(
        durable_sizes(),
        before_denied,
        "denied lookup wrote durable state"
    );
}
