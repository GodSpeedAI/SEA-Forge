//! Loop 1 (#166) as an experiment Task on the converged path: legacy-contract mapping, the fail-closed
//! arm ceiling, and the six-rule decision fed from arm results. Synthetic contract and executor; no model.

use sea_forge_settlement::comparison::ComparisonInputs;
use sea_forge_settlement::comparison::{
    freeze_experiment_declaration, ComparisonOutcome, ExperimentDeclaration,
    EXPERIMENT_DECLARATION_VERSION,
};
use sea_forge_settlement::experiment_rules::{Rule, RuleDecision};
use sea_forge_settlement::experiment_task::{
    decide, paired_inputs, run_arm, ArmLedger, Ceilings, ContractTexts, ExperimentKind,
    LegacyContract, LegacyTask, RunExecutor, RunObservation, RunStatus, StopBasis, ARM_STOP_KIND,
};
use sha2::{Digest, Sha256};

fn sha(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn criteria() -> String {
    "---\ntype: godspeed-contract-criteria\ncontract_version: 1\n---\n\
| claim_id | statement | mandatory | ground | rule | evidence |\n|---|---|---|---|---|---|\n\
| C1 | pass rate not below baseline by more than 5 points | yes | empirical | paired_noninferiority(margin=0.05, level=0.90) | runner report |\n\
| C2 | tool-schema tokens fall by at least 10% | yes | conformance | static_ratio(max=0.90) | TE estimate |\n"
        .into()
}

fn tasks_md(count: usize) -> String {
    let mut text = "---\ntype: godspeed-contract-tasks\n---\n\
| task_id | commit | parent | package | test_files | instruction_sha256 |\n|---|---|---|---|---|---|\n"
        .to_string();
    for n in 1..=count {
        text.push_str(&format!(
            "| T{n:03} | {c} | {p} | . | tests/a{n}.test.ts;tests/b{n}.test.ts | {i} |\n",
            c = sha(&format!("c{n}")),
            p = sha(&format!("p{n}")),
            i = sha(&format!("i{n}")),
        ));
    }
    text
}

fn prediction() -> String {
    "---\ntype: godspeed-contract-prediction\ncontract_version: 1\n---\n\
| field | value |\n|---|---|\n\
| candidate | cognate agent configuration after toolprune apply, committed on a branch; baseline is commit 86fb45d1 |\n\
| aa_gate | run baseline twice, 3 repeats, 30 tasks (180 runs); if the lower bound is below -5 points the outcome is unresolved |\n\
| pinned_model | claude-sonnet-5-5 |\n\
| agent_command | scripts/improvement/claude-agent.sh |\n\
| per_run_caps | 150,000 tokens (input plus output plus cache creation; cache reads not counted) and 900 seconds |\n\
| test_command | each task's own test files only, via IMPROVEMENT_TEST_FILES |\n\
| ceiling_aa | 25,300,000 tokens (180 runs x 140,482, rounded up to the next 100,000) |\n\
| ceiling_candidate | 12,700,000 tokens (90 runs x 140,482, rounded up to the next 100,000) |\n"
        .into()
}

const REGRESSION: &str =
    "---\ntype: godspeed-contract-regression\n---\n| task_id | commit |\n|---|---|\n";

struct Files {
    manifest: String,
    criteria: String,
    tasks: String,
    prediction: String,
}

fn files(task_count: usize) -> Files {
    let (criteria, tasks, prediction) = (criteria(), tasks_md(task_count), prediction());
    let manifest = format!(
        "{}  criteria.md\n{}  prediction.md\n{}  regression.md\n{}  tasks.md\n",
        sha(&criteria),
        sha(&prediction),
        sha(REGRESSION),
        sha(&tasks)
    );
    Files {
        manifest,
        criteria,
        tasks,
        prediction,
    }
}

fn contract_from(f: &Files) -> Result<LegacyContract, String> {
    LegacyContract::from_texts(
        "cognate-toolprune-1a",
        "owner",
        &ContractTexts {
            manifest: &f.manifest,
            criteria: &f.criteria,
            tasks: &f.tasks,
            prediction: &f.prediction,
            regression: REGRESSION,
        },
    )
    .map_err(|e| e.0)
}

fn contract() -> LegacyContract {
    contract_from(&files(30)).unwrap()
}

// ---- mapping ----

#[test]
fn the_legacy_contract_maps_to_a_valid_declaration_that_keeps_its_content_digest() {
    let f = files(30);
    let contract = contract_from(&f).unwrap();
    let expected = format!("contract:{}", sha(&f.manifest));
    assert_eq!(contract.contract_digest(), expected);

    let aa = contract.to_declaration(ExperimentKind::Aa).unwrap();
    assert_eq!(aa.version, EXPERIMENT_DECLARATION_VERSION);
    assert_eq!(aa.contract.identity, "cognate-toolprune-1a");
    assert_eq!(aa.contract.revision, expected);
    assert_eq!(aa.comparison.revision, expected);
    assert_eq!(aa.repeats, 3);
    assert_eq!(aa.budget, 30 * 3 * 2);
    assert!(aa.baseline.contains("86fb45d1"));
    assert!(matches!(
        aa.rule,
        Rule::PairedNonInferiority { margin, level, min_tasks: 30, .. } if margin == 0.05 && level == 0.90
    ));
    assert!(aa
        .comparison_conditions
        .iter()
        .any(|c| c == "arm_token_ceiling=12650000"));
    assert!(aa
        .comparison_conditions
        .iter()
        .any(|c| c == "experiment_token_ceiling=25300000"));
    assert!(aa
        .comparison_conditions
        .iter()
        .any(|c| c == "model=claude-sonnet-5-5"));
    aa.validate().unwrap();

    let candidate = contract.to_declaration(ExperimentKind::Candidate).unwrap();
    assert_ne!(aa.digest().unwrap(), candidate.digest().unwrap());
    assert_eq!(candidate.budget, 30 * 3);
    assert!(candidate
        .comparison_conditions
        .iter()
        .any(|c| c == "arm_token_ceiling=12700000"));
}

#[test]
fn the_declaration_round_trips_through_json_with_the_same_digest() {
    let declaration = contract().to_declaration(ExperimentKind::Aa).unwrap();
    let text = serde_json::to_string(&declaration).unwrap();
    let back: ExperimentDeclaration = serde_json::from_str(&text).unwrap();
    assert_eq!(back, declaration);
    assert_eq!(back.digest().unwrap(), declaration.digest().unwrap());
    // Mapping twice is deterministic.
    assert_eq!(
        contract().to_declaration(ExperimentKind::Aa).unwrap(),
        declaration
    );
}

#[test]
fn a_contract_edit_a_short_task_set_or_a_missing_field_is_refused() {
    let mut edited = files(30);
    edited
        .tasks
        .push_str("| T031 | a | b | . | x.test.ts | c |\n");
    let error = contract_from(&edited).unwrap_err();
    assert!(error.contains("contract_digest_mismatch"), "{error}");

    let short = files(29);
    assert!(contract_from(&short).unwrap_err().contains("frozen floor"));

    let mut missing = files(30);
    missing.prediction = missing
        .prediction
        .replace("| pinned_model | claude-sonnet-5-5 |\n", "");
    // Re-seal the manifest so only the missing field is wrong.
    missing.manifest = format!(
        "{}  criteria.md\n{}  prediction.md\n{}  regression.md\n{}  tasks.md\n",
        sha(&missing.criteria),
        sha(&missing.prediction),
        sha(REGRESSION),
        sha(&missing.tasks)
    );
    assert!(contract_from(&missing)
        .unwrap_err()
        .contains("pinned_model"));
}

// ---- ceiling, fail-closed ----

fn obs(
    arm: &str,
    task: &str,
    repeat: u32,
    passed: bool,
    tokens: Option<u64>,
    status: RunStatus,
) -> RunObservation {
    RunObservation {
        arm: arm.into(),
        task: task.into(),
        repeat,
        passed,
        tokens,
        overshoot_tokens: None,
        seconds_millis: 1,
        status,
    }
}

fn small() -> Ceilings {
    Ceilings {
        per_run_tokens: 100,
        per_run_seconds: 10,
        arm_tokens: 250,
        experiment_tokens: 400,
    }
}

#[test]
fn a_run_that_could_pass_the_arm_ceiling_is_refused_and_the_stop_is_sticky() {
    let mut ledger = ArmLedger::new(small());
    ledger.admit("A").unwrap();
    assert!(ledger
        .record(obs("A", "T001", 1, true, Some(100), RunStatus::Ok))
        .is_none());
    ledger.admit("A").unwrap();
    assert!(ledger
        .record(obs("A", "T001", 2, true, Some(100), RunStatus::Ok))
        .is_none());
    // 200 spent + 100 per-run cap > 250: refused before the run.
    let stop = ledger.admit("A").unwrap_err();
    assert_eq!(stop.basis, StopBasis::ArmTokenCeiling);
    // Sticky, including for the other arm.
    assert_eq!(
        ledger.admit("B").unwrap_err().basis,
        StopBasis::ArmTokenCeiling
    );
    assert_eq!(ledger.total_spent(), Some(200));
}

#[test]
fn the_experiment_ceiling_spans_both_arms() {
    let mut ledger = ArmLedger::new(Ceilings {
        experiment_tokens: 350,
        ..small()
    });
    for (arm, repeat) in [("A", 1), ("A", 2), ("B", 1)] {
        ledger.admit(arm).unwrap();
        assert!(ledger
            .record(obs(arm, "T001", repeat, true, Some(100), RunStatus::Ok))
            .is_none());
    }
    // B is within its own arm ceiling (100 + 100 <= 250) but 300 + 100 > 350 across the experiment.
    assert_eq!(
        ledger.admit("B").unwrap_err().basis,
        StopBasis::ExperimentTokenCeiling
    );
}

#[test]
fn unknown_usage_a_cap_hit_and_an_overspent_run_each_stop_the_experiment() {
    for (tokens, status, basis) in [
        (None, RunStatus::UsageUnknown, StopBasis::UsageUnknown),
        (None, RunStatus::Ok, StopBasis::UsageUnknown),
        (Some(100), RunStatus::TimeCeiling, StopBasis::TimeCeiling),
        (Some(150), RunStatus::Ok, StopBasis::TokenCeiling),
        (None, RunStatus::AgentFailed, StopBasis::AgentFailed),
    ] {
        let mut ledger = ArmLedger::new(small());
        ledger.admit("A").unwrap();
        let stop = ledger
            .record(obs("A", "T001", 1, false, tokens, status))
            .unwrap();
        assert_eq!(stop.basis, basis);
        assert!(ledger.admit("A").is_err());
    }
    // Unknown usage is never counted as zero.
    let mut ledger = ArmLedger::new(small());
    ledger.record(obs("A", "T001", 1, false, None, RunStatus::UsageUnknown));
    assert_eq!(ledger.arm_spent("A"), None);
}

struct Fake {
    calls: usize,
    tokens: Option<u64>,
}

impl RunExecutor for Fake {
    fn execute(&mut self, task: &LegacyTask, arm: &str, repeat: u32) -> RunObservation {
        self.calls += 1;
        obs(arm, &task.task_id, repeat, true, self.tokens, RunStatus::Ok)
    }
}

fn tmp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[test]
fn run_arm_stops_at_the_ceiling_records_it_and_a_restart_keeps_the_stop() {
    let dir = tmp();
    let contract = contract();
    let comparison = contract.comparison_identity(ExperimentKind::Aa);
    let mut ledger = ArmLedger::new(small());
    let mut exec = Fake {
        calls: 0,
        tokens: Some(100),
    };
    let summary = run_arm(
        dir.path(),
        "runner",
        &comparison,
        "A",
        &contract.tasks,
        3,
        None,
        &mut ledger,
        &mut exec,
    )
    .unwrap();
    assert_eq!(exec.calls, 2, "a third run would pass the 250 arm ceiling");
    assert_eq!(
        summary.stop.as_ref().unwrap().basis,
        StopBasis::ArmTokenCeiling
    );
    assert!(!summary.complete);

    // Restart: the ledger rebuilds the observations and the stop; nothing runs again.
    let mut resumed = ArmLedger::resume(dir.path(), &comparison, small()).unwrap();
    assert_eq!(resumed.observations().len(), 2);
    assert_eq!(resumed.stop().unwrap().basis, StopBasis::ArmTokenCeiling);
    let mut exec2 = Fake {
        calls: 0,
        tokens: Some(100),
    };
    let again = run_arm(
        dir.path(),
        "runner",
        &comparison,
        "A",
        &contract.tasks,
        3,
        None,
        &mut resumed,
        &mut exec2,
    )
    .unwrap();
    assert_eq!(exec2.calls, 0);
    assert_eq!(again.stop.unwrap().basis, StopBasis::ArmTokenCeiling);

    let entries =
        sea_forge_ledger::LedgerStream::open(dir.path(), sea_forge_authority::cep::LEDGER_ID, "t")
            .unwrap()
            .read_entries()
            .unwrap();
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.record_kind == ARM_STOP_KIND)
            .count(),
        1
    );
}

#[test]
fn run_arm_treats_unknown_usage_as_a_recorded_stop() {
    let dir = tmp();
    let contract = contract();
    let comparison = contract.comparison_identity(ExperimentKind::Aa);
    let mut ledger = ArmLedger::new(small());
    let mut exec = Fake {
        calls: 0,
        tokens: None,
    };
    let summary = run_arm(
        dir.path(),
        "runner",
        &comparison,
        "A",
        &contract.tasks,
        3,
        None,
        &mut ledger,
        &mut exec,
    )
    .unwrap();
    assert_eq!(exec.calls, 1);
    assert_eq!(summary.stop.unwrap().basis, StopBasis::UsageUnknown);
}

#[test]
fn max_runs_bounds_one_call_without_stopping_the_experiment() {
    let dir = tmp();
    let contract = contract();
    let comparison = contract.comparison_identity(ExperimentKind::Aa);
    let mut ledger = ArmLedger::new(contract.ceilings(ExperimentKind::Aa));
    let mut exec = Fake {
        calls: 0,
        tokens: Some(10),
    };
    let summary = run_arm(
        dir.path(),
        "runner",
        &comparison,
        "A",
        &contract.tasks,
        3,
        Some(1),
        &mut ledger,
        &mut exec,
    )
    .unwrap();
    assert_eq!(
        (
            exec.calls,
            summary.executed,
            summary.stop.is_none(),
            summary.complete
        ),
        (1, 1, true, false)
    );
}

// ---- decision ----

fn all_runs(
    contract: &LegacyContract,
    arm: &str,
    passed: impl Fn(&str) -> bool,
) -> Vec<RunObservation> {
    contract
        .tasks
        .iter()
        .flat_map(|t| (1..=3).map(move |r| (t.task_id.clone(), r)))
        .map(|(task, repeat)| obs(arm, &task, repeat, passed(&task), Some(10), RunStatus::Ok))
        .collect()
}

fn ledger_with(contract: &LegacyContract, runs: Vec<RunObservation>) -> ArmLedger {
    let mut ledger = ArmLedger::new(contract.ceilings(ExperimentKind::Aa));
    for run in runs {
        assert!(ledger.record(run).is_none());
    }
    ledger
}

fn frozen_dir(contract: &LegacyContract, kind: ExperimentKind) -> tempfile::TempDir {
    let dir = tmp();
    freeze_experiment_declaration(
        dir.path(),
        "runner",
        &contract.to_declaration(kind).unwrap(),
    )
    .unwrap();
    dir
}

#[test]
fn identical_arms_decide_supported_and_a_regressing_arm_decides_contradicted() {
    let contract = contract();
    let dir = frozen_dir(&contract, ExperimentKind::Aa);
    let mut runs = all_runs(&contract, "A", |_| true);
    runs.extend(all_runs(&contract, "B", |_| true));
    let supported = decide(
        dir.path(),
        "runner",
        &contract,
        ExperimentKind::Aa,
        "A",
        "B",
        &ledger_with(&contract, runs),
    )
    .unwrap();
    assert_eq!(supported.decision, RuleDecision::Supported);
    assert_eq!(supported.outcome, ComparisonOutcome::Supported);
    assert_eq!(supported.contract.revision, contract.contract_digest());

    let dir = frozen_dir(&contract, ExperimentKind::Aa);
    let mut runs = all_runs(&contract, "A", |_| true);
    runs.extend(all_runs(&contract, "B", |_| false));
    let contradicted = decide(
        dir.path(),
        "runner",
        &contract,
        ExperimentKind::Aa,
        "A",
        "B",
        &ledger_with(&contract, runs),
    )
    .unwrap();
    assert_eq!(contradicted.decision, RuleDecision::Contradicted);
}

#[test]
fn a_partial_arm_is_unresolved_never_a_pass() {
    let contract = contract();
    let dir = frozen_dir(&contract, ExperimentKind::Aa);
    let mut runs = all_runs(&contract, "A", |_| true);
    runs.extend(all_runs(&contract, "B", |_| true).into_iter().take(10));
    let ledger = ledger_with(&contract, runs);
    let ComparisonInputs::Paired { pairs } =
        paired_inputs(&contract.tasks, 3, 2, ledger.observations(), "A", "B")
    else {
        panic!("paired inputs");
    };
    assert!(pairs.iter().any(|p| p.candidate_passed.is_none()));
    let settlement = decide(
        dir.path(),
        "runner",
        &contract,
        ExperimentKind::Aa,
        "A",
        "B",
        &ledger,
    )
    .unwrap();
    assert!(
        matches!(settlement.decision, RuleDecision::Unresolved { .. }),
        "{:?}",
        settlement.decision
    );
}

#[test]
fn deciding_requires_the_declaration_to_be_frozen() {
    let contract = contract();
    let dir = tmp();
    let ledger = ledger_with(&contract, all_runs(&contract, "A", |_| true));
    assert!(decide(
        dir.path(),
        "runner",
        &contract,
        ExperimentKind::Aa,
        "A",
        "B",
        &ledger
    )
    .is_err());
}

// ---- freeze immutability ----

#[test]
fn a_frozen_loop_one_declaration_cannot_be_substituted_at_its_revision() {
    let contract = contract();
    let dir = tmp();
    let declaration = contract.to_declaration(ExperimentKind::Aa).unwrap();
    let first = freeze_experiment_declaration(dir.path(), "runner", &declaration).unwrap();
    let again = freeze_experiment_declaration(dir.path(), "runner", &declaration).unwrap();
    assert_eq!(first.entry_ulid(), again.entry_ulid());

    let mut loosened = declaration.clone();
    loosened.rule = Rule::PairedNonInferiority {
        margin: 0.20,
        level: 0.90,
        seed: 158,
        resamples: 10_000,
        min_tasks: 30,
    };
    assert!(freeze_experiment_declaration(dir.path(), "runner", &loosened).is_err());

    let mut raised = declaration;
    raised
        .comparison_conditions
        .push("arm_token_ceiling=99999999".into());
    assert!(freeze_experiment_declaration(dir.path(), "runner", &raised).is_err());
}

/// The real owner contract, when present on this machine: its digest linkage is `contract:7572d5e1...`.
#[test]
fn the_real_cognate_toolprune_1a_contract_maps_when_present() {
    let dir = std::path::Path::new("/var/lib/godspeed/contracts/owner/cognate-toolprune-1a");
    if !dir.is_dir() {
        eprintln!("NOT_RUN: {} is not on this machine", dir.display());
        return;
    }
    let contract = LegacyContract::from_dir(dir, "cognate-toolprune-1a", "owner").unwrap();
    assert_eq!(
        contract.contract_digest(),
        "contract:7572d5e1c5b98d30b306e56f416da056023842e93978d09d983dbd08fa6fb6e0"
    );
    assert_eq!(contract.tasks.len(), 30);
    assert_eq!(contract.plan.baseline_commit, "86fb45d1");
    assert_eq!(
        contract.ceilings(ExperimentKind::Aa).experiment_tokens,
        25_300_000
    );
    contract
        .to_declaration(ExperimentKind::Aa)
        .unwrap()
        .validate()
        .unwrap();
}
