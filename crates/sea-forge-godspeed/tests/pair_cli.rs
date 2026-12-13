//! End-to-end tests for `godspeed pair --bootstrap` (#141 S7/R5).
//!
//! The contract under test is the file seam Horizon consumes: a `0600`
//! `<root>/horizon-bootstrap.json` holding `{verifier_sha256, expires_at,
//! operator, tenant}` (never the raw token), plus the redeem URL printed to
//! stdout as the only place the raw token appears. Origin/rpId validation is
//! doctor's (`tailscale-origin` check), reused rather than duplicated, so the
//! refusal cases here mirror `doctor_cli.rs`.

#![cfg(unix)]

use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

const ORIGIN: &str = "https://cell.tailnet.ts.net";
const RP_ID: &str = "cell.tailnet.ts.net";

fn pair(root: &Path, extra_args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_godspeed"));
    command.env_clear();
    command.arg("pair");
    for arg in extra_args {
        command.arg(arg);
    }
    command.arg("--root").arg(root);
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().expect("run godspeed pair")
}

fn pair_bootstrap(root: &Path, env: &[(&str, &str)]) -> Output {
    pair(
        root,
        &[
            "--bootstrap",
            "--operator",
            "operator-1",
            "--tenant",
            "tenant-1",
        ],
        env,
    )
}

fn write_horizon_yaml(root: &Path, origin: &str, rp_id: &str) {
    fs::write(
        root.join("horizon.yaml"),
        format!("public_origin: {origin}\nrp_id: {rp_id}\n"),
    )
    .expect("write horizon.yaml");
}

fn bootstrap_path(root: &Path) -> PathBuf {
    root.join("horizon-bootstrap.json")
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The stdout contract is exactly one line: the redeem URL (plus newline).
fn redeem_token(output: &Output, expected_origin: &str) -> String {
    let stdout = stdout_of(output);
    let url = stdout.trim();
    assert_eq!(
        stdout.lines().count(),
        1,
        "stdout is exactly the redeem URL line: {stdout:?}"
    );
    let prefix = format!("{expected_origin}/m/pair-bootstrap#t=");
    let token = url
        .strip_prefix(&prefix)
        .unwrap_or_else(|| panic!("URL {url:?} lacks prefix {prefix:?}"));
    assert_eq!(token.len(), 64, "token is 64 hex chars: {token:?}");
    assert!(
        token
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()),
        "token is lowercase hex: {token:?}"
    );
    token.to_owned()
}

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path)
        .expect("stat bootstrap file")
        .permissions()
        .mode()
        & 0o777
}

fn unix_now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

#[test]
fn happy_path_writes_0600_verifier_file_and_prints_redeem_url() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);

    let before = unix_now();
    let output = pair_bootstrap(dir.path(), &[]);
    let after = unix_now();

    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    let token = redeem_token(&output, ORIGIN);

    let path = bootstrap_path(dir.path());
    assert_eq!(mode_of(&path), 0o600, "bootstrap file is owner-only");
    let text = fs::read_to_string(&path).expect("read bootstrap file");
    let value: serde_json::Value = serde_json::from_str(&text).expect("bootstrap file is JSON");

    let mut keys: Vec<&str> = value
        .as_object()
        .expect("bootstrap file is a JSON object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["expires_at", "operator", "tenant", "verifier_sha256"],
        "schema is exactly the four contract fields: {value}"
    );

    // verifier_sha256 is the lowercase hex SHA-256 of the 32 raw token bytes
    // (the bytes the hex token in the URL decodes to), never of the hex text.
    let raw = hex::decode(&token).expect("token decodes as hex");
    assert_eq!(raw.len(), 32);
    assert_eq!(
        value["verifier_sha256"],
        hex::encode(Sha256::digest(&raw)),
        "verifier binds the raw token bytes"
    );

    assert_eq!(value["operator"], "operator-1");
    assert_eq!(value["tenant"], "tenant-1");

    // expires_at is RFC3339 UTC, 300 seconds after minting.
    let expires_at = value["expires_at"]
        .as_str()
        .expect("expires_at is a string");
    let parsed =
        time::OffsetDateTime::parse(expires_at, &time::format_description::well_known::Rfc3339)
            .unwrap_or_else(|error| panic!("expires_at {expires_at:?} is RFC3339: {error}"));
    let expires_unix = parsed.unix_timestamp();
    assert!(
        expires_unix >= before + 299 && expires_unix <= after + 300,
        "expires_at {expires_at} is now+300s (window {before}..{after})"
    );

    // The raw token appears only in the printed URL: not in the file, not on
    // stderr (which carries only the non-credential path/expiry note).
    assert!(!text.contains(&token), "raw token stored in bootstrap file");
    assert!(
        !stderr_of(&output).contains(&token),
        "raw token leaked to stderr"
    );
}

#[test]
fn env_origin_and_rp_id_override_horizon_yaml() {
    let dir = TempDir::new().expect("temp cell");
    // No horizon.yaml at all: env is the only source and must win.
    let output = pair_bootstrap(
        dir.path(),
        &[
            ("GODSPEED_PUBLIC_ORIGIN", "https://env.tailnet.ts.net"),
            ("GODSPEED_RP_ID", "env.tailnet.ts.net"),
        ],
    );

    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    redeem_token(&output, "https://env.tailnet.ts.net");
    assert!(bootstrap_path(dir.path()).exists());
}

#[test]
fn origin_with_port_and_trailing_slash_keeps_port_in_redeem_url() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), "https://cell.tailnet.ts.net:8443/", RP_ID);

    let output = pair_bootstrap(dir.path(), &[]);

    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    redeem_token(&output, "https://cell.tailnet.ts.net:8443");
}

#[test]
fn non_https_origin_is_refused_without_minting() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), "http://cell.tailnet.ts.net", RP_ID);

    let output = pair_bootstrap(dir.path(), &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr_of(&output).contains("https"),
        "stderr: {}",
        stderr_of(&output)
    );
    assert!(
        stdout_of(&output).is_empty(),
        "no URL printed: {}",
        stdout_of(&output)
    );
    assert!(
        !bootstrap_path(dir.path()).exists(),
        "no bootstrap file minted"
    );
}

#[test]
fn rp_id_mismatch_is_refused_without_minting() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, "other.tailnet.ts.net");

    let output = pair_bootstrap(dir.path(), &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr_of(&output).contains("rpId"),
        "stderr: {}",
        stderr_of(&output)
    );
    assert!(
        stdout_of(&output).is_empty(),
        "no URL printed: {}",
        stdout_of(&output)
    );
    assert!(
        !bootstrap_path(dir.path()).exists(),
        "no bootstrap file minted"
    );
}

#[test]
fn invalid_horizon_yaml_is_refused_without_minting() {
    let dir = TempDir::new().expect("temp cell");
    fs::write(
        dir.path().join("horizon.yaml"),
        "public_origin: [unclosed\n",
    )
    .expect("write broken horizon.yaml");

    let output = pair_bootstrap(dir.path(), &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        !bootstrap_path(dir.path()).exists(),
        "no bootstrap file minted"
    );
}

#[test]
fn missing_operator_is_refused_without_minting() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);

    let output = pair(dir.path(), &["--bootstrap", "--tenant", "tenant-1"], &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr_of(&output).contains("operator"),
        "stderr names the missing field: {}",
        stderr_of(&output)
    );
    assert!(
        !bootstrap_path(dir.path()).exists(),
        "no bootstrap file minted"
    );
}

#[test]
fn pair_without_bootstrap_flag_is_refused() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);

    let output = pair(dir.path(), &[], &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        !bootstrap_path(dir.path()).exists(),
        "no bootstrap file minted"
    );
}

#[test]
fn unconsumed_unexpired_bootstrap_file_is_not_overwritten() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);

    let first = pair_bootstrap(dir.path(), &[]);
    assert_eq!(
        first.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&first)
    );
    let path = bootstrap_path(dir.path());
    let original = fs::read(&path).expect("read first bootstrap file");

    let second = pair_bootstrap(dir.path(), &[]);

    assert_eq!(second.status.code(), Some(2));
    let stderr = stderr_of(&second);
    assert!(
        stderr.contains(&path.display().to_string()),
        "error names the bootstrap path: {stderr}"
    );
    assert!(
        stderr.contains("expires"),
        "error names the expiry: {stderr}"
    );
    assert!(stdout_of(&second).is_empty(), "no second token printed");
    assert_eq!(
        fs::read(&path).expect("re-read bootstrap file"),
        original,
        "unconsumed unexpired file is byte-identical after refused overwrite"
    );
}

#[test]
fn expired_bootstrap_file_may_be_replaced() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);
    let path = bootstrap_path(dir.path());
    fs::write(
        &path,
        format!(
            "{{\n  \"verifier_sha256\": \"{}\",\n  \"expires_at\": \"2000-01-01T00:00:00Z\",\n  \"operator\": \"old-operator\",\n  \"tenant\": \"old-tenant\"\n}}\n",
            "0".repeat(64)
        ),
    )
    .expect("write expired bootstrap file");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("chmod expired file");

    let output = pair_bootstrap(dir.path(), &[]);

    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    let token = redeem_token(&output, ORIGIN);
    let value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read replaced file"))
            .expect("replaced file is JSON");
    let raw = hex::decode(&token).expect("token decodes as hex");
    assert_eq!(value["verifier_sha256"], hex::encode(Sha256::digest(&raw)));
    assert_eq!(value["operator"], "operator-1");
    assert_eq!(mode_of(&path), 0o600, "replaced file stays owner-only");
}

#[test]
fn malformed_existing_bootstrap_file_is_refused_without_clobbering() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);
    let path = bootstrap_path(dir.path());
    fs::write(&path, "not json at all\n").expect("write malformed bootstrap file");

    let output = pair_bootstrap(dir.path(), &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr_of(&output).contains(&path.display().to_string()),
        "error names the bootstrap path: {}",
        stderr_of(&output)
    );
    assert_eq!(
        fs::read_to_string(&path).expect("re-read malformed file"),
        "not json at all\n",
        "malformed file is left untouched for manual inspection"
    );
}

#[test]
fn origin_with_out_of_range_port_is_refused_before_minting() {
    let dir = TempDir::new().expect("temp cell");
    let output = pair_bootstrap(
        dir.path(),
        &[
            (
                "GODSPEED_PUBLIC_ORIGIN",
                "https://cell.tailnet.ts.net:99999",
            ),
            ("GODSPEED_RP_ID", RP_ID),
        ],
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr_of(&output).contains("port out of range"),
        "{}",
        stderr_of(&output)
    );
    assert!(
        !bootstrap_path(dir.path()).exists(),
        "no bootstrap file is minted"
    );
}

#[test]
fn oversized_identity_is_refused_before_writing() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);
    let huge = "a".repeat(70_000);
    let output = pair(
        dir.path(),
        &["--bootstrap", "--operator", &huge, "--tenant", "tenant-1"],
        &[],
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(
        !bootstrap_path(dir.path()).exists(),
        "oversized record is never written"
    );
}

#[test]
fn surrounding_whitespace_in_origin_is_trimmed_from_the_redeem_url() {
    let dir = TempDir::new().expect("temp cell");
    let output = pair_bootstrap(
        dir.path(),
        &[
            ("GODSPEED_PUBLIC_ORIGIN", "  https://cell.tailnet.ts.net\n"),
            ("GODSPEED_RP_ID", RP_ID),
        ],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    assert_eq!(
        stdout.lines().count(),
        1,
        "exactly one stdout line: {stdout:?}"
    );
    assert!(
        stdout.starts_with(&format!("{ORIGIN}/m/pair-bootstrap#t=")),
        "{stdout}"
    );
}

#[test]
fn expired_record_with_invalid_fields_is_refused_without_replacement() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);
    let path = bootstrap_path(dir.path());
    let malformed = "{\"verifier_sha256\":\"not-a-hash\",\"expires_at\":\"2000-01-01T00:00:00Z\",\"operator\":\"\",\"tenant\":\"\"}\n";
    fs::write(&path, malformed).expect("write malformed expired bootstrap file");

    let output = pair_bootstrap(dir.path(), &[]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        fs::read_to_string(&path).expect("re-read malformed file"),
        malformed,
        "malformed expired file is left untouched for manual inspection"
    );
}

#[test]
fn concurrent_mints_produce_exactly_one_winner() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);
    let root = dir.path().to_path_buf();
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let spawn = |barrier: std::sync::Arc<std::sync::Barrier>| {
        let root = root.clone();
        std::thread::spawn(move || {
            barrier.wait();
            pair_bootstrap(&root, &[])
        })
    };
    let first = spawn(barrier.clone());
    let second = spawn(barrier);
    let outputs = [
        first.join().expect("first pair thread"),
        second.join().expect("second pair thread"),
    ];
    let winners: Vec<&std::process::Output> = outputs
        .iter()
        .filter(|o| o.status.code() == Some(0))
        .collect();
    assert_eq!(
        winners.len(),
        1,
        "exactly one mint wins: {:?}",
        outputs.iter().map(|o| o.status.code()).collect::<Vec<_>>()
    );
    // The surviving file's verifier matches the winner's printed token.
    let winner_stdout = stdout_of(winners[0]);
    let token = winner_stdout
        .trim()
        .split("#t=")
        .nth(1)
        .expect("redeem token");
    let raw = hex::decode(token).expect("token decodes as hex");
    let value: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(bootstrap_path(dir.path())).expect("read bootstrap file"),
    )
    .expect("bootstrap file is JSON");
    assert_eq!(value["verifier_sha256"], hex::encode(Sha256::digest(&raw)));
}

#[test]
fn foreign_directory_at_lock_path_is_refused_and_preserved() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);
    let lock_dir = dir.path().join("horizon-bootstrap.json.lock");
    fs::create_dir(&lock_dir).expect("create foreign lock dir");
    fs::write(lock_dir.join("sentinel.txt"), "not ours").expect("write sentinel");

    let output = pair_bootstrap(dir.path(), &[]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(&output));
    assert_eq!(
        fs::read_to_string(lock_dir.join("sentinel.txt")).expect("sentinel preserved"),
        "not ours",
        "foreign lock contents are never deleted"
    );
    assert!(
        !bootstrap_path(dir.path()).exists(),
        "no bootstrap file is minted"
    );
}

#[test]
fn held_lock_times_out_bounded_without_minting() {
    let dir = TempDir::new().expect("temp cell");
    write_horizon_yaml(dir.path(), ORIGIN, RP_ID);

    // Hold the per-bootstrap-file lock the way a live writer would.
    let lock_path = dir.path().join("horizon-bootstrap.json.lock");
    let lock_file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .expect("open lock file");
    lock_file.lock().expect("take lock file lock");

    let started = std::time::Instant::now();
    let output = pair_bootstrap(dir.path(), &[]);
    let elapsed = started.elapsed();
    drop(lock_file);

    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(&output));
    assert!(
        elapsed < std::time::Duration::from_secs(20),
        "contention is bounded by the lock deadline, not a hang: {elapsed:?}"
    );
    assert!(stdout_of(&output).is_empty(), "no token printed on timeout");
    assert!(
        !bootstrap_path(dir.path()).exists(),
        "no bootstrap file is minted while locked"
    );
    assert!(lock_path.is_file(), "lock file is preserved");

    // Once released, minting proceeds normally.
    let after = pair_bootstrap(dir.path(), &[]);
    assert_eq!(after.status.code(), Some(0), "{}", stderr_of(&after));
    assert!(bootstrap_path(dir.path()).exists());
}
