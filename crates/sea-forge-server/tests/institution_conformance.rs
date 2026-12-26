//! The institutional conformance fixture, shared with DomainForge, Horizon and
//! Workbench (`tests/fixtures/institution-conformance/`): an approved binding
//! reports exactly the identities the fixture's readings name, and a changed
//! event map is refused. `organization.sea` stays in DomainForge.

use sea_forge_authority::{active_policy, AuthorityPolicyBundle};
use sea_forge_core::types::ActorRole;
use sea_forge_server::identity::{
    ActorClaim, IdentityBinding, IdentityBindings, PeerIdentity, ResolvedActor,
};
use sea_forge_server::sfwp::case_records::{
    append, digest_of, enqueue_run_event, AppendContext, AppendPolicy, FileIndex,
};
use sea_forge_server::{handle_request_as, Request, ServerConfig, ServerState};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const SUMS_DIGEST: &str = "9c6ee8b0c2ebfaa7e35358f7365b99d271d15391e5317475aaa9215a3d41aeb0";
const RECORD_KINDS: [&str; 4] = [
    "episode.frozen",
    "run.started",
    "episode.settled",
    "decision.no_self_settlement",
];

fn here() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/institution-conformance")
}

fn shared(name: &str) -> Value {
    serde_json::from_slice(&fs::read(here().join(name)).unwrap()).unwrap()
}

fn sha256(path: &Path) -> String {
    hex::encode(Sha256::digest(fs::read(path).unwrap()))
}

fn append_fixture(name: &str, case_id: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts/fde/fixtures/case-record-append/valid")
        .join(name);
    serde_json::from_str(
        &fs::read_to_string(path)
            .unwrap()
            .replace("case-0001", case_id),
    )
    .unwrap()
}

/// A cell whose policy lets operators propose and data stewards approve for the
/// fixture's world.
fn cell(world_name: &str) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let policy = root.path().join("policy.yaml");
    fs::write(
        &policy,
        format!(
            "version: \"0.1\"\nrules: []\npolicy_surfaces:\n  event_bindings:\n    grants:\n      \
             - {{name: a, actor_role: operator, worlds: [{world_name}], may: [propose]}}\n      \
             - {{name: s, actor_role: R-DS, worlds: [{world_name}], may: [approve]}}\n"
        ),
    )
    .unwrap();
    let bundle = AuthorityPolicyBundle::load(&policy).unwrap();
    active_policy::install(root.path(), &bundle).unwrap();
    root
}

/// The account `n` of this platform, as the operating system reports it.
#[cfg(unix)]
fn peer(n: u32) -> PeerIdentity {
    PeerIdentity { uid: n }
}
#[cfg(windows)]
fn peer(n: u32) -> PeerIdentity {
    PeerIdentity { sid: sid(n) }
}
fn sid(n: u32) -> String {
    format!("S-1-5-21-1-2-3-{n}")
}

fn person(uid: u32, actor_id: &str, role: ActorRole) -> ResolvedActor {
    let bindings = IdentityBindings {
        bindings: vec![IdentityBinding {
            uid: cfg!(unix).then_some(uid),
            sid: cfg!(windows).then(|| sid(uid)),
            actor_id: actor_id.into(),
            roles: vec![role.clone()],
        }],
    };
    let claim = ActorClaim {
        actor_id: actor_id.into(),
        role,
    };
    bindings.resolve(Some(&claim), Some(peer(uid))).unwrap()
}

fn call(root: &Path, actor: &ResolvedActor, request: Value) -> Value {
    let state = Arc::new(
        ServerState::new(ServerConfig {
            socket_path: root.join("unused.sock"),
            root: root.to_path_buf(),
            ..ServerConfig::default()
        })
        .unwrap(),
    );
    let request: Request = serde_json::from_value(request).unwrap();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(handle_request_as(request, &state, Some(actor)))
}

fn propose(root: &Path, event_map: &Value, binding: &Value) -> Value {
    call(
        root,
        &person(2001, "human:author", ActorRole::Operator),
        json!({"verb": "event_binding_propose", "event_map": event_map, "binding": binding}),
    )
}

/// Every record kind reported as `operation`.
fn binding(world_ref: &str, operation: &str) -> Value {
    let rows: serde_json::Map<String, Value> = RECORD_KINDS
        .iter()
        .map(|kind| (kind.to_string(), json!({"operation": operation})))
        .collect();
    json!({"schema_version": "sea-forge-event-binding/v2", "world_ref": world_ref,
           "bindings": rows})
}

fn in_case<T>(
    root: &Path,
    case_id: &str,
    principal: &str,
    f: impl FnOnce(&AppendContext) -> T,
) -> T {
    let index = FileIndex(root.to_path_buf());
    let chain = vec![principal.to_string()];
    f(&AppendContext {
        root,
        case_id,
        principal,
        role: "operator",
        chain: &chain,
        rt: &index,
        anchor: None,
        policy: &AppendPolicy::NONE,
    })
}

fn open_case(root: &Path, case_id: &str) {
    let dir = root.join("cases").join(case_id);
    fs::create_dir_all(&dir).unwrap();
    let files = [
        (
            "case.json",
            json!({"version": "0.2", "case_id": case_id, "state": "active",
                   "plan_ref": "plan_seed", "run_ids": [], "stages": [],
                   "created_at": "2026-11-15T08:00:00Z", "closed_at": null}),
        ),
        (
            "plan.json",
            json!({"version": "0.2", "plan_id": "plan_seed", "case_id": case_id,
                   "run_id": "run_seed", "intent_id": "int_seed", "items": [],
                   "template_ref": "fde.field_case@1"}),
        ),
        (
            "field_case.json",
            serde_json::to_value(sea_forge_core::field_case::opened_document(case_id)).unwrap(),
        ),
    ];
    for (file, value) in files {
        fs::write(dir.join(file), value.to_string()).unwrap();
    }
    fs::write(dir.join("case-events.jsonl"), "").unwrap();
}

/// Freeze, run and settle one episode of `case_id` in `world_ref`: one event
/// per record kind.
fn work(root: &Path, case_id: &str, world_ref: &str) {
    open_case(root, case_id);
    let mut freeze = append_fixture("request-episode-frozen.json", case_id);
    let payload = &mut freeze["payload"];
    payload["reference"]["body"]["world_ref"] = json!(world_ref);
    let digest = digest_of(&payload["reference"]["body"]).unwrap();
    let episode_ref = format!("episode:{case_id}:item-03:1@sha256:{digest}");
    payload["digest"] = json!(digest);
    payload["episode_ref"] = json!(episode_ref);
    payload["reference"]["episode_ref"] = json!(episode_ref);

    let refs = &freeze["payload"]["realitytrace_refs"];
    let ids = [&refs["question_ids"], &refs["threshold_ids"]]
        .into_iter()
        .flat_map(|list| list.as_array().unwrap())
        .chain([&refs["plan_id"]]);
    fs::create_dir_all(root.join("realitytrace")).unwrap();
    let registry: String = ids
        .map(|id| format!("{}\n", json!({"record_id": id})))
        .collect();
    fs::write(root.join("realitytrace/records.jsonl"), registry).unwrap();

    let out = in_case(root, case_id, "case-keeper", |c| append(c, &freeze));
    assert_eq!(out["outcome"], "recorded", "{out}");
    let run = json!({"run_id": "run-0001", "case_id": case_id, "episode_ref": episode_ref,
                     "verb": "item_execute", "actor": "human:builder", "actor_role": "operator",
                     "started_at": "2026-12-26T09:30:00Z"});
    enqueue_run_event(root, case_id, &run).unwrap();
    let mut settle = append_fixture("request-episode-settled.json", case_id);
    settle["payload"]["episode_ref"] = json!(episode_ref);
    let out = in_case(root, case_id, "human:verifier", |c| append(c, &settle));
    assert_eq!(out["outcome"], "recorded", "{out}");
}

fn events(root: &Path, case_id: &str) -> Vec<Value> {
    fs::read_to_string(
        root.join("cases")
            .join(case_id)
            .join("field-interaction-outbox.jsonl"),
    )
    .unwrap()
    .lines()
    .map(|line| serde_json::from_str::<Value>(line).unwrap())
    .inspect(|row| assert_ne!(row["state"], "unmapped", "{row}"))
    .filter(|row| row["state"] == "pending")
    .map(|row| row["envelope"].clone())
    .collect()
}

#[test]
fn the_shared_fixture_is_the_one_all_components_read() {
    let sums = here().join("SHA256SUMS");
    assert_eq!(sha256(&sums), SUMS_DIGEST);
    let mut checked = Vec::new();
    for line in fs::read_to_string(sums).unwrap().lines() {
        let (digest, name) = line.split_once("  ").unwrap();
        if name != "organization.sea" {
            assert_eq!(sha256(&here().join(name)), digest, "{name}");
            checked.push(name.to_string());
        }
    }
    checked.sort();
    assert_eq!(
        checked,
        ["event-map.json", "institution.json", "readings.json"]
    );
}

#[test]
fn an_approved_binding_reports_the_identities_of_the_readings() {
    let readings = shared("readings.json");
    let event_map = shared("event-map.json");
    let world_ref = readings["world"]["world_ref"].as_str().unwrap();
    let root = cell(readings["world"]["namespace"].as_str().unwrap());
    let steward = person(2002, "human:steward", ActorRole::DataSteward);
    let rows = readings["records"].as_array().unwrap();
    assert!(!rows.is_empty());
    let mut in_force = Value::Null;
    for (n, row) in rows.iter().enumerate() {
        let operation = row["operation"].as_str().unwrap();
        let out = propose(root.path(), &event_map, &binding(world_ref, operation));
        assert_eq!(out["ok"], true, "{out}");
        let out = call(
            root.path(),
            &steward,
            json!({"verb": "event_binding_decide", "proposal_digest": out["proposal_digest"],
                   "decision": "approve", "expected_in_force": in_force,
                   "reason": "conformance"}),
        );
        assert_eq!(out["state"], "in_force", "{out}");
        in_force = out["in_force"].clone();

        let case_id = format!("case-{:04}", n + 1);
        work(root.path(), &case_id, world_ref);
        let envelopes = events(root.path(), &case_id);
        assert_eq!(envelopes.len(), RECORD_KINDS.len(), "{envelopes:?}");
        for envelope in &envelopes {
            let event = &envelope["extensions"]["godspeed.interaction_event"];
            assert_eq!(event["operation"], row["operation"], "{event}");
            assert_eq!(event["semantic_ref"], row["semantic_ref"], "{event}");
            assert_eq!(event["declaration_key"], row["declaration_key"], "{event}");
            assert_eq!(event["world_ref"], json!(world_ref), "{event}");
            assert_eq!(envelope["scope"]["world_ref"], json!(world_ref));
        }
    }
}

#[test]
fn every_changed_event_map_is_refused() {
    let readings = shared("readings.json");
    let world_ref = readings["world"]["world_ref"].as_str().unwrap();
    let operation = readings["records"][0]["operation"].as_str().unwrap();
    let bound = binding(world_ref, operation);
    let root = cell(readings["world"]["namespace"].as_str().unwrap());
    let changes = readings["changed_event_maps"].as_array().unwrap();
    assert!(!changes.is_empty());
    for change in changes {
        let mut event_map = shared("event-map.json");
        let at = change["pointer"].as_str().unwrap();
        *event_map.pointer_mut(at).unwrap() = change["value"].clone();
        let out = propose(root.path(), &event_map, &bound);
        assert_eq!(
            out["error_class"], "event_binding_invalid",
            "{}: {out}",
            change["name"]
        );
    }
    assert!(!root.path().join("world-event-maps").exists());
    // and the unchanged map is not
    let out = propose(root.path(), &shared("event-map.json"), &bound);
    assert_eq!(out["ok"], true, "{out}");
}

/// The same for an organization of your own: `SEA_FORGE_INSTITUTION` names a
/// folder that holds its `event-map.json`. Horizon's lifecycle run uses it.
#[test]
#[ignore = "needs SEA_FORGE_INSTITUTION, a folder with an approved organization"]
fn any_approved_organization_is_reported_in_its_own_terms() {
    let dir = PathBuf::from(std::env::var("SEA_FORGE_INSTITUTION").unwrap());
    let event_map: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("event-map.json")).unwrap()).unwrap();
    let world_ref = event_map["world_ref"].as_str().unwrap();
    let root = cell(event_map["namespace"].as_str().unwrap());
    let author = person(2001, "human:author", ActorRole::Operator);
    let steward = person(2002, "human:steward", ActorRole::DataSteward);
    let operations = event_map["operations"].as_array().unwrap();
    assert!(!operations.is_empty());
    let mut in_force = Value::Null;
    for (n, row) in operations.iter().enumerate() {
        let out = propose(
            root.path(),
            &event_map,
            &binding(world_ref, row["operation"].as_str().unwrap()),
        );
        assert_eq!(out["ok"], true, "{out}");
        let decide = json!({"verb": "event_binding_decide", "proposal_digest": out["proposal_digest"],
                            "decision": "approve", "expected_in_force": in_force,
                            "reason": "lifecycle"});
        let own = call(root.path(), &author, decide.clone());
        assert_eq!(own["error_class"], "event_binding_denied", "{own}");
        let out = call(root.path(), &steward, decide);
        assert_eq!(out["state"], "in_force", "{out}");
        in_force = out["in_force"].clone();

        let case_id = format!("case-{:04}", n + 1);
        work(root.path(), &case_id, world_ref);
        let envelopes = events(root.path(), &case_id);
        assert_eq!(envelopes.len(), RECORD_KINDS.len(), "{envelopes:?}");
        for envelope in &envelopes {
            let event = &envelope["extensions"]["godspeed.interaction_event"];
            for key in ["operation", "semantic_ref", "declaration_key"] {
                assert_eq!(event[key], row[key], "{event}");
            }
            assert_eq!(event["world_ref"], json!(world_ref), "{event}");
        }
    }
}
