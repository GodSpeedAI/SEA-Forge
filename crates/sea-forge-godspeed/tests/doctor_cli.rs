//! End-to-end tests for `godspeed doctor`.
//!
//! Doctor's contract is a process boundary: a script runs the binary and gates
//! on its exit status and its output. These tests drive that seam directly, with
//! an otherwise-empty environment, so a broken Cell is the fixture rather than
//! the host.

#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

const PROVIDER_KEY: &str = "GODSPEED_TEST_PROVIDER_KEY";
const PROVIDER_SECRET: &str = "sk-do-not-print-this-value";

fn doctor(root: &Path, json: bool, env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_godspeed"));
    command.env_clear();
    command.arg("doctor").arg("--root").arg(root);
    if json {
        command.arg("--json");
    }
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().expect("run godspeed doctor")
}

fn report(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "stdout is not one JSON object: {error}\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn check<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["checks"]
        .as_array()
        .unwrap_or_else(|| panic!("checks is not an array: {report}"))
        .iter()
        .find(|entry| entry["id"] == id)
        .unwrap_or_else(|| panic!("doctor did not report check {id:?}: {report}"))
}

fn status<'a>(report: &'a Value, id: &str) -> &'a str {
    check(report, id)["status"]
        .as_str()
        .unwrap_or_else(|| panic!("check {id} has no string status"))
}

fn summary<'a>(report: &'a Value, id: &str) -> &'a str {
    check(report, id)["summary"]
        .as_str()
        .unwrap_or_else(|| panic!("check {id} has no string summary"))
}

const ALL_CHECKS: [&str; 9] = [
    "cell-config",
    "authority-profile",
    "authority-socket",
    "socket-peers",
    "durable-store",
    "cognate-sdks",
    "tailscale-origin",
    "provider-keys",
    "outer-safe-mode",
];

fn write_server_yaml(root: &Path, body: &str) {
    fs::write(root.join("server.yaml"), body).expect("write server.yaml");
}

fn uid_of(path: &Path) -> u32 {
    fs::metadata(path).expect("stat fixture path").uid()
}

fn bind_socket(root: &Path, mode: u32) -> UnixListener {
    let socket = root.join("server.sock");
    let listener = UnixListener::bind(&socket).expect("bind fixture socket");
    fs::set_permissions(&socket, fs::Permissions::from_mode(mode)).expect("chmod fixture socket");
    listener
}

fn write_sqlite_store(root: &Path) {
    let mut bytes = b"SQLite format 3\0".to_vec();
    bytes.resize(4096, 0);
    fs::write(root.join("workbench.sqlite"), bytes).expect("write fixture store");
}

fn write_sdk(root: &Path, declared: &str, installed: Option<&str>) {
    let app = root.join("horizon");
    fs::create_dir_all(&app).expect("create SDK manifest directory");
    fs::write(
        app.join("package.json"),
        format!(
            "{{\n  \"name\": \"horizon\",\n  \"dependencies\": {{ \"@cognate/sdk\": \"{declared}\" }}\n}}\n"
        ),
    )
    .expect("write package.json");
    if let Some(version) = installed {
        let package = app.join("node_modules").join("@cognate").join("sdk");
        fs::create_dir_all(&package).expect("create installed SDK directory");
        fs::write(
            package.join("package.json"),
            format!("{{ \"name\": \"@cognate/sdk\", \"version\": \"{version}\" }}\n"),
        )
        .expect("write installed package.json");
    }
}

fn write_safe_mode_counter(root: &Path, count: u64, last_attempt_at: &str, last_failure: &str) {
    fs::write(
        root.join("safe-mode-counter.json"),
        format!(
            "{{\n  \"count\": {count},\n  \"last_attempt_at\": \"{last_attempt_at}\",\n  \"last_failure\": \"{last_failure}\"\n}}\n"
        ),
    )
    .expect("write safe-mode counter");
}

fn write_safe_mode_journal(root: &Path, body: &str) {
    fs::write(root.join("safe-mode-audit.jsonl"), body).expect("write safe-mode journal");
}

fn write_horizon_yaml(root: &Path, origin: &str, rp_id: &str) {
    fs::write(
        root.join("horizon.yaml"),
        format!("public_origin: {origin}\nrp_id: {rp_id}\n"),
    )
    .expect("write horizon.yaml");
}

/// A Cell on which every doctor check should pass, except checks a caller
/// deliberately breaks afterwards.
fn healthy_fixture() -> (TempDir, UnixListener) {
    let dir = tempfile::tempdir().expect("temp cell");
    let root = dir.path();
    let uid = uid_of(root);
    write_server_yaml(
        root,
        &format!(
            "authority_profile: hardened\n\
             gateway:\n  uid: {uid}\n\
             agent:\n  endpoints:\n    - id: prod\n      kind: open_ai_compatible\n      base_url: https://api.example.com\n      credential_ref: {PROVIDER_KEY}\n"
        ),
    );
    let listener = bind_socket(root, 0o600);
    write_sqlite_store(root);
    write_sdk(root, "0.11.0", Some("0.11.0"));
    write_horizon_yaml(root, "https://cell.tailnet.ts.net", "cell.tailnet.ts.net");
    write_safe_mode_counter(root, 1, "2026-12-12T00:00:00Z", "");
    write_safe_mode_journal(
        root,
        "{\"id\":\"a1\",\"recorded_at\":\"2026-12-12T00:00:00Z\",\"kind\":\"boot-attempt-failed\"}\n",
    );
    (dir, listener)
}

#[test]
fn broken_cell_reports_every_diagnostic_instead_of_aborting() {
    let dir = tempfile::tempdir().expect("temp cell");

    let output = doctor(dir.path(), true, &[]);

    assert_eq!(
        output.status.code(),
        Some(2),
        "a cell with no socket is broken"
    );
    let report = report(&output);
    assert_eq!(report["status"], "broken");
    assert_eq!(report["exit_code"], 2);
    for id in ALL_CHECKS {
        check(&report, id);
    }
    // The unavailable pieces are named rather than stopping the run.
    assert_eq!(status(&report, "authority-socket"), "broken");
    assert!(summary(&report, "authority-socket").contains("missing"));
    assert_eq!(status(&report, "durable-store"), "degraded");
    assert_eq!(status(&report, "provider-keys"), "degraded");
}

#[test]
fn missing_socket_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_server_yaml(dir.path(), "authority_profile: hardened\n");

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "authority-socket"), "broken");
    assert!(summary(&report, "authority-socket").contains("missing"));
}

#[test]
fn socket_with_wrong_mode_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_server_yaml(dir.path(), "authority_profile: hardened\n");
    let _listener = bind_socket(dir.path(), 0o666);

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "authority-socket"), "broken");
    assert!(
        summary(&report, "authority-socket").contains("0o666"),
        "summary names the actual mode: {}",
        summary(&report, "authority-socket")
    );
}

#[test]
fn socket_with_expected_mode_is_ok() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_server_yaml(dir.path(), "authority_profile: hardened\n");
    let _listener = bind_socket(dir.path(), 0o600);

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "authority-socket"), "ok");
}

#[test]
fn durable_store_that_is_not_a_regular_file_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    fs::create_dir_all(dir.path().join("workbench.sqlite")).expect("create store directory");

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "durable-store"), "broken");
    assert!(
        summary(&report, "durable-store").contains("regular file"),
        "summary names the shape failure: {}",
        summary(&report, "durable-store")
    );
}

#[test]
fn durable_store_with_a_foreign_header_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    fs::write(
        dir.path().join("workbench.sqlite"),
        b"not a sqlite database",
    )
    .expect("write store");

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "durable-store"), "broken");
    assert!(summary(&report, "durable-store").contains("SQLite"));
}

#[test]
fn absent_provider_key_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    let uid = uid_of(dir.path());
    write_server_yaml(
        dir.path(),
        &format!(
            "authority_profile: hardened\n\
             gateway:\n  uid: {uid}\n\
             agent:\n  endpoints:\n    - id: prod\n      credential_ref: {PROVIDER_KEY}\n"
        ),
    );
    let _listener = bind_socket(dir.path(), 0o600);

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "provider-keys"), "broken");
    assert!(summary(&report, "provider-keys").contains(PROVIDER_KEY));
}

#[test]
fn provider_key_value_never_reaches_either_output() {
    let (dir, _listener) = healthy_fixture();

    let output = doctor(dir.path(), true, &[(PROVIDER_KEY, PROVIDER_SECRET)]);

    let report = report(&output);
    assert_eq!(status(&report, "provider-keys"), "ok");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains(PROVIDER_SECRET), "secret leaked to stdout");
    assert!(!stderr.contains(PROVIDER_SECRET), "secret leaked to stderr");
    let details = &check(&report, "provider-keys")["details"];
    assert_eq!(details["credentials"][0]["credential_ref"], PROVIDER_KEY);
    assert_eq!(details["credentials"][0]["present"], true);
}

#[test]
fn sdk_declared_but_not_installed_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_sdk(dir.path(), "0.11.0", None);

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "cognate-sdks"), "broken");
    assert!(summary(&report, "cognate-sdks").contains("not installed"));
}

#[test]
fn sdk_installed_version_mismatch_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_sdk(dir.path(), "0.11.0", Some("0.10.0"));

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "cognate-sdks"), "broken");
    let package = &check(&report, "cognate-sdks")["details"]["packages"][0];
    assert_eq!(package["declared"], "0.11.0");
    assert_eq!(package["installed"], "0.10.0");
}

#[test]
fn sdk_declared_with_a_range_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_sdk(dir.path(), "^0.11.0", Some("0.11.0"));

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "cognate-sdks"), "broken");
    assert!(summary(&report, "cognate-sdks").contains("exact"));
}

#[test]
fn tailscale_origin_that_is_not_https_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_horizon_yaml(
        dir.path(),
        "http://cell.tailnet.ts.net",
        "cell.tailnet.ts.net",
    );

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "tailscale-origin"), "broken");
    assert!(summary(&report, "tailscale-origin").contains("https"));
}

#[test]
fn rp_id_that_does_not_match_the_origin_host_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_horizon_yaml(
        dir.path(),
        "https://cell.tailnet.ts.net",
        "other.tailnet.ts.net",
    );

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "tailscale-origin"), "broken");
    assert!(summary(&report, "tailscale-origin").contains("rpId"));
}

#[test]
fn rootless_dev_profile_is_reported() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_server_yaml(dir.path(), "authority_profile: rootless_dev\n");
    let _listener = bind_socket(dir.path(), 0o600);

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "authority-profile"), "ok");
    assert_eq!(
        check(&report, "authority-profile")["details"]["profile"],
        "rootless_dev"
    );
}

#[test]
fn invalid_server_yaml_is_reported_without_echoing_its_contents() {
    let dir = tempfile::tempdir().expect("temp cell");
    // The malformed scalar is a sentinel: doctor must report the parse failure
    // without reproducing what the operator wrote.
    write_server_yaml(
        dir.path(),
        "agent: { endpoints: [ { credential_ref: \"sk-do-not-print-this-value\"\n",
    );

    let output = doctor(dir.path(), true, &[]);

    let report = report(&output);
    assert_eq!(status(&report, "cell-config"), "broken");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stdout.contains(PROVIDER_SECRET),
        "config contents leaked to stdout"
    );
    assert!(
        !stderr.contains(PROVIDER_SECRET),
        "config contents leaked to stderr"
    );
}

#[test]
fn healthy_cell_exits_zero() {
    let (dir, _listener) = healthy_fixture();

    let output = doctor(dir.path(), true, &[(PROVIDER_KEY, PROVIDER_SECRET)]);

    let report = report(&output);
    assert_eq!(output.status.code(), Some(0), "report: {report}");
    assert_eq!(report["status"], "ok");
    assert_eq!(report["exit_code"], 0);
    for id in ALL_CHECKS {
        assert_eq!(
            status(&report, id),
            "ok",
            "check {id} should be ok: {report}"
        );
    }
}

#[test]
fn degraded_cell_exits_one() {
    let (dir, _listener) = healthy_fixture();
    // Remove the remote ingress binding and the provider endpoint while keeping
    // the Cell otherwise healthy: doctor runs, reports, and exits 1.
    let uid = uid_of(dir.path());
    write_server_yaml(
        dir.path(),
        &format!("authority_profile: hardened\ngateway:\n  uid: {uid}\n"),
    );
    fs::remove_file(dir.path().join("horizon.yaml")).expect("remove horizon.yaml");

    let output = doctor(dir.path(), true, &[]);

    let report = report(&output);
    assert_eq!(output.status.code(), Some(1), "report: {report}");
    assert_eq!(report["status"], "degraded");
    assert_eq!(status(&report, "tailscale-origin"), "degraded");
    assert_eq!(status(&report, "provider-keys"), "degraded");
}

#[test]
fn human_output_names_each_check_and_the_overall_state() {
    let (dir, _listener) = healthy_fixture();

    let output = doctor(dir.path(), false, &[(PROVIDER_KEY, PROVIDER_SECRET)]);

    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("godspeed doctor"));
    assert!(text.contains("ok"));
    for id in ALL_CHECKS {
        assert!(text.contains(id), "human output omits {id}:\n{text}");
    }
    assert!(!String::from_utf8_lossy(&output.stderr).contains(PROVIDER_SECRET));

    let path: PathBuf = dir.path().to_path_buf();
    assert!(text.contains(&path.display().to_string()));
}

#[test]
fn missing_outer_safe_mode_counter_is_degraded() {
    let dir = tempfile::tempdir().expect("temp cell");

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "outer-safe-mode"), "degraded");
    assert!(
        summary(&report, "outer-safe-mode").contains("missing"),
        "summary names the missing counter: {}",
        summary(&report, "outer-safe-mode")
    );
    let details = &check(&report, "outer-safe-mode")["details"];
    let counter = dir.path().join("safe-mode-counter.json");
    assert_eq!(details["counter_path"], counter.display().to_string());
    assert_eq!(details["counter_present"], false);
    assert_eq!(details["counter_status"], "missing");
    assert_eq!(details["count"], Value::Null);
    assert_eq!(details["journal_present"], false);
    assert_eq!(details["journal_lines"], Value::Null);
    assert_eq!(details["workbench_home"], Value::Null);
}

#[test]
fn corrupted_outer_safe_mode_counter_is_broken_without_echoing_contents() {
    let dir = tempfile::tempdir().expect("temp cell");
    let path = dir.path().join("safe-mode-counter.json");
    fs::write(&path, format!("not json: {PROVIDER_SECRET}\n")).expect("write corrupted counter");

    let output = doctor(dir.path(), true, &[]);

    let report = report(&output);
    assert_eq!(status(&report, "outer-safe-mode"), "broken");
    assert!(
        summary(&report, "outer-safe-mode").contains(&path.display().to_string()),
        "summary names the broken path: {}",
        summary(&report, "outer-safe-mode")
    );
    assert_eq!(
        check(&report, "outer-safe-mode")["details"]["counter_status"],
        "malformed"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stdout.contains(PROVIDER_SECRET),
        "counter contents leaked to stdout"
    );
    assert!(
        !stderr.contains(PROVIDER_SECRET),
        "counter contents leaked to stderr"
    );
}

#[test]
fn outer_safe_mode_counter_directory_is_broken() {
    let dir = tempfile::tempdir().expect("temp cell");
    fs::create_dir_all(dir.path().join("safe-mode-counter.json")).expect("create counter dir");

    let report = report(&doctor(dir.path(), true, &[]));

    assert_eq!(status(&report, "outer-safe-mode"), "broken");
    assert!(
        summary(&report, "outer-safe-mode").contains("regular file"),
        "{}",
        summary(&report, "outer-safe-mode")
    );
}

#[test]
fn outer_safe_mode_reports_metadata_and_journal_line_count_without_contents() {
    let dir = tempfile::tempdir().expect("temp cell");
    write_safe_mode_counter(dir.path(), 3, "2026-12-12T01:02:03Z", PROVIDER_SECRET);
    write_safe_mode_journal(
        dir.path(),
        &format!(
            "{{\"id\":\"a\",\"recorded_at\":\"2026-12-12T00:00:00Z\",\"kind\":\"x\",\"note\":\"{PROVIDER_SECRET}\"}}\n\
             {{\"id\":\"b\",\"recorded_at\":\"2026-12-12T00:01:00Z\",\"kind\":\"y\"}}\n\
             {{\"id\":\"c\",\"recorded_at\":\"2026-12-12T00:02:00Z\",\"kind\":\"z\"}}"
        ),
    );

    let output = doctor(dir.path(), true, &[]);

    let report = report(&output);
    assert_eq!(status(&report, "outer-safe-mode"), "ok");
    let details = &check(&report, "outer-safe-mode")["details"];
    assert_eq!(details["counter_present"], true);
    assert_eq!(details["counter_status"], "ok");
    assert_eq!(details["count"], 3);
    assert_eq!(details["last_attempt_at"], "2026-12-12T01:02:03Z");
    assert_eq!(
        details["last_failure_present"], true,
        "only presence of last_failure is reported, never its value"
    );
    assert_eq!(details["journal_present"], true);
    assert_eq!(
        details["journal_lines"], 3,
        "final line without a trailing newline still counts"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stdout.contains(PROVIDER_SECRET),
        "journal/last_failure secret leaked to stdout"
    );
    assert!(
        !stderr.contains(PROVIDER_SECRET),
        "journal/last_failure secret leaked to stderr"
    );

    // The human rendering carries the same metadata-only facts.
    let human = doctor(dir.path(), false, &[]);
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(text.contains("outer-safe-mode"), "human output: {text}");
    assert!(
        !text.contains(PROVIDER_SECRET),
        "journal/last_failure secret leaked to human output"
    );
}

#[test]
fn workbench_home_env_reports_workbench_metadata() {
    let cell = tempfile::tempdir().expect("temp cell");
    let home = tempfile::tempdir().expect("temp workbench home");
    write_safe_mode_counter(home.path(), 7, "2026-12-12T02:00:00Z", "wb failure");
    write_safe_mode_journal(
        home.path(),
        &format!(
            "{{\"id\":\"a\",\"recorded_at\":\"2026-12-12T00:00:00Z\",\"kind\":\"x\",\"note\":\"{PROVIDER_SECRET}\"}}\n\
             {{\"id\":\"b\",\"recorded_at\":\"2026-12-12T00:01:00Z\",\"kind\":\"y\"}}\n"
        ),
    );

    let output = doctor(
        cell.path(),
        true,
        &[("COGNATE_WORKBENCH_HOME", &home.path().display().to_string())],
    );

    let report = report(&output);
    assert_eq!(
        status(&report, "outer-safe-mode"),
        "ok",
        "a valid counter in either location is ok when nothing is malformed: {report}"
    );
    let details = &check(&report, "outer-safe-mode")["details"];
    assert_eq!(details["workbench_home"], home.path().display().to_string());
    assert_eq!(
        details["counter_present"], false,
        "cell counter still missing"
    );
    let locations = details["locations"]
        .as_array()
        .expect("locations is an array");
    assert_eq!(locations.len(), 2);
    let wb = &locations[1];
    assert_eq!(wb["source"], "workbench");
    assert_eq!(wb["counter_present"], true);
    assert_eq!(wb["count"], 7);
    assert_eq!(wb["last_attempt_at"], "2026-12-12T02:00:00Z");
    assert_eq!(wb["journal_present"], true);
    assert_eq!(wb["journal_lines"], 2);
    assert!(
        !String::from_utf8_lossy(&output.stdout).contains(PROVIDER_SECRET),
        "workbench journal contents leaked to stdout"
    );
}

#[test]
fn malformed_workbench_counter_is_broken_even_when_cell_counter_is_ok() {
    let cell = tempfile::tempdir().expect("temp cell");
    let home = tempfile::tempdir().expect("temp workbench home");
    write_safe_mode_counter(cell.path(), 2, "2026-12-12T00:00:00Z", "");
    let wb_counter = home.path().join("safe-mode-counter.json");
    fs::write(&wb_counter, "garbage\n").expect("write malformed workbench counter");

    let output = doctor(
        cell.path(),
        true,
        &[("COGNATE_WORKBENCH_HOME", &home.path().display().to_string())],
    );

    let report = report(&output);
    assert_eq!(status(&report, "outer-safe-mode"), "broken");
    assert!(
        summary(&report, "outer-safe-mode").contains(&wb_counter.display().to_string()),
        "summary names the malformed workbench path: {}",
        summary(&report, "outer-safe-mode")
    );
}
