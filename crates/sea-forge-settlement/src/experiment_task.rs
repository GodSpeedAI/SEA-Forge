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

use std::collections::{BTreeMap, BTreeSet};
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
    /// The candidate against the baseline, both arms run side by side.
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

/// What a per-run cap hit does, as the frozen contract declares it (`per_run_cap_behaviour`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapBehaviour {
    /// A cap hit stops the arm (the behaviour of contracts that do not declare the field).
    #[default]
    Stop,
    /// A cap hit is a failed run charged at least the cap; the arm continues.
    FailedRun,
}

impl CapBehaviour {
    pub fn name(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::FailedRun => "failed_run",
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
    /// What a per-run cap hit does; declared by the frozen contract, never chosen by the runner.
    #[serde(default)]
    pub cap_behaviour: CapBehaviour,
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
    pub cap_behaviour: CapBehaviour,
    /// Absent when the contract plans no A/A check.
    pub ceiling_aa: Option<u64>,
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
        // Only the leading keyword counts; the cell may go on with prose. Absent means `stop`, so
        // contracts frozen before the field existed keep their semantics.
        let cap_behaviour = match fields.get("per_run_cap_behaviour") {
            None => CapBehaviour::Stop,
            Some(cell) => {
                let keyword = cell
                    .trim()
                    .split(|c: char| c == ':' || c.is_whitespace())
                    .next()
                    .unwrap_or("");
                match keyword {
                    "stop" => CapBehaviour::Stop,
                    "failed_run" => CapBehaviour::FailedRun,
                    other => {
                        return Err(refuse(format!(
                        "per_run_cap_behaviour must start with stop or failed_run, got {other:?}"
                    )))
                    }
                }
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
        let repeats_raw = field("repeats")?;
        let repeats = repeats_raw
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|repeats| *repeats > 0)
            .ok_or_else(|| {
                refuse(format!(
                    "repeats must be a positive integer, got {repeats_raw:?}"
                ))
            })?;
        let plan = ArmPlan {
            model: field("pinned_model")?,
            agent_command: field("agent_command")?,
            test_command: field("test_command")?,
            baseline_commit,
            candidate,
            repeats,
            per_run_tokens,
            per_run_seconds,
            cap_behaviour,
            ceiling_aa: fields
                .get("ceiling_aa")
                .map(|cell| first_number("ceiling_aa", cell))
                .transpose()?,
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

    /// The ceilings for one comparison. Both arms share the experiment ceiling. In an A/A each arm also
    /// gets at most half; a candidate may honestly spend more than its baseline, so there the shared
    /// ceiling is the only one. A contract that plans no A/A allows it no tokens.
    pub fn ceilings(&self, kind: ExperimentKind) -> Ceilings {
        let (arm_tokens, experiment_tokens) = match kind {
            ExperimentKind::Aa => {
                let ceiling = self.plan.ceiling_aa.unwrap_or(0);
                (ceiling / 2, ceiling)
            }
            ExperimentKind::Candidate => (self.plan.ceiling_candidate, self.plan.ceiling_candidate),
        };
        Ceilings {
            per_run_tokens: self.plan.per_run_tokens,
            per_run_seconds: self.plan.per_run_seconds,
            arm_tokens,
            experiment_tokens,
            cap_behaviour: self.plan.cap_behaviour,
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
        if kind == ExperimentKind::Aa && self.plan.ceiling_aa.is_none() {
            return Err(refuse("the contract plans no A/A check (no ceiling_aa)"));
        }
        let revision = self.contract_digest();
        let ceilings = self.ceilings(kind);
        let runs = u32::try_from(self.tasks.len()).unwrap_or(u32::MAX) * self.plan.repeats;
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
            allocation: "adjacent pairs: for each task and repeat both arms run one after the other, \
                         in an order drawn from sha256(comparison, task, repeat); a fresh worktree \
                         at the task's parent per run; a task scores the share of its repeats in \
                         which the oracle passed"
                .into(),
            eligibility: match ceilings.cap_behaviour {
                CapBehaviour::Stop => format!(
                    "the {} frozen tasks of {}; a run with unknown usage or that hits a cap stops the experiment",
                    self.tasks.len(),
                    revision
                ),
                CapBehaviour::FailedRun => format!(
                    "the {} frozen tasks of {}; a run with unknown usage stops the experiment; a run that hits a per-run cap is a failed run charged at least the cap",
                    self.tasks.len(),
                    revision
                ),
            },
            rule: Rule::PairedNonInferiority {
                margin: self.margin,
                level: self.level,
                seed: LEGACY_SEED,
                resamples: LEGACY_RESAMPLES,
                min_tasks: u32::try_from(MIN_TASKS).unwrap_or(30),
            },
            observable_property: "per-task share of repeats in which the oracle passed the task's own test files".into(),
            comparison_conditions: {
                let mut conditions = vec![
                format!("model={}", self.plan.model),
                format!("agent_command={}", self.plan.agent_command),
                format!("per_run_tokens={}", ceilings.per_run_tokens),
                format!("per_run_seconds={}", ceilings.per_run_seconds),
                format!("arm_token_ceiling={}", ceilings.arm_tokens),
                format!("experiment_token_ceiling={}", ceilings.experiment_tokens),
                "ceilings are checked before each run, never raised mid-arm, and stop the experiment unresolved".into(),
                format!("contract={revision}"),
                ];
                // Only a non-default behaviour is declared, so a `stop` contract keeps the exact
                // declaration (and digest) it was frozen with.
                if ceilings.cap_behaviour != CapBehaviour::Stop {
                    conditions.push(format!(
                        "per_run_cap_behaviour={}",
                        ceilings.cap_behaviour.name()
                    ));
                }
                conditions
            },
            budget: runs.saturating_mul(2),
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
    /// The bridge failed or reported an unknown status (infrastructure).
    AgentFailed,
    /// The oracle gave no verdict (timeout, could not start). Infrastructure, never a fail.
    OracleError,
    /// The run's workspace could not be set up. Infrastructure.
    WorkspaceFailed,
}

impl RunStatus {
    /// Infrastructure failures say nothing about the arm; they stop the experiment only when they
    /// repeat ([`INFRASTRUCTURE_FAILURE_LIMIT`]).
    pub fn is_infrastructure_failure(self) -> bool {
        matches!(
            self,
            Self::AgentFailed | Self::OracleError | Self::WorkspaceFailed
        )
    }
}

/// More than this many consecutive infrastructure failures stop the experiment.
pub const INFRASTRUCTURE_FAILURE_LIMIT: usize = 3;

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
    /// Attribution and evidence (absent on records written before #166 measurement validity). The run
    /// id names `<evidence>/<run_id>/{run.json,oracle.log}`; the log's hash and exit code let a
    /// verifier re-derive `passed` from the evidence alone.
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default)]
    pub oracle_exit: Option<i32>,
    #[serde(default)]
    pub oracle_log_sha256: Option<String>,
    #[serde(default)]
    pub workspace_head: Option<String>,
    #[serde(default)]
    pub arm_commit: Option<String>,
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
    /// More than [`INFRASTRUCTURE_FAILURE_LIMIT`] consecutive infrastructure failures.
    InfrastructureFailure,
    /// A start-of-run control did not record what it must: the measurement cannot be trusted.
    InvalidMeasurement,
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

/// The one pass rule: the run ended `ok`, its oracle exited 0, the bridge recorded no overshoot past
/// its per-run cap, and, when the caller knows the cap, its counted usage is known and within it. The
/// recorded overshoot (`max(0, tokens - cap)`, written by the bridge with the cap it enforced) lets
/// evidence-only verification apply the cap without the contract. A run that overshot the cap is
/// never a pass, whatever its oracle said.
pub fn run_passed(
    status_ok: bool,
    oracle_exit: Option<i32>,
    tokens: Option<u64>,
    overshoot_tokens: Option<u64>,
    per_run_tokens: Option<u64>,
) -> bool {
    status_ok
        && oracle_exit == Some(0)
        && overshoot_tokens.unwrap_or(0) == 0
        && per_run_tokens.is_none_or(|cap| tokens.is_some_and(|t| t <= cap))
}

/// Did this run hit a per-run cap: a cap status, or a counted spend past the token cap?
fn cap_hit(run: &RunObservation, per_run_tokens: u64) -> bool {
    match run.status {
        RunStatus::TimeCeiling | RunStatus::TokenCeiling => true,
        RunStatus::Ok => run.tokens.is_some_and(|t| t > per_run_tokens),
        _ => false,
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

    /// Is this slot finished? An infrastructure failure (rate limit, CLI error, oracle with no verdict,
    /// workspace not set up) says nothing about the task, so it does not finish the slot: a resumed
    /// run re-runs it. Every other outcome, including a recorded task failure or a cap hit, does.
    pub fn has_run(&self, arm: &str, task: &str, repeat: u32) -> bool {
        self.observations.iter().any(|o| {
            o.arm == arm
                && o.task == task
                && o.repeat == repeat
                && !o.status.is_infrastructure_failure()
        })
    }

    /// Attempts recorded for a slot, infrastructure failures included.
    pub fn attempts(&self, arm: &str, task: &str, repeat: u32) -> usize {
        self.observations
            .iter()
            .filter(|o| o.arm == arm && o.task == task && o.repeat == repeat)
            .count()
    }

    /// Check comparison-level invariants before resuming a paired run:
    /// 1. Every recorded observation belongs to one of the two named arms.
    /// 2. Every recorded arm commit matches the commit supplied for that arm.
    /// 3. If any `(task, repeat)` pair already has one partner finished, that task must be
    ///    the first unfinished task in `tasks` so other tasks cannot interleave into an open pair.
    pub fn validate_pair_resume(
        &self,
        arms: &[&str],
        arm_commits: &BTreeMap<String, String>,
        tasks: &[LegacyTask],
    ) -> Result<(), String> {
        for run in &self.observations {
            if !arms.contains(&run.arm.as_str()) {
                return Err(format!(
                    "this comparison already holds runs of arm {}: nothing was run",
                    run.arm
                ));
            }
            if let Some(recorded) = run.arm_commit.as_deref() {
                if let Some(supplied) = arm_commits.get(&run.arm).map(String::as_str) {
                    if recorded != supplied {
                        return Err(format!(
                            "arm {} was recorded at commit {recorded}, not {supplied}: nothing was run",
                            run.arm
                        ));
                    }
                }
            }
        }
        // Check for any unfinished pair across the whole comparison ledger.
        let mut seen_slots: BTreeSet<(&str, u32)> = BTreeSet::new();
        for run in &self.observations {
            if !run.status.is_infrastructure_failure() {
                seen_slots.insert((run.task.as_str(), run.repeat));
            }
        }
        let mut unfinished_tasks: Vec<(&str, u32)> = Vec::new();
        for (task, repeat) in seen_slots {
            let done = arms
                .iter()
                .filter(|arm| self.has_run(arm, task, repeat))
                .count();
            if done > 0 && done < arms.len() {
                unfinished_tasks.push((task, repeat));
            }
        }
        if let Some((open_task, open_repeat)) = unfinished_tasks.first().copied() {
            let first_unfinished = tasks.iter().find(|t| {
                let max_rep = self
                    .observations
                    .iter()
                    .filter(|o| o.task == t.task_id)
                    .map(|o| o.repeat)
                    .max()
                    .unwrap_or(1)
                    .max(open_repeat);
                (1..=max_rep).any(|r| arms.iter().any(|a| !self.has_run(a, &t.task_id, r)))
            });
            if first_unfinished.map(|t| t.task_id.as_str()) != Some(open_task) {
                return Err(format!(
                    "pair ({open_task}, repeat {open_repeat}) is unfinished: finish it before running other tasks"
                ));
            }
        }
        Ok(())
    }

    /// Tokens charged for one observation. An infrastructure failure with no usage record is charged
    /// the per-run cap (the most it could have counted), never zero, so unknown spend cannot hide.
    fn charged(&self, run: &RunObservation) -> Option<u64> {
        let cap = self.ceilings.per_run_tokens;
        if self.is_cap_hit(run) {
            // A cap hit under `failed_run` is charged at least the cap; usage need not be known.
            return Some(run.tokens.unwrap_or(0).max(cap));
        }
        run.tokens
            .or_else(|| run.status.is_infrastructure_failure().then_some(cap))
    }

    /// Does this run count as a per-run cap hit that the contract treats as a failed run?
    fn is_cap_hit(&self, run: &RunObservation) -> bool {
        self.ceilings.cap_behaviour == CapBehaviour::FailedRun
            && cap_hit(run, self.ceilings.per_run_tokens)
    }

    /// Counted tokens spent so far by an arm (`None` when any run's usage is unknown).
    pub fn arm_spent(&self, arm: &str) -> Option<u64> {
        self.sum_charged(self.observations.iter().filter(|o| o.arm == arm))
    }

    pub fn total_spent(&self) -> Option<u64> {
        self.sum_charged(self.observations.iter())
    }

    fn sum_charged<'a>(&self, mut runs: impl Iterator<Item = &'a RunObservation>) -> Option<u64> {
        runs.try_fold(0u64, |total, run| {
            self.charged(run).map(|t| total.saturating_add(t))
        })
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
        // The arm ceiling is checked against the cap. The experiment ceiling is checked against the
        // largest per-run spend seen so far (the cap before any run), so the A/A stops before a run
        // that is likely to cross it.
        let estimate = self
            .observations
            .iter()
            .filter_map(|o| o.tokens)
            .max()
            .unwrap_or(per_run);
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
        if total.saturating_add(estimate) > self.ceilings.experiment_tokens {
            return Err(self.stopped(
                arm,
                StopBasis::ExperimentTokenCeiling,
                format!(
                    "spent {total} + estimated run {estimate} would pass the experiment ceiling {}",
                    self.ceilings.experiment_tokens
                ),
            ));
        }
        Ok(())
    }

    /// Record one run. Unknown usage stops the experiment; so does a cap hit (time or token cap, or a
    /// spend past the per-run cap) under `per_run_cap_behaviour: stop`. Under `failed_run` a cap hit
    /// is a failed repeat charged at least the cap and the arm continues (owner ruling, #166,
    /// 2026-12-14). The observation is kept either way.
    pub fn record(&mut self, observation: RunObservation) -> Option<ArmStop> {
        let arm = observation.arm.clone();
        let detail = format!("{} repeat {}", observation.task, observation.repeat);
        let basis = match (observation.status, observation.tokens) {
            _ if self.is_cap_hit(&observation) => None,
            (RunStatus::TimeCeiling, _) => Some(StopBasis::TimeCeiling),
            (RunStatus::TokenCeiling, _) => Some(StopBasis::TokenCeiling),
            (RunStatus::UsageUnknown, _) | (RunStatus::Ok, None) => Some(StopBasis::UsageUnknown),
            (RunStatus::Ok, Some(tokens)) if tokens > self.ceilings.per_run_tokens => {
                Some(StopBasis::TokenCeiling)
            }
            _ => None,
        };
        let infrastructure = observation.status.is_infrastructure_failure();
        self.observations.push(observation);
        if let Some(basis) = basis {
            return Some(self.stopped(&arm, basis, detail));
        }
        let consecutive = self
            .observations
            .iter()
            .rev()
            .take_while(|o| o.status.is_infrastructure_failure())
            .count();
        if infrastructure && consecutive > INFRASTRUCTURE_FAILURE_LIMIT {
            return Some(self.stopped(
                &arm,
                StopBasis::InfrastructureFailure,
                format!("{consecutive} consecutive infrastructure failures, last {detail}"),
            ));
        }
        None
    }

    /// A control did not record what it must: stop, sticky.
    pub fn invalidate(&mut self, arm: &str, detail: String) -> ArmStop {
        self.stopped(arm, StopBasis::InvalidMeasurement, detail)
    }
}

// ---- the arm runner ---------------------------------------------------------------------------

/// Executes one arm run. Injected so the converged runner is testable without a model.
pub trait RunExecutor {
    fn execute(
        &mut self,
        task: &LegacyTask,
        arm: &str,
        repeat: u32,
        attempt: u32,
    ) -> RunObservation;

    /// Run a no-model control through the same recording path as `execute`. `None` means this executor
    /// has no controls (the default); the runner then checks nothing.
    fn control(&mut self, _task: &LegacyTask, _kind: ControlKind) -> Option<RunObservation> {
        None
    }

    /// Called once a stop has been committed, so the evidence directory can keep a copy beside the runs.
    fn preserve_stop(&mut self, _stop: &ArmStop) {}
}

/// The two start-of-run controls: the oracle at the task's solution commit must record a pass, and at
/// its parent with the commit's tests applied must record a fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Pass,
    Fail,
}

impl ControlKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
        }
    }
}

/// Does a control observation record what that control must? A control that errored, produced no
/// oracle exit or log hash, or recorded the wrong verdict means the measurement is invalid.
pub fn validate_control(kind: ControlKind, observation: &RunObservation) -> Result<(), String> {
    let wrong = |why: &str| Err(format!("control-{} {why}", kind.name()));
    if observation.status != RunStatus::Ok {
        return wrong(&format!("ended {:?}, not ok", observation.status));
    }
    if observation.run_id.is_none() || observation.oracle_log_sha256.is_none() {
        return wrong("recorded no run id or oracle log hash");
    }
    match (kind, observation.oracle_exit) {
        (_, None) => wrong("recorded no oracle exit code"),
        (ControlKind::Pass, Some(0)) if observation.passed => Ok(()),
        (ControlKind::Fail, Some(code)) if code != 0 && !observation.passed => Ok(()),
        (_, Some(code)) => wrong(&format!(
            "recorded passed={} with oracle exit {code}",
            observation.passed
        )),
    }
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
        for entry in entries.iter() {
            match entry.record_kind.as_str() {
                ARM_RUN_KIND => {
                    if let Ok(run) = serde_json::from_value::<ArmRunRecord>(entry.payload.clone()) {
                        if run.comparison == comparison {
                            ledger.observations.push(run.observation);
                        }
                    }
                }
                ARM_STOP_KIND => {
                    if let Ok(stop) = serde_json::from_value::<ArmStopRecord>(entry.payload.clone())
                    {
                        // Repeated infrastructure failure (a rate limit that has since reset) is
                        // resumable: the next failure after a restart stops again. Every other stop
                        // stays in force.
                        if stop.comparison == comparison
                            && stop.stop.basis != StopBasis::InfrastructureFailure
                        {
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
    attempt: usize,
) -> Result<(), ForgeError> {
    // A re-run of a slot after an infrastructure failure is a new attempt with its own record.
    let attempt_suffix = if attempt > 1 {
        format!(":attempt{attempt}")
    } else {
        String::new()
    };
    LedgerStream::open(root, sea_forge_authority::cep::LEDGER_ID, actor)?.commit_typed_once(
        ARM_RUN_KIND,
        format!(
            "cge-experiment-arm-run:{comparison}:{}:{}:{}{attempt_suffix}",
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
    observed: usize,
) -> Result<(), ForgeError> {
    // Keyed by how many runs were observed, so a resumable stop can recur later without a conflict.
    LedgerStream::open(root, sea_forge_authority::cep::LEDGER_ID, actor)?.commit_typed_once(
        ARM_STOP_KIND,
        format!("cge-experiment-arm-stop:{comparison}:{observed}"),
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
    /// Every task and repeat of every arm has an observation.
    pub complete: bool,
}

/// Run both controls on `task` through the executor. `None` when the executor has none or both record
/// what they must; otherwise the reason the measurement is invalid.
pub fn check_controls(executor: &mut dyn RunExecutor, task: &LegacyTask) -> Option<String> {
    for kind in [ControlKind::Pass, ControlKind::Fail] {
        let observation = executor.control(task, kind)?;
        if let Err(detail) = validate_control(kind, &observation) {
            return Some(format!("{} {detail}", task.task_id));
        }
    }
    None
}

/// The order in which `arms` run for one task and repeat. Two arms are canonicalized by name first
/// and then ordered by a coin that anyone can recompute, so CLI argument order never flips the coin
/// and a drift over time hits both arms alike.
pub fn pair_order<'a>(arms: &[&'a str], comparison: &str, task: &str, repeat: u32) -> Vec<&'a str> {
    let mut order = arms.to_vec();
    order.sort_unstable();
    let coin = Sha256::digest(format!("{comparison}\n{task}\n{repeat}").as_bytes())[0] & 1;
    if coin == 1 {
        order.reverse();
    }
    order
}

/// Run the arms: for each frozen task, repeat and arm (see [`pair_order`]) not already observed, admit
/// against the ceilings, execute, and commit the observation. Stops (a ceiling, unknown usage, a run that did not complete)
/// are committed and end the call; `max_runs` bounds this call only (a pilot).
#[allow(clippy::too_many_arguments)]
pub fn run_arm(
    root: &Path,
    actor: &str,
    comparison: &str,
    arms: &[&str],
    tasks: &[LegacyTask],
    repeats: u32,
    max_runs: Option<usize>,
    ledger: &mut ArmLedger,
    executor: &mut dyn RunExecutor,
) -> Result<ArmRunSummary, ForgeError> {
    let (mut executed, mut skipped) = (0usize, 0usize);
    let mut controls_checked = false;
    for task in tasks {
        for (repeat, arm) in (1..=repeats).flat_map(|repeat| {
            pair_order(arms, comparison, &task.task_id, repeat)
                .into_iter()
                .map(move |arm| (repeat, arm))
        }) {
            if ledger.has_run(arm, &task.task_id, repeat) {
                skipped += 1;
                continue;
            }
            // A slot is retried (a new attempt) until it ends in something other than an infrastructure
            // failure; repeated failures stop the experiment (INFRASTRUCTURE_FAILURE_LIMIT).
            loop {
                if max_runs.is_some_and(|max| executed >= max) {
                    return Ok(ArmRunSummary {
                        executed,
                        skipped,
                        stop: None,
                        complete: false,
                    });
                }
                if let Err(stop) = ledger.admit(arm) {
                    commit_stop(root, actor, comparison, &stop, ledger.observations().len())?;
                    executor.preserve_stop(&stop);
                    return Ok(ArmRunSummary {
                        executed,
                        skipped,
                        stop: Some(stop),
                        complete: false,
                    });
                }
                if !controls_checked {
                    controls_checked = true;
                    if let Some(detail) = check_controls(executor, task) {
                        let stop = ledger.invalidate(arm, detail);
                        commit_stop(root, actor, comparison, &stop, ledger.observations().len())?;
                        executor.preserve_stop(&stop);
                        return Ok(ArmRunSummary {
                            executed,
                            skipped,
                            stop: Some(stop),
                            complete: false,
                        });
                    }
                }
                let attempt = ledger.attempts(arm, &task.task_id, repeat) + 1;
                let mut observation = executor.execute(task, arm, repeat, attempt as u32);
                observation.arm = arm.into();
                observation.task = task.task_id.clone();
                observation.repeat = repeat;
                commit_run(root, actor, comparison, &observation, attempt)?;
                executed += 1;
                let retry = observation.status.is_infrastructure_failure();
                if let Some(stop) = ledger.record(observation) {
                    commit_stop(root, actor, comparison, &stop, ledger.observations().len())?;
                    executor.preserve_stop(&stop);
                    return Ok(ArmRunSummary {
                        executed,
                        skipped,
                        stop: Some(stop),
                        complete: false,
                    });
                }
                if !retry {
                    break;
                }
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
/// prints one JSON record and stores it with the oracle's log under `evidence`. Any failure to run it
/// or parse its record, or a record that is not attributed to the run asked for, is `agent_failed` with
/// unknown usage, never a pass and never zero tokens.
pub struct CommandExecutor {
    pub script: PathBuf,
    pub repo: PathBuf,
    pub scratch: PathBuf,
    /// Where each run's `run.json` and `oracle.log` are stored (`<evidence>/<run_id>/`).
    pub evidence: PathBuf,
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
    arm: String,
    task: String,
    repeat: u32,
    run_id: String,
    tokens: Option<u64>,
    overshoot_tokens: Option<u64>,
    seconds: f64,
    status: String,
    oracle_exit: Option<i32>,
    oracle_log_sha256: Option<String>,
    workspace_head: Option<String>,
    #[serde(default)]
    arm_commit: Option<String>,
}

impl CommandExecutor {
    fn failed(
        arm: &str,
        task: &LegacyTask,
        repeat: u32,
        status: RunStatus,
        arm_commit: Option<String>,
    ) -> RunObservation {
        RunObservation {
            arm: arm.into(),
            task: task.task_id.clone(),
            repeat,
            passed: false,
            tokens: None,
            overshoot_tokens: None,
            seconds_millis: 0,
            status,
            run_id: None,
            oracle_exit: None,
            oracle_log_sha256: None,
            workspace_head: None,
            arm_commit,
        }
    }

    /// Run the bridge once (an arm run, or a control when `control` is given) and turn its record into
    /// an observation. The record must be attributed to exactly the arm, task and repeat asked for.
    fn bridge(
        &self,
        task: &LegacyTask,
        arm: &str,
        repeat: u32,
        attempt: u32,
        control: Option<ControlKind>,
    ) -> RunObservation {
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
            "--evidence-dir".into(),
            self.evidence.display().to_string(),
            "--task-json".into(),
            row.to_string(),
            "--repeat".into(),
            repeat.to_string(),
            "--attempt".into(),
            attempt.to_string(),
            "--test-cmd".into(),
            self.test_command.clone(),
            "--max-seconds".into(),
            self.max_seconds.to_string(),
        ];
        let (expected_arm, expected_commit) = match control {
            Some(kind) => {
                args.extend(["--control".into(), kind.name().into()]);
                (format!("control-{}", kind.name()), None)
            }
            None => {
                let Some(commit) = self.arm_commits.get(arm) else {
                    return Self::failed(arm, task, repeat, RunStatus::AgentFailed, None);
                };
                args.extend([
                    "--arm".into(),
                    arm.into(),
                    "--arm-commit".into(),
                    commit.clone(),
                    "--model".into(),
                    self.model.clone(),
                    "--agent-cmd".into(),
                    self.agent_command.clone(),
                    "--max-tokens".into(),
                    self.max_tokens.to_string(),
                ]);
                (arm.to_string(), Some(commit.clone()))
            }
        };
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
            .and_then(|out| serde_json::from_slice::<BridgeRecord>(&out.stdout).ok())
            .filter(|r| {
                r.arm == expected_arm
                    && r.task == task.task_id
                    && r.repeat == repeat
                    && (expected_commit.is_none()
                        || r.arm_commit.is_none()
                        || r.arm_commit == expected_commit)
            });
        let Some(record) = record else {
            return Self::failed(
                &expected_arm,
                task,
                repeat,
                RunStatus::AgentFailed,
                expected_commit,
            );
        };
        let status = match record.status.as_str() {
            "ok" => RunStatus::Ok,
            "time_ceiling" => RunStatus::TimeCeiling,
            "token_ceiling" => RunStatus::TokenCeiling,
            "usage_unknown" => RunStatus::UsageUnknown,
            "oracle_error" => RunStatus::OracleError,
            "workspace_failed" => RunStatus::WorkspaceFailed,
            _ => RunStatus::AgentFailed,
        };
        RunObservation {
            arm: expected_arm,
            task: task.task_id.clone(),
            repeat,
            passed: record.passed
                && run_passed(
                    status == RunStatus::Ok,
                    record.oracle_exit,
                    record.tokens,
                    record.overshoot_tokens,
                    Some(self.max_tokens),
                ),
            tokens: record.tokens,
            overshoot_tokens: record.overshoot_tokens,
            seconds_millis: (record.seconds.max(0.0) * 1000.0) as u64,
            status,
            run_id: Some(record.run_id),
            oracle_exit: record.oracle_exit,
            oracle_log_sha256: record.oracle_log_sha256,
            workspace_head: record.workspace_head,
            arm_commit: record.arm_commit.or(expected_commit),
        }
    }
}

impl RunExecutor for CommandExecutor {
    fn execute(
        &mut self,
        task: &LegacyTask,
        arm: &str,
        repeat: u32,
        attempt: u32,
    ) -> RunObservation {
        self.bridge(task, arm, repeat, attempt, None)
    }

    fn control(&mut self, task: &LegacyTask, kind: ControlKind) -> Option<RunObservation> {
        Some(self.bridge(task, "", 1, 1, Some(kind)))
    }

    fn preserve_stop(&mut self, stop: &ArmStop) {
        // Best effort: the stop is already committed to the ledger; this keeps a copy beside the runs.
        let _ = std::fs::create_dir_all(&self.evidence).and_then(|()| {
            std::fs::write(
                self.evidence.join(format!("stop-{}.json", stop.arm)),
                serde_json::to_vec_pretty(stop).unwrap_or_default(),
            )
        });
    }
}

// ---- evidence verification -----------------------------------------------------------------------

/// One run found in an evidence directory, as re-derived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedRun {
    pub run_id: String,
    pub arm: String,
    pub task: String,
    pub repeat: u32,
    pub passed: bool,
    pub status: String,
    /// An infrastructure failure (agent_failed, oracle_error, workspace_failed): a missing result, never
    /// a task failure. It is in no pass/fail tally.
    pub excluded: bool,
}

/// What a verified evidence directory holds, with infrastructure failures counted apart.
pub fn tally(runs: &[VerifiedRun]) -> (usize, usize, usize) {
    let real = |r: &&VerifiedRun| !r.excluded && !r.arm.starts_with("control-");
    let passed = runs.iter().filter(real).filter(|r| r.passed).count();
    // A task failure is a run that completed (status ok) and whose oracle said fail.
    let failed = runs
        .iter()
        .filter(real)
        .filter(|r| {
            !r.passed && matches!(r.status.as_str(), "ok" | "time_ceiling" | "token_ceiling")
        })
        .count();
    let excluded = runs.iter().filter(|r| r.excluded).count();
    (passed, failed, excluded)
}

fn first_attempt() -> u32 {
    1
}

#[derive(Deserialize)]
struct StoredRun {
    #[serde(default = "first_attempt")]
    attempt: u32,
    run_id: String,
    arm: String,
    task: String,
    repeat: u32,
    arm_commit: String,
    task_commit: String,
    #[serde(default)]
    control: Option<String>,
    #[serde(rename = "pass")]
    passed: bool,
    #[serde(default)]
    tokens: Option<u64>,
    #[serde(default)]
    overshoot_tokens: Option<u64>,
    status: String,
    #[serde(default)]
    oracle_exit: Option<i32>,
    #[serde(default)]
    oracle_log: Option<String>,
    #[serde(default)]
    oracle_log_sha256: Option<String>,
}

/// The run id the bridge derives: `<arm>-<task>-r<repeat>-<first 12 of sha256 of the attribution>`.
pub fn derive_run_id(
    arm: &str,
    task: &str,
    repeat: u32,
    arm_commit: &str,
    task_commit: &str,
    attempt: u32,
) -> String {
    let digest =
        sha256_hex(format!("{arm}\n{task}\n{repeat}\n{arm_commit}\n{task_commit}").as_bytes());
    let suffix = if attempt > 1 {
        format!("-a{attempt}")
    } else {
        String::new()
    };
    format!("{arm}-{task}-r{repeat}-{}{suffix}", &digest[..12])
}

/// Recompute every run in an evidence directory from its stored oracle log and fail on any mismatch:
/// the run id must be the one derived from its attribution and name its directory; the stored log must
/// hash to the recorded digest and end with the recorded exit code; the recorded pass must equal what
/// that exit code and status give (a pass needs status `ok` and exit 0); a control must have recorded
/// its expected verdict. With `ledger`, every ledger observation must match a stored run by id, arm,
/// task, repeat, verdict and tokens. Returns the verified runs, or every problem found.
pub fn verify_evidence(
    dir: &Path,
    ledger: Option<&[RunObservation]>,
    per_run_tokens: Option<u64>,
) -> Result<Vec<VerifiedRun>, Vec<String>> {
    let mut problems = Vec::new();
    let mut runs = Vec::new();
    let mut stored: BTreeMap<String, (StoredRun, bool)> = BTreeMap::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => return Err(vec![format!("cannot read {}: {error}", dir.display())]),
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.join("run.json").is_file())
        .collect();
    dirs.sort();
    for run_dir in dirs {
        let name = run_dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let record = std::fs::read(run_dir.join("run.json"))
            .map_err(|e| e.to_string())
            .and_then(|bytes| {
                serde_json::from_slice::<StoredRun>(&bytes).map_err(|e| e.to_string())
            });
        let record = match record {
            Ok(record) => record,
            Err(error) => {
                problems.push(format!("{name}: unreadable run.json: {error}"));
                continue;
            }
        };
        let before = problems.len();
        let mut bad = |why: String| problems.push(format!("{name}: {why}"));
        if record.run_id != name {
            bad(format!(
                "run_id {} does not name its directory",
                record.run_id
            ));
        }
        let derived = derive_run_id(
            &record.arm,
            &record.task,
            record.repeat,
            &record.arm_commit,
            &record.task_commit,
            record.attempt,
        );
        if record.run_id != derived {
            bad(format!(
                "run_id {} is not derived from its arm, task, repeat and commits ({derived})",
                record.run_id
            ));
        }
        let derived_exit = match (&record.oracle_log, &record.oracle_log_sha256) {
            (Some(log), Some(recorded)) => match std::fs::read(dir.join(log)) {
                Err(error) => {
                    bad(format!("oracle log {log} unreadable: {error}"));
                    None
                }
                Ok(bytes) => {
                    if &sha256_hex(&bytes) != recorded {
                        bad(format!("oracle log {log} does not hash to {recorded}"));
                    }
                    let text = String::from_utf8_lossy(&bytes);
                    let exit = text
                        .lines()
                        .rev()
                        .find_map(|l| l.strip_prefix("ORACLE_EXIT="))
                        .map(str::to_string);
                    match exit.as_deref() {
                        Some("none") => None,
                        Some(code) => match code.parse::<i32>() {
                            Ok(code) => Some(code),
                            Err(_) => {
                                bad(format!("oracle log {log} has an unreadable ORACLE_EXIT"));
                                None
                            }
                        },
                        None => {
                            bad(format!("oracle log {log} carries no ORACLE_EXIT verdict"));
                            None
                        }
                    }
                }
            },
            (None, None) => None,
            _ => {
                bad("oracle_log and oracle_log_sha256 must both be present or both absent".into());
                None
            }
        };
        if record.oracle_exit != derived_exit {
            bad(format!(
                "recorded oracle_exit {:?} but the stored log says {:?}",
                record.oracle_exit, derived_exit
            ));
        }
        if record.status == "ok" && record.oracle_log.is_none() {
            bad("status ok but no oracle log was stored".into());
        }
        let derived_pass = run_passed(
            record.status == "ok",
            derived_exit,
            record.tokens,
            record.overshoot_tokens,
            per_run_tokens,
        );
        if record.passed != derived_pass {
            bad(format!(
                "recorded pass={} but status {} and oracle exit {:?} give pass={derived_pass}",
                record.passed, record.status, derived_exit
            ));
        }
        match record.control.as_deref() {
            Some("pass") if !derived_pass => bad("known-pass control did not record a pass".into()),
            Some("fail") if derived_pass || derived_exit.is_none() => {
                bad("known-fail control did not record a fail".into())
            }
            Some("pass" | "fail") | None => {}
            Some(other) => bad(format!("unknown control {other}")),
        }
        let ok = problems.len() == before;
        runs.push(VerifiedRun {
            run_id: record.run_id.clone(),
            arm: record.arm.clone(),
            task: record.task.clone(),
            repeat: record.repeat,
            passed: derived_pass,
            status: record.status.clone(),
            excluded: matches!(
                record.status.as_str(),
                "agent_failed" | "oracle_error" | "workspace_failed"
            ),
        });
        stored.insert(record.run_id.clone(), (record, ok));
    }
    if let Some(observations) = ledger {
        for o in observations {
            let label = format!("ledger {} {} repeat {}", o.arm, o.task, o.repeat);
            let Some(id) = &o.run_id else {
                problems.push(format!(
                    "{label}: no run_id, so it cannot be matched to evidence"
                ));
                continue;
            };
            match stored.get(id) {
                None => problems.push(format!("{label}: run {id} is not in the evidence")),
                Some((r, _)) => {
                    if (r.arm.as_str(), r.task.as_str(), r.repeat) != (&o.arm, &o.task, o.repeat) {
                        problems.push(format!(
                            "{label}: run {id} is attributed to {} {} repeat {}",
                            r.arm, r.task, r.repeat
                        ));
                    }
                    let derived_pass = run_passed(
                        r.status == "ok",
                        r.oracle_exit,
                        r.tokens,
                        r.overshoot_tokens,
                        per_run_tokens,
                    );
                    if o.passed != derived_pass {
                        problems.push(format!(
                            "{label}: ledger passed={} but the evidence gives {derived_pass}",
                            o.passed
                        ));
                    }
                    if o.oracle_log_sha256 != r.oracle_log_sha256 {
                        problems.push(format!(
                            "{label}: ledger oracle log hash differs from the stored run"
                        ));
                    }
                    if o.tokens != r.tokens {
                        problems.push(format!(
                            "{label}: ledger tokens {:?} differ from the stored {:?}",
                            o.tokens, r.tokens
                        ));
                    }
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(runs)
    } else {
        Err(problems)
    }
}

// ---- decision ---------------------------------------------------------------------------------

/// Per-task paired results from two arms' observations: how many of its `repeats` runs passed. A task an arm did not fully run is `None` (unresolved),
/// never a pass or a fail.
pub fn paired_inputs(
    tasks: &[LegacyTask],
    repeats: u32,
    observations: &[RunObservation],
    arm_a: &str,
    arm_b: &str,
) -> ComparisonInputs {
    paired_inputs_under(
        tasks,
        repeats,
        observations,
        arm_a,
        arm_b,
        &Ceilings {
            per_run_tokens: u64::MAX,
            per_run_seconds: u64::MAX,
            arm_tokens: u64::MAX,
            experiment_tokens: u64::MAX,
            cap_behaviour: CapBehaviour::Stop,
        },
    )
}

/// [`paired_inputs`] under the contract's ceilings. With `failed_run`, a cap-hit run is a real failed
/// repeat (never excluded, never a pass); with `stop` only `ok` runs count, as before.
pub fn paired_inputs_under(
    tasks: &[LegacyTask],
    repeats: u32,
    observations: &[RunObservation],
    arm_a: &str,
    arm_b: &str,
    ceilings: &Ceilings,
) -> ComparisonInputs {
    let failed_run = ceilings.cap_behaviour == CapBehaviour::FailedRun;
    let passes = |arm: &str, task: &str| -> Option<u32> {
        let runs: Vec<_> = observations
            .iter()
            .filter(|o| {
                o.arm == arm
                    && o.task == task
                    && (o.status == RunStatus::Ok
                        || (failed_run && cap_hit(o, ceilings.per_run_tokens)))
            })
            .collect();
        (runs.len() == repeats as usize).then(|| {
            // A cap hit is a failed repeat under `failed_run` whatever `passed` says, so the rule
            // does not rest on every caller storing `passed` through `run_passed`.
            runs.iter()
                .filter(|o| o.passed && !(failed_run && cap_hit(o, ceilings.per_run_tokens)))
                .count() as u32
        })
    };
    ComparisonInputs::Paired {
        pairs: tasks
            .iter()
            .map(|task| PairedResult {
                task_id: task.task_id.clone(),
                repeats,
                baseline_passes: passes(arm_a, &task.task_id),
                candidate_passes: passes(arm_b, &task.task_id),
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
    let inputs = paired_inputs_under(
        &contract.tasks,
        declaration.repeats,
        ledger.observations(),
        arm_a,
        arm_b,
        ledger.ceilings(),
    );
    let exclusions = match (&inputs, ledger.stop()) {
        (ComparisonInputs::Paired { pairs }, Some(stop)) => pairs
            .iter()
            .filter(|p| p.baseline_passes.is_none() || p.candidate_passes.is_none())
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
