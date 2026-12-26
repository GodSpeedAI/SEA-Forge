#![cfg(unix)]
//! SFWP case mutation and execution verbs over a real socket (T04, P2).
//!
//! Every test here drives the real server over its Unix socket on a temp
//! cell and asserts the *durable* effect: the exact `TraceKind` deltas in
//! `case-events.jsonl` (and the run `trace.jsonl` where the episode writes
//! its own events), plus ledger/plan/approval effects where applicable.
//! Refusals assert the absence of the write, not just the error text.
//!
//! The teeth named in the plan live here too:
//! - a `case.add_item` that would create a cycle is refused with `plan.json`
//!   byte-identical and no `PlanMutated`;
//! - the proposer of a discretionary item cannot resolve the approval gating
//!   it (`sod_violation`, `approvals.jsonl` unchanged);
//! - a subscriber killed mid-stream and resumed from its last cursor sees no
//!   gaps and no duplicates, with cursors monotonic.

use sea_forge_server::identity::{IdentityBinding, IdentityBindings};
use sea_forge_server::{run, ServerConfig};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{unix::OwnedReadHalf, unix::OwnedWriteHalf, UnixStream};

#[path = "support/authenticated.rs"]
mod authenticated;

// ---------------------------------------------------------------------------
// Harness (mirrors conformance_approvals / conformance_identity)
// ---------------------------------------------------------------------------

fn boot_config(root: &Path, identity: IdentityBindings) -> ServerConfig {
    // Short, because a deep temp path overflows `sun_path` (cell contract).
    let socket = std::env::temp_dir().join(format!(
        "sf-t04b-{}-{}.sock",
        std::process::id(),
        root.file_name().unwrap().to_string_lossy()
    ));
    ServerConfig {
        socket_path: socket,
        root: root.to_path_buf(),
        identity,
        ..ServerConfig::default()
    }
}

async fn boot(identity: IdentityBindings) -> (tempfile::TempDir, PathBuf) {
    let (root, socket, _server) = boot_stoppable(identity).await;
    (root, socket)
}

/// As [`boot`], with the server's task for a test that boots many and stops
/// each one before the next.
async fn boot_stoppable(
    identity: IdentityBindings,
) -> (tempfile::TempDir, PathBuf, tokio::task::JoinHandle<()>) {
    let root = tempfile::tempdir().unwrap();
    let config = boot_config(root.path(), identity);
    let socket = config.socket_path.clone();
    let server = tokio::spawn(async move {
        let _ = run(config).await;
    });
    for _ in 0..500 {
        if socket.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(socket.exists(), "server socket never appeared");
    (root, socket, server)
}

async fn stop(server: tokio::task::JoinHandle<()>) {
    server.abort();
    let _ = server.await;
}

fn local_operator() -> IdentityBindings {
    IdentityBindings::local_operator("operator_local")
}

/// Configured proposer and executor. The multi-actor control authenticates
/// each with an independent private capability; shared UID is not identity.
fn two_actors() -> IdentityBindings {
    let uid = sea_forge_server::identity::current_uid().expect("uid must be readable");
    // One uid, one actor: operator_a is the uid's direct principal; operator_b
    // has no OS principal and authenticates with its own workload capability.
    IdentityBindings {
        bindings: vec![
            IdentityBinding {
                uid: Some(uid),
                sid: None,
                actor_id: "operator_a".into(),
                roles: vec![sea_forge_core::types::ActorRole::Operator],
            },
            IdentityBinding {
                uid: None,
                sid: None,
                actor_id: "operator_b".into(),
                roles: vec![sea_forge_core::types::ActorRole::Operator],
            },
        ],
    }
}

struct Client {
    writer: OwnedWriteHalf,
    reader: BufReader<OwnedReadHalf>,
}

impl Client {
    async fn connect(socket: &Path) -> Self {
        let (reader, writer) = UnixStream::connect(socket).await.unwrap().into_split();
        Self {
            writer,
            reader: BufReader::new(reader),
        }
    }

    async fn call(&mut self, value: Value) -> Value {
        let line = format!("{value}\n");
        self.writer.write_all(line.as_bytes()).await.unwrap();
        self.writer.flush().await.unwrap();
        let mut line = String::new();
        let n = tokio::time::timeout(Duration::from_secs(30), self.reader.read_line(&mut line))
            .await
            .expect("read timed out")
            .unwrap();
        assert!(n > 0, "connection closed unexpectedly");
        serde_json::from_str(line.trim()).unwrap()
    }

    /// `call`, but tolerating (and returning) unsolicited event frames that
    /// arrive before the response — `events.subscribe` writes its replay
    /// burst onto the connection before the ack, so a resubscribe response
    /// is never the first line after a non-empty replay.
    async fn call_among_events(&mut self, value: Value) -> (Value, Vec<Value>) {
        let line = format!("{value}\n");
        self.writer.write_all(line.as_bytes()).await.unwrap();
        self.writer.flush().await.unwrap();
        let mut events = Vec::new();
        loop {
            let mut line = String::new();
            let n = tokio::time::timeout(Duration::from_secs(30), self.reader.read_line(&mut line))
                .await
                .expect("read timed out")
                .unwrap();
            assert!(n > 0, "connection closed unexpectedly");
            let parsed: Value = serde_json::from_str(line.trim()).unwrap();
            if parsed["type"] == "event" {
                events.push(parsed["event"].clone());
                continue;
            }
            return (parsed, events);
        }
    }

    /// Read the next unsolicited `{"type":"event",...}` line, polling until
    /// the deadline. Frames are published concurrently with responses, so a
    /// subscriber must tolerate waiting for them. A quiet read window sends
    /// a cheap inspect ping: the connection's request-line timeout would
    /// otherwise close a listener that only ever listens.
    async fn next_event(&mut self, want_kind: &str) -> Value {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        loop {
            let mut line = String::new();
            let read = tokio::time::timeout(
                Duration::from_millis(1500),
                self.reader.read_line(&mut line),
            )
            .await;
            let n = match read {
                Ok(Ok(n)) => n,
                Ok(Err(error)) => panic!("read error while waiting for {want_kind}: {error}"),
                Err(_) => {
                    assert!(
                        tokio::time::Instant::now() < deadline,
                        "timed out waiting for event {want_kind}"
                    );
                    self.writer
                        .write_all(b"{\"verb\":\"system_describe\"}\n")
                        .await
                        .unwrap();
                    self.writer.flush().await.unwrap();
                    continue;
                }
            };
            assert!(n > 0, "connection closed while waiting for {want_kind}");
            let value: Value = serde_json::from_str(line.trim()).unwrap();
            if value["type"] == "event" && value["event"]["kind"] == want_kind {
                return value["event"].clone();
            }
        }
    }
}

/// The policy spelling the conformance suites use: a minimal bundle allowing
/// exactly the reserved actions and command verdicts under test.
fn write_policy(root: &Path, name: &str, rules: &str) -> String {
    let path = root.join(name);
    fs::write(&path, format!("version: \"0.1\"\nrules:\n{rules}")).unwrap();
    name.to_string()
}

const ALLOW_RULES: &str = "  - name: allow-command\n    verdict: allow\n    actor_role: operator\n    operation_kind: execute_command\n    argv0: sea-forge\n";
const ESCALATE_RULES: &str = "  - name: escalate-command\n    verdict: escalate\n    actor_role: operator\n    operation_kind: execute_command\n    argv0: sea-forge\n";
const REOPEN_RULE: &str = "  - name: allow-reopen\n    verdict: allow\n    actor_role: operator\n    operation_kind: case_reopen\n";
const ADD_ITEM_RULE: &str = "  - name: allow-propose\n    verdict: allow\n    actor_role: operator\n    operation_kind: discretionary_task_add\n";
const TERMINATE_RULE: &str = "  - name: allow-terminate\n    verdict: allow\n    actor_role: operator\n    operation_kind: case_terminate\n";
const HUMAN_TASK_RULE: &str = "  - name: allow-human-task\n    verdict: allow\n    actor_role: operator\n    operation_kind: human_task_completion\n";

fn full_policy(root: &Path) -> String {
    write_policy(
        root,
        "policy.yaml",
        &format!("{ALLOW_RULES}{REOPEN_RULE}{ADD_ITEM_RULE}{TERMINATE_RULE}{HUMAN_TASK_RULE}"),
    )
}

/// An absolute path named `sea-forge` that resolves to *this* test binary —
/// the intersection of the two argv0 constraints (policy match on the file
/// name, `untrusted_executable` on the canonical path) that makes a real
/// sandboxed episode executable in a test.
fn trusted_self_executable(dir: &Path) -> PathBuf {
    let link = dir.join("sea-forge");
    // Idempotent: several fixtures in one test ask for the same link.
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(std::env::current_exe().expect("current_exe"), &link)
        .expect("link the test binary as sea-forge");
    link
}

fn actor_block(actor_id: &str) -> Value {
    json!({"actor_id": actor_id, "role": "operator"})
}

/// Arguments that make the libtest harness exit 0 without running anything.
const EXIT_ZERO: &[&str] = &["--exact", "__no_test_matches_this_name__"];

fn execute_operation(dir: &Path) -> Value {
    let mut argv = vec![trusted_self_executable(dir).to_string_lossy().into_owned()];
    argv.extend(EXIT_ZERO.iter().map(|arg| (*arg).to_owned()));
    json!({"kind": "execute_command", "argv": argv, "cwd": "."})
}

/// A plan whose single SandboxedTask carries `manual_activation`: submit
/// enables it and parks, which is exactly the state `case.advance` and
/// `item.execute` exist to drive (D-3).
fn manual_sandbox_plan(dir: &Path) -> Value {
    json!({
        "version": "0.2",
        "plan_id": "plan_t04b",
        "case_id": "case_placeholder",
        "run_id": "run_placeholder",
        "intent_id": "int_t04b",
        "items": [{
            "plan_item_id": "task",
            "name": "sandboxed",
            "operations": [execute_operation(dir)],
            "entry_criteria": [], "exit_criteria": [],
            "settlement_criteria": {"require_exit_zero": true},
            "item_kind": "sandboxed_task",
            "markers": {"required": true, "manual_activation": true},
            "max_instances": 1,
            "depends_on": []
        }],
        "template_ref": null,
        "job_contract_ref": null
    })
}

/// A plan with one human task: submit parks it with `ItemActivated
/// {"human_task": true}` awaiting `human_task.complete`.
fn human_task_plan() -> Value {
    json!({
        "version": "0.2",
        "plan_id": "plan_t04b_judge",
        "case_id": "case_placeholder",
        "run_id": "run_placeholder",
        "intent_id": "int_t04b_judge",
        "items": [{
            "plan_item_id": "judge",
            "name": "sign off",
            "operations": [],
            "entry_criteria": [], "exit_criteria": [],
            "settlement_criteria": {"required_artifacts": [], "required_declarations": [], "require_approval": true},
            "item_kind": "human_task",
            "markers": {"required": true},
            "max_instances": 1,
            "depends_on": []
        }],
        "template_ref": null,
        "job_contract_ref": null
    })
}

/// Submit a plan over the socket and return the parked case id.
async fn submit_plan(client: &mut Client, root: &Path, plan: Value, policy: &str) -> String {
    let plan_path = root.join("plan-t04b.json");
    fs::write(&plan_path, serde_json::to_vec(&plan).unwrap()).unwrap();
    let response = client
        .call(json!({
            "verb": "submit",
            "plan": "plan-t04b.json",
            "policy": policy,
            "entity": "operator_local",
            "process": "test",
            "timeout": 60,
            "request_id": format!("req-submit-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    response["case_id"]
        .as_str()
        .unwrap_or_else(|| panic!("submit did not return a case_id: {response}"))
        .to_owned()
}

fn line_nonce() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    COUNTER.fetch_add(1, Ordering::SeqCst)
}

fn case_events(root: &Path, case_id: &str) -> Vec<Value> {
    read_jsonl(&root.join("cases").join(case_id).join("case-events.jsonl"))
}

/// Reads the records of a JSONL file that a live server may still be appending
/// to. The writer emits each record and then its `\n` as separate writes, so a
/// trailing fragment without `\n` can be a record still in flight and is
/// ignored. Every newline-terminated line must parse: a malformed complete
/// line is a real bug and panics.
fn read_jsonl(path: &Path) -> Vec<Value> {
    parse_complete_jsonl(&fs::read(path).unwrap_or_default())
}

fn parse_complete_jsonl(bytes: &[u8]) -> Vec<Value> {
    let complete = match bytes.iter().rposition(|byte| *byte == b'\n') {
        Some(last_newline) => &bytes[..=last_newline],
        None => &[],
    };
    String::from_utf8_lossy(complete)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[cfg(test)]
mod read_jsonl_tests {
    use super::parse_complete_jsonl;
    use serde_json::json;

    #[test]
    fn complete_lines_parse() {
        let parsed = parse_complete_jsonl(b"{\"kind\":\"a\"}\n\n{\"kind\":\"b\"}\n");
        assert_eq!(parsed, vec![json!({"kind": "a"}), json!({"kind": "b"})]);
    }

    #[test]
    fn trailing_partial_line_is_ignored() {
        let parsed = parse_complete_jsonl(b"{\"kind\":\"a\"}\n{\"kind\":\"b\", \"x\":\"cut");
        assert_eq!(parsed, vec![json!({"kind": "a"})]);
        assert!(parse_complete_jsonl(b"{\"kind\":\"partial\"}").is_empty());
        assert!(parse_complete_jsonl(b"").is_empty());
    }

    #[test]
    #[should_panic]
    fn malformed_complete_line_panics() {
        parse_complete_jsonl(b"{\"kind\":\"a\"}\n{\"kind\":\n");
    }
}

fn kinds_of(events: &[Value]) -> Vec<String> {
    events
        .iter()
        .map(|event| event["kind"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// The kinds of one run directory's `trace.jsonl` (the newest run).
fn latest_run_trace_kinds(root: &Path, case_id: &str) -> Vec<String> {
    let latest = latest_run_dir(root, case_id).expect("at least one run directory");
    kinds_of(&read_jsonl(&latest.join("trace.jsonl")))
}

/// One JSON record from the newest run directory, for assertion context.
fn latest_run_json(root: &Path, case_id: &str, file: &str) -> String {
    match latest_run_dir(root, case_id) {
        Some(dir) => fs::read_to_string(dir.join(file)).unwrap_or_else(|_| "<missing>".into()),
        None => "<no run dir>".into(),
    }
}

fn latest_run_dir(root: &Path, case_id: &str) -> Option<PathBuf> {
    let runs = root.join("cases").join(case_id).join("runs");
    let mut dirs: Vec<PathBuf> = fs::read_dir(&runs)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .collect();
    dirs.sort();
    dirs.pop()
}

fn case_state(root: &Path, case_id: &str) -> String {
    let case: Value = serde_json::from_slice(
        &fs::read(root.join("cases").join(case_id).join("case.json")).unwrap(),
    )
    .unwrap();
    case["state"].as_str().unwrap().to_owned()
}

// ---------------------------------------------------------------------------
// case.add_item
// ---------------------------------------------------------------------------

/// Happy path: exactly one `PlanMutated`, with the verified actor as the
/// proposer of record, and the item durably in `plan.json`.
#[tokio::test]
async fn case_add_item_appends_exactly_one_plan_mutated_with_the_verified_proposer() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        human_task_plan(),
        &policy,
    )
    .await;

    let response = client
        .call(json!({
            "verb": "case_add_item",
            "case_id": case_id,
            "item": {
                "plan_item_id": "extra",
                "name": "discretionary",
                "operations": [],
                "entry_criteria": [], "exit_criteria": [],
                "settlement_criteria": {"required_artifacts": [], "required_declarations": [], "require_approval": true},
                "item_kind": "human_task",
                "markers": {"required": false},
                "max_instances": 1,
                "depends_on": []
            },
            "policy": policy,
            "request_id": format!("req-add-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;

    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(response["proposed_by"], "operator_local", "{response}");

    // The durable delta: one PlanMutated, nothing else.
    let events = case_events(root.path(), &case_id);
    let delta = &events[events.len() - 1..];
    assert_eq!(kinds_of(delta), vec!["plan_mutated"], "delta {delta:?}");
    assert_eq!(delta[0]["plan_item_id"], "extra");
    assert_eq!(delta[0]["actor_id"], "operator_local");

    // The plan carries the item with the proposer binding.
    let plan: Value = serde_json::from_slice(
        &fs::read(root.path().join("cases").join(&case_id).join("plan.json")).unwrap(),
    )
    .unwrap();
    let item = plan["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["plan_item_id"] == "extra")
        .expect("proposed item is in the durable plan");
    assert_eq!(item["proposed_by"], "operator_local");
}

/// Tooth: a proposal that would close a sentry cycle is refused with
/// `plan.json` byte-identical and no `PlanMutated` anywhere.
#[tokio::test]
async fn case_add_item_cycle_refusal_leaves_the_plan_byte_identical() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        human_task_plan(),
        &policy,
    )
    .await;

    let plan_path = root.path().join("cases").join(&case_id).join("plan.json");
    let before = fs::read(&plan_path).unwrap();
    let events_before = case_events(root.path(), &case_id).len();

    // A self-dependency closes a cycle in the sentry graph.
    let response = client
        .call(json!({
            "verb": "case_add_item",
            "case_id": case_id,
            "item": {
                "plan_item_id": "cyclic",
                "name": "cyclic",
                "operations": [],
                "entry_criteria": [], "exit_criteria": [],
                "settlement_criteria": {"required_artifacts": [], "required_declarations": [], "require_approval": true},
                "item_kind": "human_task",
                "markers": {"required": false},
                "max_instances": 1,
                "depends_on": ["cyclic"]
            },
            "policy": policy,
            "request_id": format!("req-add-cycle-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;

    assert_eq!(response["error_class"], "plan_cycle_error", "{response}");
    assert_eq!(fs::read(&plan_path).unwrap(), before, "plan.json changed");
    let events_after = case_events(root.path(), &case_id);
    assert_eq!(events_after.len(), events_before, "an event was appended");
    assert!(
        !kinds_of(&events_after).contains(&"plan_mutated".to_owned()),
        "a refused proposal emitted PlanMutated"
    );
}

// ---------------------------------------------------------------------------
// case.reopen / case.terminate
// ---------------------------------------------------------------------------

/// Reopen after a real closure appends exactly one `CaseReopened` and
/// reactivates the case; reopening an active case is refused with no write.
#[tokio::test]
async fn case_reopen_appends_case_reopened_only_after_closure() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        human_task_plan(),
        &policy,
    )
    .await;

    // Close the case for real: complete its human task.
    let complete = client
        .call(json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "judge",
            "justification": "reviewed and accepted",
            "policy": policy,
            "request_id": format!("req-htc-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(complete["ok"], true, "{complete}");
    assert_eq!(case_state(root.path(), &case_id), "completed");

    // An active... no: a *completed* case reopens. An attempt before closure
    // is exercised below on a second case.
    let reopen = client
        .call(json!({
            "verb": "case_reopen",
            "case_id": case_id,
            "reason": "late evidence arrived",
            "policy": policy,
            "request_id": format!("req-reopen-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(reopen["ok"], true, "{reopen}");
    assert_eq!(reopen["case_state"], "active");

    let events = case_events(root.path(), &case_id);
    assert_eq!(
        kinds_of(&events),
        vec![
            "case_created",
            "item_activated",
            "human_task_completed",
            "case_closed",
            "case_reopened"
        ],
        "full case history must be exactly the documented kinds"
    );
    assert_eq!(case_state(root.path(), &case_id), "active");
    // The requester's reason is part of the durable record, not just of the request.
    let reopened = events.last().unwrap();
    assert_eq!(reopened["payload"]["reason"], "late evidence arrived");
    assert_eq!(reopened["payload"]["requested_by"], "operator_local");

    // Reopening an already-active case is refused with no new event.
    let refused = client
        .call(json!({
            "verb": "case_reopen",
            "case_id": case_id,
            "policy": policy,
            "request_id": format!("req-reopen-2-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert!(
        refused["error"]
            .as_str()
            .unwrap_or_default()
            .contains("only closed cases can be reopened"),
        "{refused}"
    );
    assert_eq!(case_events(root.path(), &case_id).len(), events.len());
}

/// Terminate on an active case appends exactly one `CaseTerminated`, marks
/// the case Terminated with the operator close reason, and refuses a
/// completed case.
#[tokio::test]
async fn case_terminate_appends_case_terminated_on_an_active_case() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        manual_sandbox_plan(root.path()),
        &policy,
    )
    .await;
    assert_eq!(case_state(root.path(), &case_id), "active");

    let events_before = case_events(root.path(), &case_id).len();
    let response = client
        .call(json!({
            "verb": "case_terminate",
            "case_id": case_id,
            "reason": "superseded by case-2",
            "policy": policy,
            "request_id": format!("req-terminate-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(response["case_state"], "terminated");

    let events = case_events(root.path(), &case_id);
    assert_eq!(
        events.len(),
        events_before + 1,
        "exactly one event appended"
    );
    assert_eq!(
        kinds_of(&events)[events.len() - 1..],
        vec!["case_terminated"]
    );
    assert_eq!(case_state(root.path(), &case_id), "terminated");

    let case: Value = serde_json::from_slice(
        &fs::read(root.path().join("cases").join(&case_id).join("case.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        case["close_reason"],
        "operator_terminated:superseded by case-2"
    );

    // A terminated case is not terminable again.
    let refused = client
        .call(json!({
            "verb": "case_terminate",
            "case_id": case_id,
            "reason": "again",
            "policy": policy,
            "request_id": format!("req-terminate-2-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert!(
        refused["error"]
            .as_str()
            .unwrap_or_default()
            .contains("only active cases can be terminated"),
        "{refused}"
    );
    assert_eq!(case_events(root.path(), &case_id).len(), events.len());
}

// ---------------------------------------------------------------------------
// case.advance / item.execute (a real sandboxed episode)
// ---------------------------------------------------------------------------

/// The parked manual-activation item runs for real: the case delta is
/// exactly the engine's documented sequence and the run trace carries the
/// episode's own events, including the captured artifacts.
#[tokio::test]
async fn case_advance_runs_a_parked_sandboxed_item_end_to_end() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        manual_sandbox_plan(root.path()),
        &policy,
    )
    .await;

    // Submit parked the case at the enabled manual item.
    assert_eq!(
        kinds_of(&case_events(root.path(), &case_id)),
        vec!["case_created", "item_enabled"]
    );

    let response = client
        .call(json!({
            "verb": "case_advance",
            "case_id": case_id,
            "policy": policy,
            "timeout": 60,
            "request_id": format!("req-advance-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(
        response["state"],
        "completed",
        "advance response {response}; latest settlement {}",
        latest_run_json(root.path(), &case_id, "settlement.json")
    );
    assert_eq!(response["episodes"].as_array().unwrap().len(), 1);
    assert_eq!(response["episodes"][0]["item_id"], "task");
    assert_eq!(
        response["episodes"][0]["settlement_status"],
        "accepted",
        "settlement {}",
        latest_run_json(root.path(), &case_id, "settlement.json")
    );

    // The case-events delta: activate → settle → complete (+ milestone) →
    // close. SettlementRecorded and MilestoneAchieved are engine semantics
    // (`apply_episode_completion`), not inventions of this verb.
    assert_eq!(
        kinds_of(&case_events(root.path(), &case_id)),
        vec![
            "case_created",
            "item_enabled",
            "item_activated",
            "settlement_recorded",
            "item_completed",
            "milestone_achieved",
            "case_closed"
        ]
    );
    assert_eq!(case_state(root.path(), &case_id), "completed");

    // The run's own trace: authority → workspace → command → artifacts.
    assert_eq!(
        latest_run_trace_kinds(root.path(), &case_id),
        vec![
            "authority_evaluated",
            "workspace_created",
            "command_started",
            "command_finished",
            "artifact_captured",
            "artifact_captured"
        ]
    );
}

/// `item.execute` scopes the same engine to one item, and refuses an item
/// that is not ready (unknown, or already terminal) with no writes.
#[tokio::test]
async fn item_execute_scopes_to_one_item_and_refuses_non_ready_targets() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        manual_sandbox_plan(root.path()),
        &policy,
    )
    .await;

    // Unknown item: refused before anything is appended.
    let unknown = client
        .call(json!({
            "verb": "item_execute",
            "case_id": case_id,
            "item_id": "does-not-exist",
            "policy": policy,
            "timeout": 60,
            "request_id": format!("req-exec-1-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert!(
        unknown["error"]
            .as_str()
            .unwrap_or_default()
            .contains("not in the plan"),
        "{unknown}"
    );
    assert_eq!(
        kinds_of(&case_events(root.path(), &case_id)),
        vec!["case_created", "item_enabled"]
    );

    let response = client
        .call(json!({
            "verb": "item_execute",
            "case_id": case_id,
            "item_id": "task",
            "policy": policy,
            "timeout": 60,
            "request_id": format!("req-exec-2-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(response["state"], "completed", "{response}");
    assert_eq!(
        kinds_of(&case_events(root.path(), &case_id)),
        vec![
            "case_created",
            "item_enabled",
            "item_activated",
            "settlement_recorded",
            "item_completed",
            "milestone_achieved",
            "case_closed"
        ]
    );

    // The item is terminal now: executing it again is refused with no writes.
    let spent = client
        .call(json!({
            "verb": "item_execute",
            "case_id": case_id,
            "item_id": "task",
            "policy": policy,
            "timeout": 60,
            "request_id": format!("req-exec-3-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert!(
        spent["error"]
            .as_str()
            .unwrap_or_default()
            .contains("not ready"),
        "{spent}"
    );
    assert_eq!(case_events(root.path(), &case_id).len(), 7);
}

// ---------------------------------------------------------------------------
// human_task.complete
// ---------------------------------------------------------------------------

#[tokio::test]
async fn human_task_complete_closes_the_case_and_mandates_a_justification() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        human_task_plan(),
        &policy,
    )
    .await;

    // Missing justification: refused, no event, case unchanged.
    let missing = client
        .call(json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "judge",
            "justification": "",
            "policy": policy,
            "request_id": format!("req-htc-1-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert!(
        missing["error"]
            .as_str()
            .unwrap_or_default()
            .contains("non-empty justification"),
        "{missing}"
    );
    assert_eq!(
        kinds_of(&case_events(root.path(), &case_id)),
        vec!["case_created", "item_activated"]
    );

    let response = client
        .call(json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "judge",
            "justification": "reviewed and accepted",
            "policy": policy,
            "request_id": format!("req-htc-2-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(response["exit_code"], 0);

    assert_eq!(
        kinds_of(&case_events(root.path(), &case_id)),
        vec![
            "case_created",
            "item_activated",
            "human_task_completed",
            "case_closed"
        ]
    );
    assert_eq!(case_state(root.path(), &case_id), "completed");

    let completion = &case_events(root.path(), &case_id)[2];
    assert_eq!(completion["payload"]["note"], "reviewed and accepted");
}

#[tokio::test]
async fn human_task_complete_refuses_stale_expected_digest_and_preconditions_without_side_effect() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        human_task_plan(),
        &policy,
    )
    .await;

    let overview = client
        .call(json!({
            "verb": "case_get_overview",
            "case_id": case_id,
        }))
        .await;
    let current_digest = overview["digest"]["expected_digest"]
        .as_str()
        .expect("case_get_overview must return digest.expected_digest")
        .to_string();

    // 1. Stale top-level `expected_digest`: refused as stale, zero side effects.
    let stale_shorthand = client
        .call(json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "judge",
            "justification": "stale shorthand",
            "policy": policy,
            "request_id": format!("req-htc-stale-1-{}", line_nonce()),
            "expected_digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(
        stale_shorthand["outcome"], "rejected_as_stale",
        "{stale_shorthand}"
    );
    assert_eq!(stale_shorthand["code"], "precondition_failed");
    assert_eq!(
        stale_shorthand["changed_records"][0]["ref"],
        format!("case:{case_id}")
    );
    assert_eq!(
        stale_shorthand["changed_records"][0]["current_digest"],
        current_digest
    );
    assert_eq!(
        kinds_of(&case_events(root.path(), &case_id)),
        vec!["case_created", "item_activated"]
    );

    // 2. Stale `preconditions` bundle: refused as stale, zero side effects.
    let stale_bundle = client
        .call(json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "judge",
            "justification": "stale bundle",
            "policy": policy,
            "request_id": format!("req-htc-stale-2-{}", line_nonce()),
            "preconditions": {
                "records": [{
                    "ref": format!("case:{case_id}"),
                    "expected_digest": "sha256:1111111111111111111111111111111111111111111111111111111111111111",
                }]
            },
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(
        stale_bundle["outcome"], "rejected_as_stale",
        "{stale_bundle}"
    );
    assert_eq!(
        kinds_of(&case_events(root.path(), &case_id)),
        vec!["case_created", "item_activated"]
    );

    // 3. Matching `expected_digest` and `preconditions`: succeeds and closes the case.
    let ok = client
        .call(json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "judge",
            "justification": "confirmed at current digest",
            "policy": policy,
            "request_id": format!("req-htc-ok-{}", line_nonce()),
            "expected_digest": current_digest,
            "preconditions": {
                "records": [{
                    "ref": format!("case:{case_id}"),
                    "expected_digest": current_digest,
                }]
            },
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(case_state(root.path(), &case_id), "completed");
}

/// Seed a minimal **suspended** Field Case (`fde.field_case@1`) the way the
/// FDE scenario harness (`conformance_fde_scenarios.rs`) seeds one: a strict
/// case store — case.json with a lifecycle state, a plan carrying the Field
/// template ref, the case document, and one hash-chained case-level `suspend`
/// disposition — and no ledger. The store layout is what `load_verified`
/// verifies (Seed::new + field_case_document + `Seed::push`).
fn seed_suspended_field_case(root: &Path, case_id: &str, item_id: &str) {
    let zero = "0".repeat(64);
    let dir = root.join("cases").join(case_id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("case.json"),
        json!({"version": "0.2", "case_id": case_id, "state": "active",
               "plan_ref": "plan_seed", "run_ids": [], "stages": [],
               "created_at": "2026-11-15T08:00:00Z", "closed_at": null})
        .to_string(),
    )
    .unwrap();
    fs::write(dir.join("case-events.jsonl"), "").unwrap();
    fs::write(
        dir.join("plan.json"),
        json!({"version": "0.2", "plan_id": "plan_seed", "case_id": case_id,
               "run_id": "run_seed", "intent_id": "int_seed",
               "items": [{
                   "plan_item_id": item_id, "name": item_id,
                   "settlement_criteria": {"required_artifacts": [], "required_declarations": []},
                   "item_kind": "human_task", "markers": {"required": true}
               }],
               "template_ref": "fde.field_case@1"})
        .to_string(),
    )
    .unwrap();
    let mut doc = sea_forge_core::field_case::opened_document(case_id);
    doc["revision"] = json!(1);
    fs::write(
        dir.join("field_case.json"),
        serde_json::to_vec_pretty(&doc).unwrap(),
    )
    .unwrap();
    let mut record = json!({"kind": "disposition.recorded", "level": "case",
                            "disposition": "suspend", "idempotency_key": "seed-suspend"});
    record["payload"] = json!({"level": "case", "disposition": "suspend",
                               "rationale": "seed", "approval_ref": "appr-seed"});
    record["seq"] = json!(1);
    record["record_id"] = json!("rec-0001");
    record["prev_hash"] = json!(zero);
    record["recorded_at"] = json!("2026-11-15T08:00:00.000Z");
    let mut body = record.clone();
    body.as_object_mut().unwrap().remove("hash");
    record["hash"] = json!(sea_forge_server::sfwp::case_records::digest_of(&body).unwrap());
    fs::write(dir.join("field-records.jsonl"), format!("{record}\n")).unwrap();
}

/// A Field Case that is suspended **and** carries a stale `expected_digest`
/// answers the structured `rejected_as_stale` / `precondition_failed`, never
/// the admission gate's `CASE_SUSPENDED`: the digest check runs before the
/// episode admission, so the stale refusal is not shadowed by the lifecycle
/// refusal and no admission is recorded for a request that is stale anyway.
/// Omitted preconditions still hit the lifecycle refusal (control below), and
/// a stale request writes nothing.
#[tokio::test(flavor = "multi_thread")]
async fn human_task_complete_answers_rejected_as_stale_on_a_suspended_field_case() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let case_id = "case-0001";
    seed_suspended_field_case(root.path(), case_id, "task-a");
    let records_path = root
        .path()
        .join("cases")
        .join(case_id)
        .join("field-records.jsonl");
    let events_path = root
        .path()
        .join("cases")
        .join(case_id)
        .join("case-events.jsonl");
    let records_before = fs::read(&records_path).unwrap();
    let mut client = Client::connect(&socket).await;

    // Control: with no preconditions the suspended case is refused by the
    // admission gate, exactly as before.
    let suspended = client
        .call(json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "task-a",
            "justification": "suspended anyway",
            "policy": policy,
            "request_id": format!("req-htc-susp-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(suspended["code"], "CASE_SUSPENDED", "{suspended}");

    // Stale digest: the structured stale answer, not the gate refusal.
    let stale = client
        .call(json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "task-a",
            "justification": "stale on a suspended case",
            "policy": policy,
            "request_id": format!("req-htc-stale-susp-{}", line_nonce()),
            "expected_digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(stale["outcome"], "rejected_as_stale", "{stale}");
    assert_eq!(stale["code"], "precondition_failed");
    assert_eq!(
        stale["changed_records"][0]["ref"],
        format!("case:{case_id}")
    );
    assert!(stale["changed_records"][0]["current_digest"].is_null());

    // No side effect: the case store is untouched.
    assert_eq!(fs::read(&records_path).unwrap(), records_before);
    assert_eq!(
        fs::read(&events_path).unwrap(),
        b"",
        "an event was appended"
    );
}

/// A `policy_bundle_digest` pin is enforced, not silently accepted. A pin that
/// differs from the active policy is stale, names the active digest and writes
/// nothing; a retry pinning that digest completes the task.
#[tokio::test(flavor = "multi_thread")]
async fn human_task_complete_enforces_the_policy_bundle_digest() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        human_task_plan(),
        &policy,
    )
    .await;
    let pin = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
    let complete = |digest: &str| {
        json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "judge",
            "justification": "pinned a policy digest",
            "policy": policy,
            "request_id": format!("req-htc-policy-{}", line_nonce()),
            "preconditions": {"policy_bundle_digest": digest, "records": []},
            "actor": actor_block("operator_local"),
        })
    };
    let completed = || {
        kinds_of(&case_events(root.path(), &case_id)).contains(&"human_task_completed".to_owned())
    };

    let response = client.call(complete(pin)).await;
    assert_eq!(response["outcome"], "rejected_as_stale", "{response}");
    assert_eq!(response["code"], "precondition_failed");
    assert_eq!(response["changed_records"][0]["ref"], "policy_bundle");
    assert_eq!(response["changed_records"][0]["expected_digest"], pin);
    assert!(
        !completed(),
        "a stale policy pin must not complete the task"
    );

    let active = response["changed_records"][0]["current_digest"]
        .as_str()
        .unwrap_or_else(|| panic!("the refusal names the active digest: {response}"))
        .to_owned();
    let response = client.call(complete(&active)).await;
    assert_ne!(response["outcome"], "rejected_as_stale", "{response}");
    assert!(
        completed(),
        "the active digest completes the task: {response}"
    );
}

/// The pre-check answers "stale" and nothing else. A request whose policy
/// path is invalid is not stale, even when it also pins a digest: the verb
/// answers it with the policy error, as it did before the pre-check existed.
#[tokio::test(flavor = "multi_thread")]
async fn human_task_complete_with_an_invalid_policy_path_is_not_answered_as_stale() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        human_task_plan(),
        &policy,
    )
    .await;

    let response = client
        .call(json!({
            "verb": "human_task_complete",
            "case_id": case_id,
            "item_id": "judge",
            "justification": "an invalid policy path is not staleness",
            "policy": "/etc/passwd",
            "request_id": format!("req-htc-policy-path-{}", line_nonce()),
            "preconditions": {
                "policy_bundle_digest": "sha256:2222222222222222222222222222222222222222222222222222222222222222",
                "records": [],
            },
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_ne!(response["outcome"], "rejected_as_stale", "{response}");
    assert!(response.get("error").is_some(), "{response}");
    assert!(
        !kinds_of(&case_events(root.path(), &case_id)).contains(&"human_task_completed".to_owned()),
        "an invalid policy path must not complete the task"
    );
}

/// Regression (#268 review, item 3): the `case.add_item` check and its commit
/// run inside ONE cross-process `CaseLock` acquisition. A competing writer
/// that takes the case lock directly — exactly what a concurrent CLI process
/// is — cannot land between the precondition check and the commit: while the
/// request is parked at the check, the writer is still blocked; after the
/// request commits, the writer proceeds and its item is durable (nothing
/// clobbered), with its `plan_mutated` landing after the request's.
#[tokio::test(flavor = "multi_thread")]
async fn case_add_item_holds_the_cross_process_case_lock_across_check_and_commit() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let case_id = {
        let mut client = Client::connect(&socket).await;
        submit_plan(
            client_ref(&mut client),
            root.path(),
            human_task_plan(),
            &policy,
        )
        .await
    };

    let pause = sea_forge_server::pause_after_add_item_policy_load(root.path());
    let request_socket = socket.clone();
    let request_policy = policy.clone();
    let request_case = case_id.clone();
    let request = tokio::spawn(async move {
        let mut client = Client::connect(&request_socket).await;
        client
            .call(json!({
                "verb": "case_add_item",
                "case_id": request_case,
                "item": {
                    "plan_item_id": "extra",
                    "name": "discretionary",
                    "operations": [],
                    "entry_criteria": [], "exit_criteria": [],
                    "settlement_criteria": {"required_artifacts": [], "required_declarations": [], "require_approval": true},
                    "item_kind": "human_task",
                    "markers": {"required": false},
                    "max_instances": 1,
                    "depends_on": []
                },
                "policy": request_policy,
                "request_id": format!("req-lock-add-{}", line_nonce()),
                "actor": actor_block("operator_local"),
            }))
            .await
    });
    tokio::time::timeout(Duration::from_secs(30), pause.reached.notified())
        .await
        .expect("the request reached its pause");

    // The competing writer: exactly what a concurrent CLI process is — no
    // server lock, the cross-process CaseLock taken by the write itself. It
    // answers once its commit has landed, with the commit's result.
    let writer_root = root.path().to_path_buf();
    let writer_policy = root.path().join(&policy);
    let writer_case = case_id.clone();
    let (done_tx, mut done_rx) = tokio::sync::oneshot::channel::<Result<(), String>>();
    std::thread::spawn(move || {
        let written = (|| -> Result<(), String> {
            let _lock = sea_forge_case_runner::case_ops::case_guard::CaseLock::acquire(
                &writer_root.join("cases").join(&writer_case),
            )
            .map_err(|error| format!("acquire the case lock: {}", error.into_error()))?;
            let item: sea_forge_core::types::PlanItem = serde_json::from_value(json!({
                "plan_item_id": "cli_extra",
                "name": "cli item",
                "operations": [],
                "entry_criteria": [], "exit_criteria": [],
                "settlement_criteria": {"required_artifacts": [], "required_declarations": [], "require_approval": true},
                "item_kind": "human_task",
                "markers": {"required": false},
                "max_instances": 1,
                "depends_on": []
            }))
            .map_err(|error| error.to_string())?;
            sea_forge_case_runner::case_ops::propose_item_with(
                &writer_root,
                &writer_policy,
                "operator_cli",
                &writer_case,
                item,
                &mut |_| {},
            )
            .map(|_| ())
            .map_err(|error| format!("commit the item: {error}"))
        })();
        let _ = done_tx.send(written);
    });

    // While the request holds the lock, the writer cannot land its commit. The
    // request is resumed before that is asserted: a regression then fails
    // here, instead of leaving the request parked and the test hanging.
    let during_request = tokio::time::timeout(Duration::from_millis(500), &mut done_rx).await;
    pause.resume.notify_one();
    during_request.expect_err("a competing writer committed during the request");

    let response = tokio::time::timeout(Duration::from_secs(30), request)
        .await
        .expect("the request finished")
        .unwrap();
    assert_eq!(response["ok"], true, "{response}");

    // Now the writer proceeds, and its commit lands after the request's.
    let written = tokio::time::timeout(Duration::from_secs(30), &mut done_rx)
        .await
        .expect("the competing writer finished after the request")
        .expect("the competing writer answered");
    written.expect("the competing writer's commit succeeded");

    // Both items durable, the request's commit preceding the writer's.
    let plan: Value = serde_json::from_slice(
        &fs::read(root.path().join("cases").join(&case_id).join("plan.json")).unwrap(),
    )
    .unwrap();
    let item_ids: Vec<&str> = plan["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item["plan_item_id"].as_str())
        .collect();
    assert!(item_ids.contains(&"extra"), "plan {plan}");
    assert!(item_ids.contains(&"cli_extra"), "plan {plan}");
    let plan_mutated: Vec<String> = case_events(root.path(), &case_id)
        .iter()
        .filter(|event| event["kind"] == "plan_mutated")
        .map(|event| {
            event["plan_item_id"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(plan_mutated, vec!["extra", "cli_extra"], "{plan_mutated:?}");
    sea_forge_ledger::LedgerStream::open(root.path(), format!("case-{case_id}"), "test-observer")
        .unwrap()
        .verify()
        .unwrap();
}

// ---------------------------------------------------------------------------
// artifact.get
// ---------------------------------------------------------------------------

#[tokio::test]
async fn artifact_get_returns_content_addressed_bytes_and_refuses_unknown_digests() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut client),
        root.path(),
        manual_sandbox_plan(root.path()),
        &policy,
    )
    .await;
    let advance = client
        .call(json!({
            "verb": "case_advance",
            "case_id": case_id,
            "policy": policy,
            "timeout": 60,
            "request_id": format!("req-adv-art-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(advance["ok"], true, "{advance}");

    // The digest the kernel's own artifact store committed for stdout.
    let runs = root.path().join("cases").join(&case_id).join("runs");
    let mut dirs: Vec<PathBuf> = fs::read_dir(&runs)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    dirs.sort();
    let evidence = read_jsonl(&dirs.last().unwrap().join("evidence.jsonl"));
    let artifact_record = evidence
        .iter()
        .find(|record| {
            record["kind"] == "artifact"
                && record["uri"]
                    .as_str()
                    .unwrap_or_default()
                    .ends_with("stdout.txt")
        })
        .expect("the episode captured stdout as an evidence artifact");
    let digest = artifact_record["sha256"].as_str().unwrap().to_owned();
    let expected_bytes =
        fs::read(dirs.last().unwrap().join("artifacts").join("stdout.txt")).unwrap();

    // Inspect verb: no actor block required.
    let fetched = client
        .call(json!({"verb": "artifact_get", "digest": digest}))
        .await;
    assert_eq!(fetched["digest"], digest, "{fetched}");
    assert_eq!(fetched["uri"], "artifacts/stdout.txt");
    assert_eq!(fetched["run_id"], artifact_record["run_id"]);
    assert_eq!(fetched["evidence_id"], artifact_record["evidence_id"]);
    let content = fetched["content"].as_str().unwrap().as_bytes().to_vec();
    assert_eq!(
        content, expected_bytes,
        "content-addressed bytes must match"
    );

    // Wrong digest: a typed refusal, not a wildcard read.
    let wrong = client
        .call(json!({"verb": "artifact_get", "digest": "b".repeat(64)}))
        .await;
    assert!(
        wrong["error"]
            .as_str()
            .unwrap_or_default()
            .contains("artifact_not_found"),
        "{wrong}"
    );

    // Malformed digest: refused before touching disk.
    let malformed = client
        .call(json!({"verb": "artifact_get", "digest": "not-a-digest"}))
        .await;
    assert!(
        malformed["error"]
            .as_str()
            .unwrap_or_default()
            .contains("malformed artifact digest"),
        "{malformed}"
    );
}

// ---------------------------------------------------------------------------
// Tooth: the proposer cannot resolve its own discretionary item's approval
// ---------------------------------------------------------------------------

/// operator_a proposes a discretionary sandboxed item; operator_b executes
/// it under an escalating policy (so the episode opens an approval whose
/// requester is operator_b); operator_a then tries to resolve the approval
/// and is refused as an SoD violation with `approvals.jsonl` unchanged.
#[tokio::test]
async fn the_proposer_cannot_resolve_its_own_discretionary_items_approval() {
    let root = tempfile::tempdir().unwrap();
    let mut cell = authenticated::Cell::start(boot_config(root.path(), two_actors())).await;
    let proposer_identity =
        authenticated::principal("operator_a", sea_forge_core::types::ActorRole::Operator);
    let executor_identity =
        authenticated::principal("operator_b", sea_forge_core::types::ActorRole::Operator);
    let escalate = write_policy(
        root.path(),
        "escalate.yaml",
        &format!("{ESCALATE_RULES}{ADD_ITEM_RULE}"),
    );
    // Submit the parked case as operator_a.
    let plan_path = root.path().join("plan-sod.json");
    fs::write(
        &plan_path,
        serde_json::to_vec(&manual_sandbox_plan(root.path())).unwrap(),
    )
    .unwrap();
    let submit_request = json!({
        "verb": "submit",
        "plan": "plan-sod.json",
        "policy": escalate,
        "entity": "operator_a",
        "process": "test",
        "timeout": 60,
        "request_id": format!("req-sod-submit-{}", line_nonce()),
        "actor": actor_block("operator_a"),
    });
    let mut proposer = cell.connect_for(&proposer_identity, &submit_request).await;
    let submitted = proposer.call(submit_request).await;
    let case_id = submitted["case_id"].as_str().expect("case_id").to_owned();

    // operator_a proposes a discretionary sandboxed item (auto-activatable).
    let proposed = cell
        .call_for(
            &proposer_identity,
            json!({
                "verb": "case_add_item",
                "case_id": case_id,
                "item": {
                    "plan_item_id": "disc",
                    "name": "discretionary",
                    "operations": [execute_operation(root.path())],
                    "entry_criteria": [], "exit_criteria": [],
                    "settlement_criteria": {"require_exit_zero": true},
                    "item_kind": "sandboxed_task",
                    "markers": {"required": false},
                    "max_instances": 1,
                    "depends_on": []
                },
                "policy": escalate,
                "request_id": format!("req-sod-add-{}", line_nonce()),
                "actor": actor_block("operator_a"),
            }),
        )
        .await;
    assert_eq!(proposed["ok"], true, "{proposed}");
    assert_eq!(proposed["proposed_by"], "operator_a");

    // operator_b executes it; the escalate verdict opens an approval whose
    // requester is operator_b (the episode's entity).
    let execution_request = json!({
        "verb": "item_execute",
        "case_id": case_id,
        "item_id": "disc",
        "policy": escalate,
        "timeout": 60,
        "request_id": format!("req-sod-exec-{}", line_nonce()),
        "actor": actor_block("operator_b"),
    });
    let case_ledger_path = root
        .path()
        .join("ledgers")
        .join(format!("case-{case_id}"))
        .join("entries.jsonl");
    let before_impersonation = fs::read(&case_ledger_path).unwrap();
    let switched = proposer.call(execution_request.clone()).await;
    assert_eq!(switched["error_class"], "identity_authentication_refused");
    let mut public = Client::connect(&cell.socket).await;
    let impersonated = public.call(execution_request.clone()).await;
    assert_eq!(
        impersonated["error_class"],
        "identity_authentication_refused"
    );
    assert_eq!(fs::read(&case_ledger_path).unwrap(), before_impersonation);
    let mut executor = cell
        .connect_for(&executor_identity, &execution_request)
        .await;
    let executed = executor.call(execution_request).await;
    assert_eq!(executed["ok"], true, "{executed}");
    assert_eq!(executed["episodes"][0]["settlement_status"], "escalated");

    let listed = executor
        .call(json!({"verb": "approval_list", "case_id": case_id}))
        .await;
    let approval_id = listed["approvals"][0]["approval_id"]
        .as_str()
        .unwrap_or_else(|| panic!("no pending approval: {listed}"))
        .to_owned();

    let approvals_path = root.path().join("approvals.jsonl");
    let before = fs::read(&approvals_path).unwrap();

    // The proposer tries to resolve its own item's approval.
    let refused = cell
        .call_for(
            &proposer_identity,
            json!({
                "verb": "approval_decide",
                "case_id": case_id,
                "approval_id": approval_id,
                "decision": "approve",
                "note": "trust me",
                "request_id": format!("req-sod-decide-{}", line_nonce()),
                "actor": actor_block("operator_a"),
            }),
        )
        .await;
    assert_eq!(refused["error_class"], "sod_violation", "{refused}");
    assert!(
        refused["error"]
            .as_str()
            .unwrap_or_default()
            .contains("cannot resolve an approval"),
        "{refused}"
    );
    assert_eq!(
        fs::read(&approvals_path).unwrap(),
        before,
        "a refused resolution must leave approvals.jsonl unchanged"
    );
    sea_forge_ledger::LedgerStream::open(root.path(), format!("case-{case_id}"), "test-observer")
        .unwrap()
        .verify()
        .unwrap();
    cell.verify_authentication();
    println!(
        "MIGRATED_CASE_SOD {}",
        json!({"proposed_by":proposed["proposed_by"],"execution_status":executed["episodes"][0]["settlement_status"],"proposer_refusal":refused["error_class"],"public_impersonation":impersonated["error_class"],"same_connection_switch":switched["error_class"],"approvals_journal_unchanged":true,"case_ledger_verified":true})
    );
    cell.shutdown().await;
}

// ---------------------------------------------------------------------------
// Tooth: subscriber kill + resume from cursor
// ---------------------------------------------------------------------------

/// A subscriber sees frames in cursor order as mutations happen; after being
/// killed and resubscribed from its last seen cursor, replay has no gaps and
/// no duplicates, and every cursor is monotonic — cross-checked against the
/// durable ledger order via `events.get_range`.
#[tokio::test]
async fn subscriber_kill_and_resume_replays_without_gaps_or_duplicates() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());

    let mut subscriber = Client::connect(&socket).await;
    let subscribe = subscriber.call(json!({"verb": "events_subscribe"})).await;
    assert_eq!(subscribe["ok"], true, "{subscribe}");
    let replayed_before: usize = subscribe["replayed"].as_u64().unwrap() as usize;

    // A mutation happens; the subscriber receives its trace frame live.
    let mut operator = Client::connect(&socket).await;
    let case_id = submit_plan(
        client_ref(&mut operator),
        root.path(),
        manual_sandbox_plan(root.path()),
        &policy,
    )
    .await;
    let add = operator
        .call(json!({
            "verb": "case_add_item",
            "case_id": case_id,
            "item": {
                "plan_item_id": "extra",
                "name": "discretionary",
                "operations": [],
                "entry_criteria": [], "exit_criteria": [],
                "settlement_criteria": {"required_artifacts": [], "required_declarations": [], "require_approval": true},
                "item_kind": "human_task",
                "markers": {"required": false},
                "max_instances": 1,
                "depends_on": []
            },
            "policy": policy,
            "request_id": format!("req-sub-add-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(add["ok"], true, "{add}");

    let frame = subscriber.next_event("case.trace.plan_mutated").await;
    assert_eq!(frame["case_id"], case_id.as_str());
    assert_eq!(frame["detail"]["kind"], "plan_mutated");
    assert_eq!(frame["detail"]["plan_item_id"], "extra");
    let last_seen = frame["cursor"].as_str().unwrap().to_owned();
    let first_batch_cursors = vec![last_seen.clone()];

    // Kill the subscriber mid-stream (drop the connection entirely).
    drop(subscriber);

    // More durable mutations happen while nobody is subscribed.
    let terminate = operator
        .call(json!({
            "verb": "case_terminate",
            "case_id": case_id,
            "reason": "operator chose to stop here",
            "policy": policy,
            "request_id": format!("req-sub-term-{}", line_nonce()),
            "actor": actor_block("operator_local"),
        }))
        .await;
    assert_eq!(terminate["ok"], true, "{terminate}");

    // Resubscribe from the last seen cursor. The replay burst lands on the
    // wire before the subscribe ack, so drain the replayed frames from the
    // stream and pair them with the response.
    let mut resumed = Client::connect(&socket).await;
    let (resubscribe, replayed_frames) = resumed
        .call_among_events(json!({"verb": "events_subscribe", "from_cursor": last_seen}))
        .await;
    assert_eq!(resubscribe["ok"], true, "{resubscribe}");
    let replayed = resubscribe["replayed"].as_u64().unwrap() as usize;
    assert!(
        replayed >= 1,
        "the terminated frame must be replayed: {resubscribe}"
    );
    assert_eq!(
        replayed_frames.len(),
        replayed,
        "replayed count must equal the frames delivered before the ack"
    );
    assert_eq!(
        replayed_frames[0]["kind"], "case.trace.case_terminated",
        "replay must lead with the frame the killed subscriber missed"
    );

    // No gaps and no duplicates: combine what the first subscriber saw live
    // with what the resubscription replayed, and compare against the durable
    // ledger order from `events.get_range` starting at the same cursor.
    let range = resumed
        .call(json!({"verb": "events_get_range", "from_cursor": last_seen}))
        .await;
    let ledger_order: Vec<String> = range["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|frame| frame["cursor"].as_str().unwrap().to_owned())
        .collect();
    assert!(
        !ledger_order.is_empty(),
        "ledger must hold the missed frames"
    );
    assert_eq!(
        ledger_order.len(),
        ledger_order
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        "durable ledger itself must not repeat cursors"
    );

    // The replayed burst is a prefix of the durable order and contains the
    // terminated trace frame.
    let replayed = resubscribe["replayed"].as_u64().unwrap() as usize;
    assert!(replayed <= ledger_order.len());
    let replayed_cursors = &ledger_order[..replayed];
    let combined: Vec<String> = first_batch_cursors
        .into_iter()
        .chain(replayed_cursors.iter().cloned())
        .collect();
    let unique: std::collections::HashSet<&String> = combined.iter().collect();
    assert_eq!(
        unique.len(),
        combined.len(),
        "duplicate cursors after resume: {combined:?}"
    );
    for pair in combined.windows(2) {
        assert!(
            pair[0] < pair[1],
            "cursors must be strictly monotonic across the resume: {combined:?}"
        );
    }
    assert_eq!(
        ledger_order[0], replayed_cursors[0],
        "replay must start at the first durable frame after the cursor"
    );

    // The missed mutation is in the replay, in durable order.
    let resumed_frame = &replayed_frames[0];
    assert_eq!(resumed_frame["case_id"], case_id.as_str());
    assert_eq!(resumed_frame["detail"]["kind"], "case_terminated");
    assert!(resumed_frame["cursor"].as_str().unwrap() > last_seen.as_str());

    // Sanity: the subscriber attached to a fresh cell, so its initial
    // subscribe had nothing to replay — every frame it saw was live.
    assert_eq!(replayed_before, 0, "{subscribe}");
}

/// A tiny helper so `submit_plan` can borrow the same client the test holds.
fn client_ref(client: &mut Client) -> &mut Client {
    client
}

/// Regression (#268 review, item 3): the `human_task.complete` check and the
/// completion run inside ONE cross-process `CaseLock` acquisition. While the
/// request is parked after its check, a writer that takes the case lock the way
/// a concurrent CLI process does stays blocked.
#[tokio::test(flavor = "multi_thread")]
async fn human_task_complete_holds_the_cross_process_case_lock_across_check_and_completion() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    let case_id = {
        let mut client = Client::connect(&socket).await;
        submit_plan(
            client_ref(&mut client),
            root.path(),
            human_task_plan(),
            &policy,
        )
        .await
    };

    let pause = sea_forge_server::pause_after_human_task_policy_load(root.path());
    let request_socket = socket.clone();
    let request_policy = policy.clone();
    let request_case = case_id.clone();
    let request = tokio::spawn(async move {
        let mut client = Client::connect(&request_socket).await;
        client
            .call(json!({
                "verb": "human_task_complete",
                "case_id": request_case,
                "item_id": "judge",
                "justification": "checked and completed under one lock",
                "policy": request_policy,
                "request_id": format!("req-lock-htc-{}", line_nonce()),
                "actor": actor_block("operator_local"),
                "preconditions": {"records": []},
            }))
            .await
    });
    tokio::time::timeout(Duration::from_secs(30), pause.reached.notified())
        .await
        .expect("the request reached its pause");

    let case_dir = root.path().join("cases").join(&case_id);
    let (done_tx, mut done_rx) = tokio::sync::oneshot::channel::<bool>();
    std::thread::spawn(move || {
        let lock = sea_forge_case_runner::case_ops::case_guard::CaseLock::acquire(&case_dir);
        let _ = done_tx.send(lock.is_ok());
    });

    // Resume before asserting, so a regression fails here instead of hanging.
    let during_request = tokio::time::timeout(Duration::from_millis(500), &mut done_rx).await;
    pause.resume.notify_one();
    during_request.expect_err("a competing writer took the case lock during the request");

    let response = tokio::time::timeout(Duration::from_secs(30), request)
        .await
        .expect("the request finished")
        .unwrap();
    assert_eq!(response["ok"], true, "{response}");
    let locked = tokio::time::timeout(Duration::from_secs(30), done_rx)
        .await
        .expect("the competing writer got the lock after the request")
        .expect("the competing writer answered");
    assert!(locked);
}

// ---------------------------------------------------------------------------
// Model of a precondition-carrying request (#268, all review rounds)
//
// request x case state x policy file rewritten between the load and the check.
// The order under test is: stale, then admission and authorization, then write,
// all against one locked case and one loaded policy.
// ---------------------------------------------------------------------------

/// A policy that grants neither of the two actions under test.
const DENY_RULES: &str = ALLOW_RULES;
const GARBAGE: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pin {
    Absent,
    /// The digest of the policy file as the server loads it.
    Loaded,
    /// The digest of the file the policy is rewritten to after the load.
    Rewritten,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Records {
    Absent,
    /// Sixteen current records: the cap, which `expected_digest` is outside.
    Full,
    Stale,
    OverCap,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shorthand {
    Absent,
    Current,
    Stale,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rewrite {
    None,
    /// Allow on load, deny in the file afterwards.
    Revoked,
    /// Deny on load, allow in the file afterwards.
    Granted,
    /// There is no policy file to load.
    Missing,
}

#[derive(Debug, PartialEq)]
enum Expected {
    Refused,
    Stale(Vec<&'static str>),
    Suspended,
    Unauthorized,
    Unloadable,
    Written,
}

#[derive(Clone, Copy, Debug)]
struct Row {
    suspended: bool,
    pin: Pin,
    records: Records,
    shorthand: Shorthand,
    rewrite: Rewrite,
}

fn expected(row: Row) -> Expected {
    // A pin cannot be checked against a policy that did not load.
    if row.rewrite == Rewrite::Missing && row.pin != Pin::Absent {
        return Expected::Unloadable;
    }
    if row.records == Records::OverCap {
        return Expected::Refused;
    }
    let mut changed = Vec::new();
    if row.records == Records::Stale {
        changed.push("case");
    }
    if row.shorthand == Shorthand::Stale {
        changed.push("case");
    }
    if row.pin == Pin::Rewritten {
        changed.push("policy_bundle");
    }
    if !changed.is_empty() {
        Expected::Stale(changed)
    } else if row.suspended {
        Expected::Suspended
    } else if matches!(row.rewrite, Rewrite::Granted | Rewrite::Revoked) {
        // What the loaded policy did not grant, or the file no longer does.
        Expected::Unauthorized
    } else if row.rewrite == Rewrite::Missing {
        Expected::Unloadable
    } else {
        Expected::Written
    }
}

/// The bytes of the request's policy file before and after the rewrite.
fn policy_texts(rewrite: Rewrite) -> (String, String) {
    let allow = format!("{ALLOW_RULES}{ADD_ITEM_RULE}{HUMAN_TASK_RULE}");
    let other = format!("{allow}{REOPEN_RULE}");
    match rewrite {
        Rewrite::None | Rewrite::Missing => (allow, other),
        Rewrite::Revoked => (allow, DENY_RULES.to_string()),
        Rewrite::Granted => (DENY_RULES.to_string(), allow),
    }
}

fn digest_of_policy(root: &Path, rules: &str) -> String {
    let name = write_policy(root, "digest-probe.yaml", rules);
    let mut bundle = sea_forge_authority::AuthorityPolicyBundle::load(&root.join(name)).unwrap();
    bundle.refresh_policy_bundle_hash().unwrap();
    bundle.policy_bundle_hash.unwrap()
}

fn assert_refusal(row: &dyn std::fmt::Debug, want: &Expected, response: &Value) {
    match want {
        Expected::Stale(refs) => {
            assert_eq!(
                response["outcome"], "rejected_as_stale",
                "{row:?}: {response}"
            );
            let got: Vec<&str> = response["changed_records"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["ref"].as_str().unwrap().split(':').next().unwrap())
                .collect();
            assert_eq!(&got, refs, "{row:?}: {response}");
        }
        Expected::Suspended => {
            assert_eq!(response["code"], "CASE_SUSPENDED", "{row:?}: {response}")
        }
        Expected::Refused => assert!(
            response["error"]
                .as_str()
                .is_some_and(|e| e.contains("too many precondition records")),
            "{row:?}: {response}"
        ),
        // The denial's own words: a decision, a human completion, an added item.
        Expected::Unauthorized => assert!(
            response["error"].as_str().is_some_and(|e| {
                e.contains("approval resolution is not authorized by policy")
                    || e.contains("authority decision does not grant this action")
            }),
            "{row:?}: {response}"
        ),
        Expected::Unloadable => assert_eq!(
            response["error_class"], "missing_config_error",
            "{row:?}: {response}"
        ),
        Expected::Written => assert_eq!(response["ok"], true, "{row:?}: {response}"),
    }
}

async fn run_completion(row: Row) {
    let (root, socket, server) = boot_stoppable(local_operator()).await;
    let setup_policy = full_policy(root.path());
    let mut client = Client::connect(&socket).await;
    let case_id = if row.suspended {
        let case_id = "case-model".to_string();
        seed_suspended_field_case(root.path(), &case_id, "judge");
        // The seeded store has no ledger; give the case a digest to be current.
        sea_forge_ledger::LedgerStream::open(root.path(), format!("case-{case_id}"), "seed")
            .unwrap()
            .commit_typed("seed", vec![], &json!({}), vec![])
            .unwrap();
        case_id
    } else {
        submit_plan(
            client_ref(&mut client),
            root.path(),
            human_task_plan(),
            &setup_policy,
        )
        .await
    };
    let (loaded, rewritten) = policy_texts(row.rewrite);
    let rewritten_digest = digest_of_policy(root.path(), &rewritten);
    let loaded_digest = digest_of_policy(root.path(), &loaded);
    let policy = if row.rewrite == Rewrite::Missing {
        "absent-policy.yaml".to_string()
    } else {
        write_policy(root.path(), "request-policy.yaml", &loaded)
    };
    let request = |expected_digest: Option<&str>, preconditions: Value| {
        let mut request = json!({
            "verb": "human_task_complete", "case_id": case_id, "item_id": "judge",
            "justification": "model", "policy": policy,
            "request_id": format!("req-model-{}", line_nonce()),
            "preconditions": preconditions, "actor": actor_block("operator_local"),
        });
        if let Some(digest) = expected_digest {
            request["expected_digest"] = json!(digest);
        }
        request
    };
    // A stale request has no effect, so it is how a client learns the digest.
    let probe = client.call(request(Some(GARBAGE), json!({}))).await;
    let current = probe["changed_records"][0]["current_digest"]
        .as_str()
        .unwrap_or_else(|| panic!("{row:?}: no case digest: {probe}"))
        .to_string();

    let record =
        |digest: &str| json!({"ref": format!("case:{case_id}"), "expected_digest": digest});
    let records = match row.records {
        Records::Absent => vec![],
        Records::Full => vec![record(&current); 16],
        Records::Stale => vec![record(GARBAGE)],
        Records::OverCap => vec![record(&current); 17],
    };
    let mut preconditions = json!({"records": records});
    match row.pin {
        Pin::Absent => {}
        Pin::Loaded => preconditions["policy_bundle_digest"] = json!(loaded_digest),
        Pin::Rewritten => preconditions["policy_bundle_digest"] = json!(rewritten_digest),
    }
    let shorthand = match row.shorthand {
        Shorthand::Absent => None,
        Shorthand::Current => Some(current.as_str()),
        Shorthand::Stale => Some(GARBAGE),
    };
    let wire = request(shorthand, preconditions);

    let response = if matches!(row.rewrite, Rewrite::None | Rewrite::Missing) {
        client.call(wire).await
    } else {
        let pause = sea_forge_server::pause_after_human_task_policy_load(root.path());
        let call = tokio::spawn(async move { client.call(wire).await });
        tokio::time::timeout(Duration::from_secs(30), pause.reached.notified())
            .await
            .unwrap_or_else(|_| panic!("{row:?}: the request never loaded its policy"));
        write_policy(root.path(), "request-policy.yaml", &rewritten);
        pause.resume.notify_one();
        call.await.unwrap()
    };

    let want = expected(row);
    assert_refusal(&row, &want, &response);
    let completed =
        kinds_of(&case_events(root.path(), &case_id)).contains(&"human_task_completed".to_owned());
    assert_eq!(completed, want == Expected::Written, "{row:?}: {response}");
    stop(server).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn model_human_task_complete_is_stale_then_authorized_then_written() {
    for suspended in [false, true] {
        for pin in [Pin::Absent, Pin::Loaded, Pin::Rewritten] {
            for records in [
                Records::Absent,
                Records::Full,
                Records::Stale,
                Records::OverCap,
            ] {
                for shorthand in [Shorthand::Absent, Shorthand::Current, Shorthand::Stale] {
                    for rewrite in [
                        Rewrite::None,
                        Rewrite::Revoked,
                        Rewrite::Granted,
                        Rewrite::Missing,
                    ] {
                        // A refused request never reaches authorization; one
                        // rewrite is enough to show the file is not re-read.
                        if rewrite == Rewrite::Granted && records != Records::Absent {
                            continue;
                        }
                        run_completion(Row {
                            suspended,
                            pin,
                            records,
                            shorthand,
                            rewrite,
                        })
                        .await;
                    }
                }
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn model_case_add_item_is_stale_then_authorized_then_written() {
    for pin in [Pin::Absent, Pin::Loaded, Pin::Rewritten] {
        for rewrite in [
            Rewrite::None,
            Rewrite::Revoked,
            Rewrite::Granted,
            Rewrite::Missing,
        ] {
            let row = Row {
                suspended: false,
                pin,
                records: Records::Absent,
                shorthand: Shorthand::Absent,
                rewrite,
            };
            let (root, socket, server) = boot_stoppable(local_operator()).await;
            let setup_policy = full_policy(root.path());
            let mut client = Client::connect(&socket).await;
            let case_id = submit_plan(
                client_ref(&mut client),
                root.path(),
                human_task_plan(),
                &setup_policy,
            )
            .await;
            let (loaded, rewritten) = policy_texts(rewrite);
            let rewritten_digest = digest_of_policy(root.path(), &rewritten);
            let loaded_digest = digest_of_policy(root.path(), &loaded);
            let policy = if rewrite == Rewrite::Missing {
                "absent-policy.yaml".to_string()
            } else {
                write_policy(root.path(), "request-policy.yaml", &loaded)
            };
            let mut wire = json!({
                "verb": "case_add_item", "case_id": case_id,
                "item": {
                    "plan_item_id": "extra", "name": "discretionary", "operations": [],
                    "entry_criteria": [], "exit_criteria": [],
                    "settlement_criteria": {"required_artifacts": [], "required_declarations": [], "require_approval": true},
                    "item_kind": "human_task", "markers": {"required": false},
                    "max_instances": 1, "depends_on": []
                },
                "policy": policy,
                "request_id": format!("req-model-add-{}", line_nonce()),
                "actor": actor_block("operator_local"),
            });
            match pin {
                Pin::Absent => {}
                Pin::Loaded => {
                    wire["preconditions"] = json!({"policy_bundle_digest": loaded_digest})
                }
                Pin::Rewritten => {
                    wire["preconditions"] = json!({"policy_bundle_digest": rewritten_digest})
                }
            }
            let response = if matches!(rewrite, Rewrite::None | Rewrite::Missing) {
                client.call(wire).await
            } else {
                let pause = sea_forge_server::pause_after_add_item_policy_load(root.path());
                let call = tokio::spawn(async move { client.call(wire).await });
                tokio::time::timeout(Duration::from_secs(30), pause.reached.notified())
                    .await
                    .unwrap_or_else(|_| panic!("{row:?}: the request never loaded its policy"));
                write_policy(root.path(), "request-policy.yaml", &rewritten);
                pause.resume.notify_one();
                call.await.unwrap()
            };
            let want = expected(row);
            assert_refusal(&row, &want, &response);
            let plan =
                fs::read_to_string(root.path().join("cases").join(&case_id).join("plan.json"))
                    .unwrap();
            assert_eq!(
                plan.contains("\"extra\""),
                want == Expected::Written,
                "{row:?}: {response}"
            );
            stop(server).await;
        }
    }
}

// ---------------------------------------------------------------------------
// The same model for approve and reject (#282): the one policy is
// authority/active-policy.json, and the request may wait for the case lock
// while the case or that file changes.
// ---------------------------------------------------------------------------

const RESOLVE_RULE: &str = "  - name: allow-resolve\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n";
const ACTIVE_POLICY: &str = "authority/active-policy.json";

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// After the request arrives, before it holds the case lock.
    BeforeLock,
    /// After the request loaded its policy.
    AfterLoad,
}

#[derive(Clone, Copy, Debug)]
struct DecideRow {
    approve: bool,
    pin: Pin,
    case_changed: bool,
    rewrite: Rewrite,
    at: At,
}

fn resolve_texts(rewrite: Rewrite) -> (String, String) {
    let allow = format!("{ESCALATE_RULES}{RESOLVE_RULE}");
    let deny = ESCALATE_RULES.to_string();
    match rewrite {
        Rewrite::None | Rewrite::Missing => (allow.clone(), format!("{allow}{REOPEN_RULE}")),
        Rewrite::Revoked => (allow, deny),
        Rewrite::Granted => (deny, allow),
    }
}

fn expected_decision(row: DecideRow) -> Expected {
    if row.rewrite == Rewrite::Missing {
        return Expected::Unloadable;
    }
    let replaced = row.at == At::BeforeLock && row.rewrite != Rewrite::None;
    let mut changed = Vec::new();
    if row.case_changed {
        changed.push("case");
    }
    if (row.pin == Pin::Loaded && replaced) || (row.pin == Pin::Rewritten && !replaced) {
        changed.push("policy_bundle");
    }
    let allowed = match row.rewrite {
        // Also when it is withdrawn after the load: the grant asks the file again.
        Rewrite::Revoked => false,
        Rewrite::Granted => replaced,
        _ => true,
    };
    if !changed.is_empty() {
        Expected::Stale(changed)
    } else if allowed {
        Expected::Written
    } else {
        Expected::Unauthorized
    }
}

/// A case parked on one pending approval, requested by `operator_b` and
/// resolvable by `operator_a`.
async fn escalated_approval() -> (tempfile::TempDir, authenticated::Cell, String, String) {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("authority")).unwrap();
    escalate_in(root, ESCALATE_RULES).await
}

/// [`escalated_approval`] on a prepared cell, the episode run under
/// `episode_rules`.
async fn escalate_in(
    root: tempfile::TempDir,
    episode_rules: &str,
) -> (tempfile::TempDir, authenticated::Cell, String, String) {
    let mut cell = authenticated::Cell::start(boot_config(root.path(), two_actors())).await;
    let resolver =
        authenticated::principal("operator_a", sea_forge_core::types::ActorRole::Operator);
    let executor =
        authenticated::principal("operator_b", sea_forge_core::types::ActorRole::Operator);
    let escalate = write_policy(root.path(), "escalate.yaml", episode_rules);
    fs::write(
        root.path().join("plan-decide.json"),
        serde_json::to_vec(&manual_sandbox_plan(root.path())).unwrap(),
    )
    .unwrap();
    let submitted = cell
        .call_for(
            &resolver,
            json!({
                "verb": "submit", "plan": "plan-decide.json", "policy": escalate,
                "entity": "operator_a", "process": "test", "timeout": 60,
                "request_id": format!("req-model-submit-{}", line_nonce()),
                "actor": actor_block("operator_a"),
            }),
        )
        .await;
    let case_id = submitted["case_id"].as_str().expect("case_id").to_owned();
    let executed = cell
        .call_for(
            &executor,
            json!({
                "verb": "item_execute", "case_id": case_id, "item_id": "task",
                "policy": escalate, "timeout": 60,
                "request_id": format!("req-model-exec-{}", line_nonce()),
                "actor": actor_block("operator_b"),
            }),
        )
        .await;
    assert_eq!(
        executed["episodes"][0]["settlement_status"], "escalated",
        "{executed}"
    );
    let listed = cell
        .call_for(
            &executor,
            json!({"verb": "approval_list", "case_id": case_id}),
        )
        .await;
    let approval_id = listed["approvals"][0]["approval_id"]
        .as_str()
        .unwrap_or_else(|| panic!("no pending approval: {listed}"))
        .to_owned();

    (root, cell, case_id, approval_id)
}

async fn run_decision(row: DecideRow) {
    let (root, mut cell, case_id, approval_id) = escalated_approval().await;
    let resolver =
        authenticated::principal("operator_a", sea_forge_core::types::ActorRole::Operator);
    let (loaded, rewritten) = resolve_texts(row.rewrite);
    let loaded_digest = digest_of_policy(root.path(), &loaded);
    let rewritten_digest = digest_of_policy(root.path(), &rewritten);
    write_policy(root.path(), ACTIVE_POLICY, &loaded);
    let request = |preconditions: Value| {
        json!({
            "verb": "approval_decide", "case_id": case_id, "approval_id": approval_id,
            "decision": if row.approve { "approve" } else { "reject" }, "note": "model",
            "request_id": format!("req-model-decide-{}", line_nonce()),
            "preconditions": preconditions, "actor": actor_block("operator_a"),
        })
    };
    let record =
        |digest: &str| json!({"ref": format!("case:{case_id}"), "expected_digest": digest});
    let probe = cell
        .call_for(&resolver, request(json!({"records": [record(GARBAGE)]})))
        .await;
    let current = probe["changed_records"][0]["current_digest"]
        .as_str()
        .unwrap_or_else(|| panic!("{row:?}: no case digest: {probe}"))
        .to_string();
    let mut preconditions = json!({"records": [record(&current)]});
    match row.pin {
        Pin::Absent => {}
        Pin::Loaded => preconditions["policy_bundle_digest"] = json!(loaded_digest),
        Pin::Rewritten => preconditions["policy_bundle_digest"] = json!(rewritten_digest),
    }
    let wire = request(preconditions);

    if row.rewrite == Rewrite::Missing {
        fs::remove_file(root.path().join(ACTIVE_POLICY)).unwrap();
    }
    let changes = row.case_changed || matches!(row.rewrite, Rewrite::Revoked | Rewrite::Granted);
    let response = if changes {
        let pause = match row.at {
            At::BeforeLock => sea_forge_server::pause_after_admission(root.path()),
            At::AfterLoad => sea_forge_server::pause_after_decide_policy_load(root.path()),
        };
        let mut connection = cell.connect_for(&resolver, &wire).await;
        let call = tokio::spawn(async move { connection.call(wire).await });
        tokio::time::timeout(Duration::from_secs(30), pause.reached.notified())
            .await
            .unwrap_or_else(|_| panic!("{row:?}: the request never reached its pause"));
        if row.case_changed {
            sea_forge_ledger::LedgerStream::open(root.path(), format!("case-{case_id}"), "seed")
                .unwrap()
                .commit_typed("seed", vec![], &json!({}), vec![])
                .unwrap();
        } else {
            write_policy(root.path(), ACTIVE_POLICY, &rewritten);
        }
        pause.resume.notify_one();
        call.await.unwrap()
    } else {
        cell.call_for(&resolver, wire).await
    };

    let want = expected_decision(row);
    assert_refusal(&row, &want, &response);
    let status = if row.approve { "approved" } else { "rejected" };
    let resolved = read_jsonl(&root.path().join("approvals.jsonl"))
        .iter()
        .any(|entry| entry["approval_id"] == approval_id.as_str() && entry["status"] == status);
    assert_eq!(resolved, want == Expected::Written, "{row:?}: {response}");
}

#[tokio::test(flavor = "multi_thread")]
async fn model_approve_and_reject_are_stale_then_authorized_then_written() {
    for approve in [true, false] {
        for pin in [Pin::Absent, Pin::Loaded, Pin::Rewritten] {
            for (case_changed, rewrite, at) in [
                (false, Rewrite::None, At::BeforeLock),
                (true, Rewrite::None, At::BeforeLock),
                (false, Rewrite::Revoked, At::BeforeLock),
                (false, Rewrite::Revoked, At::AfterLoad),
                (false, Rewrite::Granted, At::BeforeLock),
                (false, Rewrite::Granted, At::AfterLoad),
                (false, Rewrite::Missing, At::BeforeLock),
            ] {
                run_decision(DecideRow {
                    approve,
                    pin,
                    case_changed,
                    rewrite,
                    at,
                })
                .await;
            }
        }
    }
}

/// Where side effects need a signed assurance, a person can still answer: the
/// answer is a record, and the effect it permits is what needs the assurance.
#[tokio::test(flavor = "multi_thread")]
async fn an_approval_is_answered_also_where_effects_need_assurance() {
    for (decision, status) in [("approve", "approved"), ("reject", "rejected")] {
        let (root, mut cell, case_id, approval_id) = escalated_approval().await;
        let resolver =
            authenticated::principal("operator_a", sea_forge_core::types::ActorRole::Operator);
        let rules = format!(
            "{ESCALATE_RULES}{RESOLVE_RULE}integrity_ledger:\n  required_for_side_effects: true\n"
        );
        write_policy(root.path(), ACTIVE_POLICY, &rules);
        let response = cell
            .call_for(
                &resolver,
                json!({
                    "verb": "approval_decide", "case_id": case_id, "approval_id": approval_id,
                    "decision": decision, "note": "assured",
                    "request_id": format!("req-assured-{}", line_nonce()),
                    "actor": actor_block("operator_a"),
                }),
            )
            .await;
        assert!(
            read_jsonl(&root.path().join("approvals.jsonl"))
                .iter()
                .any(|entry| entry["approval_id"] == approval_id.as_str()
                    && entry["status"] == status),
            "{decision}: {response}"
        );
    }
}

#[tokio::test]
async fn a_write_verb_on_a_case_that_does_not_exist_creates_no_lock_file() {
    let (root, socket) = boot(local_operator()).await;
    let policy = full_policy(root.path());
    fs::create_dir_all(root.path().join("authority")).unwrap();
    write_policy(root.path(), ACTIVE_POLICY, RESOLVE_RULE);
    let mut client = Client::connect(&socket).await;
    let item = json!({
        "plan_item_id": "extra", "name": "discretionary", "operations": [],
        "entry_criteria": [], "exit_criteria": [],
        "settlement_criteria": {"require_approval": true},
        "item_kind": "human_task", "markers": {"required": false},
        "max_instances": 1, "depends_on": []
    });
    for request in [
        json!({"verb": "human_task_complete", "item_id": "judge", "justification": "none",
               "policy": policy}),
        json!({"verb": "case_add_item", "item": item, "policy": policy}),
        json!({"verb": "case_add_item", "item": item, "policy": policy, "dry_run": true}),
        json!({"verb": "approval_decide", "approval_id": "apr-none", "decision": "approve"}),
        json!({"verb": "approval_decide", "approval_id": "apr-none", "decision": "reject"}),
    ] {
        let mut request = request;
        request["case_id"] = json!("case-nope");
        request["request_id"] = json!(format!("req-nocase-{}", line_nonce()));
        request["actor"] = actor_block("operator_local");
        let response = client.call(request.clone()).await;
        assert!(
            response["error"]
                .as_str()
                .is_some_and(|e| e.contains("read case state")),
            "{request}: {response}"
        );
        let locks: Vec<_> = fs::read_dir(root.path().join(".case-locks"))
            .map(|entries| {
                entries
                    .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                    .filter(|name| name.starts_with("case-nope"))
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(locks, Vec::<String>::new(), "{request}: {response}");
    }
}

/// A dispatcher commits settlements to the case ledger without the case lock.
/// Such a commit cannot land between the comparison of a decision's digest and
/// the decision it authorizes: it waits.
#[tokio::test(flavor = "multi_thread")]
async fn nothing_is_appended_to_a_case_between_its_check_and_its_decision() {
    for approve in [true, false] {
        let (root, mut cell, case_id, approval_id) = escalated_approval().await;
        let resolver =
            authenticated::principal("operator_a", sea_forge_core::types::ActorRole::Operator);
        write_policy(
            root.path(),
            ACTIVE_POLICY,
            &format!("{ESCALATE_RULES}{RESOLVE_RULE}"),
        );
        let request = |digest: &str| {
            json!({
                "verb": "approval_decide", "case_id": case_id, "approval_id": approval_id,
                "decision": if approve { "approve" } else { "reject" }, "note": "race",
                "request_id": format!("req-race-{}", line_nonce()),
                "preconditions": {"records": [
                    {"ref": format!("case:{case_id}"), "expected_digest": digest}
                ]},
                "actor": actor_block("operator_a"),
            })
        };
        let probe = cell.call_for(&resolver, request(GARBAGE)).await;
        let current = probe["changed_records"][0]["current_digest"]
            .as_str()
            .unwrap_or_else(|| panic!("no case digest: {probe}"))
            .to_string();

        let wire = request(&current);
        let pause = sea_forge_server::pause_after_check(root.path());
        let mut connection = cell.connect_for(&resolver, &wire).await;
        let call = tokio::spawn(async move { connection.call(wire).await });
        tokio::time::timeout(Duration::from_secs(30), pause.reached.notified())
            .await
            .expect("the decision passed its check");

        let (done_tx, mut done_rx) = tokio::sync::oneshot::channel::<()>();
        let (writer_root, stream_id) = (root.path().to_path_buf(), format!("case-{case_id}"));
        std::thread::spawn(move || {
            sea_forge_ledger::LedgerStream::open(&writer_root, stream_id, "dispatcher")
                .unwrap()
                .commit_typed("competing_settlement", vec![], &json!({}), vec![])
                .unwrap();
            let _ = done_tx.send(());
        });
        // Resume before asserting, so a regression fails here instead of hanging.
        let during_check = tokio::time::timeout(Duration::from_millis(500), &mut done_rx).await;
        pause.resume.notify_one();
        during_check.expect_err("a commit landed between the check and the decision");

        let response = tokio::time::timeout(Duration::from_secs(30), call)
            .await
            .expect("the decision finished")
            .unwrap();
        assert_eq!(response["ok"], true, "{response}");
        tokio::time::timeout(Duration::from_secs(30), done_rx)
            .await
            .expect("the writer finished after the decision")
            .unwrap();
        let kinds: Vec<String> = read_jsonl(
            &root
                .path()
                .join("ledgers")
                .join(format!("case-{case_id}"))
                .join("entries.jsonl"),
        )
        .iter()
        .map(|entry| entry["record_kind"].as_str().unwrap().to_owned())
        .collect();
        let at = |kind: &str| kinds.iter().position(|k| k == kind).unwrap();
        assert!(
            at("approval_resolution") < at("competing_settlement"),
            "{kinds:?}"
        );
    }
}

/// The bundle of the policy file at `path` under `root`, as a digest.
fn digest_of_file(root: &Path, path: &str) -> String {
    let mut bundle = sea_forge_authority::AuthorityPolicyBundle::load(&root.join(path)).unwrap();
    bundle.refresh_policy_bundle_hash().unwrap();
    bundle.policy_bundle_hash.unwrap()
}

/// An episode run under policy A, which allows resolving, while the operator's
/// active policy is B, which does not: B stays, and B judges the approval.
#[tokio::test(flavor = "multi_thread")]
async fn an_episode_leaves_the_operators_active_policy_alone() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("authority")).unwrap();
    write_policy(root.path(), ACTIVE_POLICY, ESCALATE_RULES);
    let installed = fs::read(root.path().join(ACTIVE_POLICY)).unwrap();
    let episode = format!("{ESCALATE_RULES}{RESOLVE_RULE}");
    let (root, mut cell, case_id, approval_id) = escalate_in(root, &episode).await;
    assert_eq!(
        fs::read(root.path().join(ACTIVE_POLICY)).unwrap(),
        installed
    );

    let resolver =
        authenticated::principal("operator_a", sea_forge_core::types::ActorRole::Operator);
    let response = cell
        .call_for(
            &resolver,
            json!({
                "verb": "approval_decide", "case_id": case_id, "approval_id": approval_id,
                "decision": "approve", "request_id": format!("req-b-{}", line_nonce()),
                "actor": actor_block("operator_a"),
            }),
        )
        .await;
    assert_refusal(&"judged by B", &Expected::Unauthorized, &response);
}

/// A cell with no active policy gets its configured one, never the episode's.
#[tokio::test(flavor = "multi_thread")]
async fn a_missing_active_policy_is_published_from_the_configured_one() {
    let root = tempfile::tempdir().unwrap();
    let configured = format!("{ESCALATE_RULES}{REOPEN_RULE}");
    write_policy(root.path(), "sea-forge-policy.yaml", &configured);
    let (root, _cell, _case_id, _approval_id) = escalate_in(root, ESCALATE_RULES).await;
    assert_eq!(
        digest_of_file(root.path(), ACTIVE_POLICY),
        digest_of_policy(root.path(), &configured)
    );

    // With no configured policy nothing is published.
    let bare = tempfile::tempdir().unwrap();
    let (bare, _cell, _case_id, _approval_id) = escalate_in(bare, ESCALATE_RULES).await;
    assert!(!bare.path().join(ACTIVE_POLICY).exists());
}

/// Two episodes of one cell escalating at once publish one whole file.
#[tokio::test(flavor = "multi_thread")]
async fn two_escalations_at_once_publish_the_configured_policy() {
    let root = tempfile::tempdir().unwrap();
    write_policy(root.path(), "sea-forge-policy.yaml", ESCALATE_RULES);
    let escalate = write_policy(root.path(), "escalate.yaml", ESCALATE_RULES);
    fs::write(
        root.path().join("plan-two.json"),
        serde_json::to_vec(&manual_sandbox_plan(root.path())).unwrap(),
    )
    .unwrap();
    let mut cell = authenticated::Cell::start(boot_config(root.path(), two_actors())).await;
    let proposer =
        authenticated::principal("operator_a", sea_forge_core::types::ActorRole::Operator);
    let executor =
        authenticated::principal("operator_b", sea_forge_core::types::ActorRole::Operator);
    let mut executions = Vec::new();
    for _ in 0..2 {
        let submitted = cell
            .call_for(
                &proposer,
                json!({
                    "verb": "submit", "plan": "plan-two.json", "policy": escalate,
                    "entity": "operator_a", "process": "test", "timeout": 60,
                    "request_id": format!("req-two-submit-{}", line_nonce()),
                    "actor": actor_block("operator_a"),
                }),
            )
            .await;
        let request = json!({
            "verb": "item_execute", "case_id": submitted["case_id"], "item_id": "task",
            "policy": escalate, "timeout": 60,
            "request_id": format!("req-two-exec-{}", line_nonce()),
            "actor": actor_block("operator_b"),
        });
        let mut connection = cell.connect_for(&executor, &request).await;
        executions.push(async move { connection.call(request).await });
    }
    let second = executions.pop().unwrap();
    let first = executions.pop().unwrap();
    let (first, second) = tokio::join!(first, second);
    for response in [first, second] {
        assert_eq!(
            response["episodes"][0]["settlement_status"], "escalated",
            "{response}"
        );
    }
    assert_eq!(
        digest_of_file(root.path(), ACTIVE_POLICY),
        digest_of_policy(root.path(), ESCALATE_RULES)
    );
    let mut left: Vec<String> = fs::read_dir(root.path().join("authority"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left, [".active-policy.lock", "active-policy.json"]);
}

/// Publish the case's files as generation 1 of the versioned store.
fn publish_versioned(root: &Path, case_id: &str) {
    fn walk(directory: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else {
                out.push(path);
            }
        }
    }
    let storage = root.join(".case-storage").join(case_id);
    let data = storage.join("generations/1/data");
    let mut sources = Vec::new();
    walk(&root.join("cases").join(case_id), &mut sources);
    // A generation names its case index; a case that never had one gets an
    // empty one.
    let index = root.join(".case-index").join(format!("{case_id}.json"));
    if !index.exists() {
        fs::create_dir_all(index.parent().unwrap()).unwrap();
        fs::write(&index, b"{}").unwrap();
    }
    sources.push(index);
    let mut files = serde_json::Map::new();
    for source in &sources {
        let relative = source.strip_prefix(root).unwrap();
        let bytes = fs::read(source).unwrap();
        fs::create_dir_all(data.join(relative).parent().unwrap()).unwrap();
        fs::write(data.join(relative), &bytes).unwrap();
        files.insert(
            relative.to_string_lossy().into_owned(),
            json!(hex::encode(Sha256::digest(&bytes))),
        );
    }
    let manifest = serde_json::to_vec(
        &json!({"version": 1, "case_id": case_id, "generation": 1, "files": files}),
    )
    .unwrap();
    fs::write(storage.join("generations/1/manifest.json"), &manifest).unwrap();
    fs::write(
        storage.join("current.json"),
        serde_json::to_vec(&json!({
            "version": 1, "case_id": case_id, "generation": 1,
            "manifest_sha256": hex::encode(Sha256::digest(&manifest)),
        }))
        .unwrap(),
    )
    .unwrap();
}

/// A published case's plan cannot be written, but its pending approval can
/// still be approved or rejected.
#[tokio::test(flavor = "multi_thread")]
async fn a_published_cases_approval_is_decided_and_its_plan_stays_unwritable() {
    for decision in ["approve", "reject"] {
        let (root, mut cell, case_id, approval_id) = escalated_approval().await;
        write_policy(
            root.path(),
            ACTIVE_POLICY,
            &format!("{ESCALATE_RULES}{RESOLVE_RULE}"),
        );
        publish_versioned(root.path(), &case_id);
        let resolver =
            authenticated::principal("operator_a", sea_forge_core::types::ActorRole::Operator);

        let refused = cell
            .call_for(
                &resolver,
                json!({
                    "verb": "case_add_item", "case_id": case_id,
                    "item": {
                        "plan_item_id": "extra", "name": "discretionary", "operations": [],
                        "entry_criteria": [], "exit_criteria": [],
                        "settlement_criteria": {"require_approval": true},
                        "item_kind": "human_task", "markers": {"required": false},
                        "max_instances": 1, "depends_on": []
                    },
                    "policy": "escalate.yaml",
                    "request_id": format!("req-pub-add-{}", line_nonce()),
                    "actor": actor_block("operator_a"),
                }),
            )
            .await;
        assert_eq!(refused["outcome"], "refused", "{refused}");
        assert!(
            refused["message"]
                .as_str()
                .is_some_and(|m| m.contains("versioned writer")),
            "{refused}"
        );

        let response = cell
            .call_for(
                &resolver,
                json!({
                    "verb": "approval_decide", "case_id": case_id, "approval_id": approval_id,
                    "decision": decision, "request_id": format!("req-pub-{}", line_nonce()),
                    "actor": actor_block("operator_a"),
                }),
            )
            .await;
        assert_eq!(response["ok"], true, "{decision}: {response}");
    }
}
