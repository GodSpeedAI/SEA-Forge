//! WP-14 part 2 / AT-05 (SEA-Forge half): semantic exhaust for
//! `case.record.append`. Every case ledger record and every authority decision
//! on the path yields exactly one schema-valid interaction event through a
//! durable outbox; delivery failure never blocks the write; replay is idempotent.

use sea_forge_server::sfwp::case_records::{append, AppendContext, FileIndex};
use sea_forge_server::sfwp::interaction_events::{
    declaration_key, deliver_events, reconcile_events, InteractionSink, SpoolSink, EXTENSION_SCHEMA,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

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
// Worlds other than the built-in one: operator-installed event maps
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
    json!({"schema_version": "sea-forge-event-binding/v1", "world_ref": world_ref,
           "approved_by": "human:operator", "approved_at": "2026-12-26T09:00:00Z",
           "bindings": {
               "episode.frozen": {"operation": "inspect"},
               "run.started": {"operation": "inspect"},
               "episode.settled": {"operation": "sign_off"},
               "decision.no_self_settlement": {
                   "semantic_ref": format!("{namespace}::separate_review"),
                   "operation": "refuse_self_review"}}})
}

fn map_dir(root: &Path, world_ref: &str) -> PathBuf {
    root.join("world-event-maps")
        .join(world_ref.split_once("@sha256:").unwrap().1)
}

fn install(root: &Path, world_ref: &str, map: &Value, bound: &Value) {
    let dir = map_dir(root, world_ref);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("event-map.json"), map.to_string()).unwrap();
    fs::write(dir.join("binding.json"), bound.to_string()).unwrap();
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
fn a_second_world_emits_from_its_installed_map() {
    let root = cell();
    let plant = world("plant-quality", "ab");
    install(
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
    let limits: Vec<String> = envelopes_of(root.path(), CASE)
        .iter()
        .map(|e| e["boundary_record"]["limitations"][0].to_string())
        .collect();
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
    let root = cell();
    let sop = world("godspeed-fde-sop", "ab");
    install(
        root.path(),
        &sop,
        &event_map("godspeed-fde-sop", &sop),
        &binding("godspeed-fde-sop", &sop),
    );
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

/// Each refusal records its own reason on the gap row and emits nothing; the
/// corrected map then yields exactly one event.
#[test]
fn every_refusal_is_a_gap_with_its_own_reason() {
    let root = cell();
    let plant = world("plant-quality", "ab");
    episode_in(root.path(), CASE, &plant, false);
    let dir = map_dir(root.path(), &plant);
    let good_map = event_map("plant-quality", &plant);
    let good = binding("plant-quality", &plant);
    let other = world("plant-quality", "cd");

    let refused = |expect: &str| {
        reconcile_case(root.path(), CASE);
        let rows = outbox(root.path(), CASE);
        let last = rows.last().unwrap();
        assert_eq!(last["state"], "unmapped", "{rows:?}");
        let reason = last["reason"].as_str().unwrap();
        assert!(reason.contains(expect), "want {expect:?}, got {reason:?}");
        assert!(reason.contains(&plant), "{reason}");
        // an unchanged refusal is not recorded twice
        let count = rows.len();
        assert_eq!(reconcile_case(root.path(), CASE), 0);
        assert_eq!(outbox(root.path(), CASE).len(), count);
    };
    refused("no event map is installed");

    let edit = |base: &Value, f: &dyn Fn(&mut Value)| {
        let mut v = base.clone();
        f(&mut v);
        v
    };
    let case = |map: &Value, bound: &Value, expect: &str| {
        install(root.path(), &plant, map, bound);
        refused(expect);
    };
    case(
        &edit(&good_map, &|m| m["world_ref"] = json!(other)),
        &good,
        "event-map.json names",
    );
    case(
        &good_map,
        &edit(&good, &|b| b["world_ref"] = json!(other)),
        "binding.json names",
    );
    case(
        &edit(&good_map, &|m| m["schema_version"] = json!("v2")),
        &good,
        "event-map.json has an unknown schema_version",
    );
    case(
        &good_map,
        &edit(&good, &|b| b["schema_version"] = json!("v2")),
        "binding.json has an unknown schema_version",
    );
    case(
        &good_map,
        &edit(&good, &|b| {
            b["bindings"]
                .as_object_mut()
                .unwrap()
                .remove("episode.frozen");
        }),
        "no binding for episode.frozen",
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
            b["bindings"]["episode.frozen"]["semantic_ref"] = json!("plant-quality::Ghost")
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
        &good_map,
        &edit(&good, &|b| b["approved_by"] = json!("")),
        "empty approved_by",
    );
    case(
        &good_map,
        &edit(&good, &|b| b["approved_at"] = json!("yesterday")),
        "approved_at is not an RFC3339 time",
    );

    install(root.path(), &plant, &good_map, &good);
    let huge = format!("{good_map}{}", " ".repeat(1024 * 1024));
    fs::write(dir.join("event-map.json"), huge).unwrap();
    refused("event-map.json is larger than 1 MiB");

    fs::remove_file(dir.join("event-map.json")).unwrap();
    refused("event-map.json is missing");

    #[cfg(unix)]
    {
        let elsewhere = root.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).unwrap();
        fs::write(elsewhere.join("event-map.json"), good_map.to_string()).unwrap();
        fs::write(elsewhere.join("binding.json"), good.to_string()).unwrap();
        std::os::unix::fs::symlink(elsewhere.join("event-map.json"), dir.join("event-map.json"))
            .unwrap();
        refused("event-map.json is a symlink");
        fs::remove_dir_all(&dir).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &dir).unwrap();
        refused("is a symlink");
        fs::remove_file(&dir).unwrap();
    }

    assert!(envelopes_of(root.path(), CASE).is_empty());
    install(root.path(), &plant, &good_map, &good);
    assert_eq!(reconcile_case(root.path(), CASE), 1);
    assert_eq!(envelopes_of(root.path(), CASE).len(), 1);
}

#[test]
fn a_name_the_schema_rejects_is_a_gap_not_an_event() {
    let root = cell();
    let plant = world("plant-quality", "ab");
    let spaced = "plant-quality::Inspection Report";
    let mut map = event_map("plant-quality", &plant);
    map["operations"][0]["semantic_ref"] = json!(spaced);
    map["operations"][0]["declaration_key"] = json!(key(spaced));
    install(root.path(), &plant, &map, &binding("plant-quality", &plant));
    episode_in(root.path(), CASE, &plant, false);
    let rows = outbox(root.path(), CASE);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["state"], "unmapped");
    assert!(rows[0]["reason"]
        .as_str()
        .unwrap()
        .contains("the schema rejects"));
}

#[test]
fn a_map_for_a_superseded_world_does_not_cover_the_new_one() {
    let root = cell();
    let old = world("plant-quality", "ab");
    let new = world("plant-quality", "cd");
    install(
        root.path(),
        &old,
        &event_map("plant-quality", &old),
        &binding("plant-quality", &old),
    );
    episode_in(root.path(), CASE, &new, false);
    assert!(envelopes_of(root.path(), CASE).is_empty());
    // copying the old files into the new digest's directory does not help
    install(
        root.path(),
        &new,
        &event_map("plant-quality", &old),
        &binding("plant-quality", &old),
    );
    reconcile_case(root.path(), CASE);
    assert!(envelopes_of(root.path(), CASE).is_empty());
    let rows = outbox(root.path(), CASE);
    assert!(rows.last().unwrap()["reason"]
        .as_str()
        .unwrap()
        .contains("stale"));
}

#[test]
fn a_map_installed_late_yields_exactly_one_event_for_each_record() {
    let root = cell();
    let plant = world("plant-quality", "ab");
    let episode_ref = episode_in(root.path(), CASE, &plant, true);
    let run = json!({"run_id": "run-0001", "case_id": CASE, "episode_ref": episode_ref,
                     "verb": "execute", "started_at": "2026-12-26T09:30:00Z"});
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
    let root = cell();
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
