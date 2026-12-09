#![cfg(unix)]
//! Run-record conformance tests (Task 8, ADR-003 additive): `run.list`, `run.get`.
//!
//! Fixtures are written as raw JSON rather than constructed from the typed
//! structs on purpose: that exercises the same deserialization path a real
//! kernel-written record takes, so a field this module reads by the wrong name
//! fails here instead of silently projecting an empty view. Several assertions
//! below exist specifically to catch a fixture that failed to parse (a view
//! whose `plan_item_name` is absent means `plan.json` did not deserialize, not
//! that the plan had no name).

use sea_forge_server::ServerConfig;
use serde_json::{json, Value};
use std::path::Path;

#[path = "support/authenticated.rs"]
mod authenticated;

use authenticated::Cell;

async fn boot() -> (tempfile::TempDir, Cell) {
    let root = tempfile::tempdir().unwrap();
    let socket = root.path().join("sfwp.sock");
    let config = ServerConfig {
        socket_path: socket,
        root: root.path().to_path_buf(),
        ..ServerConfig::default()
    };
    let cell = Cell::start_public(config).await;
    (root, cell)
}

fn write_json(path: &Path, value: &Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn write_jsonl(path: &Path, values: &[Value]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let body: String = values
        .iter()
        .map(|v| format!("{v}\n"))
        .collect::<Vec<_>>()
        .concat();
    std::fs::write(path, body).unwrap();
}

/// Rewrite `path` as its current contents padded with trailing whitespace to
/// `bytes` total bytes.
///
/// Trailing whitespace keeps the document valid JSON (and a padded journal's
/// extra lines are blank), so the *only* property that changed is size. A pad
/// of malformed bytes would degrade identically through the parse-error path
/// and prove nothing about the cap; this way the fixture would still render
/// if the cap were missing, which is what makes the tests below differential.
fn pad_to(path: &Path, bytes: usize) {
    let mut body = std::fs::read(path).unwrap();
    assert!(
        body.len() < bytes,
        "fixture must start below the cap to prove the cap is what fires"
    );
    body.resize(bytes, b' ');
    std::fs::write(path, body).unwrap();
}

fn trace_event(run_id: &str, event_id: &str, kind: &str, timestamp: &str, payload: Value) -> Value {
    json!({
        "version": "0.1",
        "event_id": event_id,
        "run_id": run_id,
        "plan_item_id": "item-1",
        "kind": kind,
        "actor_id": "operator_local",
        "timestamp": timestamp,
        "payload": payload,
    })
}

/// A run whose command exited 0 and whose settlement nevertheless rejected the
/// work — the exact state epic 12.4 exists to keep representable.
fn seed_rejected_despite_exit_zero(root: &Path, case_id: &str, run_id: &str) {
    let run_dir = root.join("runs").join(run_id);

    write_json(
        &root.join("cases").join(case_id).join("case.json"),
        &json!({
            "version": "0.1",
            "case_id": case_id,
            "intent": {
                "intent_id": "int-1",
                "summary": "seeded case",
                "actor_id": "operator_local",
                "process_id": "test",
                "created_at": "2026-01-01T00:00:00Z",
            },
            "state": "active",
            "plan_ref": "plan-1",
            "run_ids": [run_id],
            "stages": [],
            "close_reason": null,
            "created_at": "2026-01-01T00:00:00Z",
            "closed_at": null,
        }),
    );

    write_json(
        &run_dir.join("plan.json"),
        &json!({
            "version": "0.2",
            "plan_id": "plan-1",
            "case_id": case_id,
            "run_id": run_id,
            "intent_id": "int-1",
            "items": [{
                "plan_item_id": "item-1",
                "name": "Build the report",
                "item_kind": "sandboxed_task",
                "settlement_criteria": {
                    "require_exit_zero": true,
                    "required_artifacts": ["out/report.md"],
                },
            }],
        }),
    );

    write_jsonl(
        &run_dir.join("trace.jsonl"),
        &[
            trace_event(
                run_id,
                "evt-1",
                "run_started",
                "2026-01-01T00:00:01Z",
                json!({}),
            ),
            trace_event(
                run_id,
                "evt-2",
                "command_finished",
                "2026-01-01T00:00:02Z",
                json!({"execution": {"status": "completed", "exit_code": 0}}),
            ),
            trace_event(
                run_id,
                "evt-3",
                "item_completed",
                "2026-01-01T00:00:03Z",
                json!({}),
            ),
        ],
    );

    write_jsonl(
        &run_dir.join("evidence.jsonl"),
        &[json!({
            "version": "0.1",
            "evidence_id": "ev-1",
            "run_id": run_id,
            "kind": "execution_result",
            "uri": "runs/evidence/stdout.txt",
            "sha256": "abc123",
            "source_event_id": "evt-2",
        })],
    );

    // Exit zero, but the required artifact was missing — so the settlement
    // rejected. The two facts must both survive into the view.
    write_json(
        &run_dir.join("settlement.json"),
        &json!({
            "version": "0.1",
            "settlement_id": "set-1",
            "run_id": run_id,
            "status": "rejected",
            "basis": [
                "authority_allow",
                "exit_zero",
                "required_artifact_missing:out/report.md",
            ],
            "review_required": false,
            "settled_at": "2026-01-01T00:00:04Z",
        }),
    );
}

#[tokio::test]
async fn run_list_is_empty_for_a_fresh_cell_rather_than_an_error() {
    // A cell with no `runs/` directory has *no runs*, which is a fact, not a
    // failure. `unknown != unavailable`.
    let (_root, cell) = boot().await;
    let mut client = cell.connect().await;

    let result = client.call(json!({"verb": "run_list"})).await;

    assert!(result.get("error").is_none(), "unexpected error: {result}");
    assert_eq!(result["runs"].as_array().unwrap().len(), 0);
    assert_eq!(result["unreadable"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn a_missing_run_is_a_typed_not_found_never_an_empty_view() {
    let (_root, cell) = boot().await;
    let mut client = cell.connect().await;

    let result = client
        .call(json!({"verb": "run_get", "run_id": "run-does-not-exist"}))
        .await;

    assert_eq!(result["error_class"], "not_found");
}

#[tokio::test]
async fn a_run_id_cannot_traverse_out_of_the_runs_directory() {
    let (root, cell) = boot().await;
    std::fs::write(root.path().join("secret.json"), "{}").unwrap();
    let mut client = cell.connect().await;

    let result = client
        .call(json!({"verb": "run_get", "run_id": "../../etc"}))
        .await;

    assert_eq!(result["error_class"], "not_found");
}

/// The load-bearing test for epic 12.4: an exit code must never be able to
/// define, or be overwritten by, the governed outcome.
#[tokio::test]
async fn execution_termination_and_settlement_are_reported_as_separate_facts() {
    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-1");
    let mut client = cell.connect().await;

    let record = client
        .call(json!({"verb": "run_get", "run_id": "run-1"}))
        .await;
    assert!(record.get("error").is_none(), "unexpected error: {record}");

    // Proves `plan.json` actually deserialized — otherwise the criteria
    // assertions below would pass vacuously against an empty list.
    assert_eq!(record["plan_item_name"], "Build the report");

    // Execution completed. Settlement rejected. Both true, neither derived from
    // the other.
    assert_eq!(record["execution"], "completed");
    assert_eq!(record["settlement"], "rejected");
    assert_eq!(record["termination"]["exit_code"], 0);
    assert_eq!(record["termination"]["execution_status"], "completed");
    assert_eq!(record["settlement_record"]["status"], "rejected");
}

/// Epic 12.3: each criterion pairs with the settlement's own basis token, and
/// the join never invents a verdict the settlement did not record.
#[tokio::test]
async fn each_criterion_pairs_with_the_settlements_own_basis_token() {
    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-1");
    let mut client = cell.connect().await;

    let record = client
        .call(json!({"verb": "run_get", "run_id": "run-1"}))
        .await;
    let criteria = record["criteria"].as_array().unwrap();
    assert_eq!(criteria.len(), 2, "criteria: {criteria:?}");

    assert_eq!(criteria[0]["criterion"], "require_exit_zero");
    assert_eq!(criteria[0]["standing"], "satisfied");
    assert_eq!(criteria[0]["basis"][0], "exit_zero");

    assert_eq!(criteria[1]["criterion"], "required_artifact");
    assert_eq!(criteria[1]["expected"], "out/report.md");
    assert_eq!(criteria[1]["standing"], "unsatisfied");
    assert_eq!(
        criteria[1]["basis"][0],
        "required_artifact_missing:out/report.md"
    );
}

/// An unsettled run must never render as passing. Absence of a verdict is
/// `unavailable`, which is a different claim from "satisfied".
#[tokio::test]
async fn a_criterion_with_no_settlement_record_is_unavailable_not_satisfied() {
    let (root, cell) = boot().await;
    let run_dir = root.path().join("runs").join("run-unsettled");
    write_json(
        &run_dir.join("plan.json"),
        &json!({
            "version": "0.2",
            "plan_id": "plan-2",
            "case_id": "case-2",
            "run_id": "run-unsettled",
            "intent_id": "int-2",
            "items": [{
                "plan_item_id": "item-1",
                "name": "Unsettled work",
                "settlement_criteria": {"require_exit_zero": true},
            }],
        }),
    );
    write_jsonl(
        &run_dir.join("trace.jsonl"),
        &[trace_event(
            "run-unsettled",
            "evt-1",
            "item_activated",
            "2026-01-01T00:00:01Z",
            json!({}),
        )],
    );

    let mut client = cell.connect().await;
    let record = client
        .call(json!({"verb": "run_get", "run_id": "run-unsettled"}))
        .await;

    assert_eq!(record["settlement"], "unsettled");
    assert_eq!(record["criteria"][0]["standing"], "unavailable");
    assert_eq!(record["criteria"][0]["basis"].as_array().unwrap().len(), 0);
    // No settlement record must not be reported as a rejecting one.
    assert!(record.get("settlement_record").is_none());
}

/// Epic 12.10 / invariant "absence is reported, never inferred": a record that
/// is not on disk is listed as absent rather than rendered as an empty panel.
#[tokio::test]
async fn the_record_inventory_reports_absent_files_as_absent() {
    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-1");
    let mut client = cell.connect().await;

    let record = client
        .call(json!({"verb": "run_get", "run_id": "run-1"}))
        .await;
    let records = record["records"].as_array().unwrap();

    let presence = |name: &str| -> bool {
        records
            .iter()
            .find(|entry| entry["record"] == name)
            .unwrap_or_else(|| panic!("{name} missing from inventory"))["present"]
            .as_bool()
            .unwrap()
    };

    assert!(presence("plan.json"));
    assert!(presence("trace.jsonl"));
    assert!(presence("settlement.json"));
    // Never written by this fixture — and reported as such rather than omitted.
    assert!(!presence("authority.json"));
    assert!(!presence("declarations.jsonl"));
}

#[tokio::test]
async fn run_list_scoped_to_a_case_returns_only_the_runs_that_case_claims() {
    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-1");
    seed_rejected_despite_exit_zero(root.path(), "case-2", "run-2");
    let mut client = cell.connect().await;

    let all = client.call(json!({"verb": "run_list"})).await;
    assert_eq!(all["runs"].as_array().unwrap().len(), 2);

    let scoped = client
        .call(json!({"verb": "run_list", "case_id": "case-2"}))
        .await;
    let runs = scoped["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["run_id"], "run-2");
    assert_eq!(runs[0]["case_id"], "case-2");
    assert_eq!(runs[0]["evidence_count"], 1);
}

/// `run.get` and `run.list` are inspect methods: they must appear in the
/// negotiated catalog, or a client has no lawful way to discover them.
#[tokio::test]
async fn the_run_methods_are_advertised_in_the_negotiated_catalog() {
    let (_root, cell) = boot().await;
    let mut client = cell.connect().await;

    let hello = client
        .call(json!({"verb": "system_hello", "protocol_version": "1"}))
        .await;
    let methods: Vec<&str> = hello["implemented_methods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m.as_str().unwrap())
        .collect();

    assert!(methods.contains(&"run.list"), "methods: {methods:?}");
    assert!(methods.contains(&"run.get"), "methods: {methods:?}");
}

/// SUP-09c: `settlement.json` is a child-inflatable runtime file read whole.
/// Past the record cap it must degrade to the exact shape an absent
/// settlement produces — `unsettled`, no settlement record, criteria
/// `unavailable` — never an OOM, and never a verdict it did not read.
#[tokio::test]
async fn an_oversized_settlement_record_degrades_to_an_unsettle_run() {
    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-1");
    pad_to(
        &root
            .path()
            .join("runs")
            .join("run-1")
            .join("settlement.json"),
        4 * 1024 * 1024 + 1,
    );
    let mut client = cell.connect().await;

    let record = client
        .call(json!({"verb": "run_get", "run_id": "run-1"}))
        .await;
    assert!(record.get("error").is_none(), "unexpected error: {record}");
    assert_eq!(record["settlement"], "unsettled", "{record}");
    assert!(
        record.get("settlement_record").is_none(),
        "no settlement may render from an unread record: {record}"
    );
    assert_eq!(
        record["criteria"][0]["standing"], "unavailable",
        "an unread settlement decides nothing: {record}"
    );
    // Execution is untouched by the settlement cap: the trace still folds.
    assert_eq!(record["execution"], "completed", "{record}");
}

/// SUP-09c: `trace.jsonl` is an append-only journal a child can inflate. Past
/// the journal cap the fold must come back empty — the run renders as
/// never-having-started rather than the server reading the inflated bytes —
/// while records within the cap (here the evidence journal) keep folding.
#[tokio::test]
async fn an_oversized_trace_journal_folds_to_nothing_rather_than_reading_it() {
    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-1");
    pad_to(
        &root.path().join("runs").join("run-1").join("trace.jsonl"),
        64 * 1024 * 1024 + 1,
    );
    let mut client = cell.connect().await;

    let record = client
        .call(json!({"verb": "run_get", "run_id": "run-1"}))
        .await;
    assert!(record.get("error").is_none(), "unexpected error: {record}");
    assert_eq!(
        record["trace"].as_array().unwrap().len(),
        0,
        "an oversized journal must fold nothing: {record}"
    );
    assert_eq!(
        record["execution"], "pending",
        "no events means no execution standing was ever observed: {record}"
    );
    assert!(
        record.get("started_at").is_none(),
        "no folded event may leak a timestamp: {record}"
    );
    // The untouched evidence journal still folds — the cap degrades only the
    // file that exceeded it.
    assert_eq!(record["evidence"].as_array().unwrap().len(), 1, "{record}");

    // `run.list` folds the same journal and must degrade the same way: the
    // row stays (the settlement record is within cap) but shows no start.
    let list = client
        .call(json!({"verb": "run_list", "case_id": "case-1"}))
        .await;
    let runs = list["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 1, "{list}");
    assert_eq!(runs[0]["execution"], "pending", "{list}");
    assert!(runs[0].get("started_at").is_none(), "{list}");
}

/// The case engine records item lifecycle in the case's `case-events.jsonl`, not in the run's own
/// trace. A case-dispatched run whose trace holds only governed work (no `item_*` events) must
/// still report the episode's real execution standing, matched by run id and instance.
#[tokio::test]
async fn a_case_run_reports_the_item_lifecycle_the_engine_recorded_in_case_events() {
    let (root, cell) = boot().await;
    let case_id = "case-life";
    let case_dir = root.path().join("cases").join(case_id);
    let (done, running, other) = ("run-done", "run-running", "run-other-instance");
    write_json(
        &case_dir.join("case.json"),
        &json!({
            "version": "0.1", "case_id": case_id,
            "intent": {"intent_id": "int-1", "summary": "s", "actor_id": "operator_local", "process_id": "t", "created_at": "2026-01-01T00:00:00Z"},
            "state": "active", "plan_ref": "plan-1", "run_ids": [done, running, other],
            "stages": [], "close_reason": null, "created_at": "2026-01-01T00:00:00Z", "closed_at": null,
        }),
    );
    // Run traces carry authority/workspace/artifact only: the shape the engine really writes.
    for (run, item) in [(done, "item-a"), (running, "item-b"), (other, "item-a")] {
        let mut ev = trace_event(
            run,
            "tev_0001",
            "authority_evaluated",
            "2026-01-01T00:00:01Z",
            json!({"verdict": "allow"}),
        );
        ev["plan_item_id"] = json!(item);
        write_jsonl(&case_dir.join("runs").join(run).join("trace.jsonl"), &[ev]);
    }
    let case_event = |n: u32, kind: &str, item: &str, payload: Value| {
        json!({
            "version": "0.1", "event_id": format!("cev_{n:06}"), "run_id": "case", "plan_item_id": item,
            "kind": kind, "actor_id": "case_engine", "timestamp": format!("2026-01-01T00:00:{:02}Z", 10 + n), "payload": payload,
        })
    };
    write_jsonl(
        &case_dir.join("case-events.jsonl"),
        &[
            case_event(
                1,
                "item_activated",
                "item-a",
                json!({"instance": 1, "run_id": done}),
            ),
            case_event(
                2,
                "settlement_recorded",
                "item-a",
                json!({"instance": 1, "run_id": done, "status": "accepted"}),
            ),
            case_event(
                3,
                "item_completed",
                "item-a",
                json!({"instance": 1, "settlement": "accepted"}),
            ),
            case_event(
                4,
                "item_activated",
                "item-b",
                json!({"instance": 1, "run_id": running}),
            ),
            // A later instance of item-a completes; it must not complete run-other-instance (instance 2, never activated).
            case_event(
                5,
                "item_completed",
                "item-a",
                json!({"instance": 2, "settlement": "accepted"}),
            ),
        ],
    );

    let mut client = cell.connect().await;
    let record = |run: &'static str| json!({"verb": "run_get", "run_id": run});
    let got = client.call(record(done)).await;
    assert_eq!(got["execution"], "completed", "{got}");
    assert!(
        got["finished_at"].is_string(),
        "a completed episode names when it finished: {got}"
    );
    assert_eq!(client.call(record(running)).await["execution"], "active");
    assert_eq!(client.call(record(other)).await["execution"], "pending");

    let list = client
        .call(json!({"verb": "run_list", "case_id": case_id}))
        .await;
    let standing = |run: &str| {
        list["runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["run_id"] == run)
            .map(|r| r["execution"].clone())
            .unwrap()
    };
    assert_eq!(standing(done), "completed", "{list}");
    assert_eq!(standing(running), "active");
    assert_eq!(standing(other), "pending");
}

/// A `cge.criterion-decision.v1` record for `run_id`, as raw JSON.
fn criterion_decision_json(run_id: &str, outcome: &str, reasons: &[&str], showing: bool) -> Value {
    let mut decision = json!({
        "version": "cge.criterion-decision.v1",
        "task": {"owner": "cognate-workbench", "kind": "task", "identity": "task:config-migrate", "revision": "rev-1"},
        "contract": {"owner": "cognate-workbench", "kind": "contract", "identity": "contract:config-migrate", "revision": "rev-2"},
        "criterion": {"owner": "cognate-workbench", "kind": "criterion", "identity": "crit:config-parses", "revision": "rev-1"},
        "instrument_digest": {
            "algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": "b".repeat(64),
            "source": {"owner": "cognate-workbench", "kind": "instrument", "identity": "instrument:json-check", "revision": "rev-1"},
        },
        "attempt_id": format!("attempt-{run_id}"),
        "measured_material": {
            "identity": "material:config.json", "revision": "rev-1",
            "digest": {
                "algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": "c".repeat(64),
                "source": {"owner": "realitytrace", "kind": "measured_material", "identity": "material:config.json", "revision": "rev-1"},
            },
        },
        "decision_id": format!("criterion-decision:crit:config-parses:{run_id}"),
        "outcome": outcome,
        "operation_receipts": [format!("env-authority_decision-{run_id}")],
        "observation": {"owner": "realitytrace", "kind": "observation", "identity": format!("obs:{run_id}"), "revision": "rev-1"},
        "reasons": reasons,
    });
    if showing {
        decision["matching_showing"] = json!({
            "owner": "cognate-runtime", "kind": "containment_showing",
            "identity": format!("showing:{run_id}"), "revision": "rev-1",
        });
    }
    decision
}

/// Seed the run's authoritative criterion decision (`cge.criterion-decision.v1`,
/// #212) as the run-local projection the settlement path writes beside
/// `settlement.json`. Written as raw JSON, like every other fixture here, so the
/// deserialization path the server takes on a real record is exercised.
fn seed_criterion_decision(
    root: &Path,
    run_id: &str,
    outcome: &str,
    reasons: &[&str],
    showing: bool,
) {
    let run_dir = root.join("runs").join(run_id);
    write_json(
        &run_dir.join("criterion-decision.json"),
        &criterion_decision_json(run_id, outcome, reasons, showing),
    );
}

/// Acceptance criterion 1: the run view shows the declared criterion, the
/// qualifying observation and its containment showing, and the authoritative
/// criterion decision with its scope and reasons — while execution, termination
/// and settlement stay separate facts (epic 12.4).
#[tokio::test]
async fn a_run_view_shows_the_declared_criterion_evidence_and_criterion_decision() {
    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-1");
    seed_criterion_decision(
        root.path(),
        "run-1",
        "accepted",
        &["criterion satisfied on qualified evidence"],
        true,
    );
    let mut client = cell.connect().await;

    let record = client
        .call(json!({"verb": "run_get", "run_id": "run-1"}))
        .await;
    assert!(record.get("error").is_none(), "unexpected error: {record}");

    // The declared criterion and its paired settlement basis are unchanged.
    assert_eq!(record["criteria"][0]["criterion"], "require_exit_zero");

    // The decision carries its scope: the approved Task, contract and criterion
    // revisions, the attempt and the measured material.
    let decision = &record["criterion_decision"];
    assert_eq!(decision["outcome"], "accepted", "{record}");
    assert_eq!(decision["task"]["identity"], "task:config-migrate");
    assert_eq!(decision["contract"]["revision"], "rev-2");
    assert_eq!(decision["criterion"]["identity"], "crit:config-parses");
    assert_eq!(decision["attempt_id"], "attempt-run-1");
    assert_eq!(
        decision["measured_material"]["revision"], "rev-1",
        "the decision names the measured material revision: {record}"
    );
    assert_eq!(
        decision["reasons"][0],
        "criterion satisfied on qualified evidence"
    );

    // The qualifying observation and the containment showing it was judged on.
    assert_eq!(decision["observation"]["identity"], "obs:run-1");
    assert_eq!(
        decision["matching_showing"]["identity"], "showing:run-1",
        "an accepted decision carries the showing that qualified the measurement: {record}"
    );
    assert_eq!(
        decision["operation_receipts"][0],
        "env-authority_decision-run-1"
    );

    // Three separate facts: the process exited zero, the operation settlement
    // rejected the run, and the criterion decision accepted the measurement.
    assert_eq!(record["termination"]["exit_code"], 0);
    assert_eq!(record["execution"], "completed");
    assert_eq!(record["settlement"], "rejected");
    assert_ne!(decision["outcome"], record["settlement"]);
}

/// Acceptance criterion 1, ledger path: a run settled by the real settlement path has no run-local
/// `criterion-decision.json` (only the conformance seed writes one). The view resolves the run's
/// operation from its committed authority decision and reads the decision back from the settlement
/// ledger, so a real settlement still exposes its criterion decision.
#[tokio::test]
async fn a_run_reads_its_committed_criterion_decision_through_the_ledger() {
    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-1");
    let run_dir = root.path().join("runs").join("run-1");
    // The run's committed authority decision names the operation the criterion was settled for. No
    // run-local `criterion-decision.json` is written: the decision lives only in the ledger.
    write_json(
        &run_dir.join("authority.json"),
        &json!([{
            "action_request": {
                "action": {
                    "kind": "reserved",
                    "resource_type": "cognate_action",
                    "resource_id": "run.start",
                    "parameters": {"operation_id": "op-run-1"},
                },
            },
        }]),
    );
    let decision: sea_forge_authority::evidence_chain::CriterionDecision =
        serde_json::from_value(criterion_decision_json(
            "run-1",
            "accepted",
            &["criterion satisfied on qualified evidence"],
            true,
        ))
        .unwrap();
    sea_forge_settlement::commit_criterion_decision(root.path(), "settler", "op-run-1", &decision)
        .unwrap();
    assert!(
        !run_dir.join("criterion-decision.json").exists(),
        "the decision is not projected into the run directory"
    );

    let mut client = cell.connect().await;
    let record = client
        .call(json!({"verb": "run_get", "run_id": "run-1"}))
        .await;
    assert!(record.get("error").is_none(), "unexpected error: {record}");
    assert_eq!(
        record["criterion_decision"]["outcome"], "accepted",
        "the committed decision is read back: {record}"
    );
    assert_eq!(
        record["criterion_decision"]["observation"]["identity"],
        "obs:run-1"
    );
    // The list path exposes the same committed outcome.
    let listed = client.call(json!({"verb": "run_list"})).await;
    assert_eq!(
        listed["runs"][0]["criterion_outcome"], "accepted",
        "{listed}"
    );
}

/// Acceptance criterion 3: a failed, an unqualified and an accepted outcome
/// must read differently, so a long-lived reader can tell a real failure from a
/// broken measurement from an acceptance.
#[tokio::test]
async fn failed_unqualified_and_accepted_decisions_read_differently() {
    let (root, cell) = boot().await;
    for run_id in ["run-accepted", "run-failed", "run-unqualified"] {
        seed_rejected_despite_exit_zero(root.path(), "case-1", run_id);
    }
    seed_criterion_decision(root.path(), "run-accepted", "accepted", &["a"], true);
    seed_criterion_decision(
        root.path(),
        "run-failed",
        "failed",
        &["execution_failure"],
        false,
    );
    seed_criterion_decision(
        root.path(),
        "run-unqualified",
        "inconclusive",
        &["missing_containment_showing"],
        false,
    );
    let mut client = cell.connect().await;

    let fetch = |run: &'static str| json!({"verb": "run_get", "run_id": run});
    let accepted = client.call(fetch("run-accepted")).await;
    let failed = client.call(fetch("run-failed")).await;
    let unqualified = client.call(fetch("run-unqualified")).await;

    assert_eq!(accepted["criterion_decision"]["outcome"], "accepted");
    assert_eq!(failed["criterion_decision"]["outcome"], "failed");
    assert_eq!(unqualified["criterion_decision"]["outcome"], "inconclusive");

    // The three outcomes are mutually distinguishable, and the unqualified one
    // explains itself and carries no showing.
    let outcomes = [
        accepted["criterion_decision"]["outcome"].clone(),
        failed["criterion_decision"]["outcome"].clone(),
        unqualified["criterion_decision"]["outcome"].clone(),
    ];
    assert_ne!(outcomes[0], outcomes[1]);
    assert_ne!(outcomes[1], outcomes[2]);
    assert_ne!(outcomes[0], outcomes[2]);
    assert_eq!(
        failed["criterion_decision"]["reasons"][0],
        "execution_failure"
    );
    assert_eq!(
        unqualified["criterion_decision"]["reasons"][0],
        "missing_containment_showing"
    );
    assert!(
        unqualified["criterion_decision"]
            .get("matching_showing")
            .is_none(),
        "an unqualified measurement carries no showing: {unqualified}"
    );
    assert!(accepted["criterion_decision"]["matching_showing"].is_object());
}

/// Acceptance criterion 3, legacy half: a record written before this change has
/// no criterion decision, and must still read its execution, settlement and
/// criteria — never a fabricated decision.
#[tokio::test]
async fn a_legacy_run_without_a_criterion_decision_still_reads_its_settlement() {
    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-legacy");
    let mut client = cell.connect().await;

    let record = client
        .call(json!({"verb": "run_get", "run_id": "run-legacy"}))
        .await;
    assert!(record.get("error").is_none(), "unexpected error: {record}");
    assert!(
        record.get("criterion_decision").is_none(),
        "a legacy run has no decision to show: {record}"
    );
    // The legacy facts still read: it executed, and the settlement rejected it.
    assert_eq!(record["execution"], "completed");
    assert_eq!(record["settlement"], "rejected");
    assert_eq!(record["criteria"][1]["standing"], "unsatisfied");

    let list = client
        .call(json!({"verb": "run_list", "case_id": "case-1"}))
        .await;
    let row = &list["runs"][0];
    assert!(
        row.get("criterion_outcome").is_none(),
        "a legacy run row shows no criterion outcome: {list}"
    );
}

/// Acceptance criterion 2: a missing or oversized criterion-decision record
/// degrades to the explicit *no decision* (unsettled) state — never an error,
/// never a blank outcome.
#[tokio::test]
async fn a_missing_or_oversized_criterion_decision_degrades_to_no_decision() {
    let (root, cell) = boot().await;
    // Missing: the settlement ran but wrote no decision for this attempt.
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-missing");
    // Oversized: a child-inflatable record past the read cap.
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-oversized");
    seed_criterion_decision(root.path(), "run-oversized", "accepted", &["a"], true);
    pad_to(
        &root
            .path()
            .join("runs")
            .join("run-oversized")
            .join("criterion-decision.json"),
        4 * 1024 * 1024 + 1,
    );
    let mut client = cell.connect().await;

    for run in ["run-missing", "run-oversized"] {
        let record = client.call(json!({"verb": "run_get", "run_id": run})).await;
        assert!(record.get("error").is_none(), "unexpected error: {record}");
        assert!(
            record.get("criterion_decision").is_none(),
            "an unread decision is no decision, not an error: {record}"
        );
        // Execution is untouched by the decision cap: the trace still folds.
        assert_eq!(record["execution"], "completed", "{record}");
    }

    let list = client.call(json!({"verb": "run_list"})).await;
    assert_eq!(list["runs"].as_array().unwrap().len(), 2, "{list}");
    for row in list["runs"].as_array().unwrap() {
        assert!(
            row.get("criterion_outcome").is_none(),
            "row {} must carry no outcome: {list}",
            row["run_id"]
        );
    }
}

/// `run.list` must surface the decision outcome so the list row distinguishes
/// an accepted, a failed and an unsettled run without opening each record.
#[tokio::test]
async fn run_list_surfaces_the_criterion_outcome() {
    let (root, cell) = boot().await;
    for run_id in ["run-accepted", "run-failed", "run-legacy"] {
        seed_rejected_despite_exit_zero(root.path(), "case-1", run_id);
    }
    seed_criterion_decision(root.path(), "run-accepted", "accepted", &["a"], true);
    seed_criterion_decision(
        root.path(),
        "run-failed",
        "failed",
        &["execution_failure"],
        false,
    );
    let mut client = cell.connect().await;

    let list = client.call(json!({"verb": "run_list"})).await;
    let row = |run: &str| {
        list["runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["run_id"] == run)
            .cloned()
            .unwrap_or_else(|| panic!("{run} missing from {list}"))
    };
    assert_eq!(row("run-accepted")["criterion_outcome"], "accepted");
    assert_eq!(row("run-failed")["criterion_outcome"], "failed");
    assert!(row("run-legacy").get("criterion_outcome").is_none());
}

/// #223, Q44/Q48: the run view shows the **current** qualification of the decision's dependencies,
/// resolved from the committed loss facts, and links the loss to the affected dependency — while the
/// historical decision stays readable unchanged.
#[tokio::test]
async fn a_run_view_shows_current_qualification_and_links_a_loss_to_its_dependency() {
    use sea_forge_authority::evidence_chain::{LinkQualification, RecordRef};
    use sea_forge_authority::qualification::{
        record_qualification_loss, LossState, QualificationLoss,
    };

    let (root, cell) = boot().await;
    seed_rejected_despite_exit_zero(root.path(), "case-1", "run-qual");
    seed_criterion_decision(root.path(), "run-qual", "accepted", &["a"], true);
    let mut client = cell.connect().await;

    // Before any loss, every dependency of the decision is qualified.
    let before = client
        .call(json!({"verb": "run_get", "run_id": "run-qual"}))
        .await;
    let deps = before["criterion_qualification"]
        .as_array()
        .unwrap_or_else(|| panic!("a decision reports its dependencies: {before}"));
    assert!(!deps.is_empty(), "{before}");
    assert!(deps.iter().all(|d| d["qualified"] == true), "{before}");
    assert!(
        deps.iter()
            .any(|d| d["evidence"]["identity"] == "obs:run-qual"),
        "the qualifying observation is a reported dependency: {before}"
    );
    // The instrument the measurement was taken with is a reported dependency too (#223, #236 review):
    // a loss naming it must be shown beside the affected instrument.
    assert!(
        deps.iter().any(|d| {
            d["evidence"]["kind"] == "instrument"
                && d["evidence"]["identity"] == "instrument:json-check"
        }),
        "the instrument is a reported dependency: {before}"
    );

    // The observation loses its qualification through the authority path.
    record_qualification_loss(
        root.path(),
        "test-authority",
        &QualificationLoss::new(
            RecordRef {
                owner: "realitytrace".into(),
                kind: "observation".into(),
                identity: "obs:run-qual".into(),
                revision: "rev-1".into(),
                qualification: LinkQualification::Qualified,
            },
            LossState::Stale,
            "superseded by rev-2",
        ),
    )
    .unwrap();

    // The instrument loses its qualification too: the loss is exposed beside the affected instrument.
    record_qualification_loss(
        root.path(),
        "test-authority",
        &QualificationLoss::new(
            RecordRef {
                owner: "cognate-workbench".into(),
                kind: "instrument".into(),
                identity: "instrument:json-check".into(),
                revision: "rev-1".into(),
                qualification: LinkQualification::Qualified,
            },
            LossState::Invalid,
            "instrument withdrawn",
        ),
    )
    .unwrap();

    let after = client
        .call(json!({"verb": "run_get", "run_id": "run-qual"}))
        .await;
    let deps = after["criterion_qualification"].as_array().unwrap();
    let observation = deps
        .iter()
        .find(|d| d["evidence"]["identity"] == "obs:run-qual")
        .unwrap_or_else(|| panic!("the observation dependency is still reported: {after}"));
    assert_eq!(observation["qualified"], false, "{after}");
    assert_eq!(observation["loss"]["state"], "stale", "{after}");
    assert_eq!(observation["loss"]["reason"], "superseded by rev-2");
    assert!(
        observation["loss"]["loss_ref"]
            .as_str()
            .is_some_and(|s| !s.is_empty()),
        "the loss links back to its ledger entry: {after}"
    );
    // The instrument dependency carries its own loss.
    let instrument = deps
        .iter()
        .find(|d| d["evidence"]["identity"] == "instrument:json-check")
        .unwrap_or_else(|| panic!("the instrument dependency is reported after its loss: {after}"));
    assert_eq!(instrument["qualified"], false, "{after}");
    assert_eq!(instrument["loss"]["state"], "invalid", "{after}");
    // A dependency with no loss stays usable, and the historical decision is unchanged.
    assert!(deps.iter().any(|d| d["qualified"] == true), "{after}");
    assert_eq!(
        after["criterion_decision"]["outcome"], "accepted",
        "{after}"
    );
}
