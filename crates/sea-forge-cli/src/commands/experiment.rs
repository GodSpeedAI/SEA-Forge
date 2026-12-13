//! `sea-forge experiment freeze | run-arm | decide`: run a frozen legacy contract (Loop 1, #166) as an
//! experiment Task on the converged path. The logic is `sea_forge_settlement::experiment_task`; this
//! file reads the contract directory (read-only, verified against its manifest), wires the arm
//! executor and prints the result. The contracts root is `contracts_root()`, never an option.

use sea_forge_core::contract::contracts_root;
use sea_forge_core::errors::ForgeError;
use sea_forge_settlement::comparison::freeze_experiment_declaration;
use sea_forge_settlement::experiment_task::{
    decide, run_arm, ArmLedger, CommandExecutor, ExperimentKind, LegacyContract,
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
    pub arm: &'a str,
    /// `<arm>=<full commit>` pairs.
    pub arm_commits: &'a [String],
    pub repo: &'a Path,
    pub scratch: &'a Path,
    pub script: &'a Path,
    /// Executable commands (the contract's prose names the legacy scripts; absolute paths needed here).
    pub agent_cmd: &'a str,
    pub test_cmd: &'a str,
    pub max_runs: Option<usize>,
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
    let mut executor = CommandExecutor {
        script: options.script.to_path_buf(),
        repo: options.repo.to_path_buf(),
        scratch: options.scratch.to_path_buf(),
        model: contract.plan.model.clone(),
        agent_command: options.agent_cmd.to_string(),
        test_command: options.test_cmd.to_string(),
        max_tokens: ceilings.per_run_tokens,
        max_seconds: ceilings.per_run_seconds,
        arm_commits,
    };
    let summary = run_arm(
        root,
        ACTOR,
        &comparison,
        options.arm,
        &contract.tasks,
        contract.plan.repeats,
        options.max_runs,
        &mut ledger,
        &mut executor,
    )?;
    println!(
        "arm={} executed={} skipped={} complete={} tokens_arm={:?} tokens_total={:?}",
        options.arm,
        summary.executed,
        summary.skipped,
        summary.complete,
        ledger.arm_spent(options.arm),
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
