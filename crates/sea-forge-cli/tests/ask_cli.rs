//! Binary-spawn tests for `sea-forge ask` (spec-adlc-thoth §8.6, §11.1).
//! Tests exit codes: 0 answered, 4 denied, 2 usage, 1 error.

use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn bin_path() -> String {
    env!("CARGO_BIN_EXE_sea-forge").to_owned()
}

fn temp_root(name: &str) -> std::path::PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    // macOS clocks tick in microseconds, so parallel tests can share a nanosecond reading:
    // add the process id and a process-wide counter so a directory is never reused.
    static NEXT_TEMP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nonce = format!(
        "{nonce}-{}-{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let root = std::env::temp_dir().join(format!("sea-forge-ask-{name}-{nonce}"));
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn ask_unknown_kind_exits_nonzero() {
    let root = temp_root("unknown_kind");
    let bin = bin_path();
    let _ = Command::new(&bin)
        .args(["self-model", "--root", root.to_str().unwrap(), "rebuild"])
        .output();
    let output = Command::new(&bin)
        .args([
            "ask",
            "bogus_kind",
            "foo",
            "--root",
            root.to_str().unwrap(),
            "--scope",
            "owner",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success(), "unknown kind must not succeed");
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn ask_without_snapshot_exits_1() {
    let root = temp_root("no_snapshot");
    let bin = bin_path();
    let output = Command::new(&bin)
        .args([
            "ask",
            "ask_capability",
            "domain-rust",
            "--root",
            root.to_str().unwrap(),
            "--scope",
            "owner",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    std::fs::remove_dir_all(root).ok();
}

/// T14B: the CLI adapter over the real Task 14A service — a granted policy
/// against a real, ledger-joined capability produces disposition "answered"
/// (not the fixture/denied paths the other tests above exercise).
#[test]
fn ask_with_granted_policy_answers_real_capability() {
    let root = temp_root("granted");
    let bin = bin_path();
    let _ = Command::new(&bin)
        .args(["self-model", "--root", root.to_str().unwrap(), "rebuild"])
        .output();

    let composed = sea_forge_self_model::load_composed(&sea_forge_self_model::bundled()).unwrap();
    let name = composed.concepts().into_iter().next().unwrap();

    let authority_dir = root.join("authority");
    std::fs::create_dir_all(&authority_dir).unwrap();
    std::fs::write(
        authority_dir.join("active-policy.json"),
        r#"
version: "0.1"
rules: []
policy_surfaces:
  self_disclosure:
    mode: deny-by-default
    grants:
      - name: full-grant
        actor_role: operator_local
        claim_classes:
          - declared_capability
          - installed_capability
          - demonstrated_capability
"#,
    )
    .unwrap();

    let output = Command::new(&bin)
        .args([
            "ask",
            "ask_capability",
            &name,
            "--root",
            root.to_str().unwrap(),
            "--scope",
            "owner",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "granted capability ask must succeed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("\"answered\""), "{stdout}");
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn ask_with_snapshot_but_no_policy_denies_exits_4() {
    let root = temp_root("denied");
    let bin = bin_path();
    let _ = Command::new(&bin)
        .args(["self-model", "--root", root.to_str().unwrap(), "rebuild"])
        .output();
    let output = Command::new(&bin)
        .args([
            "ask",
            "ask_capability",
            "domain-rust",
            "--root",
            root.to_str().unwrap(),
            "--scope",
            "owner",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(4),
        "absent surface must deny: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("denied"));
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn ask_without_scope_is_refused_with_usage_error() {
    let root = temp_root("no_scope");
    let output = Command::new(bin_path())
        .args([
            "ask",
            "ask_capability",
            "domain-rust",
            "--root",
            root.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--scope"), "{stderr}");
    std::fs::remove_dir_all(root).ok();
}
