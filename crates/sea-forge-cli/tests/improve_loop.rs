//! Binary-spawn tests for `sea-forge improve` and `sea-forge disposition` (#165).
//!
//! The full open, settle, card and digest loop (supporting, contradicting, missing claim, fabricated
//! runner digest) is in `crates/sea-forge-authority/tests/improvement_loop.rs`, where the test-only contract
//! overrides exist. Here the shipped binary is driven: it has no such overrides, which is the property
//! under test, and the commands' own refusals and files.

use std::process::{Command, Output};

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";
const POLICY: &str = "version: \"0.1\"\nrules:\n  - name: a\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n";
const RUNNER: &str = "ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12";

struct Cell {
    dir: tempfile::TempDir,
}

impl Cell {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("demo.sea"), SRC).unwrap();
        std::fs::write(dir.path().join("policy.yaml"), POLICY).unwrap();
        Self { dir }
    }
    fn path(&self, name: &str) -> String {
        self.dir.path().join(name).display().to_string()
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_sea-forge"))
            .args(args)
            .output()
            .unwrap()
    }
    fn improve(&self, tail: &[&str]) -> Output {
        let root = self.path("cell");
        let policy = self.path("policy.yaml");
        let world = format!("demo={}", self.path("demo.sea"));
        let mut args = vec![
            "improve", "--root", &root, "--policy", &policy, "--world", &world,
        ];
        args.extend_from_slice(tail);
        self.run(&args)
    }
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn open_ignores_environment_overrides_of_the_contracts_root_and_uid() {
    let cell = Cell::new();
    // A contract directory the "improver" wrote itself, and the variables that would make it count in a
    // test build. The binary is a normal build: both are ignored.
    let fake = cell.path("fake-contracts");
    std::fs::create_dir_all(format!("{fake}/owner/mine")).unwrap();
    let args = [
        "open",
        "--contract",
        "mine",
        "--proposer",
        "p1",
        "--verifier-sha256",
        RUNNER,
    ];
    let root = cell.path("cell");
    let policy = cell.path("policy.yaml");
    let world = format!("demo={}", cell.path("demo.sea"));
    let out = Command::new(env!("CARGO_BIN_EXE_sea-forge"))
        .args([
            "improve", "--root", &root, "--policy", &policy, "--world", &world,
        ])
        .args(args)
        .env("SEA_FORGE_CONTRACTS_ROOT", &fake)
        .env("SEA_FORGE_CONTRACTS_UID_OVERRIDE", "0")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let said = text(&out);
    // It reached contract resolution (policy and world loaded) and refused there.
    assert!(said.contains("contract_unbound"), "{said}");
    assert!(!said.contains("operation="), "{said}");
}

#[test]
fn open_refuses_a_malformed_runner_digest_and_a_malformed_world() {
    let cell = Cell::new();
    let out = cell.improve(&[
        "open",
        "--contract",
        "c",
        "--proposer",
        "p",
        "--verifier-sha256",
        "nothex",
    ]);
    assert!(!out.status.success());
    assert!(text(&out).contains("64 lowercase hex"), "{}", text(&out));
    let out = cell.run(&[
        "improve",
        "--root",
        &cell.path("cell"),
        "--policy",
        &cell.path("policy.yaml"),
        "--world",
        "no-equals",
        "open",
        "--contract",
        "c",
        "--proposer",
        "p",
        "--verifier-sha256",
        RUNNER,
    ]);
    assert!(!out.status.success());
    assert!(text(&out).contains("--world must be"), "{}", text(&out));
}

#[test]
fn settle_refuses_an_unknown_operation_and_an_absent_report() {
    let cell = Cell::new();
    let report = cell.path("report.json");
    std::fs::write(&report, "{}").unwrap();
    let out = cell.improve(&[
        "settle",
        "--operation",
        "never-opened",
        "--report",
        &report,
        "--evaluator",
        "e1",
    ]);
    assert!(!out.status.success());
    let out = cell.improve(&[
        "settle",
        "--operation",
        "x",
        "--report",
        &cell.path("absent.json"),
        "--evaluator",
        "e1",
    ]);
    assert!(!out.status.success());
}

#[test]
fn the_card_of_an_unknown_operation_is_an_error() {
    let cell = Cell::new();
    let out = cell.run(&["disposition", "--root", &cell.path("cell"), "card", "nope"]);
    assert!(!out.status.success());
}

#[test]
fn the_digest_writes_one_file_per_week_even_when_the_week_is_empty() {
    let cell = Cell::new();
    let out_dir = cell.path("dispositions");
    let out = cell.run(&[
        "disposition",
        "--root",
        &cell.path("cell"),
        "digest",
        "--week",
        "2026-W49",
        "--out-dir",
        &out_dir,
    ]);
    assert!(out.status.success(), "{}", text(&out));
    let page = std::fs::read_to_string(format!("{out_dir}/2026-W49.md")).unwrap();
    assert!(page.contains("No improvement operation was settled this week."));
    let bad = cell.run(&[
        "disposition",
        "--root",
        &cell.path("cell"),
        "digest",
        "--week",
        "2026-W60",
        "--out-dir",
        &out_dir,
    ]);
    assert!(!bad.status.success());
}

#[test]
fn open_takes_the_rollback_and_hold_clear_flags_and_validates_them() {
    let cell = Cell::new();
    let base = [
        "open",
        "--contract",
        "c",
        "--proposer",
        "p",
        "--verifier-sha256",
        RUNNER,
    ];
    let with = |extra: &[&str]| {
        let mut a = base.to_vec();
        a.extend_from_slice(extra);
        cell.improve(&a)
    };
    // A revert names its cause, and the cause is one of the three.
    let said = text(&with(&["--reverts", "op-1"]));
    assert!(said.contains("--reverts-cause"), "{said}");
    let said = text(&with(&["--reverts", "op-1", "--reverts-cause", "because"]));
    assert!(said.contains("invalid value"), "{said}");
    let said = text(&with(&["--reverts-cause", "regression"]));
    assert!(said.contains("--reverts"), "{said}");
    // Valid flags are accepted: the binary gets as far as contract resolution and refuses there.
    for extra in [
        &["--reverts", "op-1", "--reverts-cause", "owner_objection"][..],
        &[
            "--operation-type",
            "decision_class_hold_clear",
            "--clears-hold",
            "tool_pruning",
        ][..],
    ] {
        let out = with(extra);
        assert!(!out.status.success());
        assert!(text(&out).contains("contract_unbound"), "{}", text(&out));
    }
}
