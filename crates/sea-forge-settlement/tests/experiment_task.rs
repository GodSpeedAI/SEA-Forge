//! Loop 1 (#166) as an experiment Task on the converged path: legacy-contract mapping, the fail-closed
//! arm ceiling, and the six-rule decision fed from arm results. Synthetic contract and executor; no model.

use sea_forge_settlement::comparison::ComparisonInputs;
use sea_forge_settlement::comparison::{
    freeze_experiment_declaration, ComparisonOutcome, ExperimentDeclaration,
    EXPERIMENT_DECLARATION_VERSION,
};
use sea_forge_settlement::experiment_rules::{Rule, RuleDecision};
use sea_forge_settlement::experiment_task::{
    decide, derive_run_id, pair_order, paired_inputs, paired_inputs_under, run_arm, run_passed,
    tally, validate_control, verify_evidence, ArmLedger, ArmStop, CapBehaviour, Ceilings,
    ContractTexts, ControlKind, ExperimentKind, LegacyContract, LegacyTask, RunExecutor,
    RunObservation, RunStatus, StopBasis, ARM_STOP_KIND, INFRASTRUCTURE_FAILURE_LIMIT,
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
| repeats | 3 |\n\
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
    assert_eq!(candidate.budget, 30 * 3 * 2);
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
        run_id: None,
        oracle_exit: None,
        oracle_log_sha256: None,
        workspace_head: None,
        arm_commit: None,
    }
}

fn small() -> Ceilings {
    Ceilings {
        per_run_tokens: 100,
        per_run_seconds: 10,
        arm_tokens: 250,
        experiment_tokens: 400,
        cap_behaviour: CapBehaviour::Stop,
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
    fn execute(
        &mut self,
        task: &LegacyTask,
        arm: &str,
        repeat: u32,
        _attempt: u32,
    ) -> RunObservation {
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
        &["A"],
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
        &["A"],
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
        &["A"],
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
        &["A"],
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
        paired_inputs(&contract.tasks, 3, ledger.observations(), "A", "B")
    else {
        panic!("paired inputs");
    };
    assert!(pairs.iter().any(|p| p.candidate_passes.is_none()));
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

// ---- #166 measurement validity: termination conditions, controls, evidence ----

fn run_with(
    dir: &std::path::Path,
    ledger: &mut ArmLedger,
    exec: &mut dyn RunExecutor,
    repeats: u32,
) -> sea_forge_settlement::experiment_task::ArmRunSummary {
    let contract = contract();
    let comparison = contract.comparison_identity(ExperimentKind::Aa);
    run_arm(
        dir,
        "runner",
        &comparison,
        &["A"],
        &contract.tasks,
        repeats,
        None,
        ledger,
        exec,
    )
    .unwrap()
}

/// Returns a scripted status per call, with controls and a record of preserved stops.
struct Scripted {
    statuses: Vec<RunStatus>,
    calls: usize,
    tokens: u64,
    controls: Option<(RunObservation, RunObservation)>,
    control_calls: usize,
    preserved: Vec<ArmStop>,
}

impl Scripted {
    fn new(statuses: Vec<RunStatus>) -> Self {
        Self {
            statuses,
            calls: 0,
            tokens: 10,
            controls: None,
            control_calls: 0,
            preserved: Vec::new(),
        }
    }
}

impl RunExecutor for Scripted {
    fn execute(
        &mut self,
        task: &LegacyTask,
        arm: &str,
        repeat: u32,
        _attempt: u32,
    ) -> RunObservation {
        let status = self.statuses[self.calls.min(self.statuses.len() - 1)];
        self.calls += 1;
        obs(
            arm,
            &task.task_id,
            repeat,
            status == RunStatus::Ok,
            Some(self.tokens),
            status,
        )
    }
    fn control(&mut self, _task: &LegacyTask, kind: ControlKind) -> Option<RunObservation> {
        self.control_calls += 1;
        self.controls.as_ref().map(|(pass, fail)| match kind {
            ControlKind::Pass => pass.clone(),
            ControlKind::Fail => fail.clone(),
        })
    }
    fn preserve_stop(&mut self, stop: &ArmStop) {
        self.preserved.push(stop.clone());
    }
}

fn control_obs(passed: bool, exit: Option<i32>, status: RunStatus) -> RunObservation {
    RunObservation {
        run_id: Some("control-x".into()),
        oracle_exit: exit,
        oracle_log_sha256: Some("ab".repeat(32)),
        ..obs("control", "T001", 1, passed, Some(0), status)
    }
}

fn good_controls() -> (RunObservation, RunObservation) {
    (
        control_obs(true, Some(0), RunStatus::Ok),
        control_obs(false, Some(1), RunStatus::Ok),
    )
}

#[test]
fn consecutive_infrastructure_failures_beyond_the_limit_stop_the_experiment() {
    assert_eq!(INFRASTRUCTURE_FAILURE_LIMIT, 3);
    for failure in [
        RunStatus::AgentFailed,
        RunStatus::OracleError,
        RunStatus::WorkspaceFailed,
    ] {
        let dir = tmp();
        let mut ledger = ArmLedger::new(contract().ceilings(ExperimentKind::Aa));
        let mut exec = Scripted::new(vec![failure]);
        let summary = run_with(dir.path(), &mut ledger, &mut exec, 3);
        assert_eq!(
            exec.calls, 4,
            "{failure:?}: the fourth consecutive failure stops it"
        );
        let stop = summary.stop.unwrap();
        assert_eq!(stop.basis, StopBasis::InfrastructureFailure);
        assert_eq!(exec.preserved, vec![stop]);
        // Every observation, including the failed ones, is kept in the ledger.
        assert_eq!(ledger.observations().len(), 4);
    }
}

#[test]
fn a_run_that_completes_resets_the_infrastructure_failure_count() {
    let dir = tmp();
    let mut ledger = ArmLedger::new(contract().ceilings(ExperimentKind::Aa));
    let f = RunStatus::OracleError;
    let mut exec = Scripted::new(vec![f, f, f, RunStatus::Ok, f, f, f, RunStatus::Ok]);
    let summary = run_with(dir.path(), &mut ledger, &mut exec, 1);
    // Three failures, a good run, three failures, a good run: never more than three in a row.
    assert_eq!(exec.calls, ledger.observations().len());
    assert!(exec.calls >= 8);
    assert!(
        summary.stop.is_none() || summary.stop.unwrap().basis != StopBasis::InfrastructureFailure
    );
}

#[test]
fn the_infrastructure_failure_count_survives_a_restart() {
    let dir = tmp();
    let mut ledger = ArmLedger::new(contract().ceilings(ExperimentKind::Aa));
    let mut exec = Scripted::new(vec![RunStatus::OracleError]);
    let comparison = contract().comparison_identity(ExperimentKind::Aa);
    let contract = contract();
    run_arm(
        dir.path(),
        "runner",
        &comparison,
        &["A"],
        &contract.tasks,
        3,
        Some(3),
        &mut ledger,
        &mut exec,
    )
    .unwrap();
    assert!(
        ledger.stop().is_none(),
        "three in a row is within the limit"
    );
    let mut resumed = ArmLedger::resume(
        dir.path(),
        &comparison,
        contract.ceilings(ExperimentKind::Aa),
    )
    .unwrap();
    let mut exec = Scripted::new(vec![RunStatus::OracleError]);
    let summary = run_with(dir.path(), &mut resumed, &mut exec, 3);
    assert_eq!(exec.calls, 1);
    assert_eq!(
        summary.stop.unwrap().basis,
        StopBasis::InfrastructureFailure
    );
}

#[test]
fn an_invalid_control_stops_before_any_billed_run_and_keeps_the_evidence() {
    let wrong: Vec<(&str, (RunObservation, RunObservation))> = vec![
        (
            "known-pass control recorded a fail",
            (
                control_obs(false, Some(1), RunStatus::Ok),
                good_controls().1,
            ),
        ),
        (
            "known-fail control recorded a pass",
            (good_controls().0, control_obs(true, Some(0), RunStatus::Ok)),
        ),
        (
            "control with no oracle verdict",
            (
                good_controls().0,
                control_obs(false, None, RunStatus::OracleError),
            ),
        ),
    ];
    for (why, controls) in wrong {
        let dir = tmp();
        let mut ledger = ArmLedger::new(contract().ceilings(ExperimentKind::Aa));
        let mut exec = Scripted::new(vec![RunStatus::Ok]);
        exec.controls = Some(controls);
        let summary = run_with(dir.path(), &mut ledger, &mut exec, 3);
        assert_eq!(exec.calls, 0, "{why}: nothing billed runs");
        let stop = summary.stop.unwrap();
        assert_eq!(stop.basis, StopBasis::InvalidMeasurement, "{why}");
        assert_eq!(exec.preserved.len(), 1, "{why}");
        // Sticky across a restart.
        let comparison = contract().comparison_identity(ExperimentKind::Aa);
        let resumed = ArmLedger::resume(
            dir.path(),
            &comparison,
            contract().ceilings(ExperimentKind::Aa),
        )
        .unwrap();
        assert_eq!(resumed.stop().unwrap().basis, StopBasis::InvalidMeasurement);
    }
}

#[test]
fn valid_controls_are_checked_once_per_call_and_the_runs_proceed() {
    let dir = tmp();
    let mut ledger = ArmLedger::new(contract().ceilings(ExperimentKind::Aa));
    let mut exec = Scripted::new(vec![RunStatus::Ok]);
    exec.controls = Some(good_controls());
    let summary = run_with(dir.path(), &mut ledger, &mut exec, 2);
    assert_eq!(exec.control_calls, 2, "pass and fail, once");
    assert!(exec.calls > 0);
    assert!(summary.stop.is_none() || summary.stop.unwrap().basis != StopBasis::InvalidMeasurement);
}

#[test]
fn validate_control_demands_the_right_verdict_and_the_evidence_fields() {
    let (pass, fail) = good_controls();
    assert!(validate_control(ControlKind::Pass, &pass).is_ok());
    assert!(validate_control(ControlKind::Fail, &fail).is_ok());
    assert!(validate_control(ControlKind::Pass, &fail).is_err());
    assert!(validate_control(ControlKind::Fail, &pass).is_err());
    // A pass flag without exit 0 is not a pass; a fail with no exit code is not a recorded fail.
    assert!(validate_control(
        ControlKind::Pass,
        &control_obs(true, Some(1), RunStatus::Ok)
    )
    .is_err());
    assert!(validate_control(ControlKind::Fail, &control_obs(false, None, RunStatus::Ok)).is_err());
    let mut unattributed = pass;
    unattributed.run_id = None;
    assert!(validate_control(ControlKind::Pass, &unattributed).is_err());
}

#[test]
fn the_experiment_ceiling_stops_before_a_run_likely_to_cross_it_using_the_max_observed_run() {
    let ceilings = Ceilings {
        per_run_tokens: 400,
        per_run_seconds: 10,
        arm_tokens: 10_000,
        experiment_tokens: 1000,
        cap_behaviour: CapBehaviour::Stop,
    };
    let mut ledger = ArmLedger::new(ceilings);
    // The first run is admitted against the cap (0 + 400 <= 1000).
    ledger.admit("A").unwrap();
    for repeat in 1..=4 {
        assert!(ledger
            .record(obs("A", "T001", repeat, true, Some(100), RunStatus::Ok))
            .is_none());
    }
    // 400 spent, biggest run 100: 400 + 100 <= 1000 although 400 + the 400 cap would also fit; push on.
    for repeat in 5..=9 {
        ledger.admit("A").unwrap();
        ledger.record(obs("A", "T001", repeat, true, Some(100), RunStatus::Ok));
    }
    // 900 spent: 900 + 100 <= 1000 admits, though 900 + the 400 cap would not.
    ledger.admit("A").unwrap();
    ledger.record(obs("A", "T001", 10, true, Some(150), RunStatus::Ok));
    // 1050 spent already past; 1050 + 150 > 1000 stops.
    let stop = ledger.admit("A").unwrap_err();
    assert_eq!(stop.basis, StopBasis::ExperimentTokenCeiling);
    assert!(stop.detail.contains("estimated run 150"), "{}", stop.detail);
}

#[allow(clippy::too_many_arguments)]
fn write_run(
    dir: &std::path::Path,
    arm: &str,
    task: &str,
    repeat: u32,
    exit: Option<i32>,
    status: &str,
    recorded_pass: bool,
    control: Option<&str>,
) -> String {
    let (arm_commit, task_commit) = ("a".repeat(40), "b".repeat(40));
    let run_id = derive_run_id(arm, task, repeat, &arm_commit, &task_commit, 1);
    let run_dir = dir.join(&run_id);
    std::fs::create_dir_all(&run_dir).unwrap();
    let log = format!(
        "oracle output\nORACLE_EXIT={}\n",
        exit.map_or("none".to_string(), |c| c.to_string())
    );
    std::fs::write(run_dir.join("oracle.log"), &log).unwrap();
    let record = serde_json::json!({
        "schema": 1, "run_id": run_id, "arm": arm, "task": task, "repeat": repeat,
        "arm_commit": arm_commit, "task_commit": task_commit, "control": control,
        "pass": recorded_pass, "tokens": 10, "overshoot_tokens": 0, "seconds": 1.0,
        "status": status, "oracle_exit": exit, "oracle_log": format!("{run_id}/oracle.log"),
        "oracle_log_sha256": sha(&log), "workspace_head": "c".repeat(40),
    });
    std::fs::write(
        run_dir.join("run.json"),
        serde_json::to_vec_pretty(&record).unwrap(),
    )
    .unwrap();
    run_id
}

#[test]
fn verify_evidence_rederives_pass_fail_and_attribution_from_the_stored_logs() {
    let dir = tmp();
    write_run(dir.path(), "A", "T003", 1, Some(0), "ok", true, None);
    write_run(dir.path(), "B", "T003", 1, Some(1), "ok", false, None);
    write_run(
        dir.path(),
        "control-pass",
        "T003",
        1,
        Some(0),
        "ok",
        true,
        Some("pass"),
    );
    write_run(
        dir.path(),
        "control-fail",
        "T003",
        1,
        Some(1),
        "ok",
        false,
        Some("fail"),
    );
    let runs = verify_evidence(dir.path(), None, None).unwrap();
    assert_eq!(runs.len(), 4);
    let a = runs.iter().find(|r| r.arm == "A").unwrap();
    assert_eq!((a.task.as_str(), a.repeat, a.passed), ("T003", 1, true));
}

#[test]
fn verify_evidence_fails_on_every_kind_of_tampering() {
    // A recorded pass whose stored log says the oracle exited 1.
    let dir = tmp();
    write_run(dir.path(), "A", "T003", 1, Some(1), "ok", true, None);
    assert!(verify_evidence(dir.path(), None, None).unwrap_err()[0].contains("recorded pass=true"));

    // A log edited after recording no longer hashes to its digest.
    let dir = tmp();
    let id = write_run(dir.path(), "A", "T003", 1, Some(1), "ok", false, None);
    std::fs::write(
        dir.path().join(&id).join("oracle.log"),
        "oracle output\nORACLE_EXIT=0\n",
    )
    .unwrap();
    let problems = verify_evidence(dir.path(), None, None).unwrap_err();
    assert!(
        problems.iter().any(|p| p.contains("does not hash")),
        "{problems:?}"
    );

    // A run record re-attributed to another repeat no longer matches its derived id.
    let dir = tmp();
    let id = write_run(dir.path(), "A", "T003", 1, Some(0), "ok", true, None);
    let path = dir.path().join(&id).join("run.json");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\"repeat\": 1", "\"repeat\": 2");
    std::fs::write(&path, text).unwrap();
    let problems = verify_evidence(dir.path(), None, None).unwrap_err();
    assert!(
        problems.iter().any(|p| p.contains("not derived")),
        "{problems:?}"
    );

    // A control that recorded the wrong verdict.
    let dir = tmp();
    write_run(
        dir.path(),
        "control-pass",
        "T003",
        1,
        Some(1),
        "ok",
        false,
        Some("pass"),
    );
    assert!(verify_evidence(dir.path(), None, None).unwrap_err()[0].contains("known-pass control"));

    // An oracle with no verdict cannot be a pass or a fail.
    let dir = tmp();
    write_run(dir.path(), "A", "T003", 1, None, "ok", false, None);
    let ok = verify_evidence(dir.path(), None, None).unwrap();
    assert!(!ok[0].passed);
    let dir = tmp();
    write_run(dir.path(), "A", "T003", 1, None, "ok", true, None);
    assert!(verify_evidence(dir.path(), None, None).is_err());

    // A missing directory is an error, not an empty success.
    assert!(verify_evidence(&dir.path().join("absent"), None, None).is_err());
}

#[test]
fn verify_evidence_matches_the_ledger_to_the_stored_runs() {
    let dir = tmp();
    let id = write_run(dir.path(), "A", "T003", 1, Some(0), "ok", true, None);
    let log_sha = sha("oracle output\nORACLE_EXIT=0\n");
    let matching = RunObservation {
        run_id: Some(id.clone()),
        oracle_exit: Some(0),
        oracle_log_sha256: Some(log_sha),
        ..obs("A", "T003", 1, true, Some(10), RunStatus::Ok)
    };
    assert!(verify_evidence(dir.path(), Some(std::slice::from_ref(&matching)), None).is_ok());
    let wrong_verdict = RunObservation {
        passed: false,
        ..matching.clone()
    };
    assert!(verify_evidence(dir.path(), Some(&[wrong_verdict]), None).is_err());
    let wrong_repeat = RunObservation {
        repeat: 2,
        ..matching.clone()
    };
    assert!(verify_evidence(dir.path(), Some(&[wrong_repeat]), None).is_err());
    let unattributed = RunObservation {
        run_id: None,
        ..matching
    };
    assert!(verify_evidence(dir.path(), Some(&[unattributed]), None).is_err());
}

// ---- #166: infrastructure failures are retried and never counted as task failures ----

fn infra_ledger_obs(status: RunStatus, tokens: Option<u64>) -> RunObservation {
    obs("A", "T001", 1, false, tokens, status)
}

#[test]
fn an_infrastructure_failure_does_not_finish_its_slot_but_a_task_failure_or_cap_hit_does() {
    for status in [
        RunStatus::AgentFailed,
        RunStatus::OracleError,
        RunStatus::WorkspaceFailed,
    ] {
        let mut ledger = ArmLedger::new(small());
        ledger.record(infra_ledger_obs(status, None));
        assert!(!ledger.has_run("A", "T001", 1), "{status:?} must be re-run");
        assert_eq!(ledger.attempts("A", "T001", 1), 1);
    }
    for (status, passed) in [
        (RunStatus::Ok, false),
        (RunStatus::Ok, true),
        (RunStatus::TokenCeiling, false),
    ] {
        let mut ledger = ArmLedger::new(small());
        ledger.record(obs("A", "T001", 1, passed, Some(50), status));
        assert!(
            ledger.has_run("A", "T001", 1),
            "{status:?} finishes the slot"
        );
    }
}

/// Fails the first `fail` calls for the first slot, then runs normally; records attempts seen.
struct Flaky {
    fail: usize,
    calls: usize,
    attempts: Vec<u32>,
}

impl RunExecutor for Flaky {
    fn execute(
        &mut self,
        task: &LegacyTask,
        arm: &str,
        repeat: u32,
        attempt: u32,
    ) -> RunObservation {
        self.calls += 1;
        self.attempts.push(attempt);
        if self.calls <= self.fail {
            return obs(
                arm,
                &task.task_id,
                repeat,
                false,
                None,
                RunStatus::AgentFailed,
            );
        }
        obs(arm, &task.task_id, repeat, true, Some(10), RunStatus::Ok)
    }
}

#[test]
fn a_slot_that_failed_for_infrastructure_is_re_run_with_a_new_attempt_and_the_retry_is_the_result()
{
    let dir = tmp();
    let contract = contract();
    let comparison = contract.comparison_identity(ExperimentKind::Aa);
    let mut ledger = ArmLedger::new(contract.ceilings(ExperimentKind::Aa));
    let mut exec = Flaky {
        fail: 2,
        calls: 0,
        attempts: vec![],
    };
    run_arm(
        dir.path(),
        "r",
        &comparison,
        &["A"],
        &contract.tasks,
        1,
        Some(3),
        &mut ledger,
        &mut exec,
    )
    .unwrap();
    // Two failed attempts then a pass, all on the first slot, within one call.
    assert_eq!(exec.attempts, vec![1, 2, 3]);
    assert!(ledger.has_run("A", "T001", 1));
    // Unknown usage on the failed attempts is charged the per-run cap, not zero and not a stop.
    assert!(ledger.stop().is_none());
    let cap = contract.ceilings(ExperimentKind::Aa).per_run_tokens;
    assert_eq!(ledger.arm_spent("A"), Some(2 * cap + 10));

    // Resume: all three attempts are in the ledger; the slot is finished; the next slot runs.
    let mut resumed = ArmLedger::resume(
        dir.path(),
        &comparison,
        contract.ceilings(ExperimentKind::Aa),
    )
    .unwrap();
    assert_eq!(resumed.observations().len(), 3);
    assert_eq!(resumed.attempts("A", "T001", 1), 3);
    let mut exec = Flaky {
        fail: 0,
        calls: 0,
        attempts: vec![],
    };
    run_arm(
        dir.path(),
        "r",
        &comparison,
        &["A"],
        &contract.tasks,
        1,
        Some(1),
        &mut resumed,
        &mut exec,
    )
    .unwrap();
    assert_eq!(exec.calls, 1);
    assert_eq!(
        resumed.attempts("A", "T001", 1),
        3,
        "the finished slot is not run again"
    );
}

#[test]
fn a_restart_re_runs_an_infrastructure_failed_slot_and_the_stop_for_it_is_resumable() {
    let dir = tmp();
    let contract = contract();
    let comparison = contract.comparison_identity(ExperimentKind::Aa);
    let mut ledger = ArmLedger::new(contract.ceilings(ExperimentKind::Aa));
    // Every attempt fails (a rate limit): 4 consecutive failures stop the experiment.
    let mut exec = Flaky {
        fail: usize::MAX,
        calls: 0,
        attempts: vec![],
    };
    let summary = run_arm(
        dir.path(),
        "r",
        &comparison,
        &["A"],
        &contract.tasks,
        1,
        None,
        &mut ledger,
        &mut exec,
    )
    .unwrap();
    assert_eq!(
        summary.stop.unwrap().basis,
        StopBasis::InfrastructureFailure
    );
    assert_eq!(exec.calls, 4);

    // After the limit resets the owner reruns the same command: the stop does not bind, the same slot
    // is retried as attempt 5, and it completes.
    let mut resumed = ArmLedger::resume(
        dir.path(),
        &comparison,
        contract.ceilings(ExperimentKind::Aa),
    )
    .unwrap();
    assert!(
        resumed.stop().is_none(),
        "an infrastructure stop is resumable"
    );
    assert!(!resumed.has_run("A", "T001", 1));
    let mut exec = Flaky {
        fail: 0,
        calls: 0,
        attempts: vec![],
    };
    run_arm(
        dir.path(),
        "r",
        &comparison,
        &["A"],
        &contract.tasks,
        1,
        Some(1),
        &mut resumed,
        &mut exec,
    )
    .unwrap();
    assert_eq!(exec.attempts, vec![5]);
    assert!(resumed.has_run("A", "T001", 1));

    // A second infrastructure stop later can be recorded (its ledger key is distinct).
    let mut again = ArmLedger::resume(
        dir.path(),
        &comparison,
        contract.ceilings(ExperimentKind::Aa),
    )
    .unwrap();
    let mut exec = Flaky {
        fail: usize::MAX,
        calls: 0,
        attempts: vec![],
    };
    let summary = run_arm(
        dir.path(),
        "r",
        &comparison,
        &["A"],
        &contract.tasks,
        1,
        None,
        &mut again,
        &mut exec,
    )
    .unwrap();
    assert_eq!(
        summary.stop.unwrap().basis,
        StopBasis::InfrastructureFailure
    );
}

#[test]
fn a_per_run_cap_hit_is_a_recorded_stop_not_infrastructure_and_is_not_retried() {
    assert!(!RunStatus::TokenCeiling.is_infrastructure_failure());
    assert!(!RunStatus::TimeCeiling.is_infrastructure_failure());
    assert!(!RunStatus::UsageUnknown.is_infrastructure_failure());
    let mut ledger = ArmLedger::new(small());
    let stop = ledger
        .record(obs("A", "T001", 1, false, Some(150), RunStatus::Ok))
        .unwrap();
    assert_eq!(stop.basis, StopBasis::TokenCeiling);
    assert!(ledger.has_run("A", "T001", 1));
}

#[test]
fn decide_inputs_exclude_infrastructure_failures_so_they_are_never_a_task_failure() {
    let contract = contract();
    let task = &contract.tasks[0].task_id;
    let with = |retry_passed: Option<bool>| {
        let mut runs = vec![obs("A", task, 1, false, None, RunStatus::AgentFailed)];
        if let Some(passed) = retry_passed {
            runs.push(obs("A", task, 1, passed, Some(10), RunStatus::Ok));
        }
        match paired_inputs(&contract.tasks[..1], 1, &runs, "A", "B") {
            ComparisonInputs::Paired { pairs } => pairs[0].baseline_passes,
            _ => unreachable!(),
        }
    };
    assert_eq!(
        with(None),
        None,
        "only an infrastructure failure: unresolved, not a failure"
    );
    assert_eq!(with(Some(true)), Some(1), "the retry's result stands");
    assert_eq!(with(Some(false)), Some(0));
}

#[test]
fn verify_evidence_tallies_infrastructure_failures_apart_from_task_failures() {
    let dir = tmp();
    write_run(dir.path(), "A", "T001", 1, Some(0), "ok", true, None);
    write_run(dir.path(), "A", "T002", 1, Some(1), "ok", false, None);
    // An agent failure has no oracle log; write it by hand.
    let (arm_commit, task_commit) = ("a".repeat(40), "b".repeat(40));
    let id = derive_run_id("A", "T003", 1, &arm_commit, &task_commit, 1);
    std::fs::create_dir_all(dir.path().join(&id)).unwrap();
    let record = serde_json::json!({
        "schema": 1, "run_id": id, "arm": "A", "task": "T003", "repeat": 1,
        "arm_commit": arm_commit, "task_commit": task_commit, "control": null,
        "pass": false, "tokens": null, "status": "agent_failed", "oracle_exit": null,
        "oracle_log": null, "oracle_log_sha256": null,
    });
    std::fs::write(
        dir.path().join(&id).join("run.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
    let runs = verify_evidence(dir.path(), None, None).unwrap();
    assert_eq!(
        tally(&runs),
        (1, 1, 1),
        "1 passed, 1 task failure, 1 excluded"
    );
    // A re-run is its own attempt with its own id and directory.
    assert_ne!(
        derive_run_id("A", "T003", 1, &arm_commit, &task_commit, 2),
        id
    );
}

// ---- per_run_cap_behaviour (#166, owner ruling 2026-12-14) ----

fn contract_with_behaviour(row: Option<&str>) -> Result<LegacyContract, String> {
    let mut f = files(30);
    if let Some(row) = row {
        f.prediction
            .push_str(&format!("| per_run_cap_behaviour | {row} |\n"));
    }
    f.manifest = format!(
        "{}  criteria.md\n{}  prediction.md\n{}  regression.md\n{}  tasks.md\n",
        sha(&f.criteria),
        sha(&f.prediction),
        sha(REGRESSION),
        sha(&f.tasks)
    );
    contract_from(&f)
}

fn failed_run() -> Ceilings {
    Ceilings {
        cap_behaviour: CapBehaviour::FailedRun,
        ..small()
    }
}

#[test]
fn an_absent_field_and_stop_keep_the_stop_semantics_and_the_frozen_declaration() {
    let absent = contract_with_behaviour(None).unwrap();
    assert_eq!(
        absent.ceilings(ExperimentKind::Aa).cap_behaviour,
        CapBehaviour::Stop
    );
    let stop = contract_with_behaviour(Some("stop")).unwrap();
    assert_eq!(
        stop.ceilings(ExperimentKind::Aa).cap_behaviour,
        CapBehaviour::Stop
    );
    let a = absent.to_declaration(ExperimentKind::Aa).unwrap();
    assert!(!a
        .comparison_conditions
        .iter()
        .any(|c| c.starts_with("per_run_cap_behaviour")));
    // Stop still stops on a time cap.
    let mut ledger = ArmLedger::new(small());
    let stop = ledger
        .record(obs("A", "T001", 1, false, Some(10), RunStatus::TimeCeiling))
        .unwrap();
    assert_eq!(stop.basis, StopBasis::TimeCeiling);
}

#[test]
fn the_prose_cell_form_parses_by_its_leading_keyword_and_other_values_are_refused() {
    let prose = "failed_run: a run that hits a per-run cap is recorded as a failed run (pass false), \
                 charged max(observed tokens, 150,000) against the arm and experiment ceilings, and \
                 does not stop the arm; unknown usage still stops the arm with outcome unresolved";
    let contract = contract_with_behaviour(Some(prose)).unwrap();
    assert_eq!(
        contract.ceilings(ExperimentKind::Candidate).cap_behaviour,
        CapBehaviour::FailedRun
    );
    for bad in ["skip", "failed_runs", "Stop", "", "stopping: x"] {
        assert!(
            contract_with_behaviour(Some(bad)).is_err(),
            "{bad:?} must be refused"
        );
    }
}

#[test]
fn the_declaration_digest_differs_between_stop_and_failed_run() {
    let stop = contract_with_behaviour(Some("stop")).unwrap();
    let failed = contract_with_behaviour(Some("failed_run: x")).unwrap();
    for kind in [ExperimentKind::Aa, ExperimentKind::Candidate] {
        let a = stop.to_declaration(kind).unwrap();
        let b = failed.to_declaration(kind).unwrap();
        assert_ne!(a.digest().unwrap(), b.digest().unwrap());
        assert!(b
            .comparison_conditions
            .iter()
            .any(|c| c == "per_run_cap_behaviour=failed_run"));
    }
}

#[test]
fn under_failed_run_a_cap_hit_continues_and_is_a_failed_repeat() {
    let mut ledger = ArmLedger::new(failed_run());
    ledger.admit("A").unwrap();
    for (repeat, status, tokens) in [
        (1, RunStatus::TimeCeiling, None),
        (2, RunStatus::TokenCeiling, Some(120)),
        (3, RunStatus::Ok, Some(150)),
    ] {
        assert!(ledger
            .record(obs("A", "T001", repeat, true, tokens, status))
            .is_none());
        assert!(ledger.has_run("A", "T001", repeat));
    }
    assert!(ledger.stop().is_none());
    assert!(!RunStatus::TimeCeiling.is_infrastructure_failure());
}

#[test]
fn under_failed_run_the_charge_is_at_least_the_cap_and_the_observed_amount_over_it() {
    let mut ledger = ArmLedger::new(failed_run());
    ledger.record(obs("A", "T001", 1, false, None, RunStatus::TimeCeiling));
    assert_eq!(ledger.arm_spent("A"), Some(100));
    ledger.record(obs(
        "A",
        "T001",
        2,
        false,
        Some(40),
        RunStatus::TokenCeiling,
    ));
    assert_eq!(ledger.arm_spent("A"), Some(200));
    ledger.record(obs("A", "T001", 3, false, Some(150), RunStatus::Ok));
    assert_eq!(ledger.arm_spent("A"), Some(350));
    assert_eq!(ledger.total_spent(), Some(350));
}

#[test]
fn an_arm_ceiling_is_still_enforced_with_cap_charged_runs() {
    let mut ledger = ArmLedger::new(failed_run());
    ledger.admit("A").unwrap();
    ledger.record(obs("A", "T001", 1, false, None, RunStatus::TimeCeiling));
    ledger.admit("A").unwrap(); // 100 + 100 <= 250
    ledger.record(obs("A", "T001", 2, false, None, RunStatus::TimeCeiling));
    let stop = ledger.admit("A").unwrap_err(); // 200 + 100 > 250
    assert_eq!(stop.basis, StopBasis::ArmTokenCeiling);
}

#[test]
fn under_failed_run_unknown_usage_still_stops_and_infrastructure_is_unchanged() {
    for status in [RunStatus::UsageUnknown, RunStatus::Ok] {
        let mut ledger = ArmLedger::new(failed_run());
        let stop = ledger
            .record(obs("A", "T001", 1, false, None, status))
            .unwrap();
        assert_eq!(stop.basis, StopBasis::UsageUnknown);
    }
    let mut ledger = ArmLedger::new(failed_run());
    assert!(ledger
        .record(obs("A", "T001", 1, false, None, RunStatus::AgentFailed))
        .is_none());
    assert!(!ledger.has_run("A", "T001", 1));
    assert_eq!(ledger.arm_spent("A"), Some(100));
}

#[test]
fn under_failed_run_cap_hits_count_as_fails_in_the_decision_inputs() {
    let contract = contract();
    let task = &contract.tasks[0].task_id;
    // Two clean passes and one time-cap run (never a pass): 2 of 3 pass.
    let runs = vec![
        obs("A", task, 1, true, Some(10), RunStatus::Ok),
        obs("A", task, 2, true, Some(10), RunStatus::Ok),
        obs("A", task, 3, false, None, RunStatus::TimeCeiling),
    ];
    let passes = |ceilings: &Ceilings| match paired_inputs_under(
        &contract.tasks[..1],
        3,
        &runs,
        "A",
        "B",
        ceilings,
    ) {
        ComparisonInputs::Paired { pairs } => pairs[0].baseline_passes,
        _ => unreachable!(),
    };
    assert_eq!(passes(&failed_run()), Some(2));
    // Under stop the cap run is not a counted repeat, so the task stays unresolved.
    assert_eq!(passes(&small()), None);
    let one = vec![obs("A", task, 1, false, None, RunStatus::TimeCeiling)];
    match paired_inputs_under(&contract.tasks[..1], 1, &one, "A", "B", &failed_run()) {
        ComparisonInputs::Paired { pairs } => assert_eq!(pairs[0].baseline_passes, Some(0)),
        _ => unreachable!(),
    }
    // A cap hit never counts as a pass, even if an injected observation claims passed=true.
    let claimed = vec![obs("A", task, 1, true, None, RunStatus::TimeCeiling)];
    match paired_inputs_under(&contract.tasks[..1], 1, &claimed, "A", "B", &failed_run()) {
        ComparisonInputs::Paired { pairs } => assert_eq!(pairs[0].baseline_passes, Some(0)),
        _ => unreachable!(),
    }
}

#[test]
fn an_over_cap_ok_run_with_oracle_exit_zero_is_not_a_pass_in_the_stored_record_or_in_verify() {
    // The one predicate: ok, exit 0, usage known and within the cap.
    assert!(run_passed(true, Some(0), Some(10), Some(0), Some(10)));
    assert!(!run_passed(true, Some(0), Some(11), Some(1), Some(10)));
    assert!(!run_passed(true, Some(0), None, None, Some(10)));
    assert!(!run_passed(true, Some(1), Some(1), Some(0), Some(10)));
    assert!(!run_passed(false, Some(0), Some(1), Some(0), Some(10)));
    assert!(run_passed(true, Some(0), None, None, None));
    // Evidence-only verification: the recorded overshoot applies the cap without the contract.
    assert!(!run_passed(true, Some(0), Some(11), Some(1), None));
    assert!(run_passed(true, Some(0), Some(9), Some(0), None));

    // write_run stores tokens=10. Under a cap of 5 the run overshot: a recorded pass is tampering,
    // a recorded fail verifies, and the ledger agrees with the same derivation.
    let dir = tmp();
    let id = write_run(dir.path(), "A", "T003", 1, Some(0), "ok", true, None);
    let err = verify_evidence(dir.path(), None, Some(5)).unwrap_err();
    assert!(err[0].contains("recorded pass=true"), "{err:?}");
    assert!(verify_evidence(dir.path(), None, Some(10)).is_ok());

    let dir = tmp();
    let id2 = write_run(dir.path(), "A", "T003", 1, Some(0), "ok", false, None);
    assert_eq!(id, id2);
    let runs = verify_evidence(dir.path(), None, Some(5)).unwrap();
    assert!(!runs[0].passed);
    let mut observation = obs("A", "T003", 1, false, Some(10), RunStatus::Ok);
    observation.run_id = Some(id2);
    observation.oracle_exit = Some(0);
    observation.oracle_log_sha256 = Some(sha("oracle output\nORACLE_EXIT=0\n"));
    assert!(verify_evidence(dir.path(), Some(&[observation.clone()]), Some(5)).is_ok());
    observation.passed = true;
    assert!(verify_evidence(dir.path(), Some(&[observation]), Some(5)).is_err());
}

// ---- the paired design (#166, owner decision 2026-12-20) ----

#[test]
fn a_task_scores_its_share_of_passes_not_a_vote() {
    let contract = contract();
    let dir = frozen_dir(&contract, ExperimentKind::Candidate);
    // Every task passes 3 of 3 in the baseline and 2 of 3 in the candidate. A 2-of-3 vote would call
    // the arms equal; the share says the candidate is a third worse.
    let runs = contract
        .tasks
        .iter()
        .flat_map(|t| {
            (1..=3).flat_map(|r| {
                [
                    obs("A", &t.task_id, r, true, Some(10), RunStatus::Ok),
                    obs("B", &t.task_id, r, r > 1, Some(10), RunStatus::Ok),
                ]
            })
        })
        .collect();
    let settlement = decide(
        dir.path(),
        "operator",
        &contract,
        ExperimentKind::Candidate,
        "A",
        "B",
        &ledger_with(&contract, runs),
    )
    .unwrap();
    assert_eq!(settlement.decision, RuleDecision::Contradicted);
    assert!(settlement.basis.contains(&"estimate:-0.333333".to_string()));
}

/// Records the order of the runs.
struct Order(Vec<(String, u32, String)>);
impl RunExecutor for Order {
    fn execute(&mut self, task: &LegacyTask, arm: &str, repeat: u32, _: u32) -> RunObservation {
        self.0.push((task.task_id.clone(), repeat, arm.into()));
        obs(arm, &task.task_id, repeat, true, Some(10), RunStatus::Ok)
    }
}

#[test]
fn two_arms_run_as_adjacent_pairs_in_a_recomputable_order_and_a_restart_continues_it() {
    let contract = contract();
    let comparison = contract.comparison_identity(ExperimentKind::Candidate);
    let dir = tmp();
    let ceilings = contract.ceilings(ExperimentKind::Candidate);
    let mut order = Order(Vec::new());
    // One call is cut inside a pair; the next continues from the ledger.
    for max_runs in [Some(7), None] {
        let mut ledger = ArmLedger::resume(dir.path(), &comparison, ceilings).unwrap();
        run_arm(
            dir.path(),
            "runner",
            &comparison,
            &["A", "B"],
            &contract.tasks,
            3,
            max_runs,
            &mut ledger,
            &mut order,
        )
        .unwrap();
    }
    assert_eq!(order.0.len(), 30 * 3 * 2);
    let mut baseline_first = 0;
    for pair in order.0.chunks(2) {
        assert_eq!((&pair[0].0, pair[0].1), (&pair[1].0, pair[1].1));
        let expected = pair_order(&["A", "B"], &comparison, &pair[0].0, pair[0].1);
        assert_eq!([pair[0].2.as_str(), pair[1].2.as_str()], expected[..]);
        baseline_first += usize::from(pair[0].2 == "A");
    }
    assert!(
        (30..=60).contains(&baseline_first),
        "{baseline_first} of 90"
    );
}

#[test]
fn a_contract_without_an_aa_check_cannot_run_one() {
    let mut f = files(30);
    f.prediction = f
        .prediction
        .lines()
        .filter(|line| !line.starts_with("| ceiling_aa"))
        .map(|line| format!("{line}\n"))
        .collect();
    f.manifest = format!(
        "{}  criteria.md\n{}  prediction.md\n{}  regression.md\n{}  tasks.md\n",
        sha(&f.criteria),
        sha(&f.prediction),
        sha(REGRESSION),
        sha(&f.tasks)
    );
    let contract = contract_from(&f).unwrap();
    contract.to_declaration(ExperimentKind::Candidate).unwrap();
    assert!(contract.to_declaration(ExperimentKind::Aa).is_err());
    assert!(ArmLedger::new(contract.ceilings(ExperimentKind::Aa))
        .admit("A")
        .is_err());
}

#[test]
fn pair_order_is_independent_of_cli_arm_order() {
    for task in ["T001", "T002", "T003", "T004"] {
        for repeat in 1..=3 {
            assert_eq!(
                pair_order(&["A", "B"], "cmp-1", task, repeat),
                pair_order(&["B", "A"], "cmp-1", task, repeat),
            );
        }
    }
}

#[test]
fn validate_pair_resume_pins_arm_commits_and_prevents_task_interleaving() {
    let f = files(30);
    let contract = contract_from(&f).unwrap();
    let mut ledger = ArmLedger::new(contract.ceilings(ExperimentKind::Candidate));
    let mut run = obs("A", "T001", 1, true, Some(100), RunStatus::Ok);
    run.arm_commit = Some("commit-a1".into());
    assert!(ledger.record(run).is_none());

    let commits = std::collections::BTreeMap::from([
        ("A".into(), "commit-a1".into()),
        ("B".into(), "commit-b1".into()),
    ]);
    let wrong_commits = std::collections::BTreeMap::from([
        ("A".into(), "commit-a2".into()),
        ("B".into(), "commit-b1".into()),
    ]);

    // Changing an arm's commit on resume is refused.
    assert!(ledger
        .validate_pair_resume(&["A", "B"], &wrong_commits, &contract.tasks)
        .is_err());
    // Interleaving T002 while T001 has an unfinished partner is refused.
    assert!(ledger
        .validate_pair_resume(&["A", "B"], &commits, &contract.tasks[1..])
        .is_err());
    // Resuming with T001 first (or the full task list) is accepted.
    assert!(ledger
        .validate_pair_resume(&["A", "B"], &commits, &contract.tasks)
        .is_ok());
    assert!(ledger
        .validate_pair_resume(&["A", "B"], &commits, &contract.tasks[..1])
        .is_ok());
}

#[test]
fn repeats_must_be_a_strict_positive_integer() {
    for bad in ["-3", "1.5", "0", "3 repeats"] {
        let mut f = files(30);
        f.prediction = f
            .prediction
            .replace("| repeats | 3 |", &format!("| repeats | {bad} |"));
        f.manifest = format!(
            "{}  criteria.md\n{}  prediction.md\n{}  regression.md\n{}  tasks.md\n",
            sha(&f.criteria),
            sha(&f.prediction),
            sha(REGRESSION),
            sha(&f.tasks)
        );
        assert!(
            contract_from(&f).is_err(),
            "expected repeats={bad:?} to be refused"
        );
    }
}
