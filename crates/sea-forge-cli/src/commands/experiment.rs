//! `sea-forge experiment freeze | run-arm | decide`: run a frozen legacy contract (Loop 1, #166) as an
//! experiment Task on the converged path. The logic is `sea_forge_settlement::experiment_task`; this
//! file reads the contract directory (read-only, verified against its manifest), wires the arm
//! executor and prints the result. The contracts root is `contracts_root()`, never an option.

use sea_forge_core::contract::contracts_root;
use sea_forge_core::errors::ForgeError;
use sea_forge_settlement::comparison::freeze_experiment_declaration;
use sea_forge_settlement::experiment_task::{
    check_controls, decide, run_arm, tally, verify_evidence, ArmLedger, CommandExecutor,
    ExperimentKind, LegacyContract,
};
use std::collections::BTreeMap;
use std::path::Path;

const ACTOR: &str = "operator_local";

fn input(message: impl std::fmt::Display) -> ForgeError {
    ForgeError::Input(message.to_string())
}

fn kind(name: &str) -> Result<ExperimentKind, ForgeError> {
    match name {
        "aa" => Ok(ExperimentKind::Aa),
        "candidate" => Ok(ExperimentKind::Candidate),
        other => Err(input(format!(
            "--kind must be aa or candidate, got {other}"
        ))),
    }
}

fn load(id: &str, scope: &str) -> Result<LegacyContract, ForgeError> {
    LegacyContract::from_dir(&contracts_root().join(scope).join(id), id, scope).map_err(input)
}

pub fn freeze(root: &Path, id: &str, scope: &str, kind_name: &str) -> Result<(), ForgeError> {
    let contract = load(id, scope)?;
    let kind = kind(kind_name)?;
    let declaration = contract.to_declaration(kind).map_err(input)?;
    let committed = freeze_experiment_declaration(root, ACTOR, &declaration)?;
    println!(
        "frozen {} {} declaration_digest={} entry={}",
        contract.contract_digest(),
        kind.name(),
        declaration.digest()?,
        committed.entry_ulid()
    );
    Ok(())
}

pub struct RunArmOptions<'a> {
    pub id: &'a str,
    pub scope: &'a str,
    pub kind: &'a str,
    /// The arms to run. Two arms run as adjacent pairs.
    pub arms: &'a [String],
    /// `<arm>=<full commit>` pairs.
    pub arm_commits: &'a [String],
    pub repo: &'a Path,
    pub scratch: &'a Path,
    pub script: &'a Path,
    /// Executable commands (the contract's prose names the legacy scripts; absolute paths needed here).
    pub agent_cmd: &'a str,
    pub test_cmd: &'a str,
    pub max_runs: Option<usize>,
    /// Run only this frozen task (a pilot or a qualification).
    pub task: Option<&'a str>,
    /// Where run records and oracle logs are stored (default `<scratch>/evidence`).
    pub evidence_dir: Option<&'a Path>,
    /// Run only the known-pass and known-fail controls (no agent, no tokens) and report.
    pub controls_only: bool,
    /// Lowers (never raises) the declared experiment and arm token ceilings, for a pilot.
    pub max_experiment_tokens: Option<u64>,
}

pub fn run(root: &Path, options: &RunArmOptions<'_>) -> Result<u8, ForgeError> {
    let contract = load(options.id, options.scope)?;
    let kind = kind(options.kind)?;
    let declaration = contract.to_declaration(kind).map_err(input)?;
    let frozen = sea_forge_settlement::comparison::frozen_experiment_declaration(
        root,
        &declaration.comparison,
    )?;
    if frozen.as_ref() != Some(&declaration) {
        return Err(input(
            "the experiment declaration is not frozen (or differs): run `experiment freeze` first",
        ));
    }
    let mut ceilings = contract.ceilings(kind);
    if let Some(cap) = options.max_experiment_tokens {
        ceilings.experiment_tokens = ceilings.experiment_tokens.min(cap);
        ceilings.arm_tokens = ceilings.arm_tokens.min(cap);
    }
    let comparison = contract.comparison_identity(kind);
    let mut ledger = ArmLedger::resume(root, &comparison, ceilings)?;
    let mut arm_commits = BTreeMap::new();
    for pair in options.arm_commits {
        let (arm, commit) = pair
            .split_once('=')
            .filter(|(a, c)| !a.is_empty() && !c.is_empty())
            .ok_or_else(|| input("--arm-commit must be <arm>=<commit>"))?;
        arm_commits.insert(arm.to_string(), commit.to_string());
    }
    let tasks: Vec<_> = contract
        .tasks
        .iter()
        .filter(|t| options.task.is_none_or(|id| t.task_id == id))
        .cloned()
        .collect();
    if tasks.is_empty() {
        return Err(input("--task names no frozen task of the contract"));
    }
    let mut executor = CommandExecutor {
        script: options.script.to_path_buf(),
        repo: options.repo.to_path_buf(),
        scratch: options.scratch.to_path_buf(),
        evidence: options
            .evidence_dir
            .map_or_else(|| options.scratch.join("evidence"), Path::to_path_buf),
        model: contract.plan.model.clone(),
        agent_command: options.agent_cmd.to_string(),
        test_command: options.test_cmd.to_string(),
        max_tokens: ceilings.per_run_tokens,
        max_seconds: ceilings.per_run_seconds,
        arm_commits,
    };
    if options.controls_only {
        return match check_controls(&mut executor, &tasks[0]) {
            None => {
                println!(
                    "controls ok task={} evidence={}",
                    tasks[0].task_id,
                    executor.evidence.display()
                );
                Ok(0)
            }
            Some(detail) => {
                println!("controls INVALID: {detail}");
                Ok(3)
            }
        };
    }
    // The declaration promises adjacent pairs, so one arm alone is refused; and an arm without a commit
    // would fail every attempt, each charged at the per-run cap. Both are refused before anything runs.
    let arms: Vec<&str> = options.arms.iter().map(String::as_str).collect();
    if arms.len() != 2 || arms[0] == arms[1] {
        return Err(input(
            "name the two arms of the pair: --arm <baseline> --arm <candidate>",
        ));
    }
    if let Some(arm) = arms
        .iter()
        .find(|a| !executor.arm_commits.contains_key(**a))
    {
        return Err(input(format!(
            "--arm-commit {arm}=<commit> is missing: nothing was run"
        )));
    }
    // One comparison, one pair: runs made beside another partner cannot be reused for this one.
    if let Some(other) = ledger
        .observations()
        .iter()
        .find(|run| !arms.contains(&run.arm.as_str()))
    {
        return Err(input(format!(
            "this comparison already holds runs of arm {}: nothing was run",
            other.arm
        )));
    }
    let summary = run_arm(
        root,
        ACTOR,
        &comparison,
        &arms,
        &tasks,
        contract.plan.repeats,
        options.max_runs,
        &mut ledger,
        &mut executor,
    )?;
    println!(
        "arms={} executed={} skipped={} complete={} tokens_per_arm={:?} tokens_total={:?}",
        arms.join(","),
        summary.executed,
        summary.skipped,
        summary.complete,
        arms.iter()
            .map(|arm| ledger.arm_spent(arm))
            .collect::<Vec<_>>(),
        ledger.total_spent()
    );
    if let Some(stop) = &summary.stop {
        println!("{stop}");
        return Ok(3);
    }
    Ok(0)
}

pub fn decision(
    root: &Path,
    id: &str,
    scope: &str,
    kind_name: &str,
    arm_a: &str,
    arm_b: &str,
) -> Result<(), ForgeError> {
    let contract = load(id, scope)?;
    let kind = kind(kind_name)?;
    let ledger = ArmLedger::resume(
        root,
        &contract.comparison_identity(kind),
        contract.ceilings(kind),
    )?;
    let settlement = decide(root, ACTOR, &contract, kind, arm_a, arm_b, &ledger)?;
    println!("{}", serde_json::to_string_pretty(&settlement)?);
    Ok(())
}

/// `experiment verify-evidence <dir>`: recompute every stored run from its oracle log and fail on any
/// mismatch. With the contract and kind, also match the settlement ledger's observations to the runs.
/// A run passes only if it ended ok, its oracle exited 0 and it recorded no overshoot past the per-run
/// cap; without a contract the recorded `overshoot_tokens` applies the cap, with one the contract's
/// cap is also checked against the recorded tokens.
pub fn verify(
    root: &Path,
    dir: &Path,
    ledger_of: Option<(&str, &str, &str)>,
) -> Result<u8, ForgeError> {
    let (observations, per_run_tokens) = match ledger_of {
        Some((id, scope, kind_name)) => {
            let contract = load(id, scope)?;
            let kind = kind(kind_name)?;
            let ceilings = contract.ceilings(kind);
            let ledger = ArmLedger::resume(root, &contract.comparison_identity(kind), ceilings)?;
            (
                Some(ledger.observations().to_vec()),
                Some(ceilings.per_run_tokens),
            )
        }
        None => (None, None),
    };
    match verify_evidence(dir, observations.as_deref(), per_run_tokens) {
        Ok(runs) => {
            for run in &runs {
                println!(
                    "verified {} arm={} task={} repeat={} status={} passed={}{}",
                    run.run_id,
                    run.arm,
                    run.task,
                    run.repeat,
                    run.status,
                    run.passed,
                    if run.excluded {
                        " (infrastructure failure: excluded)"
                    } else {
                        ""
                    }
                );
            }
            let (passed, failed, excluded) = tally(&runs);
            println!(
                "tally (controls omitted): passed={passed} task_failed={failed} excluded_infrastructure={excluded}"
            );
            println!("evidence ok: {} run(s)", runs.len());
            Ok(0)
        }
        Err(problems) => {
            for problem in &problems {
                println!("MISMATCH {problem}");
            }
            println!("evidence INVALID: {} problem(s)", problems.len());
            Ok(4)
        }
    }
}
