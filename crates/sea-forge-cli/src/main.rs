#![forbid(unsafe_code)]

mod approvals;
mod commands;
mod pipeline;
mod plan_pipeline;

use clap::{Parser, Subcommand, ValueEnum};
use sea_forge_core::types::SettlementStatus;
use std::{path::PathBuf, process::ExitCode};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "sea-forge",
    version,
    about = "Governed capability-execution kernel"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Run {
        #[arg(long, required_unless_present = "plan", conflicts_with = "plan")]
        intent: Option<String>,
        #[arg(long, required_unless_present = "intent", conflicts_with = "intent")]
        plan: Option<PathBuf>,
        #[arg(long, default_value = "sea-forge-policy.yaml")]
        policy: PathBuf,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long, default_value_t = 60)]
        timeout: u64,
        #[arg(long, default_value = "operator_local")]
        entity: String,
        #[arg(long, default_value = "cli")]
        process: String,
    },
    Runs {
        #[arg(long)]
        unsettled: bool,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
    },
    #[command(hide = true)]
    Validate {
        file: PathBuf,
        /// Have DomainForge read the file whatever it looks like, and refuse the JSON stub.
        #[arg(long)]
        domainforge: bool,
    },
    /// Hidden self-hosted M5 stage acceptance gate: reads `file`, verifies its
    /// SHA-256 equals `sha256`, and exits 0/1. Config-free, like `validate`;
    /// exists so a spec-pipeline stage's `ExecuteCommand` can only ever
    /// re-invoke this exact binary (the workspace-wide trusted-argv0
    /// invariant), never an arbitrary external command.
    #[command(hide = true)]
    StageCheck { file: PathBuf, sha256: String },
    #[command(hide = true)]
    InternalTestSleep { seconds: u64 },
    #[command(hide = true)]
    InternalTestSweSeed {
        #[arg(long)]
        fail: bool,
        #[arg(long)]
        delay: Option<u64>,
        #[arg(long)]
        outage_file: Option<PathBuf>,
    },
    Recall {
        query: String,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long)]
        entity: Option<String>,
        #[arg(long)]
        process: Option<String>,
        #[arg(long)]
        result: Option<ResultArg>,
        /// When set, search memory/items.jsonl (MemoryItem) instead of
        /// capabilities.jsonl (SemanticEnvelope). §10.5 M4b upgrade.
        #[arg(long)]
        kind: Option<MemoryKindArg>,
        #[arg(long, default_value_t = 10)]
        limit: usize,
        #[arg(long)]
        policy: Option<PathBuf>,
        #[arg(long, default_value = "operator_local")]
        actor: String,
    },
    Inspect {
        run_id: String,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long)]
        policy: Option<PathBuf>,
        #[arg(long, default_value = "operator_local")]
        entity: String,
    },
    Migrate {
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long)]
        policy: Option<PathBuf>,
        #[arg(long)]
        key_dir: Option<PathBuf>,
        #[arg(long, default_value = "migration")]
        key_id: String,
    },
    /// Run a spec-to-code pipeline (M5, §10.7) as ordinary governed case
    /// episodes, then independently settle CALM/RDF ProjectionRecords from
    /// the same validated DomainForge model.
    Project {
        entry: PathBuf,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long, default_value = "sea-forge-policy.yaml")]
        policy: PathBuf,
        #[arg(long, default_value = "operator_local")]
        entity: String,
        #[arg(long, default_values_t = ["calm".to_string(), "rdf".to_string()])]
        projection: Vec<String>,
    },
    Case {
        #[command(subcommand)]
        action: CaseCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long)]
        policy: Option<PathBuf>,
        #[arg(long, default_value = "operator_local")]
        actor: String,
    },
    Task {
        #[command(subcommand)]
        action: TaskCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long)]
        policy: Option<PathBuf>,
        #[arg(long, default_value = "operator_local")]
        actor: String,
    },
    Ledger {
        #[command(subcommand)]
        action: LedgerAction,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
    },
    Approve {
        case_id: String,
        approval_id: String,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long)]
        policy: Option<PathBuf>,
        #[arg(long, default_value = "operator_local")]
        actor: String,
        #[arg(long)]
        note: Option<String>,
    },
    /// Resolve a settlement claim whose outcome is uncertain: its lease has lapsed and no declaration is recorded.
    /// Give exactly one of `--declared <declaration_ref>` (the attempt completes on that declaration) or
    /// `--not-declared <evidence>` (the attempt is released for a fenced retry).
    ResolveUncertain {
        case_id: String,
        approval_id: String,
        #[arg(long)]
        attempt: u32,
        #[arg(
            long,
            conflicts_with = "not_declared",
            required_unless_present = "not_declared"
        )]
        declared: Option<String>,
        #[arg(
            long,
            conflicts_with = "declared",
            required_unless_present = "declared"
        )]
        not_declared: Option<String>,
        /// With `--not-declared`: state that you verified by hand that the SWE_SEED command's process group is
        /// gone. Overrides only an unknown liveness check, never a group that is positively alive. Audited.
        #[arg(long, requires = "not_declared")]
        attest_command_gone: bool,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long)]
        policy: Option<PathBuf>,
        #[arg(long, default_value = "operator_local")]
        actor: String,
    },
    Reject {
        case_id: String,
        approval_id: String,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long)]
        policy: Option<PathBuf>,
        #[arg(long, default_value = "operator_local")]
        actor: String,
        #[arg(long)]
        note: Option<String>,
    },
    Resume {
        case_id: String,
        #[arg(long, default_value = "sea-forge-policy.yaml")]
        policy: PathBuf,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long, default_value_t = 60)]
        timeout: u64,
        #[arg(long, default_value = "operator_local")]
        entity: String,
        #[arg(long, default_value = "cli")]
        process: String,
    },
    Memory {
        #[command(subcommand)]
        action: MemoryCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
    },
    /// List or show EnvironmentSpecs (§7.6).
    Env {
        #[command(subcommand)]
        action: EnvCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
    },
    /// The cell's active policy: what approvals and unattended passes are decided by.
    Policy {
        #[command(subcommand)]
        action: PolicyCommand,
    },
    /// Export selected runs (and optionally templates) to a federation bundle.
    Export {
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long, default_value = "sea-forge-policy.yaml")]
        policy: PathBuf,
        #[arg(long, default_value = "operator_local")]
        actor: String,
        #[arg(long, num_args = 1.., required = true)]
        run_ids: Vec<String>,
        #[arg(long, num_args = 0..)]
        templates: Vec<String>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Import a federation bundle.
    Import {
        bundle: PathBuf,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long, default_value = "sea-forge-policy.yaml")]
        policy: PathBuf,
        #[arg(long, default_value = "operator_local")]
        actor: String,
    },
    /// Adopt an imported template (§10.6).
    Adopt {
        cell_id: String,
        reference: String,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long, default_value = "sea-forge-policy.yaml")]
        policy: PathBuf,
        #[arg(long, default_value = "operator_local")]
        actor: String,
    },
    Artifact {
        #[command(subcommand)]
        action: ArtifactCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long, default_value = "operator_local")]
        actor: String,
    },
    /// Genesis self-model (spec-adlc-thoth E11): validate, rebuild, show.
    SelfModel {
        #[command(subcommand)]
        action: SelfModelCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
    },
    /// Ask Thoth a typed question about the self-model (spec-adlc-thoth E13).
    Ask {
        /// Question kind (§7.4).
        kind: String,
        /// Subject (capability name, concept ref, etc.).
        subject: String,
        #[arg(long, default_value = "planning")]
        purpose: String,
        #[arg(long)]
        case: Option<String>,
        /// Scope the question is asked in: owner, global or client:<id>. The answer
        /// draws only on that scope plus global.
        #[arg(long)]
        scope: String,
        #[arg(long)]
        json: bool,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long, default_value = "operator_local")]
        actor: String,
    },
    /// Relay one settlement receipt request to an authenticated Linux service.
    ReceiptRelay {
        #[arg(long)]
        socket: PathBuf,
        #[arg(long)]
        server_uid: u32,
        /// Recover the receipt of an earlier, ambiguous call instead of settling: stdin is a
        /// `request_get_status` for this request id. Never settles.
        #[arg(long)]
        recover: Option<String>,
        /// The operation the recovered receipt must belong to. Required for a request id that is not of
        /// the form `settle:<operation>:<uuid>`; otherwise taken from that form.
        #[arg(long, requires = "recover")]
        operation: Option<String>,
    },
    /// Freeze and inspect improvement contracts in the protected contract directory.
    Contract {
        #[command(subcommand)]
        action: ContractCommand,
    },
    /// Open and settle improvement operations against a frozen contract.
    Improve {
        #[command(subcommand)]
        action: ImproveCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        /// Authority policy bundle (default: `<root>/authority/active-policy.json`).
        #[arg(long)]
        policy: Option<PathBuf>,
        /// The world the operation is pinned to, as `<name>=<path to a .sea file>`.
        #[arg(long)]
        world: String,
    },
    /// Run a frozen legacy contract (Loop 1, #166) as an experiment Task on the converged path.
    Experiment {
        #[command(subcommand)]
        action: ExperimentCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
        #[arg(long, default_value = "owner")]
        scope: String,
        /// Legacy contract id (read from the protected contracts root, verified against its manifest).
        #[arg(long)]
        contract: Option<String>,
        /// `aa` (baseline against baseline) or `candidate`.
        #[arg(long)]
        kind: Option<String>,
    },
    /// Read improvement settlements back: one card per operation, one digest per ISO week.
    Disposition {
        #[command(subcommand)]
        action: DispositionCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
    },
    /// Governed HTTP agent connectivity (M12).
    Agent {
        #[command(subcommand)]
        action: AgentCommand,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
    },
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)] // one parsed value per process
enum ExperimentCommand {
    /// Map the contract to a declaration and freeze it (idempotent; a substitution is refused).
    Freeze,
    /// Run the arms, two as adjacent pairs in a recomputable random order: each run is admitted against the frozen ceilings and committed; stops are recorded.
    RunArm {
        /// An arm to run; give both to compare them.
        #[arg(long, required = true)]
        arm: Vec<String>,
        /// `<arm>=<full commit>`; repeatable.
        #[arg(long = "arm-commit")]
        arm_commit: Vec<String>,
        #[arg(long)]
        repo: PathBuf,
        #[arg(long)]
        scratch: PathBuf,
        #[arg(long, default_value = "scripts/improvement/arm_run_once.py")]
        script: PathBuf,
        /// Agent command (the legacy one is `bash <abs>/claude-agent.sh`).
        #[arg(long)]
        agent_cmd: String,
        /// Oracle command (the legacy one is `bash <abs>/testcmd.sh`).
        #[arg(long)]
        test_cmd: String,
        /// Bound this call to N runs (a pilot).
        #[arg(long)]
        max_runs: Option<usize>,
        /// Run only this frozen task (a pilot or a qualification).
        #[arg(long)]
        task: Option<String>,
        /// Where run records and oracle logs are stored (default `<scratch>/evidence`).
        #[arg(long)]
        evidence_dir: Option<PathBuf>,
        /// Run only the known-pass and known-fail controls (no agent, no tokens) and report.
        #[arg(long)]
        controls_only: bool,
        /// Lower (never raise) the declared token ceilings, for a pilot.
        #[arg(long)]
        max_experiment_tokens: Option<u64>,
    },
    /// Recompute every stored run (oracle log hash, exit code, verdict, attribution) and fail on any
    /// mismatch. With `--contract` and `--kind`, also match the settlement ledger to the runs.
    VerifyEvidence {
        /// The evidence directory (`<dir>/<run_id>/{run.json,oracle.log}`).
        dir: PathBuf,
    },
    /// Feed the arm results to the frozen rule and commit the comparison settlement.
    Decide {
        #[arg(long)]
        arm_a: String,
        #[arg(long)]
        arm_b: String,
    },
}

#[derive(Subcommand)]
enum ImproveCommand {
    /// Open an operation whose claims are the contract's claims. Prints `operation=<id>`.
    Open {
        #[arg(long)]
        contract: String,
        #[arg(long, default_value = "owner")]
        scope: String,
        #[arg(long)]
        proposer: String,
        /// The paired runner's digest (`verifier_sha256` in its report), recorded at open.
        #[arg(long)]
        verifier_sha256: String,
        /// Operation id (default: generated).
        #[arg(long)]
        operation: Option<String>,
        /// The decision-class row this operation is (`tool_pruning`, `library_activate`, ...).
        #[arg(long, default_value = "improve.open")]
        operation_type: String,
        /// A class the proposer states (`contained`, `local`, `cross_cutting`, `irreversible`); it can only raise.
        #[arg(long)]
        stated_class: Option<String>,
        /// `<condition>=<settlement ledger entry>`: a settled claim of that name, in this scope (repeatable).
        #[arg(long = "condition-receipt")]
        condition_receipt: Vec<String>,
        /// A rollback: the operation this one reverts. Needs `--reverts-cause`.
        #[arg(long, requires = "reverts_cause")]
        reverts: Option<String>,
        /// Why the reverted operation is rolled back.
        #[arg(long, requires = "reverts", value_parser = ["regression", "rollback_check_failed", "owner_objection"])]
        reverts_cause: Option<String>,
        /// A `decision_class_hold_clear` operation: the operation type whose circuit-breaker hold it releases.
        #[arg(long)]
        clears_hold: Option<String>,
    },
    /// Submit a runner report as evidence and settle with a residue.
    Settle {
        #[arg(long)]
        operation: String,
        #[arg(long)]
        report: PathBuf,
        /// Must differ from the proposer named at open.
        #[arg(long)]
        evaluator: String,
        /// Default: the operation id.
        #[arg(long)]
        problem_key: Option<String>,
        #[arg(long, default_value = "not stated")]
        cause_hypothesis: String,
        /// The improvement-policy version.
        #[arg(long, default_value = "1")]
        generation: String,
        #[arg(long, default_value_t = 0.0)]
        owner_minutes: f64,
        /// Overrides the candidate arm's commit taken from the report.
        #[arg(long)]
        candidate_digest: Option<String>,
    },
}

#[derive(Subcommand)]
enum DispositionCommand {
    /// Print one page for an operation.
    Card { operation: String },
    /// Write the week's cards to `<out-dir>/<week>.md` (default `.agents/dispositions`).
    Digest {
        /// ISO week, `2026-W49`.
        #[arg(long)]
        week: String,
        #[arg(long, default_value = ".agents/dispositions")]
        out_dir: PathBuf,
    },
}

#[derive(Subcommand)]
enum ContractCommand {
    /// Check that sudo asks for a password and print the commands that create the
    /// `godspeed-contracts` account and directory. Runs nothing privileged.
    Init,
    /// Validate a draft contract and copy it, as `godspeed-contracts`, into the contract directory.
    /// Prints `contract:<sha256>`. Clears the sudo credential cache before and after.
    Freeze {
        draft: PathBuf,
        #[arg(long, default_value = "owner")]
        scope: String,
        #[arg(long)]
        id: Option<String>,
        /// The draft is the decision-class policy (one `decision-classes.md`), frozen into `<root>/policy/`.
        #[arg(long)]
        policy: bool,
    },
    /// Show a frozen contract with its digest and file owners.
    Show {
        id: String,
        #[arg(long, default_value = "owner")]
        scope: String,
        #[arg(long)]
        json: bool,
    },
    /// Recompute the digest and check that the contract account owns every file.
    Verify {
        id: String,
        #[arg(long, default_value = "owner")]
        scope: String,
    },
}

#[derive(Subcommand)]
enum LedgerAction {
    /// Read-only. Exits 1 on failure; crash residue is reported with the `ledger repair` hint.
    Verify { ledger_id: String },
    /// Offline crash recovery: quarantine a torn final record and rebuild the derived MMR cache from
    /// verified entries, then verify. Refuses (writes nothing) when the ledger is damaged beyond an
    /// interrupted append. Stop the server first.
    Repair { ledger_id: String },
    Prove {
        ledger_id: String,
        entry_ulid: String,
    },
    /// Reproduce the persisted dispatch/settlement order for a case
    /// (spec §17.2 T13.2). Reads `case-events.jsonl` only; never re-executes.
    Replay {
        #[arg(long)]
        case: String,
    },
    /// Read-only. List past settlements that were accepted although no criterion was
    /// evaluated (basis only `authority_allow`, `write_only` or `legacy_unattributed_criteria`).
    /// Flags history; never rewrites a record.
    AuditNoCriterion {
        /// Emit a JSON array instead of text lines.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum CaseCommand {
    Reopen {
        case_id: String,
    },
    AddTask {
        case_id: String,
        #[arg(long)]
        item: PathBuf,
    },
    ManagerIterate {
        case_id: String,
        #[arg(long, default_value_t = 8)]
        max_iterations: u32,
        /// Endpoint the manager loop proposes discretionary agent_task items
        /// against. Required — the manager never invents or auto-routes
        /// among endpoints (audit remediation Task 17).
        #[arg(long)]
        endpoint: String,
    },
}

#[derive(Subcommand)]
enum TaskCommand {
    Complete {
        case_id: String,
        item_id: String,
        #[arg(long)]
        note: Option<String>,
    },
}

#[derive(Subcommand)]
enum ArtifactCommand {
    Register {
        input: PathBuf,
    },
    Synthesize {
        input: PathBuf,
    },
    Productize {
        input: PathBuf,
    },
    Capitalize {
        input: PathBuf,
    },
    Demote {
        input: PathBuf,
    },
    Verify {
        #[arg(long)]
        artifact_id: Option<String>,
    },
    Attest {
        artifact_id: String,
        #[arg(long, default_value = "ifl")]
        ledger: String,
        #[arg(long, default_value = "forbidden")]
        degraded_mode: String,
        #[arg(long, default_value = "operator")]
        requester_role: String,
        #[arg(long, default_value = "R-SO")]
        approver_role: String,
        #[arg(long = "degraded-control")]
        degraded_controls: Vec<String>,
    },
}

#[derive(Subcommand)]
enum MemoryCommand {
    /// Rebuild the memory FTS index from items.jsonl (§10.5).
    Rebuild,
}

#[derive(Subcommand)]
enum SelfModelCommand {
    /// Verify bundled models + current snapshot + projections.
    Validate,
    /// Build a new self-model snapshot (init-or-upgrade, then rebuild).
    Rebuild {
        #[arg(long)]
        probe: bool,
        #[arg(long, default_value = "operator_local")]
        actor: String,
    },
    /// Show the newest snapshot (composed-view summary, or full JSON).
    Show {
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum PolicyCommand {
    /// Check a policy bundle and make it the active policy, replacing the one the cell has.
    Install {
        bundle: PathBuf,
        #[arg(long, default_value = ".sea-forge")]
        root: PathBuf,
    },
}

#[derive(Subcommand)]
enum EnvCommand {
    /// List available EnvironmentSpecs.
    List,
    /// Show a specific EnvironmentSpec.
    Show { reference: String },
}

#[derive(Subcommand)]
enum AgentCommand {
    List,
    Probe {
        endpoint: String,
        prompt: String,
        #[arg(long)]
        model: Option<String>,
        #[arg(long, default_value = "sea-forge-policy.yaml")]
        policy: String,
        #[arg(long, default_value = "operator_local")]
        entity: String,
        #[arg(long, default_value = "cli")]
        process: String,
    },
    /// Delegate a task to an agent endpoint (M13).
    Delegate {
        endpoint: String,
        instruction: String,
        /// Stable run identity required to cancel this delegation while in flight.
        #[arg(long)]
        run_id: Option<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long, default_value_t = 1)]
        max_turns: u32,
        #[arg(long)]
        token_budget: Option<u64>,
        /// Literal the agent's final response must contain for acceptance.
        #[arg(long)]
        agent_output_must_contain: Option<String>,
        #[arg(long, default_value = "sea-forge-policy.yaml")]
        policy: String,
        #[arg(long, default_value = "operator_local")]
        entity: String,
        #[arg(long, default_value = "cli")]
        process: String,
    },
    /// Request cancellation of an active delegation.
    Cancel {
        run_id: String,
        #[arg(long, default_value = "sea-forge-policy.yaml")]
        policy: String,
        #[arg(long, default_value = "operator_local")]
        entity: String,
        #[arg(long, default_value = "cli")]
        process: String,
    },
}

#[derive(Clone, ValueEnum)]
enum MemoryKindArg {
    Fact,
    Decision,
    Outcome,
    Preference,
}

impl From<MemoryKindArg> for sea_forge_core::types::MemoryKind {
    fn from(v: MemoryKindArg) -> Self {
        match v {
            MemoryKindArg::Fact => Self::Fact,
            MemoryKindArg::Decision => Self::Decision,
            MemoryKindArg::Outcome => Self::Outcome,
            MemoryKindArg::Preference => Self::Preference,
        }
    }
}

#[derive(Clone, ValueEnum)]
enum ResultArg {
    Accepted,
    Rejected,
    Escalated,
}
impl From<ResultArg> for SettlementStatus {
    fn from(v: ResultArg) -> Self {
        match v {
            ResultArg::Accepted => Self::Accepted,
            ResultArg::Rejected => Self::Rejected,
            ResultArg::Escalated => Self::Escalated,
        }
    }
}

fn main() -> ExitCode {
    init_diagnostics();
    match dispatch(Cli::parse()) {
        Ok(code) => ExitCode::from(code),
        Err((code, error)) => {
            let run_id = error.run_id().unwrap_or("none");
            tracing::error!(event="command_failed",run_id=run_id,component="sea-forge-cli",error_class=error.class(),message=%error);
            ExitCode::from(code)
        }
    }
}
fn dispatch(cli: Cli) -> Result<u8, (u8, sea_forge_core::ForgeError)> {
    match cli.command {
        Command::Validate { file, domainforge } => {
            commands::validate::execute(&file, domainforge).map_err(|error| (1, error))
        }
        Command::StageCheck { file, sha256 } => {
            commands::validate::execute_stage_check(&file, &sha256).map_err(|error| (1, error))
        }
        Command::InternalTestSleep { seconds } => {
            std::thread::sleep(std::time::Duration::from_secs(seconds));
            Ok(0)
        }
        Command::InternalTestSweSeed {
            fail,
            delay,
            outage_file,
        } => {
            use std::io::Read;
            if let Some(seconds) = delay {
                std::thread::sleep(std::time::Duration::from_secs(seconds));
            }
            let mut request = Vec::new();
            std::io::stdin()
                .take(1_048_577)
                .read_to_end(&mut request)
                .map_err(|error| {
                    (
                        1,
                        sea_forge_core::ForgeError::io("read SWE_SEED request", error),
                    )
                })?;
            if request.len() > 1_048_576 {
                return Err((
                    1,
                    sea_forge_core::ForgeError::Input("SWE_SEED request exceeds 1 MiB cap".into()),
                ));
            }
            serde_json::from_slice::<sea_forge_core::types::SettlementDeclarationRequest>(&request)
                .map_err(|error| {
                    (
                        1,
                        sea_forge_core::ForgeError::Serialization(error.to_string()),
                    )
                })?;
            if fail || outage_file.is_some_and(|path| path.exists()) {
                return Ok(1);
            }
            println!(
                "{}",
                serde_json::to_string(&sea_forge_settlement::SweSeedResponse {
                    attestation_ref: "attestation:test-swe-seed".into(),
                    attribution_confidence: "1.000000".into(),
                    gaming_exposure: "0.000000".into(),
                    hidden_debt_blindness: "0.000000".into(),
                    feedback_delay_ms: 1,
                })
                .map_err(|error| (
                    1,
                    sea_forge_core::ForgeError::Serialization(error.to_string())
                ))?
            );
            Ok(0)
        }
        Command::Run {
            intent,
            plan,
            policy,
            root,
            timeout,
            entity,
            process,
        } => commands::run::execute(intent, plan, policy, root, timeout, entity, process).map_err(
            |e| {
                let code = if matches!(
                    e,
                    sea_forge_core::ForgeError::Input(_)
                        | sea_forge_core::ForgeError::UnknownIntent(_)
                        | sea_forge_core::ForgeError::Plan { .. }
                ) {
                    2
                } else {
                    1
                };
                (code, e)
            },
        ),
        Command::Recall {
            query,
            root,
            entity,
            process,
            result,
            kind,
            limit,
            policy,
            actor,
        } => commands::recall::execute(commands::recall::RecallOptions {
            root: &root,
            policy: policy.as_deref(),
            actor_id: &actor,
            query: &query,
            entity: entity.as_deref(),
            process: process.as_deref(),
            result: result.map(Into::into),
            kind: kind.map(Into::into),
            limit,
        })
        .map_err(|e| (1, e)),
        Command::Inspect {
            run_id,
            root,
            policy,
            entity,
        } => commands::inspect::execute(&root, policy.as_deref(), &entity, &run_id)
            .map_err(|e| (1, e)),
        Command::Migrate {
            root,
            policy,
            key_dir,
            key_id,
        } => commands::migrate::execute(commands::migrate::MigrateOptions {
            root: &root,
            policy: policy.as_deref(),
            key_dir: key_dir.as_deref(),
            key_id: &key_id,
        })
        .map_err(|e| (1, e)),
        Command::Project {
            entry,
            root,
            policy,
            entity,
            projection,
        } => {
            let projections = projection
                .iter()
                .map(|kind| {
                    serde_json::from_value(serde_json::Value::String(kind.clone())).map_err(|_| {
                        sea_forge_core::ForgeError::Input(format!(
                            "unknown projection kind: {kind}"
                        ))
                    })
                })
                .collect::<Result<Vec<sea_forge_core::types::ProjectionKind>, _>>()
                .map_err(|e| (2, e))?;
            commands::project::execute(commands::project::ProjectOptions {
                entry: &entry,
                root: &root,
                policy: &policy,
                entity: &entity,
                projections: &projections,
            })
            .map_err(|e| (1, e))
        }
        Command::Case {
            action,
            root,
            policy,
            actor,
        } => {
            let policy = commands::mediated::policy_path(&root, policy.as_deref());
            match action {
                CaseCommand::Reopen { case_id } => {
                    commands::case::reopen(&root, &policy, &actor, &case_id)
                }
                CaseCommand::AddTask { case_id, item } => {
                    commands::case::add_task(&root, &policy, &actor, &case_id, &item)
                }
                CaseCommand::ManagerIterate {
                    case_id,
                    max_iterations,
                    endpoint,
                } => commands::manager::iterate(commands::manager::ManagerIterateOptions {
                    root: &root,
                    policy: &policy,
                    actor: &actor,
                    case_id: &case_id,
                    max_iterations,
                    endpoint_ref: &endpoint,
                }),
            }
            .map_err(|error| (1, error))
        }
        Command::Task {
            action,
            root,
            policy,
            actor,
        } => {
            let policy = commands::mediated::policy_path(&root, policy.as_deref());
            match action {
                TaskCommand::Complete {
                    case_id,
                    item_id,
                    note,
                } => commands::task::complete(
                    &root,
                    &policy,
                    &actor,
                    &case_id,
                    &item_id,
                    note.as_deref(),
                ),
            }
            .map_err(|error| (1, error))
        }
        Command::Ledger { action, root } => {
            commands::ledger::execute(action, &root).map_err(|e| (1, e))
        }
        Command::Approve {
            case_id,
            approval_id,
            root,
            policy,
            actor,
            note,
        } => {
            let policy = commands::mediated::policy_path(&root, policy.as_deref());
            commands::approve::approve(commands::approve::ApproveOptions {
                root: &root,
                case_id: &case_id,
                approval_id: &approval_id,
                actor: &actor,
                note: note.as_deref(),
                policy: Some(&policy),
            })
            .map_err(|e| (1, e))
        }
        Command::ResolveUncertain {
            case_id,
            approval_id,
            attempt,
            declared,
            not_declared,
            attest_command_gone,
            root,
            policy,
            actor,
        } => {
            let policy = commands::mediated::policy_path(&root, policy.as_deref());
            let resolution = match (declared, not_declared) {
                (Some(declaration_ref), None) => {
                    commands::approve::UncertainResolutionArg::Declared(declaration_ref)
                }
                (None, Some(evidence)) if attest_command_gone => {
                    commands::approve::UncertainResolutionArg::NotDeclaredCommandGone(evidence)
                }
                (None, Some(evidence)) => {
                    commands::approve::UncertainResolutionArg::NotDeclared(evidence)
                }
                _ => {
                    return Err((
                        2,
                        sea_forge_core::errors::ForgeError::Input(
                            "give exactly one of --declared or --not-declared".into(),
                        ),
                    ))
                }
            };
            commands::approve::resolve_uncertain(commands::approve::UncertainOptions {
                root: &root,
                case_id: &case_id,
                approval_id: &approval_id,
                attempt,
                actor: &actor,
                resolution,
                policy: &policy,
            })
            .map_err(|e| (1, e))
        }
        Command::Reject {
            case_id,
            approval_id,
            root,
            policy,
            actor,
            note,
        } => {
            let policy = commands::mediated::policy_path(&root, policy.as_deref());
            commands::approve::reject(commands::approve::ApproveOptions {
                root: &root,
                case_id: &case_id,
                approval_id: &approval_id,
                actor: &actor,
                note: note.as_deref(),
                policy: Some(&policy),
            })
            .map_err(|e| (1, e))
        }
        Command::Resume {
            case_id,
            policy,
            root,
            timeout,
            entity,
            process,
        } => commands::resume::resume(commands::resume::ResumeOptions {
            root,
            case_id,
            policy,
            timeout_secs: timeout,
            entity,
            process,
        })
        .map(|outcome| {
            println!("case_id={}", outcome.case_id);
            println!("case_state={}", outcome.state);
            outcome.exit_code
        })
        .map_err(|e| (1, e)),
        Command::Runs { unsettled, root } => {
            commands::runs::list(&root, unsettled).map_err(|e| (1, e))
        }
        Command::Memory { action, root } => match action {
            MemoryCommand::Rebuild => commands::memory::rebuild(&root)
                .map(|_| 0)
                .map_err(|e| (1, e)),
        },
        Command::Env { action, root } => match action {
            EnvCommand::List => commands::env::list(&root).map_err(|e| (1, e)),
            EnvCommand::Show { reference } => {
                commands::env::show(&root, &reference).map_err(|e| (1, e))
            }
        },
        Command::Policy {
            action: PolicyCommand::Install { bundle, root },
        } => commands::policy::install(&root, &bundle).map_err(|e| (1, e)),
        Command::Export {
            root,
            policy,
            actor,
            run_ids,
            templates,
            out,
        } => commands::federation::export(commands::federation::ExportOptions {
            root: &root,
            policy: Some(&policy),
            actor: &actor,
            run_ids: &run_ids,
            templates: &templates,
            out: &out,
        })
        .map_err(|e| (1, e)),
        Command::Import {
            bundle,
            root,
            policy,
            actor,
        } => commands::federation::import(commands::federation::ImportOptions {
            root: &root,
            policy: Some(&policy),
            actor: &actor,
            bundle: &bundle,
        })
        .map_err(|e| (1, e)),
        Command::Adopt {
            cell_id,
            reference,
            root,
            policy,
            actor,
        } => commands::federation::adopt(commands::federation::AdoptOptions {
            root: &root,
            policy: Some(&policy),
            actor: &actor,
            cell_id: &cell_id,
            reference: &reference,
        })
        .map_err(|e| (1, e)),
        Command::Artifact {
            action,
            root,
            actor,
        } => match action {
            ArtifactCommand::Register { input } => {
                commands::artifact::register_command(&root, &actor, &input)
            }
            ArtifactCommand::Synthesize { input } => commands::artifact::transition_command(
                &root,
                &actor,
                sea_forge_artifact_ip::TransitionKind::Synthesize,
                &input,
            ),
            ArtifactCommand::Productize { input } => commands::artifact::transition_command(
                &root,
                &actor,
                sea_forge_artifact_ip::TransitionKind::Productize,
                &input,
            ),
            ArtifactCommand::Capitalize { input } => commands::artifact::transition_command(
                &root,
                &actor,
                sea_forge_artifact_ip::TransitionKind::Capitalize,
                &input,
            ),
            ArtifactCommand::Demote { input } => commands::artifact::transition_command(
                &root,
                &actor,
                sea_forge_artifact_ip::TransitionKind::Demote,
                &input,
            ),
            ArtifactCommand::Verify { artifact_id } => {
                commands::artifact::verify_command(&root, artifact_id.as_deref())
            }
            ArtifactCommand::Attest {
                artifact_id,
                ledger,
                degraded_mode,
                requester_role,
                approver_role,
                degraded_controls,
            } => commands::artifact::attest_command(commands::artifact::AttestOptions {
                root: &root,
                actor: &actor,
                artifact_id: &artifact_id,
                ledger: &ledger,
                degraded_mode: &degraded_mode,
                requester_role: &requester_role,
                approver_role: &approver_role,
                degraded_controls,
            }),
        }
        .map_err(|e| (1, e)),
        Command::Contract { action } => {
            let root = sea_forge_core::contract::contracts_root();
            let mut out = std::io::stdout();
            match action {
                ContractCommand::Init => {
                    commands::contract::init(&commands::contract::RealHost, &root, &mut out)
                }
                ContractCommand::Freeze {
                    draft,
                    scope,
                    id,
                    policy: true,
                } => {
                    if id.is_some() || scope != "owner" {
                        Err(sea_forge_core::errors::ForgeError::Input(
                            "--policy takes no --scope or --id".into(),
                        ))
                    } else {
                        commands::contract::freeze_policy(
                            &commands::contract::RealHost,
                            &root,
                            &draft,
                        )
                        .map(|reference| println!("{reference}"))
                    }
                }
                ContractCommand::Freeze {
                    draft, scope, id, ..
                } => commands::contract::freeze(
                    &commands::contract::RealHost,
                    &root,
                    &draft,
                    &scope,
                    id.as_deref(),
                )
                .map(|reference| println!("{reference}")),
                ContractCommand::Show { id, scope, json } => {
                    commands::contract::show(&root, &id, &scope, json, &mut out)
                }
                ContractCommand::Verify { id, scope } => commands::contract::contract_account_uid()
                    .and_then(|uid| commands::contract::verify(&root, &id, &scope, Some(uid)))
                    .map(|reference| println!("{reference}: verified")),
            }
            .map(|()| 0)
            .map_err(|e| (1, e))
        }
        Command::Improve {
            action,
            root,
            policy,
            world,
        } => {
            let policy = commands::mediated::policy_path(&root, policy.as_deref());
            let cell = commands::improve::CellOptions {
                root: &root,
                policy: &policy,
                world: &world,
            };
            match action {
                ImproveCommand::Open {
                    contract,
                    scope,
                    proposer,
                    verifier_sha256,
                    operation,
                    operation_type,
                    stated_class,
                    condition_receipt,
                    reverts,
                    reverts_cause,
                    clears_hold,
                } => commands::improve::open(
                    &cell,
                    &commands::improve::OpenOptions {
                        contract: &contract,
                        scope: &scope,
                        proposer: &proposer,
                        verifier_sha256: &verifier_sha256,
                        operation: operation.as_deref(),
                        operation_type: &operation_type,
                        stated_class: stated_class.as_deref(),
                        condition_receipts: &condition_receipt,
                        reverts: reverts.as_deref().zip(reverts_cause.as_deref()),
                        clears_hold: clears_hold.as_deref(),
                    },
                ),
                ImproveCommand::Settle {
                    operation,
                    report,
                    evaluator,
                    problem_key,
                    cause_hypothesis,
                    generation,
                    owner_minutes,
                    candidate_digest,
                } => commands::improve::settle(
                    &cell,
                    &commands::improve::SettleOptions {
                        operation: &operation,
                        report: &report,
                        evaluator: &evaluator,
                        problem_key: problem_key.as_deref(),
                        cause_hypothesis: &cause_hypothesis,
                        generation: &generation,
                        owner_minutes,
                        candidate_digest: candidate_digest.as_deref(),
                    },
                ),
            }
            .map_err(|e| (1, e))
        }
        Command::Experiment {
            action,
            root,
            scope,
            contract,
            kind,
        } => {
            let need = |value: &Option<String>, name: &str| {
                value.clone().ok_or_else(|| {
                    (
                        1,
                        sea_forge_core::ForgeError::Input(format!("--{name} is required")),
                    )
                })
            };
            match action {
                ExperimentCommand::VerifyEvidence { dir } => {
                    let ledger_of = match (&contract, &kind) {
                        (Some(c), Some(k)) => Some((c.as_str(), scope.as_str(), k.as_str())),
                        (None, None) => None,
                        _ => {
                            return Err((
                                1,
                                sea_forge_core::ForgeError::Input(
                                    "--contract and --kind go together (ledger match)".into(),
                                ),
                            ))
                        }
                    };
                    commands::experiment::verify(&root, &dir, ledger_of).map_err(|e| (1, e))
                }
                ExperimentCommand::Freeze => {
                    let (contract, kind) = (need(&contract, "contract")?, need(&kind, "kind")?);
                    commands::experiment::freeze(&root, &contract, &scope, &kind)
                        .map(|()| 0)
                        .map_err(|e| (1, e))
                }
                ExperimentCommand::RunArm {
                    arm,
                    arm_commit,
                    repo,
                    scratch,
                    script,
                    agent_cmd,
                    test_cmd,
                    max_runs,
                    task,
                    evidence_dir,
                    controls_only,
                    max_experiment_tokens,
                } => {
                    let (contract, kind) = (need(&contract, "contract")?, need(&kind, "kind")?);
                    commands::experiment::run(
                        &root,
                        &commands::experiment::RunArmOptions {
                            id: &contract,
                            scope: &scope,
                            kind: &kind,
                            arms: &arm,
                            arm_commits: &arm_commit,
                            repo: &repo,
                            scratch: &scratch,
                            script: &script,
                            agent_cmd: &agent_cmd,
                            test_cmd: &test_cmd,
                            max_runs,
                            task: task.as_deref(),
                            evidence_dir: evidence_dir.as_deref(),
                            controls_only,
                            max_experiment_tokens,
                        },
                    )
                    .map_err(|e| (1, e))
                }
                ExperimentCommand::Decide { arm_a, arm_b } => {
                    let (contract, kind) = (need(&contract, "contract")?, need(&kind, "kind")?);
                    commands::experiment::decision(&root, &contract, &scope, &kind, &arm_a, &arm_b)
                        .map(|()| 0)
                        .map_err(|e| (1, e))
                }
            }
        }
        Command::Disposition { action, root } => match action {
            DispositionCommand::Card { operation } => {
                commands::disposition::card(&root, &operation).map(|()| 0)
            }
            DispositionCommand::Digest { week, out_dir } => {
                commands::disposition::digest(&root, &week, &out_dir)
                    .map(|path| println!("{}", path.display()))
                    .map(|()| 0)
            }
        }
        .map_err(|e| (1, e)),
        Command::SelfModel { action, root } => match action {
            SelfModelCommand::Validate => commands::self_model::validate(&root),
            SelfModelCommand::Rebuild { probe, actor } => {
                commands::self_model::rebuild(&root, probe, &actor)
            }
            SelfModelCommand::Show { json } => commands::self_model::show(&root, json),
        }
        .map_err(|e| (1, e)),
        Command::Ask {
            kind,
            subject,
            purpose,
            case,
            scope,
            json,
            root,
            actor,
        } => commands::ask::run(
            &commands::ask::Question {
                kind: &kind,
                scope: &scope,
                subject: &subject,
                purpose: &purpose,
                case_id: case.as_deref(),
            },
            json,
            &root,
            &actor,
        )
        .map_err(|e| (1, e)),
        Command::ReceiptRelay {
            socket,
            server_uid,
            recover,
            operation,
        } => commands::receipt_relay::run(
            &socket,
            server_uid,
            recover.as_deref(),
            operation.as_deref(),
        )
        .map(|_| 0)
        .map_err(|e| (1, e)),
        Command::Agent { action, root } => match action {
            AgentCommand::List => commands::agent::list(&root).map(|_| 0),
            AgentCommand::Probe {
                endpoint,
                prompt,
                model,
                policy,
                entity,
                process,
            } => commands::agent::probe(
                &root,
                &endpoint,
                &prompt,
                model.as_deref(),
                &policy,
                &entity,
                &process,
            ),
            AgentCommand::Delegate {
                endpoint,
                instruction,
                run_id,
                model,
                max_turns,
                token_budget,
                agent_output_must_contain,
                policy,
                entity,
                process,
            } => commands::agent::delegate(
                &root,
                &endpoint,
                &instruction,
                run_id.as_deref(),
                model.as_deref(),
                max_turns,
                token_budget,
                agent_output_must_contain.as_deref(),
                &policy,
                &entity,
                &process,
            ),
            AgentCommand::Cancel {
                run_id,
                policy,
                entity,
                process,
            } => commands::agent::cancel(&root, &run_id, &policy, &entity, &process),
        }
        .map_err(|e| (1, e)),
    }
}
fn init_diagnostics() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_target(false)
        .with_current_span(false)
        .with_span_list(false)
        .init();
}
