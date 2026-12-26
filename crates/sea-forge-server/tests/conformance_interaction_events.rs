//! WP-14 part 2 / AT-05 (SEA-Forge half): semantic exhaust for
//! `case.record.append`. Every case ledger record and every authority decision
//! on the path yields exactly one schema-valid interaction event through a
//! durable outbox; delivery failure never blocks the write; replay is idempotent.

use sea_forge_authority::{active_policy, AuthorityPolicyBundle};
use sea_forge_core::types::ActorRole;
use sea_forge_server::identity::{
    ActorClaim, IdentityBinding, IdentityBindings, PeerIdentity, ResolvedActor,
};
use sea_forge_server::sfwp::case_records::{append, AppendContext, FileIndex};
use sea_forge_server::sfwp::interaction_events::{
    declaration_key, deliver_events, reconcile_events, InteractionSink, SpoolSink, EXTENSION_SCHEMA,
};
use sea_forge_server::{handle_request_as, Request, ServerConfig, ServerState};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

fn contracts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/fde")
}

fn fixture(name: &str) -> Value {
    let path = contracts().join("fixtures/case-record-append").join(name);
    serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap()
}

fn cell() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("cases/case-0001");
    fs::create_dir_all(&dir).unwrap();
    // A valid Field Case: state, Field plan, derived document, event ledger.
    fs::write(
        dir.join("case.json"),
        json!({"version": "0.2", "case_id": "case-0001", "state": "active",
               "plan_ref": "plan_seed", "run_ids": [], "stages": [],
               "created_at": "2026-11-15T08:00:00Z", "closed_at": null})
        .to_string(),
    )
    .unwrap();
    fs::write(
        dir.join("plan.json"),
        json!({"version": "0.2", "plan_id": "plan_seed", "case_id": "case-0001",
               "run_id": "run_seed", "intent_id": "int_seed", "items": [],
               "template_ref": "fde.field_case@1"})
        .to_string(),
    )
    .unwrap();
    fs::write(
        dir.join("field_case.json"),
        serde_json::to_vec_pretty(&sea_forge_core::field_case::opened_document("case-0001"))
            .unwrap(),
    )
    .unwrap();
    fs::write(dir.join("case-events.jsonl"), "").unwrap();
    root
}

fn rt_register_for(root: &Path, request: &Value) {
    let refs = &request["payload"]["realitytrace_refs"];
    let mut ids: Vec<String> = vec![refs["plan_id"].as_str().unwrap().into()];
    for f in ["question_ids", "threshold_ids"] {
        ids.extend(
            refs[f]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string()),
        );
    }
    let dir = root.join("realitytrace");
    fs::create_dir_all(&dir).unwrap();
    let mut text = fs::read_to_string(dir.join("records.jsonl")).unwrap_or_default();
    for id in ids {
        text.push_str(&format!("{}\n", json!({"record_id": id})));
    }
    fs::write(dir.join("records.jsonl"), text).unwrap();
}

fn run(root: &Path, principal: &str, request: &Value) -> Value {
    let idx = FileIndex(root.to_path_buf());
    let chain = vec![principal.to_string()];
    let ctx = AppendContext {
        root,
        case_id: "case-0001",
        principal,
        role: "operator",
        chain: &chain,
        rt: &idx,
        anchor: None,
        policy: &sea_forge_server::sfwp::case_records::AppendPolicy::NONE,
    };
    append(&ctx, request)
}

fn with_ctx<T>(root: &Path, f: impl FnOnce(&AppendContext) -> T) -> T {
    let idx = FileIndex(root.to_path_buf());
    let chain = vec!["case-keeper".to_string()];
    f(&AppendContext {
        root,
        case_id: "case-0001",
        principal: "case-keeper",
        role: "operator",
        chain: &chain,
        rt: &idx,
        anchor: None,
        policy: &sea_forge_server::sfwp::case_records::AppendPolicy::NONE,
    })
}

fn lines(root: &Path, file: &str) -> Vec<Value> {
    fs::read_to_string(root.join("cases/case-0001").join(file))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn pending_envelopes(root: &Path) -> Vec<Value> {
    lines(root, "field-interaction-outbox.jsonl")
        .into_iter()
        .filter(|r| r["state"] == "pending")
        .map(|r| r["envelope"].clone())
        .collect()
}

fn ext(envelope: &Value) -> &Value {
    &envelope["extensions"]["godspeed.interaction_event"]
}

fn validator() -> jsonschema::Validator {
    let schema: Value = serde_json::from_str(EXTENSION_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap()
}

/// Freeze item-03 (evaluated), record an executor's event, settle as another
/// principal. Returns the root.
fn freeze_and_settle() -> tempfile::TempDir {
    let root = cell();
    let freeze = fixture("valid/request-episode-frozen.json");
    rt_register_for(root.path(), &freeze);
    assert_eq!(
        run(root.path(), "case-keeper", &freeze)["outcome"],
        "recorded"
    );
    let settle = fixture("valid/request-episode-settled.json");
    let out = run(root.path(), "human:verifier", &settle);
    assert_eq!(out["outcome"], "recorded", "{out}");
    root
}

struct Counting(RefCell<Vec<String>>);
impl InteractionSink for Counting {
    fn deliver(&self, event_id: &str, _: &Value) -> Result<(), String> {
        self.0.borrow_mut().push(event_id.to_string());
        Ok(())
    }
}
struct Failing;
impl InteractionSink for Failing {
    fn deliver(&self, _: &str, _: &Value) -> Result<(), String> {
        Err("emitter down".into())
    }
}

#[test]
fn vendored_extension_schema_matches_the_cep_digest() {
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("contracts/cep/DIGESTS"))
            .unwrap();
    let want = manifest.split_whitespace().next().unwrap();
    assert_eq!(
        hex::encode(Sha256::digest(EXTENSION_SCHEMA.as_bytes())),
        want
    );
    // When the CEP worktree is present, the vendored copy equals its source.
    let cep = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fde-cep-integration/schemas/extensions/godspeed.interaction_event.v1.json");
    if let Ok(source) = fs::read_to_string(cep) {
        assert_eq!(source, EXTENSION_SCHEMA, "vendored copy drifted from CEP");
    }
}

/// #142 R4 (sxr parity): `correlation.trace_id` is an optional `^[0-9a-f]{32}$` field in the
/// vendored schema — historical events without it stay valid, a valid trace-id validates, and
/// malformed values are rejected.
#[test]
fn the_extension_schema_accepts_an_optional_correlation_trace_id() {
    let root = freeze_and_settle();
    let envs = pending_envelopes(root.path());
    let valid = ext(&envs[0]).clone();
    let v = validator();
    assert_eq!(
        v.iter_errors(&valid).count(),
        0,
        "a historical event without trace_id stays valid"
    );
    let mut traced = valid.clone();
    traced["correlation"]["trace_id"] = json!("0123456789abcdef0123456789abcdef");
    assert_eq!(
        v.iter_errors(&traced).count(),
        0,
        "a 32-lowercase-hex trace_id validates"
    );
    for bad in [
        json!("0123456789ABCDEF0123456789ABCDEF"), // uppercase hex: pattern is lowercase-only
        json!("0123456789abcdef0123456789abcde"),  // 31 chars
        json!("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"), // 32 non-hex
        json!(42),                                 // not a string
        json!(Value::Null),
    ] {
        let mut malformed = valid.clone();
        malformed["correlation"]["trace_id"] = bad.clone();
        assert!(
            v.iter_errors(&malformed).count() > 0,
            "malformed trace_id {bad} must be rejected"
        );
    }
}

#[test]
fn at_05_every_record_and_decision_yields_exactly_one_schema_valid_event() {
    let root = freeze_and_settle();
    let records = lines(root.path(), "field-records.jsonl");
    let decisions = lines(root.path(), "field-decisions.jsonl");
    assert_eq!((records.len(), decisions.len()), (2, 1));
    let envelopes = pending_envelopes(root.path());
    assert_eq!(
        envelopes.len(),
        3,
        "2 ledger records + 1 authority decision"
    );
    let v = validator();
    for env in &envelopes {
        let errors: Vec<String> = v.iter_errors(ext(env)).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{errors:?}\n{env}");
        assert_eq!(env["envelope_kind"], "execution_trace");
        assert_eq!(
            env["extensions"]["cep.profile"]["profile_id"],
            "godspeed.execution_trace"
        );
        // unsigned in S1 (E §5): no emitter block, no signature claim
        assert!(ext(env).get("emitter").is_none(), "{env}");
        // correlation is a structured object
        assert!(ext(env)["correlation"].is_object());
        assert_eq!(
            ext(env)["declaration_key"],
            declaration_key(ext(env)["semantic_ref"].as_str().unwrap())
        );
    }
    // one event per source record id, none repeated
    let mut ids: Vec<&str> = envelopes
        .iter()
        .map(|e| ext(e)["source"]["record_id"].as_str().unwrap())
        .collect();
    ids.sort();
    assert_eq!(ids, ["dec-0001", "rec-0001", "rec-0002"]);
}

#[test]
fn at_05_source_record_and_authority_decision_resolve_at_the_owner() {
    let root = freeze_and_settle();
    let records = lines(root.path(), "field-records.jsonl");
    let decisions = lines(root.path(), "field-decisions.jsonl");
    for env in pending_envelopes(root.path()) {
        let e = ext(&env);
        let (system, id, seq) = (
            e["source"]["system"].as_str().unwrap(),
            e["source"]["record_id"].as_str().unwrap(),
            e["source"]["sequence"].as_u64().unwrap(),
        );
        let owner = if system == "sea-forge.case-ledger" {
            &records
        } else {
            &decisions
        };
        let found = owner
            .iter()
            .find(|r| r["record_id"] == id || r["decision_id"] == id)
            .unwrap_or_else(|| panic!("{id} does not resolve at {system}"));
        assert_eq!(found["seq"], seq, "sequence is the owner's");
        let decision = e["authority"]["decision_id"].as_str().unwrap();
        if decision != "not_required" {
            assert!(
                decisions.iter().any(|d| d["decision_id"] == decision),
                "{decision} does not resolve"
            );
        }
    }
    // the freeze needs no authority decision on this path; the settlement cites one
    let by_op: Vec<(String, String)> = pending_envelopes(root.path())
        .iter()
        .map(|e| {
            (
                ext(e)["source"]["record_id"].as_str().unwrap().to_string(),
                ext(e)["authority"]["decision_id"]
                    .as_str()
                    .unwrap()
                    .to_string(),
            )
        })
        .collect();
    assert!(by_op.contains(&("rec-0001".into(), "not_required".into())));
    assert!(by_op.contains(&("rec-0002".into(), "dec-0001".into())));
}

#[test]
fn at_05_semantic_refs_come_from_the_translation_map() {
    let root = freeze_and_settle();
    let refs: Vec<(String, String)> = pending_envelopes(root.path())
        .iter()
        .map(|e| {
            (
                ext(e)["source"]["record_id"].as_str().unwrap().to_string(),
                ext(e)["semantic_ref"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert!(refs.contains(&("rec-0001".into(), "godspeed-fde-sop::Episode".into())));
    assert!(refs.contains(&(
        "rec-0002".into(),
        "godspeed-fde-sop.evidence::Settlement".into()
    )));
    assert!(refs.contains(&(
        "dec-0001".into(),
        "godspeed-fde-sop::no_self_settlement".into()
    )));
}

#[test]
fn at_05_exploratory_event_is_valid_without_expectation_refs() {
    let root = cell();
    let freeze = fixture("valid/request-episode-frozen-exploratory.json");
    rt_register_for(root.path(), &freeze);
    assert_eq!(
        run(root.path(), "case-keeper", &freeze)["outcome"],
        "recorded"
    );
    let envs = pending_envelopes(root.path());
    assert_eq!(envs.len(), 1);
    assert_eq!(ext(&envs[0])["kind"], "exploratory");
    assert!(ext(&envs[0]).get("expectation_refs").is_none());
    assert_eq!(validator().iter_errors(ext(&envs[0])).count(), 0);
}

#[test]
fn at_05_denied_i2_decision_is_an_event_that_resolves_without_a_ledger_record() {
    let root = cell();
    let freeze = fixture("valid/request-episode-frozen.json");
    rt_register_for(root.path(), &freeze);
    run(root.path(), "case-keeper", &freeze);
    let item = freeze["payload"]["reference"]["body"]["plan_item_id"]
        .as_str()
        .unwrap();
    fs::write(
        root.path().join("cases/case-0001/case-events.jsonl"),
        format!(
            "{}\n",
            json!({"version": "0.2", "run_id": "run_seed", "payload": {},
                   "event_id": "ev-1", "plan_item_id": item, "actor_id": "agent:builder-01",
                   "kind": "command_started", "timestamp": "2026-11-12T10:00:00Z"})
        ),
    )
    .unwrap();
    let settle = fixture("valid/request-episode-settled.json");
    let out = run(root.path(), "agent:builder-01", &settle);
    assert_eq!(out["code"], "SELF_SETTLEMENT_REFUSED");
    assert_eq!(
        lines(root.path(), "field-records.jsonl").len(),
        1,
        "no settlement record"
    );
    let denied: Vec<Value> = pending_envelopes(root.path())
        .into_iter()
        .filter(|e| ext(e)["outcome"]["status"] == "denied")
        .collect();
    assert_eq!(denied.len(), 1);
    let e = ext(&denied[0]);
    assert_eq!(e["source"]["system"], "sea-forge.authority");
    assert_eq!(e["authority"]["decision_id"], e["source"]["record_id"]);
    assert_eq!(validator().iter_errors(e).count(), 0);
    // the same denied request again does not mint a second decision or event
    run(root.path(), "agent:builder-01", &settle);
    assert_eq!(lines(root.path(), "field-decisions.jsonl").len(), 1);
    assert_eq!(pending_envelopes(root.path()).len(), 2);
}

#[test]
fn injected_emitter_failure_leaves_the_write_committed_and_the_event_owed() {
    let root = freeze_and_settle();
    assert_eq!(
        lines(root.path(), "field-records.jsonl").len(),
        2,
        "writes committed"
    );
    let sent = with_ctx(root.path(), |c| deliver_events(c, &Failing)).unwrap();
    assert_eq!(sent, 0);
    let rows = lines(root.path(), "field-interaction-outbox.jsonl");
    assert_eq!(rows.iter().filter(|r| r["state"] == "pending").count(), 3);
    assert_eq!(
        rows.iter().filter(|r| r["state"] == "delivered").count(),
        0,
        "still owed"
    );
    // the emitter recovers: everything owed is delivered, once
    let sink = Counting(RefCell::new(vec![]));
    assert_eq!(
        with_ctx(root.path(), |c| deliver_events(c, &sink)).unwrap(),
        3
    );
    assert_eq!(sink.0.borrow().len(), 3);
}

#[test]
fn an_outbox_write_failure_does_not_block_the_case_write_and_is_reconciled() {
    let root = cell();
    // make the outbox unwritable: a directory where the file should be
    fs::create_dir_all(
        root.path()
            .join("cases/case-0001/field-interaction-outbox.jsonl"),
    )
    .unwrap();
    let freeze = fixture("valid/request-episode-frozen.json");
    rt_register_for(root.path(), &freeze);
    let out = run(root.path(), "case-keeper", &freeze);
    assert_eq!(out["outcome"], "recorded", "{out}");
    assert_eq!(lines(root.path(), "field-records.jsonl").len(), 1);
    fs::remove_dir(
        root.path()
            .join("cases/case-0001/field-interaction-outbox.jsonl"),
    )
    .unwrap();
    assert_eq!(
        with_ctx(root.path(), reconcile_events).unwrap(),
        1,
        "the owed event is rebuilt from the ledger"
    );
    assert_eq!(
        with_ctx(root.path(), reconcile_events).unwrap(),
        0,
        "reconcile is idempotent"
    );
    assert_eq!(pending_envelopes(root.path()).len(), 1);
}

#[test]
fn replay_and_redelivery_do_not_duplicate_events() {
    let root = freeze_and_settle();
    // replaying both requests returns the originals and adds nothing
    let freeze = fixture("valid/request-episode-frozen.json");
    let settle = fixture("valid/request-episode-settled.json");
    assert_eq!(run(root.path(), "case-keeper", &freeze)["replayed"], true);
    assert_eq!(
        run(root.path(), "human:verifier", &settle)["replayed"],
        true
    );
    assert_eq!(pending_envelopes(root.path()).len(), 3);
    assert_eq!(lines(root.path(), "field-decisions.jsonl").len(), 1);
    // delivery to the spool is idempotent, also when the delivered mark is lost
    let sink = SpoolSink::new(root.path());
    assert_eq!(
        with_ctx(root.path(), |c| deliver_events(c, &sink)).unwrap(),
        3
    );
    assert_eq!(
        with_ctx(root.path(), |c| deliver_events(c, &sink)).unwrap(),
        0
    );
    let spool = root.path().join("interaction-events/case-0001.jsonl");
    assert_eq!(fs::read_to_string(&spool).unwrap().lines().count(), 3);
    let outbox = root
        .path()
        .join("cases/case-0001/field-interaction-outbox.jsonl");
    let kept: Vec<String> = fs::read_to_string(&outbox)
        .unwrap()
        .lines()
        .filter(|l| !l.contains("\"delivered\""))
        .map(String::from)
        .collect();
    fs::write(&outbox, kept.join("\n") + "\n").unwrap();
    assert_eq!(
        with_ctx(root.path(), |c| deliver_events(c, &sink)).unwrap(),
        3,
        "re-marked"
    );
    assert_eq!(
        fs::read_to_string(&spool).unwrap().lines().count(),
        3,
        "spool unchanged"
    );
}

#[test]
fn an_episode_in_another_world_records_a_gap_and_invents_no_semantic_ref() {
    let root = freeze_and_settle();
    let dir = root.path().join("cases/case-0001");
    let text = fs::read_to_string(dir.join("field-records.jsonl")).unwrap();
    // The ledger is hash-chained: the edit is made the way an honest writer
    // would leave it, with the chain, the document's index and digests redone.
    let digest = sea_forge_server::sfwp::case_records::digest_of;
    let mut prev = "0".repeat(64);
    let mut out = String::new();
    for line in text
        .replace("world:godspeed-fde-sop@", "world:other-world@")
        .lines()
    {
        let mut r: Value = serde_json::from_str(line).unwrap();
        if let (Some(kind), true) = (
            r["kind"].as_str().map(String::from),
            r.get("payload").is_some(),
        ) {
            r["body_digest"] =
                json!(digest(&json!({"kind": kind, "payload": r["payload"]})).unwrap());
        }
        r["prev_hash"] = json!(prev);
        r.as_object_mut().unwrap().remove("hash");
        r["hash"] = json!(digest(&r).unwrap());
        prev = r["hash"].as_str().unwrap().to_string();
        out.push_str(&format!("{r}\n"));
    }
    fs::write(dir.join("field-records.jsonl"), out).unwrap();
    let _ = fs::remove_file(root.path().join(".case-index/case-0001.json"));
    fs::remove_file(dir.join("field-interaction-outbox.jsonl")).unwrap();
    with_ctx(root.path(), reconcile_events).unwrap();
    let rows = lines(root.path(), "field-interaction-outbox.jsonl");
    assert!(rows.iter().all(|r| r["state"] == "unmapped"), "{rows:?}");
    assert_eq!(rows.len(), 3);
    assert!(rows[0]["reason"]
        .as_str()
        .unwrap()
        .contains("no semantic_ref is invented"));
}

// ---------------------------------------------------------------------------
// Worlds other than the built-in one: bindings approved through the verbs
// (ADR-019)
// ---------------------------------------------------------------------------

const CASE: &str = "case-0001";

fn world(name: &str, hex: &str) -> String {
    format!("world:{name}@sha256:{}", hex.repeat(32))
}

fn add_case(root: &Path, case_id: &str) {
    if case_id == CASE {
        return;
    }
    let seed = cell();
    let from = seed.path().join("cases").join(CASE);
    let to = root.join("cases").join(case_id);
    fs::create_dir_all(&to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap().replace(CASE, case_id);
        fs::write(to.join(path.file_name().unwrap()), text).unwrap();
    }
}

fn in_case<T>(
    root: &Path,
    case_id: &str,
    principal: &str,
    f: impl FnOnce(&AppendContext) -> T,
) -> T {
    let idx = FileIndex(root.to_path_buf());
    let chain = vec![principal.to_string()];
    f(&AppendContext {
        root,
        case_id,
        principal,
        role: "operator",
        chain: &chain,
        rt: &idx,
        anchor: None,
        policy: &sea_forge_server::sfwp::case_records::AppendPolicy::NONE,
    })
}

fn case_lines(root: &Path, case_id: &str, file: &str) -> Vec<Value> {
    fs::read_to_string(root.join("cases").join(case_id).join(file))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn outbox(root: &Path, case_id: &str) -> Vec<Value> {
    case_lines(root, case_id, "field-interaction-outbox.jsonl")
}

fn envelopes_of(root: &Path, case_id: &str) -> Vec<Value> {
    outbox(root, case_id)
        .into_iter()
        .filter(|r| r["state"] == "pending")
        .map(|r| r["envelope"].clone())
        .collect()
}

/// Freeze (and optionally settle) an episode of `case_id` pinned to
/// `world_ref`. Returns the episode_ref.
fn episode_in(root: &Path, case_id: &str, world_ref: &str, settle: bool) -> String {
    add_case(root, case_id);
    let text = fs::read_to_string(
        contracts().join("fixtures/case-record-append/valid/request-episode-frozen.json"),
    )
    .unwrap()
    .replace(CASE, case_id);
    let mut freeze: Value = serde_json::from_str(&text).unwrap();
    let payload = &mut freeze["payload"];
    payload["reference"]["body"]["world_ref"] = json!(world_ref);
    let digest =
        sea_forge_server::sfwp::case_records::digest_of(&payload["reference"]["body"]).unwrap();
    let episode_ref = format!("episode:{case_id}:item-03:1@sha256:{digest}");
    payload["digest"] = json!(digest);
    payload["episode_ref"] = json!(episode_ref);
    payload["reference"]["episode_ref"] = json!(episode_ref);
    rt_register_for(root, &freeze);
    let out = in_case(root, case_id, "case-keeper", |c| append(c, &freeze));
    assert_eq!(out["outcome"], "recorded", "{out}");
    if settle {
        let mut request = fixture("valid/request-episode-settled.json");
        request["payload"]["episode_ref"] = json!(episode_ref);
        let out = in_case(root, case_id, "human:verifier", |c| append(c, &request));
        assert_eq!(out["outcome"], "recorded", "{out}");
    }
    episode_ref
}

fn key(semantic_ref: &str) -> String {
    declaration_key(semantic_ref)
}

fn event_map(namespace: &str, world_ref: &str) -> Value {
    let report = format!("{namespace}::InspectionReport");
    let verdict = format!("{namespace}.evidence::Verdict");
    let policy = format!("{namespace}::separate_review");
    json!({"schema_version": "domainforge-event-map/v1", "namespace": namespace,
           "world_ref": world_ref,
           "operations": [
               {"operation": "inspect", "semantic_ref": report, "declaration_key": key(&report),
                "role": "Inspector", "source": ["SOP-1#2.1"]},
               {"operation": "sign_off", "semantic_ref": verdict, "declaration_key": key(&verdict),
                "role": "QualityEngineer", "source": []}],
           "concepts": [{"semantic_ref": policy, "declaration_key": key(&policy),
                         "kind": "policy"}]})
}

fn binding(namespace: &str, world_ref: &str) -> Value {
    json!({"schema_version": "sea-forge-event-binding/v2", "world_ref": world_ref,
           "bindings": {
               "episode.frozen": {"operation": "inspect"},
               "run.started": {"operation": "inspect"},
               "episode.settled": {"operation": "sign_off"},
               "decision.no_self_settlement": {
                   "semantic_ref": format!("{namespace}::separate_review"),
                   "operation": "refuse_self_review"}}})
}

/// The same binding with freezes and runs reported as `sign_off`.
fn second_binding(namespace: &str, world_ref: &str) -> Value {
    let mut bound = binding(namespace, world_ref);
    bound["bindings"]["episode.frozen"]["operation"] = json!("sign_off");
    bound
}

/// Operators propose, data stewards approve and withdraw; `extra` is appended
/// to the grants.
fn policy(sole_operator: bool, extra: &str) -> String {
    format!(
        r#"version: "0.1"
rules: []
policy_surfaces:
  event_bindings:
    sole_operator: {sole_operator}
    grants:
      - name: authors
        actor_role: operator
        worlds: [plant-quality, lab, godspeed-fde-sop]
        may: [propose]
      - name: stewards
        actor_role: R-DS
        worlds: [plant-quality, lab, godspeed-fde-sop]
        may: [approve, withdraw]
{extra}"#
    )
}

fn load_policy(text: &str) -> Result<AuthorityPolicyBundle, String> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("policy.yaml");
    fs::write(&path, text).unwrap();
    AuthorityPolicyBundle::load(&path).map_err(|e| e.to_string())
}

fn set_policy(root: &Path, text: &str) {
    active_policy::install(root, &load_policy(text).unwrap()).unwrap();
}

/// A cell whose active policy is [`policy`].
fn governed_cell() -> tempfile::TempDir {
    let root = cell();
    set_policy(root.path(), &policy(false, ""));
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

fn author() -> ResolvedActor {
    person(2001, "human:author", ActorRole::Operator)
}

fn steward() -> ResolvedActor {
    person(2002, "human:steward", ActorRole::DataSteward)
}

/// One request, as the server runs it once the identity gate has passed. The
/// state is opened anew each time, so nothing survives in memory between calls.
fn call(root: &Path, actor: Option<&ResolvedActor>, request: Value) -> Value {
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
        .block_on(handle_request_as(request, &state, actor))
}

fn propose(root: &Path, actor: &ResolvedActor, map: &Value, bound: &Value) -> Value {
    call(
        root,
        Some(actor),
        json!({"verb": "event_binding_propose", "event_map": map, "binding": bound}),
    )
}

fn decide_request(digest: &str, decision: &str, expected: Option<&str>) -> Value {
    json!({"verb": "event_binding_decide", "proposal_digest": digest, "decision": decision,
           "expected_decision": expected, "reason": "reviewed against the SOP"})
}

fn decide(
    root: &Path,
    actor: &ResolvedActor,
    digest: &str,
    decision: &str,
    expected: Option<&str>,
) -> Value {
    let seen = last_seen(root, digest, expected);
    call(
        root,
        Some(actor),
        decide_request(digest, decision, seen.as_deref()),
    )
}

/// The decision a person saw who saw `in_force` in force for the world of the
/// proposal `digest`. When something else is in force, one that never was.
fn last_seen(root: &Path, digest: &str, in_force: Option<&str>) -> Option<String> {
    let out = call(root, None, json!({"verb": "event_binding_list"}));
    let worlds = out["worlds"].as_array().cloned().unwrap_or_default();
    let world = worlds.iter().find(|w| {
        w["proposals"]
            .as_array()
            .is_some_and(|all| all.iter().any(|p| p["proposal_digest"] == digest))
    })?;
    if world["in_force"].as_str() == in_force {
        return world["last_decision"].as_str().map(String::from);
    }
    Some("seen-something-else".into())
}

fn listed(root: &Path, world_ref: &str) -> Value {
    let out = call(root, None, json!({"verb": "event_binding_list"}));
    assert_eq!(out["ok"], true, "{out}");
    out["worlds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["world_ref"] == world_ref)
        .cloned()
        .unwrap_or(Value::Null)
}

fn proposed(root: &Path, map: &Value, bound: &Value) -> String {
    let out = propose(root, &author(), map, bound);
    assert_eq!(out["ok"], true, "{out}");
    out["proposal_digest"].as_str().unwrap().to_string()
}

/// Propose as the author and approve as the steward, over whatever stands.
fn install(root: &Path, world_ref: &str, map: &Value, bound: &Value) -> String {
    let digest = proposed(root, map, bound);
    let standing = listed(root, world_ref)["in_force"].clone();
    let out = decide(root, &steward(), &digest, "approve", standing.as_str());
    assert_eq!(out["state"], "in_force", "{out}");
    digest
}

fn map_dir(root: &Path, world_ref: &str) -> PathBuf {
    root.join("world-event-maps")
        .join(world_ref.split_once("@sha256:").unwrap().1)
}

fn proposal_dir(root: &Path, world_ref: &str, digest: &str) -> PathBuf {
    map_dir(root, world_ref).join(digest.strip_prefix("sha256:").unwrap())
}

/// Files put in place by hand, with no approval in the ledger.
fn drop_files(dir: &Path, map: &Value, bound: &Value) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("event-map.json"), map.to_string()).unwrap();
    fs::write(dir.join("binding.json"), bound.to_string()).unwrap();
}

/// The reason on the newest gap row of the case.
fn last_gap(root: &Path) -> String {
    let rows = outbox(root, CASE);
    let last = rows.last().unwrap();
    assert_eq!(last["state"], "unmapped", "{rows:?}");
    last["reason"].as_str().unwrap().to_string()
}

fn limitations(root: &Path) -> Vec<String> {
    envelopes_of(root, CASE)
        .iter()
        .map(|e| {
            e["boundary_record"]["limitations"][0]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect()
}

fn reconcile_case(root: &Path, case_id: &str) -> usize {
    in_case(root, case_id, "case-keeper", |c| {
        reconcile_events(c).unwrap()
    })
}

/// `(record_id, semantic_ref, operation)` of every pending event, checked
/// against the schema and the declaration key.
fn reported(root: &Path, case_id: &str) -> Vec<(String, String, String)> {
    let v = validator();
    let mut out: Vec<(String, String, String)> = envelopes_of(root, case_id)
        .iter()
        .map(|env| {
            let e = ext(env);
            assert_eq!(v.iter_errors(e).count(), 0, "{e}");
            let text = |x: &Value| x.as_str().unwrap().to_string();
            assert_eq!(
                e["declaration_key"],
                key(e["semantic_ref"].as_str().unwrap())
            );
            (
                text(&e["source"]["record_id"]),
                text(&e["semantic_ref"]),
                text(&e["operation"]),
            )
        })
        .collect();
    out.sort();
    out
}

fn triple(a: &str, b: &str, c: &str) -> (String, String, String) {
    (a.into(), b.into(), c.into())
}

#[test]
fn a_second_world_emits_from_its_approved_binding() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let digest = install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    episode_in(root.path(), CASE, &plant, true);
    assert_eq!(
        reported(root.path(), CASE),
        [
            triple(
                "dec-0001",
                "plant-quality::separate_review",
                "refuse_self_review"
            ),
            triple("rec-0001", "plant-quality::InspectionReport", "inspect"),
            triple("rec-0002", "plant-quality.evidence::Verdict", "sign_off"),
        ]
    );
    let limits = limitations(root.path());
    assert!(
        limits
            .iter()
            .all(|l| l.contains(&format!("approved as {digest}")) && !l.contains("sole-operator")),
        "{limits:?}"
    );
    assert!(
        limits
            .iter()
            .any(|l| l.contains("source clauses SOP-1#2.1")),
        "{limits:?}"
    );
    assert!(
        limits
            .iter()
            .any(|l| l.contains("the row names no source clause")),
        "{limits:?}"
    );
    assert!(
        limits
            .iter()
            .any(|l| l.contains("names no source clause for it")),
        "{limits:?}"
    );
}

#[test]
fn a_file_map_cannot_override_the_built_in_world() {
    let root = governed_cell();
    let sop = world("godspeed-fde-sop", "ab");
    let map = event_map("godspeed-fde-sop", &sop);
    let bound = binding("godspeed-fde-sop", &sop);
    let out = propose(root.path(), &author(), &map, &bound);
    assert_eq!(out["error_class"], "event_binding_invalid", "{out}");
    drop_files(&map_dir(root.path(), &sop), &map, &bound);
    episode_in(root.path(), CASE, &sop, false);
    assert_eq!(
        reported(root.path(), CASE),
        [triple("rec-0001", "godspeed-fde-sop::Episode", "nav_aim")]
    );
    assert_eq!(
        envelopes_of(root.path(), CASE)[0]["boundary_record"]["limitations"],
        json!(["semantic_ref from translation-map row 7.2d"])
    );
}

/// Every content rule is applied when the documents are proposed, and a
/// refused proposal stores and records nothing.
#[test]
fn a_proposal_with_bad_content_is_refused_and_leaves_nothing() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let good_map = event_map("plant-quality", &plant);
    let good = binding("plant-quality", &plant);
    let other = world("plant-quality", "cd");

    let edit = |base: &Value, f: &dyn Fn(&mut Value)| {
        let mut v = base.clone();
        f(&mut v);
        v
    };
    let case = |map: &Value, bound: &Value, expect: &str| {
        let out = propose(root.path(), &author(), map, bound);
        assert_eq!(out["error_class"], "event_binding_invalid", "{out}");
        let error = out["error"].as_str().unwrap();
        assert!(error.contains(expect), "want {expect:?}, got {error:?}");
    };
    case(
        &edit(&good_map, &|m| m["world_ref"] = json!(other)),
        &good,
        "stale or foreign",
    );
    case(
        &good_map,
        &edit(&good, &|b| b["world_ref"] = json!(other)),
        "stale or foreign",
    );
    case(
        &edit(&good_map, &|m| m["schema_version"] = json!("v2")),
        &good,
        "the event map has an unknown schema_version",
    );
    case(
        &good_map,
        &edit(&good, &|b| {
            b["schema_version"] = json!("sea-forge-event-binding/v1")
        }),
        "the binding has an unknown schema_version",
    );
    case(
        &good_map,
        &edit(&good, &|b| b["approved_by"] = json!("human:operator")),
        "unknown field",
    );
    case(
        &good_map,
        &edit(&good, &|b| {
            b["bindings"]["episode.setled"] = json!({"operation": "sign_off"})
        }),
        "unknown record kind episode.setled",
    );
    case(
        &good_map,
        &edit(&good, &|b| {
            b["bindings"]["episode.frozen"]["operation"] = json!("weld")
        }),
        "operation weld is not declared",
    );
    case(
        &good_map,
        &edit(&good, &|b| {
            b["bindings"]["run.started"]["operation"] = json!("")
        }),
        "empty operation",
    );
    case(
        &good_map,
        &edit(&good, &|b| {
            b["bindings"]["episode.settled"]["semantic_ref"] = json!("plant-quality::Ghost")
        }),
        "semantic_ref plant-quality::Ghost is not declared",
    );
    case(
        &edit(&good_map, &|m| {
            m["operations"][0]["declaration_key"] = json!(key("plant-quality::Other"))
        }),
        &good,
        "declaration_key of plant-quality::InspectionReport does not match",
    );
    for foreign in [
        "other::Thing",
        "plant-qualityx::Thing",
        "plant-quality.::Thing",
    ] {
        case(
            &edit(&good_map, &|m| {
                m["concepts"][0]["semantic_ref"] = json!(foreign);
                m["concepts"][0]["declaration_key"] = json!(key(foreign));
            }),
            &good,
            &format!("semantic_ref {foreign} is outside"),
        );
    }
    case(
        &edit(&good_map, &|m| m["pad"] = json!(" ".repeat(1024 * 1024))),
        &good,
        "larger than 1 MiB",
    );
    assert!(!root.path().join("world-event-maps").exists());
    assert_eq!(listed(root.path(), &plant), Value::Null);
}

#[test]
fn loose_files_have_no_effect_and_the_gap_says_nobody_approved_them() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    episode_in(root.path(), CASE, &plant, false);
    assert!(last_gap(root.path()).contains("no event binding is approved"));
    let map = event_map("plant-quality", &plant);
    let mut bound = binding("plant-quality", &plant);
    bound["approved_by"] = json!("human:operator");
    drop_files(&map_dir(root.path(), &plant), &map, &bound);
    reconcile_case(root.path(), CASE);
    assert!(last_gap(root.path()).contains("nobody approved them"));
    // a proposal that nobody has decided on has no effect either
    proposed(root.path(), &map, &binding("plant-quality", &plant));
    reconcile_case(root.path(), CASE);
    assert!(last_gap(root.path()).contains("nobody approved it"));
    assert!(envelopes_of(root.path(), CASE).is_empty());
}

#[test]
fn a_policy_without_the_surface_allows_nothing() {
    let root = cell();
    let plant = world("plant-quality", "ab");
    let map = event_map("plant-quality", &plant);
    let bound = binding("plant-quality", &plant);
    set_policy(root.path(), "version: \"0.1\"\nrules: []\n");
    let out = propose(root.path(), &author(), &map, &bound);
    assert_eq!(out["error_class"], "event_binding_denied", "{out}");
    // neither does it approve or withdraw what was proposed before
    set_policy(root.path(), &policy(false, ""));
    let digest = proposed(root.path(), &map, &bound);
    set_policy(root.path(), "version: \"0.1\"\nrules: []\n");
    let out = decide(root.path(), &steward(), &digest, "approve", None);
    assert_eq!(out["error_class"], "event_binding_denied", "{out}");
    // a cell with no policy at all allows nothing
    let bare = cell();
    let out = propose(bare.path(), &author(), &map, &bound);
    assert_eq!(out["error_class"], "event_binding_denied", "{out}");
    assert!(!bare.path().join("world-event-maps").exists());
}

#[test]
fn a_grant_covers_only_the_worlds_and_acts_it_names() {
    let root = cell();
    let plant = world("plant-quality", "ab");
    set_policy(
        root.path(),
        r#"version: "0.1"
rules: []
policy_surfaces:
  event_bindings:
    grants:
      - {name: authors, actor_role: operator, worlds: [plant-quality], may: [propose]}
      - {name: elsewhere, actor_role: R-DS, worlds: [lab], may: [approve, withdraw]}
      - {name: withdrawers, actor_role: R-SO, worlds: [plant-quality], may: [withdraw]}
"#,
    );
    let digest = proposed(
        root.path(),
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    let officer = person(2003, "human:officer", ActorRole::SecurityOfficer);
    for actor in [&steward(), &officer] {
        for decision in ["approve", "refuse"] {
            let out = decide(root.path(), actor, &digest, decision, None);
            assert_eq!(out["error_class"], "event_binding_denied", "{out}");
        }
    }
    // the steward holds no propose at all
    let out = propose(
        root.path(),
        &steward(),
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    assert_eq!(out["error_class"], "event_binding_denied", "{out}");
    assert_eq!(listed(root.path(), &plant)["in_force"], Value::Null);
}

#[test]
fn a_policy_that_lets_a_program_approve_or_names_no_world_does_not_load() {
    let grant = |role: &str, worlds: &str, may: &str| {
        load_policy(&format!(
            "version: \"0.1\"\nrules: []\npolicy_surfaces:\n  event_bindings:\n    grants:\n      \
             - {{name: g, actor_role: {role}, worlds: {worlds}, may: {may}}}\n"
        ))
    };
    for role in ["agent", "service", "system", "R-AA"] {
        assert!(grant(role, "[lab]", "[propose]").is_ok(), "{role}");
        for act in ["approve", "withdraw"] {
            let error = grant(role, "[lab]", &format!("[{act}]")).unwrap_err();
            assert!(error.contains("program role"), "{error}");
        }
    }
    for (worlds, may) in [
        ("[\"*\"]", "[propose]"),
        ("[\"plant-*\"]", "[propose]"),
        ("[]", "[propose]"),
        ("[lab]", "[delete]"),
    ] {
        assert!(grant("operator", worlds, may).is_err(), "{worlds} {may}");
    }
    for surface in ["{mode: allow}", "{wildcard: true}"] {
        let text =
            format!("version: \"0.1\"\nrules: []\npolicy_surfaces:\n  event_bindings: {surface}\n");
        assert!(load_policy(&text).is_err(), "{surface}");
    }
}

/// The policy hash is over the serialized bundle, so an absent surface must not
/// appear in it.
#[test]
fn a_policy_without_the_surface_serializes_as_it_did_before() {
    let bundle = load_policy("version: \"0.1\"\nrules: []\n").unwrap();
    assert!(bundle.policy_surfaces.event_bindings.is_none());
    let surfaces = serde_json::to_value(&bundle.policy_surfaces).unwrap();
    let mut keys: Vec<&String> = surfaces.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "external_api",
            "file",
            "git_commit",
            "github_pr",
            "prompt_risk",
            "self_disclosure"
        ]
    );
}

#[test]
fn nobody_approves_their_own_proposal_unless_the_cell_has_a_sole_operator() {
    let root = cell();
    let plant = world("plant-quality", "ab");
    let both =
        "      - {name: both, actor_role: operator, worlds: [plant-quality], may: [approve]}\n";
    set_policy(root.path(), &policy(false, both));
    let map = event_map("plant-quality", &plant);
    let bound = binding("plant-quality", &plant);
    let digest = proposed(root.path(), &map, &bound);
    let out = decide(root.path(), &author(), &digest, "approve", None);
    assert_eq!(out["error_class"], "event_binding_denied", "{out}");
    assert!(out["error"].as_str().unwrap().contains("own proposal"));
    // having someone else propose the same content does not launder it
    let second = person(2004, "human:second", ActorRole::Operator);
    propose(root.path(), &second, &map, &bound);
    for actor in [&author(), &second] {
        let out = decide(root.path(), actor, &digest, "approve", None);
        assert_eq!(out["error_class"], "event_binding_denied", "{out}");
    }

    set_policy(root.path(), &policy(true, both));
    let out = decide(root.path(), &author(), &digest, "approve", None);
    assert_eq!(out["state"], "in_force", "{out}");
    assert_eq!(out["sole_operator"], true);
    assert_eq!(
        listed(root.path(), &plant)["proposals"][0]["sole_operator"],
        true
    );
    episode_in(root.path(), CASE, &plant, false);
    assert!(limitations(root.path())[0].contains("sole-operator approval"));
}

#[test]
fn an_approval_covers_exactly_the_stored_bytes() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let map = event_map("plant-quality", &plant);
    let bound = binding("plant-quality", &plant);
    let digest = proposed(root.path(), &map, &bound);
    let dir = proposal_dir(root.path(), &plant, &digest);
    let file = dir.join("binding.json");
    let approved = fs::read_to_string(&file).unwrap();
    // changed before the decision: not approved
    fs::write(&file, format!("{approved} ")).unwrap();
    let out = decide(root.path(), &steward(), &digest, "approve", None);
    assert_eq!(out["error_class"], "event_binding_invalid", "{out}");
    fs::write(&file, &approved).unwrap();
    let out = decide(root.path(), &steward(), &digest, "approve", None);
    assert_eq!(out["state"], "in_force", "{out}");

    episode_in(root.path(), CASE, &plant, false);
    let refused = |expect: &str| {
        fs::remove_file(
            root.path()
                .join("cases/case-0001/field-interaction-outbox.jsonl"),
        )
        .unwrap();
        reconcile_case(root.path(), CASE);
        let gap = last_gap(root.path());
        assert!(gap.contains(expect), "want {expect:?}, got {gap:?}");
    };
    fs::write(&file, approved.replacen("sign_off", "sign_ofg", 1)).unwrap();
    refused("digest changed");
    fs::write(&file, format!("{approved} ")).unwrap();
    refused("its bytes changed");
    fs::write(&file, " ".repeat(1024 * 1024 + 1)).unwrap();
    refused("larger than 1 MiB");
    fs::remove_file(&file).unwrap();
    refused("is missing");
    #[cfg(unix)]
    {
        let elsewhere = root.path().join("elsewhere.json");
        fs::write(&elsewhere, &approved).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &file).unwrap();
        refused("is a symlink");
        fs::remove_file(&file).unwrap();
        fs::write(&file, &approved).unwrap();
        let moved = root.path().join("moved");
        fs::rename(&dir, &moved).unwrap();
        std::os::unix::fs::symlink(&moved, &dir).unwrap();
        refused("is a symlink");
    }
}

#[test]
fn a_tampered_ledger_approves_nothing() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    let entries = root.path().join("ledgers/event-bindings/entries.jsonl");
    let text = fs::read_to_string(&entries).unwrap();
    fs::write(&entries, text.replace("human:steward", "human:someone")).unwrap();
    episode_in(root.path(), CASE, &plant, false);
    assert!(last_gap(root.path()).contains("event-binding ledger is refused"));
}

#[test]
fn an_approval_does_not_cover_another_version_of_the_world() {
    let root = governed_cell();
    let old = world("plant-quality", "ab");
    let new = world("plant-quality", "cd");
    let digest = install(
        root.path(),
        &old,
        &event_map("plant-quality", &old),
        &binding("plant-quality", &old),
    );
    episode_in(root.path(), CASE, &new, false);
    assert!(envelopes_of(root.path(), CASE).is_empty());
    // copying the approved files into the new digest's directory does not help
    let out = Command::new("cp")
        .arg("-r")
        .arg(proposal_dir(root.path(), &old, &digest))
        .arg(map_dir(root.path(), &new))
        .status()
        .unwrap();
    assert!(out.success());
    reconcile_case(root.path(), CASE);
    assert!(envelopes_of(root.path(), CASE).is_empty());
    assert!(last_gap(root.path()).contains("nobody approved them"));
}

#[test]
fn of_two_deciders_who_saw_the_same_approval_only_one_succeeds() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let map = event_map("plant-quality", &plant);
    let first = proposed(root.path(), &map, &binding("plant-quality", &plant));
    let second = proposed(root.path(), &map, &second_binding("plant-quality", &plant));
    let state = Arc::new(
        ServerState::new(ServerConfig {
            socket_path: root.path().join("unused.sock"),
            root: root.path().to_path_buf(),
            ..ServerConfig::default()
        })
        .unwrap(),
    );
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let other = person(2005, "human:other-steward", ActorRole::DataSteward);
    let one = steward();
    let request = |digest: &str| -> Request {
        serde_json::from_value(decide_request(digest, "approve", None)).unwrap()
    };
    let (a, b) = runtime.block_on(async {
        tokio::join!(
            handle_request_as(request(&first), &state, Some(&one)),
            handle_request_as(request(&second), &state, Some(&other)),
        )
    });
    let won: Vec<&Value> = [&a, &b].into_iter().filter(|r| r["ok"] == true).collect();
    assert_eq!(won.len(), 1, "{a} {b}");
    let lost = if a["ok"] == true { &b } else { &a };
    assert_eq!(lost["error_class"], "event_binding_conflict", "{lost}");
    assert_eq!(
        listed(root.path(), &plant)["in_force"],
        won[0]["proposal_digest"]
    );
}

#[test]
fn a_later_approval_replaces_the_earlier_one_for_later_events_only() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let map = event_map("plant-quality", &plant);
    let first = install(root.path(), &plant, &map, &binding("plant-quality", &plant));
    episode_in(root.path(), CASE, &plant, false);
    let before = envelopes_of(root.path(), CASE);
    let second = install(
        root.path(),
        &plant,
        &map,
        &second_binding("plant-quality", &plant),
    );
    let world_view = listed(root.path(), &plant);
    assert_eq!(world_view["in_force"], json!(second));
    assert_eq!(world_view["proposals"][0]["state"], "replaced");
    assert_eq!(world_view["proposals"][1]["state"], "in_force");

    episode_in(root.path(), "case-0002", &plant, false);
    reconcile_case(root.path(), CASE);
    assert_eq!(envelopes_of(root.path(), CASE), before);
    assert!(limitations(root.path())[0].contains(&first));
    assert_eq!(
        reported(root.path(), "case-0002"),
        [triple(
            "rec-0001",
            "plant-quality.evidence::Verdict",
            "sign_off"
        )]
    );
    // the replaced binding is no longer the one to withdraw
    let out = decide(root.path(), &steward(), &first, "withdraw", Some(&second));
    assert_eq!(out["error_class"], "event_binding_conflict", "{out}");
}

#[test]
fn a_decision_answers_the_last_one_the_person_saw_not_equal_content() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let digest = install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    let first = listed(root.path(), &plant)["last_decision"].clone();
    let out = decide(root.path(), &steward(), &digest, "withdraw", Some(&digest));
    assert_ne!(out["last_decision"], first, "{out}");
    let out = decide(root.path(), &steward(), &digest, "approve", None);
    assert_eq!(out["state"], "in_force", "{out}");
    assert_eq!(
        listed(root.path(), &plant)["last_decision"],
        out["last_decision"]
    );
    // someone who still looks at the first approval of the same content
    let late = decide_request(&digest, "withdraw", first.as_str());
    let out = call(root.path(), Some(&steward()), late);
    assert_eq!(out["error_class"], "event_binding_conflict", "{out}");
    assert_eq!(listed(root.path(), &plant)["in_force"], json!(digest));
}

/// Every file of the cell, with its size.
fn files_of(root: &Path) -> Vec<(PathBuf, u64)> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap().map(Result::unwrap) {
            if entry.path().is_dir() {
                folders.push(entry.path());
            }
            found.push((entry.path(), entry.metadata().unwrap().len()));
        }
    }
    found.sort();
    found
}

#[test]
fn a_request_without_a_grant_writes_nothing() {
    let plant = world("plant-quality", "ab");
    let (map, bound) = (
        event_map("plant-quality", &plant),
        binding("plant-quality", &plant),
    );
    let stranger = person(4001, "human:stranger", ActorRole::RiskManager);
    let bare = tempfile::tempdir().unwrap();
    // the first call sets up what every server start does
    listed_nothing(bare.path());
    let before = files_of(bare.path());
    let out = propose(bare.path(), &stranger, &map, &bound);
    assert_eq!(out["error_class"], "event_binding_denied", "{out}");
    let unknown = decide_request("sha256:00", "approve", None);
    let out = call(bare.path(), Some(&stranger), unknown);
    assert_eq!(
        out["error_class"], "event_binding_unknown_proposal",
        "{out}"
    );
    assert_eq!(files_of(bare.path()), before);

    let root = governed_cell();
    let out = propose(root.path(), &author(), &map, &bound);
    let digest = out["proposal_digest"].as_str().unwrap().to_string();
    let before = files_of(root.path());
    let out = decide(root.path(), &stranger, &digest, "approve", None);
    assert_eq!(out["error_class"], "event_binding_denied", "{out}");
    assert_eq!(files_of(root.path()), before);
}

fn listed_nothing(root: &Path) {
    let out = call(root, None, json!({"verb": "event_binding_list"}));
    assert_eq!(out["worlds"], json!([]), "{out}");
}

#[test]
fn a_withdrawn_approval_leaves_a_gap_until_it_is_given_again() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let digest = install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    episode_in(root.path(), "case-0002", &plant, false);
    let earlier = envelopes_of(root.path(), "case-0002");
    assert_eq!(earlier.len(), 1);
    let out = decide(root.path(), &steward(), &digest, "withdraw", Some(&digest));
    assert_eq!(out["state"], "withdrawn", "{out}");
    assert_eq!(out["in_force"], Value::Null);
    // what was already reported stays as it was
    assert_eq!(reconcile_case(root.path(), "case-0002"), 0);
    assert_eq!(envelopes_of(root.path(), "case-0002"), earlier);
    episode_in(root.path(), CASE, &plant, false);
    assert!(last_gap(root.path()).contains("the approval was withdrawn"));
    assert!(envelopes_of(root.path(), CASE).is_empty());

    let out = decide(root.path(), &steward(), &digest, "approve", None);
    assert_eq!(out["state"], "in_force", "{out}");
    assert_eq!(reconcile_case(root.path(), CASE), 1);
    assert_eq!(reconcile_case(root.path(), CASE), 0);
    assert_eq!(envelopes_of(root.path(), CASE).len(), 1);
}

#[test]
fn a_refused_proposal_needs_proposing_again() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let map = event_map("plant-quality", &plant);
    let bound = binding("plant-quality", &plant);
    let digest = proposed(root.path(), &map, &bound);
    let out = decide(root.path(), &steward(), &digest, "refuse", None);
    assert_eq!(out["state"], "refused", "{out}");
    let out = decide(root.path(), &steward(), &digest, "approve", None);
    assert_eq!(out["error_class"], "event_binding_conflict", "{out}");
    episode_in(root.path(), CASE, &plant, false);
    assert!(last_gap(root.path()).contains("was refused"));
    let again = propose(root.path(), &author(), &map, &bound);
    assert_eq!(again["state"], "proposed", "{again}");
    let out = decide(root.path(), &steward(), &digest, "approve", None);
    assert_eq!(out["state"], "in_force", "{out}");
}

#[test]
fn authority_must_still_stand_when_the_approval_is_used() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let digest = install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    set_policy(
        root.path(),
        "version: \"0.1\"\nrules: []\npolicy_surfaces:\n  event_bindings:\n    grants:\n      \
         - {name: s, actor_role: R-DS, worlds: [lab], may: [approve]}\n",
    );
    episode_in(root.path(), CASE, &plant, false);
    let gap = last_gap(root.path());
    assert!(
        gap.contains(&digest) && gap.contains("no `approve`"),
        "{gap}"
    );
    set_policy(root.path(), &policy(false, ""));
    assert_eq!(reconcile_case(root.path(), CASE), 1);
    assert_eq!(envelopes_of(root.path(), CASE).len(), 1);
}

// A gateway is named by its uid, which only Unix has.
#[cfg(unix)]
#[test]
fn a_delegated_act_records_which_gateway_spoke_for_the_actor() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let bindings = IdentityBindings {
        bindings: [
            (3000, "gateway", ActorRole::Service),
            (3001, "human:remote-steward", ActorRole::DataSteward),
        ]
        .into_iter()
        .map(|(uid, actor_id, role)| IdentityBinding {
            uid: Some(uid),
            sid: None,
            actor_id: actor_id.into(),
            roles: vec![role],
        })
        .collect(),
    };
    let gateway: sea_forge_server::config::GatewayConfig =
        serde_json::from_value(json!({"uid": 3000, "delegable_actors": ["human:remote-steward"]}))
            .unwrap();
    let claim = |actor_id: &str, role| ActorClaim {
        actor_id: actor_id.into(),
        role,
    };
    let remote = bindings
        .resolve_delegated(
            Some(&claim("gateway", ActorRole::Service)),
            Some(&claim("human:remote-steward", ActorRole::DataSteward)),
            Some(&gateway),
            Some(PeerIdentity { uid: 3000 }),
        )
        .unwrap();
    let digest = proposed(
        root.path(),
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    let out = decide(root.path(), &remote, &digest, "approve", None);
    assert_eq!(out["state"], "in_force", "{out}");
    let view = listed(root.path(), &plant);
    let decided = &view["proposals"][0]["decided_by"];
    assert_eq!(decided["actor_id"], "human:remote-steward");
    assert_eq!(decided["role"], "R-DS");
    assert_eq!(decided["delegated_by"]["gateway_actor_id"], "gateway");
    assert_eq!(
        view["proposals"][0]["proposed_by"][0]["actor_id"],
        "human:author"
    );
}

/// Each refusal records its reason once on the gap row.
#[test]
fn a_name_the_schema_rejects_is_a_gap_not_an_event() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let spaced = "plant-quality::Inspection Report";
    let mut map = event_map("plant-quality", &plant);
    map["operations"][0]["semantic_ref"] = json!(spaced);
    map["operations"][0]["declaration_key"] = json!(key(spaced));
    install(root.path(), &plant, &map, &binding("plant-quality", &plant));
    episode_in(root.path(), CASE, &plant, false);
    let rows = outbox(root.path(), CASE);
    assert_eq!(rows.len(), 1);
    assert!(last_gap(root.path()).contains("the schema rejects"));
    assert_eq!(reconcile_case(root.path(), CASE), 0);
    assert_eq!(outbox(root.path(), CASE).len(), 1);
}

#[test]
fn an_approval_given_late_yields_exactly_one_event_for_each_record() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let episode_ref = episode_in(root.path(), CASE, &plant, true);
    let run = json!({"run_id": "run-0001", "case_id": CASE, "episode_ref": episode_ref,
                     "verb": "item_execute", "actor": "human:builder", "actor_role": "R-DEV",
                     "started_at": "2026-12-26T09:30:00Z"});
    fs::write(
        root.path().join("cases/case-0001/field-runs.jsonl"),
        format!("{run}\n"),
    )
    .unwrap();
    sea_forge_server::sfwp::case_records::enqueue_run_event(root.path(), CASE, &run).unwrap();
    let rows = outbox(root.path(), CASE);
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|r| r["state"] == "unmapped"), "{rows:?}");

    install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    assert_eq!(reconcile_case(root.path(), CASE), 4);
    assert_eq!(reconcile_case(root.path(), CASE), 0);
    let ids: Vec<String> = reported(root.path(), CASE)
        .into_iter()
        .map(|r| r.0)
        .collect();
    assert_eq!(ids, ["dec-0001", "rec-0001", "rec-0002", "run-0001"]);
    let sink = SpoolSink::new(root.path());
    let deliver = || {
        in_case(root.path(), CASE, "case-keeper", |c| {
            deliver_events(c, &sink)
        })
    };
    assert_eq!(deliver().unwrap(), 4);
    assert_eq!(deliver().unwrap(), 0);
    let spool = root.path().join("interaction-events/case-0001.jsonl");
    assert_eq!(fs::read_to_string(spool).unwrap().lines().count(), 4);
}

#[test]
fn two_worlds_in_one_cell_do_not_leak_into_each_other() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let lab = world("lab", "cd");
    for (name, world_ref) in [("plant-quality", &plant), ("lab", &lab)] {
        install(
            root.path(),
            world_ref,
            &event_map(name, world_ref),
            &binding(name, world_ref),
        );
    }
    episode_in(root.path(), CASE, &plant, false);
    episode_in(root.path(), "case-0002", &lab, false);
    assert_eq!(
        reported(root.path(), CASE),
        [triple(
            "rec-0001",
            "plant-quality::InspectionReport",
            "inspect"
        )]
    );
    assert_eq!(
        reported(root.path(), "case-0002"),
        [triple("rec-0001", "lab::InspectionReport", "inspect")]
    );
    assert_eq!(
        ext(&envelopes_of(root.path(), "case-0002")[0])["world_ref"],
        lab
    );
}

/// Over the socket: the identity gate, admission and a restarted server.
#[cfg(unix)]
mod over_the_socket {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::process::{Child, Stdio};

    struct Server(Child);
    impl Drop for Server {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// A server whose one bound actor is this test's uid, an operator who may
    /// do all three acts in a sole-operator cell. The policy is the configured
    /// one, so the server publishes it as the active policy itself.
    fn start(root: &Path) -> Server {
        fs::write(
            root.join("policy.yaml"),
            policy(
                true,
                "      - {name: sole, actor_role: operator, worlds: [plant-quality], \
                 may: [approve, withdraw]}\n",
            ),
        )
        .unwrap();
        let mut config = ServerConfig {
            socket_path: root.join("s.sock"),
            root: root.to_path_buf(),
            identity: IdentityBindings::local_operator("operator_local"),
            ..ServerConfig::default()
        };
        config.cep_authority.policy = "policy.yaml".into();
        fs::write(
            root.join("server.yaml"),
            serde_json::to_string(&config).unwrap(),
        )
        .unwrap();
        let _ = fs::remove_file(&config.socket_path);
        let server = Server(
            Command::new(env!("CARGO_BIN_EXE_sea-forge-server"))
                .env("SEA_FORGE_ROOT", root)
                .env_remove("SEA_FORGE_SOCKET")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        for _ in 0..500 {
            if UnixStream::connect(&config.socket_path).is_ok() {
                return server;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("the server did not start");
    }

    fn send(root: &Path, request: &Value) -> Value {
        let mut stream = UnixStream::connect(root.join("s.sock")).unwrap();
        stream.write_all(format!("{request}\n").as_bytes()).unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn by(actor_id: &str, mut request: Value, request_id: &str) -> Value {
        request["actor"] = json!({"actor_id": actor_id, "role": "operator"});
        request["request_id"] = json!(request_id);
        request
    }

    fn decisions_in_ledger(root: &Path) -> usize {
        fs::read_to_string(root.join("ledgers/event-bindings/entries.jsonl"))
            .unwrap()
            .lines()
            .count()
    }

    #[test]
    fn the_gate_refuses_strangers_replays_record_once_and_approval_survives_a_restart() {
        let root = cell();
        let plant = world("plant-quality", "ab");
        let server = start(root.path());
        let propose = json!({"verb": "event_binding_propose",
                             "event_map": event_map("plant-quality", &plant),
                             "binding": binding("plant-quality", &plant)});

        let mut anonymous = propose.clone();
        anonymous["request_id"] = json!("p-0");
        let out = send(root.path(), &anonymous);
        assert_eq!(out["error_class"], "identity_required", "{out}");
        let out = send(root.path(), &by("intruder", propose.clone(), "p-0"));
        assert_eq!(out["error_class"], "identity_not_bound", "{out}");
        assert!(!root.path().join("world-event-maps").exists());

        let request = by("operator_local", propose, "p-1");
        let first = send(root.path(), &request);
        assert_eq!(first["ok"], true, "{first}");
        assert_eq!(send(root.path(), &request), first);
        let digest = first["proposal_digest"].as_str().unwrap().to_string();

        let decide = decide_request(&digest, "approve", None);
        let out = send(root.path(), &by("intruder", decide.clone(), "d-1"));
        assert_eq!(out["error_class"], "identity_not_bound", "{out}");
        let request = by("operator_local", decide, "d-2");
        let approved = send(root.path(), &request);
        assert_eq!(approved["state"], "in_force", "{approved}");
        assert_eq!(send(root.path(), &request), approved);
        assert_eq!(decisions_in_ledger(root.path()), 2);

        drop(server);
        let _server = start(root.path());
        assert_eq!(send(root.path(), &request), approved);
        let out = send(root.path(), &json!({"verb": "event_binding_list"}));
        assert_eq!(out["worlds"][0]["in_force"], json!(digest), "{out}");
        episode_in(root.path(), CASE, &plant, false);
        assert_eq!(envelopes_of(root.path(), CASE).len(), 1);
        assert_eq!(decisions_in_ledger(root.path()), 2);
    }
}

// ---------------------------------------------------------------------------
// An event names the actor of the stored record, never whoever retries
// ---------------------------------------------------------------------------

fn actors(root: &Path) -> Vec<(String, Value)> {
    let mut out: Vec<(String, Value)> = envelopes_of(root, CASE)
        .iter()
        .map(|e| {
            let ext = ext(e);
            (
                ext["source"]["record_id"].as_str().unwrap().to_string(),
                ext["actor"].clone(),
            )
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn settle_as(root: &Path, episode_ref: &str, principal: &str, role: &str) {
    let mut request = fixture("valid/request-episode-settled.json");
    request["payload"]["episode_ref"] = json!(episode_ref);
    let index = FileIndex(root.to_path_buf());
    let chain = vec![principal.to_string()];
    let out = append(
        &AppendContext {
            root,
            case_id: CASE,
            principal,
            role,
            chain: &chain,
            rt: &index,
            anchor: None,
            policy: &sea_forge_server::sfwp::case_records::AppendPolicy::NONE,
        },
        &request,
    );
    assert_eq!(out["outcome"], "recorded", "{out}");
}

fn recover_as_the_service(root: &Path) {
    sea_forge_server::sfwp::case_records::recover_for(root, CASE).unwrap();
}

fn run_line(run_id: &str, episode_ref: &str, verb: &str, actor: &str) -> Value {
    json!({"run_id": run_id, "case_id": CASE, "episode_ref": episode_ref, "verb": verb,
           "role": "executor", "actor": actor, "actor_role": "R-DEV",
           "started_at": "2026-12-26T09:30:00Z"})
}

#[test]
fn a_late_approval_recovered_by_the_service_names_who_acted() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let episode_ref = episode_in(root.path(), CASE, &plant, false);
    settle_as(root.path(), &episode_ref, "human:verifier", "R-SO");
    assert!(envelopes_of(root.path(), CASE).is_empty());
    install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    recover_as_the_service(root.path());
    let keeper = json!({"principal": "case-keeper", "role": "operator"});
    let verifier = json!({"principal": "human:verifier", "role": "R-SO"});
    assert_eq!(
        actors(root.path()),
        [
            ("dec-0001".to_string(), verifier.clone()),
            ("rec-0001".to_string(), keeper),
            ("rec-0002".to_string(), verifier),
        ]
    );
}

#[test]
fn recovery_emits_runs_that_have_no_row_but_never_reservations() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    let episode_ref = episode_in(root.path(), CASE, &plant, false);
    let mut unsaid = run_line("run-0003", &episode_ref, "item_execute", "human:builder");
    // the store requires a `verb`; one that names no execution is not one
    unsaid["verb"] = json!("execute");
    let mut roleless = run_line("run-0004", &episode_ref, "item_execute", "human:builder");
    roleless.as_object_mut().unwrap().remove("actor_role");
    let runs: String = [
        run_line("run-0001", &episode_ref, "item_execute", "human:builder"),
        run_line(
            "run-0002",
            &episode_ref,
            "assignment_delegate_admit",
            "agent:w",
        ),
        unsaid,
        roleless,
    ]
    .iter()
    .map(|r| format!("{r}\n"))
    .collect();
    fs::write(root.path().join("cases/case-0001/field-runs.jsonl"), runs).unwrap();
    recover_as_the_service(root.path());
    recover_as_the_service(root.path());
    let run_rows: Vec<(String, String)> = outbox(root.path(), CASE)
        .iter()
        .filter(|r| {
            r["source"]["record_id"]
                .as_str()
                .is_some_and(|id| id.starts_with("run-"))
        })
        .map(|r| {
            (
                r["source"]["record_id"].as_str().unwrap().to_string(),
                r["state"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        run_rows,
        [
            ("run-0001".to_string(), "pending".to_string()),
            ("run-0004".to_string(), "unmapped".to_string()),
        ]
    );
    assert!(last_gap(root.path()).contains("in what role"));
    let run = actors(root.path())
        .into_iter()
        .find(|(id, _)| id == "run-0001")
        .unwrap();
    assert_eq!(
        run.1,
        json!({"principal": "human:builder", "role": "R-DEV"})
    );
}

#[test]
fn a_freeze_completed_by_recovery_is_its_preparers() {
    use sea_forge_server::sfwp::case_records::{append_faulted, Fault};
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    add_case(root.path(), CASE);
    let mut freeze = fixture("valid/request-episode-frozen.json");
    let payload = &mut freeze["payload"];
    payload["reference"]["body"]["world_ref"] = json!(plant);
    let digest =
        sea_forge_server::sfwp::case_records::digest_of(&payload["reference"]["body"]).unwrap();
    let episode_ref = format!("episode:{CASE}:item-03:1@sha256:{digest}");
    payload["digest"] = json!(digest);
    payload["episode_ref"] = json!(episode_ref);
    payload["reference"]["episode_ref"] = json!(episode_ref);
    rt_register_for(root.path(), &freeze);
    in_case(root.path(), CASE, "human:preparer", |c| {
        assert!(append_faulted(c, &freeze, Some(Fault::AfterPrepare)).is_err());
    });
    recover_as_the_service(root.path());
    assert_eq!(
        actors(root.path()),
        [(
            "rec-0001".to_string(),
            json!({"principal": "human:preparer", "role": "operator"})
        )]
    );
}

#[test]
fn a_self_approval_ends_when_the_sole_operator_setting_ends() {
    let root = cell();
    let plant = world("plant-quality", "ab");
    let both =
        "      - {name: both, actor_role: operator, worlds: [plant-quality], may: [approve]}\n";
    let second = person(2004, "human:second", ActorRole::Operator);
    set_policy(root.path(), &policy(true, both));
    let digest = proposed(
        root.path(),
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    let out = decide(root.path(), &author(), &digest, "approve", None);
    assert_eq!(out["state"], "in_force", "{out}");
    assert_eq!(listed(root.path(), &plant)["stands"], true);

    set_policy(root.path(), &policy(false, both));
    episode_in(root.path(), CASE, &plant, false);
    let gap = last_gap(root.path());
    assert!(
        gap.contains("approved by its own proposer, and the active policy no longer has a sole"),
        "{gap}"
    );
    let view = listed(root.path(), &plant);
    assert_eq!(view["stands"], false, "{view}");
    assert!(view["reason"].as_str().unwrap().contains("own proposer"));
    // the proposer still cannot, a second person can, directly
    let out = decide(root.path(), &author(), &digest, "approve", Some(&digest));
    assert_eq!(out["error_class"], "event_binding_denied", "{out}");
    let out = decide(root.path(), &second, &digest, "approve", Some(&digest));
    assert_eq!(out["state"], "in_force", "{out}");
    assert_eq!(listed(root.path(), &plant)["stands"], true);
    assert_eq!(reconcile_case(root.path(), CASE), 1);
}

#[test]
fn a_later_proposal_by_the_approver_does_not_make_it_a_self_approval() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let map = event_map("plant-quality", &plant);
    let bound = binding("plant-quality", &plant);
    let digest = install(root.path(), &plant, &map, &bound);
    // the steward, in a role that may propose, proposes what they approved
    let out = propose(
        root.path(),
        &person(2002, "human:steward", ActorRole::Operator),
        &map,
        &bound,
    );
    assert_eq!(out["state"], "in_force", "{out}");
    episode_in(root.path(), CASE, &plant, false);
    assert_eq!(envelopes_of(root.path(), CASE).len(), 1);
    assert_eq!(listed(root.path(), &plant)["stands"], true);
    // and a standing approval is not given twice
    let other = person(2005, "human:other", ActorRole::DataSteward);
    let out = decide(root.path(), &other, &digest, "approve", Some(&digest));
    assert_eq!(out["error_class"], "event_binding_conflict", "{out}");
}

#[test]
fn an_approval_whose_role_lost_its_grant_can_be_given_again() {
    let root = governed_cell();
    let plant = world("plant-quality", "ab");
    let digest = install(
        root.path(),
        &plant,
        &event_map("plant-quality", &plant),
        &binding("plant-quality", &plant),
    );
    set_policy(
        root.path(),
        "version: \"0.1\"\nrules: []\npolicy_surfaces:\n  event_bindings:\n    grants:\n      \
         - {name: s, actor_role: R-SO, worlds: [plant-quality], may: [approve]}\n",
    );
    assert_eq!(listed(root.path(), &plant)["stands"], false);
    let officer = person(2003, "human:officer", ActorRole::SecurityOfficer);
    let out = decide(root.path(), &officer, &digest, "approve", Some(&digest));
    assert_eq!(out["state"], "in_force", "{out}");
    let view = listed(root.path(), &plant);
    assert_eq!(view["stands"], true, "{view}");
    assert_eq!(view["proposals"][0]["state"], "in_force");
}

/// Records written before `role` was stored: a settlement takes its decision's
/// role, and a freeze, which has none to take, is a gap.
#[test]
fn a_stored_record_without_a_role_is_never_given_an_invented_one() {
    let root = freeze_and_settle();
    let dir = root.path().join("cases/case-0001");
    let digest = sea_forge_server::sfwp::case_records::digest_of;
    let mut prev = "0".repeat(64);
    let mut out = String::new();
    for line in fs::read_to_string(dir.join("field-records.jsonl"))
        .unwrap()
        .lines()
    {
        // re-chained, as an honest older writer would have left it
        let mut r: Value = serde_json::from_str(line).unwrap();
        let record = r.as_object_mut().unwrap();
        record.remove("role");
        record.remove("hash");
        r["prev_hash"] = json!(prev);
        r["hash"] = json!(digest(&r).unwrap());
        prev = r["hash"].as_str().unwrap().to_string();
        out.push_str(&format!("{r}\n"));
    }
    fs::write(dir.join("field-records.jsonl"), out).unwrap();
    let _ = fs::remove_file(root.path().join(".case-index/case-0001.json"));
    fs::remove_file(dir.join("field-interaction-outbox.jsonl")).unwrap();
    with_ctx(root.path(), reconcile_events).unwrap();
    let settler = actors(root.path())
        .into_iter()
        .find(|(id, _)| id == "rec-0002")
        .unwrap();
    assert_eq!(
        settler.1,
        json!({"principal": "human:verifier", "role": "operator"})
    );
    let rows = outbox(root.path(), CASE);
    let freeze = rows.iter().find(|r| r["source"]["record_id"] == "rec-0001");
    let freeze = freeze.unwrap();
    assert_eq!(freeze["state"], "unmapped", "{freeze}");
    assert!(freeze["reason"].as_str().unwrap().contains("in what role"));
}
