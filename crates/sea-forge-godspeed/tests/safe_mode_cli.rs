//! End-to-end tests for `godspeed safe-mode` (#147 slice 4, R1/R5).
//!
//! The contract under test is the cross-repo file seam shared with the
//! Workbench outer shell: `<root>/safe-mode-counter.json` (`0600`, atomic,
//! serialized) holding `{count, last_attempt_at, last_failure}`, where
//! `count` increments per recorded boot attempt. The doctor-side
//! `outer-safe-mode` check reads this file's metadata only; those cases
//! live in `doctor_cli.rs`.

#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

const FAILURE_SECRET: &str = "store open failed: sk-do-not-print-this-value";

fn safe_mode(root: &Path, extra_args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_godspeed"));
    command.env_clear();
    command.arg("safe-mode");
    for arg in extra_args {
        command.arg(arg);
    }
    command.arg("--root").arg(root);
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().expect("run godspeed safe-mode")
}

fn counter_path(root: &Path) -> PathBuf {
    root.join("safe-mode-counter.json")
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path)
        .expect("stat counter file")
        .permissions()
        .mode()
        & 0o777
}

fn read_counter(root: &Path) -> Value {
    let text = fs::read_to_string(counter_path(root)).expect("read counter file");
    serde_json::from_str(&text).expect("counter file is JSON")
}

fn parse_rfc3339(value: &Value, field: &str) -> i64 {
    let text = value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is a string: {value}"));
    time::OffsetDateTime::parse(text, &time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|error| panic!("{field} {text:?} is RFC3339: {error}"))
        .unix_timestamp()
}

#[test]
fn counter_created_0600_with_schema_and_increment_across_invocations() {
    let dir = TempDir::new().expect("temp cell");
    let root = dir.path();

    let first = safe_mode(root, &[], &[]);
    assert_eq!(
        first.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&first)
    );
    assert_eq!(mode_of(&counter_path(root)), 0o600, "counter is owner-only");
    let value = read_counter(root);
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("counter is a JSON object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["count", "last_attempt_at", "last_failure"],
        "schema is exactly the three contract fields: {value}"
    );
    assert_eq!(value["count"], 1);
    assert_eq!(value["last_failure"], "");
    let first_attempt = parse_rfc3339(&value, "last_attempt_at");

    // Human output names the recorded attempt without echoing file contents.
    let stdout = stdout_of(&first);
    assert!(stdout.contains("safe-mode"), "stdout: {stdout}");
    assert!(stdout.contains(&counter_path(root).display().to_string()));
    assert!(stdout.contains('1'), "stdout names the count: {stdout}");

    let second = safe_mode(root, &["--failure", FAILURE_SECRET], &[]);
    assert_eq!(
        second.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&second)
    );
    assert_eq!(mode_of(&counter_path(root)), 0o600, "counter stays 0600");
    let value = read_counter(root);
    assert_eq!(value["count"], 2, "second attempt increments: {value}");
    assert_eq!(value["last_failure"], FAILURE_SECRET);
    assert!(
        parse_rfc3339(&value, "last_attempt_at") >= first_attempt,
        "last_attempt_at advances: {value}"
    );
    // The failure text is operator-supplied free text: recorded in the file,
    // never echoed to either output stream.
    assert!(!stdout_of(&second).contains(FAILURE_SECRET));
    assert!(!stderr_of(&second).contains(FAILURE_SECRET));

    // A later attempt with no --failure preserves the last known failure.
    let third = safe_mode(root, &[], &[]);
    assert_eq!(
        third.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&third)
    );
    let value = read_counter(root);
    assert_eq!(value["count"], 3);
    assert_eq!(
        value["last_failure"], FAILURE_SECRET,
        "absent --failure preserves the previous last_failure"
    );
}

#[test]
fn json_output_reports_recorded_attempt_without_failure_text() {
    let dir = TempDir::new().expect("temp cell");

    let output = safe_mode(dir.path(), &["--failure", FAILURE_SECRET, "--json"], &[]);

    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    let value: Value = serde_json::from_slice(&output.stdout).expect("stdout is one JSON object");
    assert_eq!(value["schema"], "godspeed.safe-mode.v1");
    assert_eq!(
        value["counter_path"],
        counter_path(dir.path()).display().to_string()
    );
    assert_eq!(value["count"], 1);
    parse_rfc3339(&value, "last_attempt_at");
    assert_eq!(value["last_failure_present"], true);
    assert!(
        !stdout_of(&output).contains(FAILURE_SECRET),
        "failure text echoed to stdout"
    );
    assert!(
        !stderr_of(&output).contains(FAILURE_SECRET),
        "failure text echoed to stderr"
    );
}

#[test]
fn missing_root_is_created() {
    let dir = TempDir::new().expect("temp cell");
    let root = dir.path().join("nested").join("cell");

    let output = safe_mode(&root, &[], &[]);

    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    assert_eq!(read_counter(&root)["count"], 1);
}

#[test]
fn corrupted_counter_is_refused_and_left_untouched() {
    let dir = TempDir::new().expect("temp cell");
    let path = counter_path(dir.path());
    fs::write(&path, "not json at all\n").expect("write corrupted counter");

    let output = safe_mode(dir.path(), &[], &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr_of(&output).contains(&path.display().to_string()),
        "error names the counter path: {}",
        stderr_of(&output)
    );
    assert!(stdout_of(&output).is_empty(), "nothing recorded");
    assert_eq!(
        fs::read_to_string(&path).expect("re-read corrupted counter"),
        "not json at all\n",
        "corrupted counter is left untouched for manual inspection"
    );
}

#[test]
fn malformed_counter_fields_are_refused_without_clobbering() {
    let bodies = [
        "{\"count\":\"1\",\"last_attempt_at\":\"2026-01-01T00:00:00Z\",\"last_failure\":\"x\"}\n",
        "{\"count\":1,\"last_attempt_at\":\"not-a-time\",\"last_failure\":\"x\"}\n",
        "{\"count\":1,\"last_attempt_at\":\"2026-01-01T00:00:00Z\"}\n",
        "{\"count\":-1,\"last_attempt_at\":\"2026-01-01T00:00:00Z\",\"last_failure\":\"x\"}\n",
    ];
    for body in bodies {
        let dir = TempDir::new().expect("temp cell");
        let path = counter_path(dir.path());
        fs::write(&path, body).expect("write malformed counter");

        let output = safe_mode(dir.path(), &[], &[]);

        assert_eq!(output.status.code(), Some(2), "body: {body}");
        assert_eq!(
            fs::read_to_string(&path).expect("re-read malformed counter"),
            body,
            "malformed counter is never clobbered: {body}"
        );
    }
}

#[test]
fn empty_failure_is_refused_without_recording() {
    let dir = TempDir::new().expect("temp cell");

    let output = safe_mode(dir.path(), &["--failure", "  "], &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        !counter_path(dir.path()).exists(),
        "no attempt recorded for an empty failure"
    );
}

#[test]
fn oversized_failure_is_refused_before_writing() {
    let dir = TempDir::new().expect("temp cell");
    let huge = "a".repeat(70_000);

    let output = safe_mode(dir.path(), &["--failure", &huge], &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        !counter_path(dir.path()).exists(),
        "oversized record is never written"
    );
}

#[test]
fn concurrent_invocations_serialize_without_lost_increment() {
    let dir = TempDir::new().expect("temp cell");
    let root = dir.path().to_path_buf();
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let spawn = |barrier: std::sync::Arc<std::sync::Barrier>| {
        let root = root.clone();
        std::thread::spawn(move || {
            barrier.wait();
            safe_mode(&root, &[], &[])
        })
    };
    let first = spawn(barrier.clone());
    let second = spawn(barrier);
    let outputs = [
        first.join().expect("first safe-mode thread"),
        second.join().expect("second safe-mode thread"),
    ];

    for output in &outputs {
        assert_eq!(
            output.status.code(),
            Some(0),
            "both invocations record: {}",
            stderr_of(output)
        );
    }
    assert_eq!(
        read_counter(dir.path())["count"],
        2,
        "serialized increments are both counted"
    );
    // File locking leaves the (empty) `.lock` file in place and releases
    // the kernel lock on drop: a later invocation proceeds at once.
    assert!(
        dir.path().join("safe-mode-counter.json.lock").is_file(),
        "lock file remains after release"
    );
    let third = safe_mode(dir.path(), &[], &[]);
    assert_eq!(third.status.code(), Some(0), "{}", stderr_of(&third));
    assert_eq!(read_counter(dir.path())["count"], 3);
}

#[test]
fn foreign_directory_at_lock_path_is_refused_and_preserved() {
    let dir = TempDir::new().expect("temp cell");
    let lock_dir = dir.path().join("safe-mode-counter.json.lock");
    fs::create_dir(&lock_dir).expect("create foreign lock dir");
    fs::write(lock_dir.join("sentinel.txt"), "not ours").expect("write sentinel");

    let output = safe_mode(dir.path(), &[], &[]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(&output));
    assert_eq!(
        fs::read_to_string(lock_dir.join("sentinel.txt")).expect("sentinel preserved"),
        "not ours",
        "foreign lock contents are never deleted"
    );
    assert!(
        !counter_path(dir.path()).exists(),
        "no attempt recorded while the lock path is a foreign directory"
    );
}

#[test]
fn held_lock_times_out_bounded_and_preserves_counter() {
    let dir = TempDir::new().expect("temp cell");
    let first = safe_mode(dir.path(), &[], &[]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr_of(&first));
    let original = fs::read(counter_path(dir.path())).expect("read counter");

    // Hold the per-counter file lock the way a live writer would.
    let lock_path = dir.path().join("safe-mode-counter.json.lock");
    let lock_file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .expect("open lock file");
    lock_file.lock().expect("take lock file lock");

    let started = std::time::Instant::now();
    let output = safe_mode(dir.path(), &[], &[]);
    let elapsed = started.elapsed();
    drop(lock_file);

    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(&output));
    assert!(
        elapsed < std::time::Duration::from_secs(20),
        "contention is bounded by the lock deadline, not a hang: {elapsed:?}"
    );
    assert!(stdout_of(&output).is_empty(), "nothing recorded on timeout");
    assert!(
        stderr_of(&output).contains("safe-mode-counter.json"),
        "error names the counter: {}",
        stderr_of(&output)
    );
    assert_eq!(
        fs::read(counter_path(dir.path())).expect("re-read counter"),
        original,
        "counter is byte-identical after a refused attempt"
    );
    assert!(lock_path.is_file(), "lock file is preserved");

    // Once the holder releases, the next attempt records normally.
    let after = safe_mode(dir.path(), &[], &[]);
    assert_eq!(after.status.code(), Some(0), "{}", stderr_of(&after));
    assert_eq!(read_counter(dir.path())["count"], 2);
}
