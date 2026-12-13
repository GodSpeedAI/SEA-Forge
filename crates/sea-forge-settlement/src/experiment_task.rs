//! Loop 1 as an experiment Task on the converged path (#166, Q20 of SPEC #201).
//!
//! Loop 1 (contract `cognate-toolprune-1a`) was frozen in the legacy contract format (`criteria.md`,
//! `tasks.md`, `prediction.md`, `regression.md`, `MANIFEST.sha256`) and run by
//! `scripts/improvement/paired_runner.py`. Q20 re-scopes it: it becomes the first experiment Task on the
//! converged path. This module is the missing entry point and owns three things:
//!
//! * **the mapping** from the legacy contract to one `cge.experiment-declaration.v1` per comparison
//!   (the A/A noise check and the candidate comparison). The declaration's `contract` reference carries
//!   the legacy contract's frozen content digest (`contract:<sha256 of MANIFEST.sha256>`), so the
//!   linkage to what the owner froze survives, and every file is re-verified against `MANIFEST.sha256`
//!   on load (a mismatch is a refusal);
//! * **the arm accounting** [`ArmLedger`]: a fail-closed per-arm and per-experiment token ceiling checked
//!   before every run, a sticky stop (a stop is recorded and nothing runs after it, across restarts),
//!   and unknown usage treated as a stop, never as zero; and
//! * **the arm runner** [`run_arm`]: executes one arm through an injected [`RunExecutor`], commits each
//!   observation and each stop to the settlement ledger, and resumes from the ledger. The default
//!   executor, [`CommandExecutor`], reuses the legacy runner's single-run logic and usage accounting
//!   (`scripts/improvement/arm_run_once.py` over `paired_runner.one_run`).
//!
//! The decision itself is never made here: [`decide`] feeds the arm results to the frozen six-rule
//! evaluator in [`crate::comparison`] and commits its settlement.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use sea_forge_authority::evidence_chain::{
    ClaimedDigest, DigestSource, LinkQualification, RecordRef, CANONICAL_ENCODING, DIGEST_ALGORITHM,
};
use sea_forge_core::errors::ForgeError;
use sea_forge_ledger::LedgerStream;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::comparison::{
    commit_comparison_settlement, evaluate_comparison, frozen_experiment_declaration,
    ComparisonExclusion, ComparisonInputs, ComparisonRequest, ComparisonSettlement,
    ExclusionReason, ExperimentDeclaration, EXPERIMENT_DECLARATION_VERSION,
};
use crate::experiment_rules::{PairedResult, Rule};

/// Ledger record kind of one arm run observation.
pub const ARM_RUN_KIND: &str = "experiment_arm_run";
/// Ledger record kind of an arm stop (a ceiling, unknown usage or a run that did not complete).
pub const ARM_STOP_KIND: &str = "experiment_arm_stop";

/// The frozen task count floor of the paired non-inferiority rule (legacy `rules.MIN_TASKS`).
pub const MIN_TASKS: usize = 30;
/// Bootstrap seed and resamples of the legacy runner (`--seed 158`, `rules.RESAMPLES`). The legacy
/// contract does not state them, so the mapping pins them in the declaration, where they are frozen.
pub const LEGACY_SEED: u64 = 158;
pub const LEGACY_RESAMPLES: u32 = 10_000;

/// A mapping, parse or ceiling refusal. Always fail-closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExperimentTaskError(pub String);

impl fmt::Display for ExperimentTaskError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ExperimentTaskError {}

fn refuse(message: impl Into<String>) -> ExperimentTaskError {
    ExperimentTaskError(message.into())
}

fn to_forge(error: ExperimentTaskError) -> ForgeError {
    ForgeError::Plan {
        class: "experiment_task_refused",
        message: error.0,
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// One frozen task row of the legacy `tasks.md`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LegacyTask {
    pub task_id: String,
    pub commit: String,
    pub parent: String,
    pub package: String,
    /// `;`-separated in the file, split here.
    pub test_files: Vec<String>,
    pub instruction_sha256: String,
}

/// Which comparison of the contract a declaration describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExperimentKind {
    /// Baseline against baseline: the noise check that gates the candidate.
    Aa,
    /// The toolprune candidate against the first baseline arm.
    Candidate,
}

impl ExperimentKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Aa => "aa",
            Self::Candidate => "candidate",
        }
    }
}

/// The token and time ceilings an experiment enforces. Fail-closed: see [`ArmLedger::admit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ceilings {
    /// Counted tokens one run may spend (input + output + cache creation; cache reads not counted).
    pub per_run_tokens: u64,
    pub per_run_seconds: u64,
    /// Counted tokens one arm may spend.
    pub arm_tokens: u64,
    /// Counted tokens the whole experiment may spend.
    pub experiment_tokens: u64,
}

/// What the legacy `prediction.md` fixed about how the experiment runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmPlan {
    pub model: String,
    pub agent_command: String,
    pub test_command: String,
    /// The baseline commit as `prediction.md` names it (a short SHA).
    pub baseline_commit: String,
    pub candidate: String,
    pub repeats: u32,
    pub per_run_tokens: u64,
    pub per_run_seconds: u64,
    pub ceiling_aa: u64,
    pub ceiling_candidate: u64,
}

/// A legacy contract read from its directory (or from the same texts), digest-verified.
#[derive(Clone, Debug, PartialEq)]
pub struct LegacyContract {
    pub id: String,
    pub scope: String,
    /// `sha256(MANIFEST.sha256)`: the contract's content digest, `contract:<this>` in the legacy CLI.
    pub manifest_sha256: String,
    pub criteria_sha256: String,
    pub tasks: Vec<LegacyTask>,
    pub plan: ArmPlan,
    pub margin: f64,
    pub level: f64,
}

/// The raw texts of a legacy contract directory.
pub struct ContractTexts<'a> {
    pub manifest: &'a str,
    pub criteria: &'a str,
    pub tasks: &'a str,
    pub prediction: &'a str,
    pub regression: &'a str,
}

fn table_rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(str::trim)
        .filter(|line| line.starts_with('|'))
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|cells| {
            !cells
                .iter()
                .all(|cell| cell.chars().all(|c| c == '-' || c == ':'))
        })
        .collect()
}

fn numbers(value: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in value.chars().chain(std::iter::once(' ')) {
        if ch.is_ascii_digit() || (ch == ',' && !current.is_empty()) {
            current.push(ch);
        } else {
            let digits: String = current.chars().filter(char::is_ascii_digit).collect();
            if !digits.is_empty() {
                if let Ok(n) = digits.parse() {
                    out.push(n);
                }
            }
            current.clear();
        }
    }
    out
}

fn first_number(field: &str, value: &str) -> Result<u64, ExperimentTaskError> {
    numbers(value)
        .first()
        .copied()
        .ok_or_else(|| refuse(format!("prediction field {field} has no number: {value:?}")))
}

fn param(params: &str, name: &str) -> Result<f64, ExperimentTaskError> {
    params
        .split(',')
        .filter_map(|part| part.split_once('='))
        .find(|(key, _)| key.trim() == name)
        .and_then(|(_, value)| value.trim().parse::<f64>().ok())
        .ok_or_else(|| refuse(format!("criterion C1 has no numeric {name}: {params:?}")))
}

fn verify_manifest(texts: &ContractTexts<'_>) -> Result<(), ExperimentTaskError> {
    let files = [
        ("criteria.md", texts.criteria),
        ("tasks.md", texts.tasks),
        ("prediction.md", texts.prediction),
        ("regression.md", texts.regression),
    ];
    let mut listed = BTreeMap::new();
    for line in texts.manifest.lines().filter(|l| !l.trim().is_empty()) {
        let (sum, name) = line
            .split_once("  ")
            .ok_or_else(|| refuse(format!("malformed MANIFEST line {line:?}")))?;
        listed.insert(name.trim().to_string(), sum.trim().to_string());
    }
    if listed.len() != files.len() {
        return Err(refuse(format!(
            "MANIFEST lists {} files, expected {}",
            listed.len(),
            files.len()
        )));
    }
    for (name, body) in files {
        let expected = listed
            .get(name)
            .ok_or_else(|| refuse(format!("MANIFEST does not list {name}")))?;
        if &sha256_hex(body.as_bytes()) != expected {
            return Err(refuse(format!(
                "contract_digest_mismatch: {name} differs from MANIFEST.sha256"
            )));
        }
    }
    Ok(())
}

impl LegacyContract {
    /// Read a legacy contract directory. Read-only; every file is verified against `MANIFEST.sha256`.
    pub fn from_dir(dir: &Path, id: &str, scope: &str) -> Result<Self, ExperimentTaskError> {
        let read = |name: &str| {
            std::fs::read_to_string(dir.join(name)).map_err(|error| {
                refuse(format!("cannot read {}: {error}", dir.join(name).display()))
            })
        };
        let (manifest, criteria, tasks, prediction, regression) = (
            read("MANIFEST.sha256")?,
            read("criteria.md")?,
            read("tasks.md")?,
            read("prediction.md")?,
            read("regression.md")?,
        );
        Self::from_texts(
            id,
            scope,
            &ContractTexts {
                manifest: &manifest,
                criteria: &criteria,
                tasks: &tasks,
                prediction: &prediction,
                regression: &regression,
            },
        )
    }

    pub fn from_texts(
        id: &str,
        scope: &str,
        texts: &ContractTexts<'_>,
    ) -> Result<Self, ExperimentTaskError> {
        if id.trim().is_empty() || scope.trim().is_empty() {
            return Err(refuse("contract id and scope must not be empty"));
        }
        verify_manifest(texts)?;

        let mut tasks = Vec::new();
        for cells in table_rows(texts.tasks).into_iter().skip(1) {
            if cells.len() != 6 {
                return Err(refuse(format!(
                    "tasks.md row has {} columns, expected 6",
                    cells.len()
                )));
            }
            tasks.push(LegacyTask {
                task_id: cells[0].clone(),
                commit: cells[1].clone(),
                parent: cells[2].clone(),
                package: cells[3].clone(),
                test_files: cells[4]
                    .split(';')
                    .filter(|f| !f.is_empty())
                    .map(String::from)
                    .collect(),
                instruction_sha256: cells[5].clone(),
            });
        }
        if tasks.len() < MIN_TASKS {
            return Err(refuse(format!(
                "contract has {} tasks, the frozen floor is {MIN_TASKS}",
                tasks.len()
            )));
        }

        let c1 = table_rows(texts.criteria)
            .into_iter()
            .find(|cells| cells.first().map(String::as_str) == Some("C1"))
            .ok_or_else(|| refuse("criteria.md has no C1 row"))?;
        let rule = c1.get(4).cloned().unwrap_or_default();
        let params = rule
            .strip_prefix("paired_noninferiority(")
            .and_then(|rest| rest.strip_suffix(')'))
            .ok_or_else(|| {
                refuse(format!(
                    "C1 rule is not paired_noninferiority(...): {rule:?}"
                ))
            })?;
        let (margin, level) = (param(params, "margin")?, param(params, "level")?);

        let fields: BTreeMap<String, String> = table_rows(texts.prediction)
            .into_iter()
            .filter(|cells| cells.len() >= 2)
            .map(|cells| (cells[0].clone(), cells[1..].join("|")))
            .collect();
        let field = |name: &str| {
            fields
                .get(name)
                .cloned()
                .ok_or_else(|| refuse(format!("prediction.md has no {name} field")))
        };
        let caps = numbers(&field("per_run_caps")?);
        let (per_run_tokens, per_run_seconds) = match caps.as_slice() {
            [tokens, seconds, ..] => (*tokens, *seconds),
            _ => {
                return Err(refuse(
                    "per_run_caps must name a token cap and a seconds cap",
                ))
            }
        };
        let candidate = field("candidate")?;
        let baseline_commit = candidate
            .split("baseline is commit ")
            .nth(1)
            .and_then(|rest| rest.split(|c: char| !c.is_ascii_hexdigit()).next())
            .filter(|sha| sha.len() >= 7)
            .ok_or_else(|| refuse("prediction candidate field names no baseline commit"))?
            .to_string();
        let aa_gate = field("aa_gate")?;
        let repeats = aa_gate
            .split_whitespace()
            .collect::<Vec<_>>()
            .windows(2)
            .find(|pair| pair[1].trim_matches(|c: char| !c.is_alphabetic()) == "repeats")
            .and_then(|pair| {
                pair[0]
                    .trim_matches(|c: char| !c.is_ascii_digit())
                    .parse::<u32>()
                    .ok()
            })
            .ok_or_else(|| refuse("aa_gate does not state repeats"))?;
        let plan = ArmPlan {
            model: field("pinned_model")?,
            agent_command: field("agent_command")?,
            test_command: field("test_command")?,
            baseline_commit,
            candidate,
            repeats,
            per_run_tokens,
            per_run_seconds,
            ceiling_aa: first_number("ceiling_aa", &field("ceiling_aa")?)?,
            ceiling_candidate: first_number("ceiling_candidate", &field("ceiling_candidate")?)?,
        };
        if plan.model.trim().is_empty() || plan.agent_command.trim().is_empty() {
            return Err(refuse("pinned_model and agent_command must not be empty"));
        }

        Ok(Self {
            id: id.into(),
            scope: scope.into(),
            manifest_sha256: sha256_hex(texts.manifest.as_bytes()),
            criteria_sha256: sha256_hex(texts.criteria.as_bytes()),
            tasks,
            plan,
            margin,
            level,
        })
    }

    /// The linkage back to the owner's frozen contract: the legacy CLI prints this same string.
    pub fn contract_digest(&self) -> String {
        format!("contract:{}", self.manifest_sha256)
    }

    /// The ceilings for one comparison. The A/A experiment ceiling covers both baseline arms, so each
    /// arm gets half of it (the legacy run used `--arm-max-tokens 12650000 --experiment-max-tokens
    /// 25300000`). The candidate comparison runs one new arm under its own ceiling.
    pub fn ceilings(&self, kind: ExperimentKind) -> Ceilings {
        match kind {
            ExperimentKind::Aa => Ceilings {
                per_run_tokens: self.plan.per_run_tokens,
                per_run_seconds: self.plan.per_run_seconds,
                arm_tokens: self.plan.ceiling_aa / 2,
                experiment_tokens: self.plan.ceiling_aa,
            },
            ExperimentKind::Candidate => Ceilings {
                per_run_tokens: self.plan.per_run_tokens,
                per_run_seconds: self.plan.per_run_seconds,
                arm_tokens: self.plan.ceiling_candidate,
                experiment_tokens: self.plan.ceiling_candidate,
            },
        }
    }

    pub fn comparison_identity(&self, kind: ExperimentKind) -> String {
        format!("comparison:{}:{}", self.id, kind.name())
    }

    /// Map the legacy contract into one frozen `cge.experiment-declaration.v1`.
    pub fn to_declaration(
        &self,
        kind: ExperimentKind,
    ) -> Result<ExperimentDeclaration, ExperimentTaskError> {
        let revision = self.contract_digest();
        let ceilings = self.ceilings(kind);
        let runs = u32::try_from(self.tasks.len()).unwrap_or(u32::MAX) * self.plan.repeats;
        let arms = if kind == ExperimentKind::Aa { 2 } else { 1 };
        let declaration = ExperimentDeclaration {
            version: EXPERIMENT_DECLARATION_VERSION.into(),
            comparison: record("comparison", &self.comparison_identity(kind), &revision),
            task: RecordRef {
                owner: "cognate-workbench".into(),
                ..record("task", &format!("task:{}:{}", self.id, kind.name()), &revision)
            },
            contract: record("contract", &self.id, &revision),
            baseline: format!("cognate commit {} (baseline agent configuration)", self.plan.baseline_commit),
            intervention: match kind {
                ExperimentKind::Aa => "none: A/A, both arms run the baseline configuration".into(),
                ExperimentKind::Candidate => self.plan.candidate.clone(),
            },
            scoring_command: self.plan.test_command.clone(),
            repeats: self.plan.repeats,
            allocation: "sequential; a fresh worktree at the task's parent per task and repeat; \
                         a task passes in an arm when the oracle passes in at least 2 of 3 repeats"
                .into(),
            eligibility: format!(
                "the {} frozen tasks of {}; a run with unknown usage or that hits a cap stops the experiment",
                self.tasks.len(),
                revision
            ),
            rule: Rule::PairedNonInferiority {
                margin: self.margin,
                level: self.level,
                seed: LEGACY_SEED,
                resamples: LEGACY_RESAMPLES,
                min_tasks: u32::try_from(MIN_TASKS).unwrap_or(30),
            },
            observable_property: "per-task oracle pass (at least 2 of 3 repeats) of the task's own test files".into(),
            comparison_conditions: vec![
                format!("model={}", self.plan.model),
                format!("agent_command={}", self.plan.agent_command),
                format!("per_run_tokens={}", ceilings.per_run_tokens),
                format!("per_run_seconds={}", ceilings.per_run_seconds),
                format!("arm_token_ceiling={}", ceilings.arm_tokens),
                format!("experiment_token_ceiling={}", ceilings.experiment_tokens),
                "ceilings are checked before each run, never raised mid-arm, and stop the experiment unresolved".into(),
                format!("contract={revision}"),
            ],
            budget: runs * arms,
            independent_unit: "task (repeats and retries stay within their task)".into(),
        };
        declaration
            .validate()
            .map_err(|error| refuse(error.to_string()))?;
        Ok(declaration)
    }

    /// The criterion digest bound to the comparison: the legacy `criteria.md` digest, sourced to the contract.
    pub fn criterion_digest(&self) -> ClaimedDigest {
        ClaimedDigest {
            algorithm: DIGEST_ALGORITHM.into(),
            encoding: CANONICAL_ENCODING.into(),
            sha256: self.criteria_sha256.clone(),
            source: Some(DigestSource {
                owner: "sea-forge".into(),
                kind: "contract_criteria".into(),
                identity: self.id.clone(),
                revision: self.contract_digest(),
            }),
        }
    }
}

fn record(kind: &str, identity: &str, revision: &str) -> RecordRef {
    RecordRef {
        owner: "sea-forge".into(),
        kind: kind.into(),
        identity: identity.into(),
        revision: revision.into(),
        qualification: LinkQualification::Qualified,
    }
}

// ---- arm accounting ---------------------------------------------------------------------------

/// How one run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Ok,
    TimeCeiling,
    TokenCeiling,
    UsageUnknown,
    AgentFailed,
}

/// One arm run as recorded. `tokens` is `None` when usage is unknown, which is never zero.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunObservation {
    pub arm: String,
    pub task: String,
    pub repeat: u32,
    pub passed: bool,
    pub tokens: Option<u64>,
    pub overshoot_tokens: Option<u64>,
    pub seconds_millis: u64,
    pub status: RunStatus,
}

/// Why the experiment stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopBasis {
    ArmTokenCeiling,
    ExperimentTokenCeiling,
    UsageUnknown,
    TokenCeiling,
    TimeCeiling,
    AgentFailed,
}

/// A recorded stop: the outcome is `unresolved` with this basis. Deterministic, so it replays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmStop {
    pub arm: String,
    pub basis: StopBasis,
    pub detail: String,
}

impl fmt::Display for ArmStop {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "stopped unresolved: {:?} ({}): {}",
            self.basis, self.arm, self.detail
        )
    }
}

/// Counted-token accounting with fail-closed ceilings and a sticky stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmLedger {
    ceilings: Ceilings,
    observations: Vec<RunObservation>,
    stop: Option<ArmStop>,
}

impl ArmLedger {
    pub fn new(ceilings: Ceilings) -> Self {
        Self {
            ceilings,
            observations: Vec::new(),
            stop: None,
        }
    }

    pub fn ceilings(&self) -> &Ceilings {
        &self.ceilings
    }

    pub fn observations(&self) -> &[RunObservation] {
        &self.observations
    }

    pub fn stop(&self) -> Option<&ArmStop> {
        self.stop.as_ref()
    }

    pub fn has_run(&self, arm: &str, task: &str, repeat: u32) -> bool {
        self.observations
            .iter()
            .any(|o| o.arm == arm && o.task == task && o.repeat == repeat)
    }

    /// Counted tokens spent so far by an arm (`None` when any run's usage is unknown).
    pub fn arm_spent(&self, arm: &str) -> Option<u64> {
        sum_tokens(self.observations.iter().filter(|o| o.arm == arm))
    }

    pub fn total_spent(&self) -> Option<u64> {
        sum_tokens(self.observations.iter())
    }

    fn stopped(&mut self, arm: &str, basis: StopBasis, detail: String) -> ArmStop {
        let stop = ArmStop {
            arm: arm.into(),
            basis,
            detail,
        };
        self.stop = Some(stop.clone());
        stop
    }

    /// Checked before every run. A run is admitted only if it could not carry the arm or the experiment
    /// past its ceiling even at the per-run cap. Unknown prior usage, or an earlier stop, refuses.
    pub fn admit(&mut self, arm: &str) -> Result<(), ArmStop> {
        if let Some(stop) = &self.stop {
            return Err(stop.clone());
        }
        let (Some(arm_spent), Some(total)) = (self.arm_spent(arm), self.total_spent()) else {
            return Err(self.stopped(
                arm,
                StopBasis::UsageUnknown,
                "a recorded run has unknown usage".into(),
            ));
        };
        let per_run = self.ceilings.per_run_tokens;
        if arm_spent.saturating_add(per_run) > self.ceilings.arm_tokens {
            return Err(self.stopped(
                arm,
                StopBasis::ArmTokenCeiling,
                format!(
                    "spent {arm_spent} + per-run cap {per_run} would pass the arm ceiling {}",
                    self.ceilings.arm_tokens
                ),
            ));
        }
        if total.saturating_add(per_run) > self.ceilings.experiment_tokens {
            return Err(self.stopped(
                arm,
                StopBasis::ExperimentTokenCeiling,
                format!(
                    "spent {total} + per-run cap {per_run} would pass the experiment ceiling {}",
                    self.ceilings.experiment_tokens
                ),
            ));
        }
        Ok(())
    }

    /// Record one run. A run that did not end `ok`, has unknown usage or spent past the per-run cap
    /// stops the experiment; the observation is kept either way.
    pub fn record(&mut self, observation: RunObservation) -> Option<ArmStop> {
        let arm = observation.arm.clone();
        let detail = format!("{} repeat {}", observation.task, observation.repeat);
        let basis = match (observation.status, observation.tokens) {
            (RunStatus::TimeCeiling, _) => Some(StopBasis::TimeCeiling),
            (RunStatus::TokenCeiling, _) => Some(StopBasis::TokenCeiling),
            (RunStatus::AgentFailed, _) => Some(StopBasis::AgentFailed),
            (RunStatus::UsageUnknown, _) | (RunStatus::Ok, None) => Some(StopBasis::UsageUnknown),
            (RunStatus::Ok, Some(tokens)) if tokens > self.ceilings.per_run_tokens => {
                Some(StopBasis::TokenCeiling)
            }
            _ => None,
        };
        self.observations.push(observation);
        basis.map(|basis| self.stopped(&arm, basis, detail))
    }
}

fn sum_tokens<'a>(mut runs: impl Iterator<Item = &'a RunObservation>) -> Option<u64> {
    runs.try_fold(0u64, |total, run| {
        run.tokens.map(|t| total.saturating_add(t))
    })
}

// ---- the arm runner ---------------------------------------------------------------------------

/// Executes one arm run. Injected so the converged runner is testable without a model.
pub trait RunExecutor {
    fn execute(&mut self, task: &LegacyTask, arm: &str, repeat: u32) -> RunObservation;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ArmRunRecord {
    comparison: String,
    observation: RunObservation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ArmStopRecord {
    comparison: String,
    stop: ArmStop,
}

const ACTOR_OBSERVER: &str = "sea-forge-experiment-arm-observer";

impl ArmLedger {
    /// Rebuild the accounting for a comparison from the settlement ledger (resume after a restart). A
    /// recorded stop stays in force.
    pub fn resume(root: &Path, comparison: &str, ceilings: Ceilings) -> Result<Self, ForgeError> {
        let mut ledger = Self::new(ceilings);
        let entries =
            LedgerStream::open(root, sea_forge_authority::cep::LEDGER_ID, ACTOR_OBSERVER)?
                .read_entries()?;
        for entry in entries {
            match entry.record_kind.as_str() {
                ARM_RUN_KIND => {
                    if let Ok(run) = serde_json::from_value::<ArmRunRecord>(entry.payload) {
                        if run.comparison == comparison {
                            ledger.observations.push(run.observation);
                        }
                    }
                }
                ARM_STOP_KIND => {
                    if let Ok(stop) = serde_json::from_value::<ArmStopRecord>(entry.payload) {
                        if stop.comparison == comparison {
                            ledger.stop = Some(stop.stop);
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(ledger)
    }
}

fn commit_run(
    root: &Path,
    actor: &str,
    comparison: &str,
    observation: &RunObservation,
) -> Result<(), ForgeError> {
    LedgerStream::open(root, sea_forge_authority::cep::LEDGER_ID, actor)?.commit_typed_once(
        ARM_RUN_KIND,
        format!(
            "cge-experiment-arm-run:{comparison}:{}:{}:{}",
            observation.arm, observation.task, observation.repeat
        ),
        vec!["sea-forge".into(), comparison.into()],
        &ArmRunRecord {
            comparison: comparison.into(),
            observation: observation.clone(),
        },
        Vec::new(),
    )?;
    Ok(())
}

fn commit_stop(
    root: &Path,
    actor: &str,
    comparison: &str,
    stop: &ArmStop,
) -> Result<(), ForgeError> {
    LedgerStream::open(root, sea_forge_authority::cep::LEDGER_ID, actor)?.commit_typed_once(
        ARM_STOP_KIND,
        format!("cge-experiment-arm-stop:{comparison}"),
        vec!["sea-forge".into(), comparison.into()],
        &ArmStopRecord {
            comparison: comparison.into(),
            stop: stop.clone(),
        },
        Vec::new(),
    )?;
    Ok(())
}

/// What one `run_arm` call did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmRunSummary {
    pub executed: usize,
    pub skipped: usize,
    pub stop: Option<ArmStop>,
    /// Every task and repeat of the arm has an observation.
    pub complete: bool,
}

/// Run one arm: for each frozen task and repeat not already observed, admit against the ceilings,
/// execute, and commit the observation. Stops (a ceiling, unknown usage, a run that did not complete)
/// are committed and end the call; `max_runs` bounds this call only (a pilot).
#[allow(clippy::too_many_arguments)]
pub fn run_arm(
    root: &Path,
    actor: &str,
    comparison: &str,
    arm: &str,
    tasks: &[LegacyTask],
    repeats: u32,
    max_runs: Option<usize>,
    ledger: &mut ArmLedger,
    executor: &mut dyn RunExecutor,
) -> Result<ArmRunSummary, ForgeError> {
    let (mut executed, mut skipped) = (0usize, 0usize);
    for task in tasks {
        for repeat in 1..=repeats {
            if ledger.has_run(arm, &task.task_id, repeat) {
                skipped += 1;
                continue;
            }
            if max_runs.is_some_and(|max| executed >= max) {
                return Ok(ArmRunSummary {
                    executed,
                    skipped,
                    stop: None,
                    complete: false,
                });
            }
            if let Err(stop) = ledger.admit(arm) {
                commit_stop(root, actor, comparison, &stop)?;
                return Ok(ArmRunSummary {
                    executed,
                    skipped,
                    stop: Some(stop),
                    complete: false,
                });
            }
            let mut observation = executor.execute(task, arm, repeat);
            observation.arm = arm.into();
            observation.task = task.task_id.clone();
            observation.repeat = repeat;
            commit_run(root, actor, comparison, &observation)?;
            executed += 1;
            if let Some(stop) = ledger.record(observation) {
                commit_stop(root, actor, comparison, &stop)?;
                return Ok(ArmRunSummary {
                    executed,
                    skipped,
                    stop: Some(stop),
                    complete: false,
                });
            }
        }
    }
    Ok(ArmRunSummary {
        executed,
        skipped,
        stop: None,
        complete: true,
    })
}

/// The default executor: one run through the legacy runner's `one_run` (worktree at the task's parent,
/// the arm's configuration, the agent, the oracle) via `scripts/improvement/arm_run_once.py`, which
/// prints one JSON record. Any failure to run it or parse its record is `agent_failed` with unknown
/// usage, never a pass and never zero tokens.
pub struct CommandExecutor {
    pub script: PathBuf,
    pub repo: PathBuf,
    pub scratch: PathBuf,
    pub model: String,
    pub agent_command: String,
    pub test_command: String,
    pub max_tokens: u64,
    pub max_seconds: u64,
    /// Arm name to the full commit its agent configuration comes from.
    pub arm_commits: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct BridgeRecord {
    #[serde(rename = "pass")]
    passed: bool,
    tokens: Option<u64>,
    overshoot_tokens: Option<u64>,
    seconds: f64,
    status: String,
}

impl RunExecutor for CommandExecutor {
    fn execute(&mut self, task: &LegacyTask, arm: &str, repeat: u32) -> RunObservation {
        let failed = |status| RunObservation {
            arm: arm.into(),
            task: task.task_id.clone(),
            repeat,
            passed: false,
            tokens: None,
            overshoot_tokens: None,
            seconds_millis: 0,
            status,
        };
        let Some(commit) = self.arm_commits.get(arm) else {
            return failed(RunStatus::AgentFailed);
        };
        let row = serde_json::json!({
            "task_id": task.task_id, "commit": task.commit, "parent": task.parent,
            "package": task.package, "test_files": task.test_files.join(";"),
            "instruction_sha256": task.instruction_sha256,
        });
        let mut args: Vec<String> = vec![
            "--repo".into(),
            self.repo.display().to_string(),
            "--scratch".into(),
            self.scratch.display().to_string(),
            "--task-json".into(),
            row.to_string(),
            "--arm".into(),
            arm.into(),
            "--arm-commit".into(),
            commit.clone(),
            "--repeat".into(),
            repeat.to_string(),
            "--model".into(),
            self.model.clone(),
            "--agent-cmd".into(),
            self.agent_command.clone(),
            "--test-cmd".into(),
            self.test_command.clone(),
            "--max-tokens".into(),
            self.max_tokens.to_string(),
            "--max-seconds".into(),
            self.max_seconds.to_string(),
        ];
        args.shrink_to_fit();
        let output = Command::new("python3")
            .arg("-I")
            .arg(&self.script)
            .args(&args)
            .stdin(Stdio::null())
            .stderr(Stdio::inherit())
            .output();
        let record = output
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| serde_json::from_slice::<BridgeRecord>(&out.stdout).ok());
        let Some(record) = record else {
            return failed(RunStatus::AgentFailed);
        };
        let status = match record.status.as_str() {
            "ok" => RunStatus::Ok,
            "time_ceiling" => RunStatus::TimeCeiling,
            "token_ceiling" => RunStatus::TokenCeiling,
            "usage_unknown" => RunStatus::UsageUnknown,
            _ => RunStatus::AgentFailed,
        };
        RunObservation {
            arm: arm.into(),
            task: task.task_id.clone(),
            repeat,
            passed: record.passed && status == RunStatus::Ok,
            tokens: record.tokens,
            overshoot_tokens: record.overshoot_tokens,
            seconds_millis: (record.seconds.max(0.0) * 1000.0) as u64,
            status,
        }
    }
}

// ---- decision ---------------------------------------------------------------------------------

/// Per-task paired results from two arms' observations: a task passes in an arm when at least
/// `min_pass` of its `repeats` runs passed. A task an arm did not fully run is `None` (unresolved),
/// never a pass or a fail.
pub fn paired_inputs(
    tasks: &[LegacyTask],
    repeats: u32,
    min_pass: u32,
    observations: &[RunObservation],
    arm_a: &str,
    arm_b: &str,
) -> ComparisonInputs {
    let verdict = |arm: &str, task: &str| -> Option<bool> {
        let runs: Vec<_> = observations
            .iter()
            .filter(|o| o.arm == arm && o.task == task && o.status == RunStatus::Ok)
            .collect();
        (runs.len() == repeats as usize)
            .then(|| runs.iter().filter(|o| o.passed).count() >= min_pass as usize)
    };
    ComparisonInputs::Paired {
        pairs: tasks
            .iter()
            .map(|task| PairedResult {
                task_id: task.task_id.clone(),
                baseline_passed: verdict(arm_a, &task.task_id),
                candidate_passed: verdict(arm_b, &task.task_id),
            })
            .collect(),
    }
}

/// Feed the arm results to the frozen six-rule evaluator and commit the comparison settlement. The
/// declaration must already be frozen and identical to the contract's mapping; a stop in the ledger
/// is passed on as budget exhaustion and recorded as exclusions.
pub fn decide(
    root: &Path,
    actor: &str,
    contract: &LegacyContract,
    kind: ExperimentKind,
    arm_a: &str,
    arm_b: &str,
    ledger: &ArmLedger,
) -> Result<ComparisonSettlement, ForgeError> {
    let declaration = contract.to_declaration(kind).map_err(to_forge)?;
    match frozen_experiment_declaration(root, &declaration.comparison)? {
        Some(frozen) if frozen == declaration => {}
        Some(_) => return Err(to_forge(refuse(
            "declaration_digest_mismatch: the contract no longer maps to the frozen declaration",
        ))),
        None => return Err(to_forge(refuse("the experiment declaration is not frozen"))),
    }
    let min_pass = declaration.repeats / 2 + 1;
    let inputs = paired_inputs(
        &contract.tasks,
        declaration.repeats,
        min_pass,
        ledger.observations(),
        arm_a,
        arm_b,
    );
    let exclusions = match (&inputs, ledger.stop()) {
        (ComparisonInputs::Paired { pairs }, Some(stop)) => pairs
            .iter()
            .filter(|p| p.baseline_passed.is_none() || p.candidate_passed.is_none())
            .map(|p| ComparisonExclusion {
                opportunity: p.task_id.clone(),
                unit: declaration.independent_unit.clone(),
                reason: ExclusionReason::BudgetExhausted,
                detail: format!("{:?}: {}", stop.basis, stop.detail),
            })
            .collect(),
        _ => Vec::new(),
    };
    let lineage: Vec<RecordRef> = [arm_a, arm_b]
        .into_iter()
        .map(|arm| {
            let set: Vec<&RunObservation> = ledger
                .observations()
                .iter()
                .filter(|o| o.arm == arm)
                .collect();
            let digest = sha256_hex(serde_json::to_string(&set).unwrap_or_default().as_bytes());
            record(
                "experiment_arm_runs",
                &format!("{}:{arm}", declaration.comparison.identity),
                &digest,
            )
        })
        .collect();
    let request = ComparisonRequest {
        declaration_digest: ClaimedDigest {
            algorithm: DIGEST_ALGORITHM.into(),
            encoding: CANONICAL_ENCODING.into(),
            sha256: declaration.digest()?,
            source: None,
        },
        declaration,
        criterion_digest: contract.criterion_digest(),
        inputs,
        budget_exhausted: ledger.stop().is_some(),
        exclusions,
        lineage,
        eligible: true,
    };
    let settlement = evaluate_comparison(&contract.criterion_digest(), &request)
        .map_err(|error| to_forge(refuse(error.to_string())))?;
    commit_comparison_settlement(root, actor, &settlement)?;
    Ok(settlement)
}
