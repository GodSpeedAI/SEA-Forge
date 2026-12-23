//! The active policy is the operator's (#283): a run may fill it in while the
//! cell has none, never replace it. `policy install` replaces it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ESCALATE: &str = r#"version: "0.1"
identity:
  source: test
  allow_unresolved: false
identity_bindings:
  - principal: operator_local
    actor_type: human
    role: operator
  - principal: security_officer
    actor_type: human
    role: R-SO
rules:
  - name: escalate-write
    verdict: escalate
    actor_role: operator
    operation_kind: write_file
    path_prefix: ""
  - name: allow-execute
    verdict: allow
    actor_role: operator
    operation_kind: execute_command
    argv0: sh
    sandbox_class: jail
"#;

fn sea_forge(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sea-forge"))
        .args(args)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap()
}

fn write(directory: &Path, name: &str, text: &str) -> PathBuf {
    let path = directory.join(name);
    fs::write(&path, text).unwrap();
    path
}

fn active(root: &Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(root.join("authority/active-policy.json")).unwrap()).unwrap()
}

fn rule_names(root: &Path) -> Vec<String> {
    active(root)["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn a_run_fills_in_a_missing_active_policy_and_never_replaces_one() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("state");
    let first = write(directory.path(), "first.yaml", ESCALATE);
    let second = write(
        directory.path(),
        "second.yaml",
        &ESCALATE.replace("escalate-write", "other-write"),
    );
    let run = |policy: &Path| {
        sea_forge(
            &root,
            &[
                "run",
                "--intent",
                "generate a .sea model",
                "--policy",
                policy.to_str().unwrap(),
            ],
        )
    };

    let output = run(&first);
    // The policy ends the run early; what it leaves behind is what counts here.
    assert_eq!(
        output.status.code(),
        Some(4),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let installed = active(&root);
    assert_eq!(rule_names(&root), ["escalate-write", "allow-execute"]);

    assert_eq!(run(&second).status.code(), Some(4));
    assert_eq!(
        active(&root),
        installed,
        "a run must not replace the policy"
    );
    // Both runs keep the bundle they ran under.
    let kept = fs::read_dir(root.join("authority/policy-bundles")).unwrap();
    assert_eq!(kept.count(), 2);

    let install = sea_forge(&root, &["policy", "install", second.to_str().unwrap()]);
    assert!(
        install.status.success(),
        "{}",
        String::from_utf8_lossy(&install.stderr)
    );
    assert_eq!(rule_names(&root), ["other-write", "allow-execute"]);
}

#[test]
fn a_bundle_that_does_not_load_is_not_installed() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("state");
    let good = write(directory.path(), "good.yaml", ESCALATE);
    let bad = write(directory.path(), "bad.yaml", "rules: [");
    assert!(
        sea_forge(&root, &["policy", "install", good.to_str().unwrap()])
            .status
            .success()
    );
    let before = active(&root);
    assert!(
        !sea_forge(&root, &["policy", "install", bad.to_str().unwrap()])
            .status
            .success()
    );
    assert_eq!(active(&root), before);
}
