use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Intent {
    pub intent_id: String,
    pub summary: String,
    pub actor_id: String,
    pub process_id: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CaseState {
    Active,
    AwaitingApproval,
    Completed,
    Terminated,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub version: String,
    pub case_id: String,
    pub intent: Intent,
    pub state: CaseState,
    pub plan_ref: String,
    pub run_ids: Vec<String>,
    #[serde(default)]
    pub stages: Vec<String>,
    pub close_reason: Option<String>,
    pub created_at: String,
    pub closed_at: Option<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CasePlan {
    pub version: String,
    pub plan_id: String,
    pub case_id: String,
    pub run_id: String,
    pub intent_id: String,
    pub items: Vec<PlanItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_contract_ref: Option<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    #[default]
    SandboxedTask,
    HumanTask,
    Milestone,
    Stage,
    TimerListener,
    UserEventListener,
    AgentTask,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct ItemMarkers {
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub repetition: bool,
    #[serde(default)]
    pub manual_activation: bool,
    /// The step is a review of another step's work. Omitted from the wire
    /// (and from the plan's canonical hash) when false, so plans written before
    /// this marker existed keep their hash.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub review: bool,
}

/// What kind of outside record an [`ExternalRef`] names.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExternalRefKind {
    GithubIssue,
    Ticket,
}

/// A link from a plan item to a record held outside the case keeper (for
/// example a GitHub issue). Carried verbatim; the case keeper never follows it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ExternalRef {
    pub kind: ExternalRefKind,
    pub id: String,
    pub url: String,
}

/// How an item's `entry_criteria` list combines (§7.5 E16a). `Any` (default)
/// preserves the original OR-of-sentries behavior; `All` requires every
/// listed sentry satisfied — used for concurrent-branch success rollups.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EntryCriteriaMode {
    #[default]
    Any,
    All,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SentryTrigger {
    pub source: String,
    pub event: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SentryPredicate {
    ArtifactExists { path: String },
    SettlementStatus { status: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Sentry {
    pub on: SentryTrigger,
    #[serde(rename = "if", default, skip_serializing_if = "Option::is_none")]
    pub if_predicate: Option<SentryPredicate>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlanItem {
    pub plan_item_id: String,
    pub name: String,
    #[serde(default)]
    pub operations: Vec<Operation>,
    #[serde(default)]
    pub entry_criteria: Vec<Sentry>,
    #[serde(default)]
    pub entry_criteria_mode: EntryCriteriaMode,
    #[serde(default)]
    pub exit_criteria: Vec<Sentry>,
    pub settlement_criteria: SettlementCriteria,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement_criteria_ref: Option<String>,
    #[serde(default)]
    pub item_kind: ItemKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_stage: Option<String>,
    #[serde(default)]
    pub markers: ItemMarkers,
    #[serde(default = "default_max_instances")]
    pub max_instances: u32,
    #[serde(default)]
    pub depends_on: Vec<String>,
    /// Optional environment reference `name@version` (§7.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// Immutable proposer identity when a discretionary item was proposed
    /// by the Thoth manager loop rather than a human (§7.6, §10.3). Part of
    /// the plan's canonical hash — cannot be relabeled after the fact.
    /// Enables SoD: the proposer cannot resolve approvals over its own item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposed_by: Option<String>,
    /// Optional link to an outside record. Omitted from the wire and from the
    /// plan's canonical hash when `None`, so existing plans are unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_ref: Option<ExternalRef>,
}

fn default_max_instances() -> u32 {
    1
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Operation {
    WriteFile {
        path: String,
        content_hint: String,
    },
    ExecuteCommand {
        argv: Vec<String>,
        cwd: String,
    },
    /// A command that runs inside an OpenShell sandbox defined by one
    /// DomainForge projection. It never runs on the host.
    ExecuteSandboxCommand {
        argv: Vec<String>,
        cwd: String,
        cell_id: String,
        model_hash: String,
        policy_digest: String,
        image: String,
    },
    AgentProbe {
        endpoint_ref: String,
        model: String,
        prompt_sha256: String,
    },
    AgentTask {
        endpoint_ref: String,
        instruction: String,
        max_turns: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        token_budget: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        response_schema: Option<serde_json::Value>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        transcript_retention: Option<String>,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuthorityAction {
    WriteFile {
        path: String,
        content_hint: String,
    },
    ExecuteCommand {
        argv: Vec<String>,
        cwd: String,
    },
    /// A command that runs inside an OpenShell sandbox defined by one
    /// DomainForge projection. It never runs on the host.
    ExecuteSandboxCommand {
        argv: Vec<String>,
        cwd: String,
        cell_id: String,
        model_hash: String,
        policy_digest: String,
        image: String,
    },
    ExternalApi {
        host: String,
    },
    AgentProbe {
        endpoint_ref: String,
        descriptor_config_sha256: String,
        provider_kind: String,
        scheme: String,
        host: String,
        port: u16,
        path: String,
        model: String,
        max_request_bytes: u64,
        max_response_bytes: u64,
        timeout_secs: u64,
        credential_ref: Option<String>,
        prompt_sha256: String,
    },
    AgentTask {
        endpoint_ref: String,
        descriptor_config_sha256: String,
        provider_kind: String,
        scheme: String,
        host: String,
        port: u16,
        path: String,
        model: String,
        max_request_bytes: u64,
        max_response_bytes: u64,
        timeout_secs: u64,
        credential_ref: Option<String>,
        instruction_sha256: String,
        max_turns: u32,
        token_budget: Option<u64>,
    },
    GitCommit {
        paths: Vec<String>,
    },
    GithubPr {
        has_required_evidence: bool,
    },
    /// The authority to move an authoritative Git reference to one exact
    /// proposed changeset. Always escalates; grantable only after approval.
    PromoteChangeset {
        /// Canonical absolute path of the authoritative repository.
        repository: String,
        /// Full reference, e.g. `refs/heads/main`.
        reference: String,
        /// Commit the reference must still point at.
        expected_base: String,
        /// Proposal commit to promote.
        proposed_commit: String,
        /// Tree of the proposal commit.
        proposed_tree: String,
        /// sea-forge-changeset digest, `sha256:<64 hex>`.
        changeset_digest: String,
        /// Sorted changed paths.
        paths: Vec<String>,
    },
    Reserved {
        resource_type: String,
        resource_id: String,
        parameters: Value,
    },
    Unclassified {
        raw_kind: String,
        parameters: Value,
    },
}

impl From<&Operation> for AuthorityAction {
    fn from(operation: &Operation) -> Self {
        match operation {
            Operation::WriteFile { path, content_hint } => Self::WriteFile {
                path: path.clone(),
                content_hint: content_hint.clone(),
            },
            Operation::ExecuteCommand { argv, cwd } => Self::ExecuteCommand {
                argv: argv.clone(),
                cwd: cwd.clone(),
            },
            Operation::ExecuteSandboxCommand {
                argv,
                cwd,
                cell_id,
                model_hash,
                policy_digest,
                image,
            } => Self::ExecuteSandboxCommand {
                argv: argv.clone(),
                cwd: cwd.clone(),
                cell_id: cell_id.clone(),
                model_hash: model_hash.clone(),
                policy_digest: policy_digest.clone(),
                image: image.clone(),
            },
            Operation::AgentProbe {
                endpoint_ref,
                model,
                prompt_sha256,
            } => Self::AgentProbe {
                endpoint_ref: endpoint_ref.clone(),
                descriptor_config_sha256: String::new(),
                provider_kind: String::new(),
                scheme: String::new(),
                host: String::new(),
                port: 0,
                path: String::new(),
                model: model.clone(),
                max_request_bytes: 0,
                max_response_bytes: 0,
                timeout_secs: 0,
                credential_ref: None,
                prompt_sha256: prompt_sha256.clone(),
            },
            Operation::AgentTask {
                endpoint_ref,
                instruction,
                max_turns,
                token_budget,
                ..
            } => Self::AgentTask {
                endpoint_ref: endpoint_ref.clone(),
                descriptor_config_sha256: String::new(),
                provider_kind: String::new(),
                scheme: String::new(),
                host: String::new(),
                port: 0,
                path: String::new(),
                model: String::new(),
                max_request_bytes: 0,
                max_response_bytes: 0,
                timeout_secs: 0,
                credential_ref: None,
                instruction_sha256: {
                    use sha2::Digest;
                    format!(
                        "sha256:{}",
                        hex::encode(sha2::Sha256::digest(instruction.as_bytes()))
                    )
                },
                max_turns: *max_turns,
                token_budget: *token_budget,
            },
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActorRole {
    Operator,
    Agent,
    Service,
    System,
    #[serde(rename = "R-DS")]
    DataSteward,
    #[serde(rename = "R-AG")]
    AgentGovernor,
    #[serde(rename = "R-LC")]
    LifecycleCustodian,
    #[serde(rename = "R-SO")]
    SecurityOfficer,
    #[serde(rename = "R-RM")]
    RiskManager,
    #[serde(rename = "R-DEV")]
    Developer,
    #[serde(rename = "R-AA")]
    AutomatedAgent,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    pub actor_id: String,
    pub role: ActorRole,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ActorType {
    Human,
    Agent,
    Service,
    System,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum BindingResolution {
    Exact,
    LocalDefault,
    Unresolved,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct IdentityBinding {
    #[serde(default)]
    pub identity_id: Option<String>,
    pub principal: String,
    #[serde(default)]
    pub roles: Vec<ActorRole>,
    pub actor_type: ActorType,
    pub binding_resolution: BindingResolution,
    pub identity_binding_source: String,
    #[serde(default)]
    pub source: Option<String>,
    pub sponsor: Option<String>,
    #[serde(default)]
    pub issued_at: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub identity_binding_hash: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AuthorityRequest {
    pub schema_version: String,
    pub action_id: String,
    pub correlation_id: String,
    pub timestamp_utc: String,
    pub actor: Value,
    pub action: Value,
    pub context: Value,
    pub evidence: Value,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Allow,
    Deny,
    Escalate,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NormalizedDisposition {
    Allow,
    Deny,
    Escalate,
    Boundary,
    Degraded,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Determinism {
    pub policy_bundle_hash: String,
    pub action_request_hash: String,
    pub identity_binding_hash: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AuditRecord {
    pub engine: String,
    pub disposition: String,
    pub subject: String,
    pub reason: String,
    pub evidence_refs: Vec<String>,
    pub recorded_at: String,
    #[serde(default)]
    pub decision_id: Option<String>,
    #[serde(default)]
    pub case_id: Option<String>,
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default)]
    pub policy_bundle_hash: Option<String>,
    #[serde(default)]
    pub action_request_hash: Option<String>,
    #[serde(default)]
    pub identity_binding_hash: Option<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct GovernanceVerdictRecord {
    pub engine: String,
    pub disposition: NormalizedDisposition,
    pub subject: String,
    pub reason: String,
    pub evidence_refs: Vec<String>,
    pub recorded_at: String,
    #[serde(default)]
    pub boundary_constraints: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub compensating_controls: Vec<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AuthorityDecision {
    pub version: String,
    pub decision_id: String,
    pub run_id: String,
    pub plan_item_id: String,
    pub action_id: String,
    pub correlation_id: String,
    pub operation: AuthorityAction,
    pub outcome: Verdict,
    pub verdict: Verdict,
    pub normalized_disposition: NormalizedDisposition,
    pub matched_rule: Option<String>,
    pub reason_codes: Vec<String>,
    pub reason: String,
    pub policy_refs: Vec<String>,
    pub required_next_steps: Vec<String>,
    pub identity_binding: IdentityBinding,
    pub determinism: Determinism,
    pub action_request: AuthorityRequest,
    pub audit_record: AuditRecord,
    pub decided_at: String,
    #[serde(default)]
    pub candidate_verdicts: Vec<GovernanceVerdictRecord>,
    #[serde(default)]
    pub winning_source: Option<String>,
    #[serde(default)]
    pub precedence_reason: Option<String>,
    #[serde(default)]
    pub sandbox_class_granted: Option<String>,
    #[serde(default)]
    pub approval_request_id: Option<String>,
    #[serde(default)]
    pub opaque_constraint_id: Option<String>,
    #[serde(default)]
    pub boundary_constraints: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub compensating_controls: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ExecutionRequest {
    pub plan_item_id: String,
    pub operation: Operation,
    pub timeout_secs: u64,
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub compensating_controls: Vec<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Completed,
    SpawnFailed,
    TimedOut,
    /// Ended because the authority it was started under no longer stood.
    Withdrawn,
    SandboxViolation,
    /// A jail violation *inferred* from child-controlled stderr rather than
    /// observed from the jail itself. The child may have failed for its own
    /// permission reasons (a remote 403, a user-facing message), so this
    /// status records a suspected — never a definite — violation (F-20).
    SuspectedSandboxViolation,
}
/// The lifecycle containment that held for a run's process tree, claimed by
/// the sandbox backend that executed it (F08). Every claim names the
/// strongest mechanism actually active and what was verified about it; a
/// backend never reports containment it did not provide or verify.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleContainment {
    /// Linux: the run lived in a cgroup-v2 leaf; `cgroup.kill` was verified
    /// to leave every descendant dead (`kill_verified: true`) or the
    /// verified kill failed and the run's `execute` returned the error
    /// instead of this result.
    CgroupLeaf {
        /// Whether the leaf's verified-empty teardown completed.
        kill_verified: bool,
    },
    /// Windows Local: the run lived in a kill-on-close Job Object whose
    /// membership was verified by an `IsProcessInJob` read-back at spawn;
    /// the timeout teardown polls the job empty before a result is produced.
    JobObject,
    /// POSIX process-group kill verified; no stronger mechanism was active
    /// (Local/trusted, or cgroup unavailable with a typed degrade already
    /// reported). The group teardown is the whole claim; this variant is
    /// never used where descendants could have left the group unobserved
    /// (see `LifecycleContainment::GroupTerminatedDescendantsUnverified`).
    ProcessGroup,
    /// macOS jail: the process-group kill is verified, but no mechanism that
    /// survives reparenting tracks the workload's descendants, so a
    /// double-fork+`setsid` daemon that reparents to launchd before any
    /// census sample is unobservable. What is known is that the group was
    /// terminated and that no CENSUSED descendant survived; completeness of
    /// the descendant set is NOT claimed. Census survivors are reported as
    /// `LifecycleContainment::SandboxCagePersists` instead.
    GroupTerminatedDescendantsUnverified,
    /// Isolated: the run was the init of its own PID namespace
    /// (`unshare --pid`). Membership is structural — the namespace is
    /// established before exec and inherited by every descendant, and kernel
    /// teardown is unconditional (the namespace, with every member, dies
    /// when its init exits or is killed). The parent does not read
    /// emptiness back, so no kill verification is claimed here.
    PidNamespace,
    /// The run's process tree lived inside an externally managed OpenShell
    /// sandbox: this process neither performs nor verifies per-run
    /// process-tree teardown — the gateway enforces the timeout inside the
    /// sandbox, and sandbox deletion at `destroy` is the lifecycle boundary.
    ExternalSandbox,
    /// macOS: group kill verified, but census-observed descendants survive
    /// as setsid escapees; the inherited App Sandbox cage remains their
    /// enforcement boundary (F08 documented residual).
    SandboxCagePersists {
        /// How many censused descendants survived the kill sweep.
        survivor_count: u32,
    },
    /// No process ran for this result (a spawn that never succeeded, or a
    /// write-only plan item): there is no process tree whose lifecycle could
    /// have been contained.
    NoProcess,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ExecutionResult {
    pub status: ExecutionStatus,
    pub exit_code: Option<i64>,
    pub stdout_path: String,
    pub stderr_path: String,
    pub started_at: String,
    pub finished_at: String,
    /// The lifecycle containment claimed for this run's process tree (F08).
    /// Set explicitly by every backend — never defaulted into silence.
    pub lifecycle_containment: LifecycleContainment,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TraceKind {
    CaseCreated,
    RunStarted,
    PlanCreated,
    AuthorityEvaluated,
    WorkspaceCreated,
    CommandStarted,
    CommandFinished,
    ArtifactCaptured,
    SettlementRecorded,
    RunHalted,
    RunFinished,
    CaseClosed,
    InternalError,
    MilestoneAchieved,
    PlanMutated,
    CaseFileItemAdded,
    ItemEnabled,
    ItemActivated,
    ItemCompleted,
    ItemFailed,
    ItemTerminated,
    HumanTaskCompleted,
    CaseReopened,
    CaseTerminated,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TraceEvent {
    pub version: String,
    pub event_id: String,
    pub run_id: String,
    pub plan_item_id: Option<String>,
    pub kind: TraceKind,
    pub actor_id: String,
    pub timestamp: String,
    pub payload: Value,
    /// Federation origin (spec-full §7.4). Absent = local legacy, valid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactType {
    SeaModel,
    GeneratedContract,
    EvidenceFile,
    Other,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactStage {
    Cognitive,
    Intellectual,
    Product,
    Capital,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    Draft,
    Reviewed,
    Approved,
    Capitalized,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ArtifactProducer {
    pub entity_id: String,
    pub process_id: String,
    pub run_id: String,
    pub plan_item_id: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ArtifactDescriptor {
    pub artifact_id: String,
    pub artifact_type: ArtifactType,
    pub stage: Option<ArtifactStage>,
    pub producer: ArtifactProducer,
    pub owner: String,
    pub license: String,
    pub review_status: ReviewStatus,
    pub source_refs: Vec<String>,
    pub content_sha256: String,
    pub pre_mint_identity: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    Artifact,
    AuthorityDecision,
    ExecutionResult,
    Recall,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EvidenceRecord {
    pub version: String,
    pub evidence_id: String,
    pub run_id: String,
    pub kind: EvidenceKind,
    pub uri: String,
    pub sha256: Option<String>,
    pub source_event_id: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, Value>,
    /// Federation origin (spec-full §7.4). Absent = local legacy, valid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct SettlementCriteria {
    #[serde(default)]
    pub require_exit_zero: bool,
    #[serde(default)]
    pub required_artifacts: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stdout_must_contain: Option<String>,
    /// Literal required in the final redacted agent response (M13).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_output_must_contain: Option<String>,
    #[serde(default)]
    pub require_approval: bool,
    /// `<env>.<name>` — combines AND with existing checks (§7.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evaluator: Option<String>,
    /// Workspace-relative JSONL path for batch settlement (§7.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub records: Option<String>,
    /// `<env>.<name>` applied per-record in batch mode (§7.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_record_evaluator: Option<String>,
    /// Pass ratio in `0.0..=1.0` for batch acceptance (§7.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_pass_ratio: Option<f64>,
}

impl SettlementCriteria {
    /// True when these criteria declare something a run can be judged
    /// against: exit-zero, a required artifact, a stdout or agent-output
    /// match, required approval, an evaluator, or a batch records file.
    ///
    /// This is the process-settlement criteria type. It is a different type
    /// from `sea_forge_authority::cep::SettlementCriteria` (supporting
    /// evidence and reliability thresholds), which this does not describe.
    /// Settlement, planner validation and the no-criterion audit all use this
    /// one definition of "has a criterion".
    pub fn declares_criterion(&self) -> bool {
        self.require_exit_zero
            || !self.required_artifacts.is_empty()
            || self.stdout_must_contain.is_some()
            || self.agent_output_must_contain.is_some()
            || self.require_approval
            || self.evaluator.is_some()
            || self.records.is_some()
    }
}

/// Origin reference for a job or settlement criterion.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct OriginRef {
    pub kind: OriginRefKind,
    pub reference: String,
    pub sha256: String,
    pub role: OriginRole,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_refs: Vec<String>,
    /// M10 (E12 §7.5): typed model reference required for `DesiredOutcome`
    /// kind; absent for all legacy kinds. Names the validated seed/client model
    /// that contains the desired-outcome concept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain_model_ref: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OriginRefKind {
    Intent,
    PlanTemplate,
    SpecPipelineStage,
    PolicyRequirement,
    Issue,
    ExternalRequirement,
    JobContract,
    ImplementationDefined,
    /// M10 (E12 §7.5): reference to a Desired Outcome Criterion entity in a
    /// validated seed/client model. Old readers fail cleanly on serde Err for
    /// this variant; they are structurally shielded because `desired_outcome`
    /// refs only appear in new ADLC/ODI template-derived criteria records.
    DesiredOutcome,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OriginRole {
    DesiredResult,
    Constraint,
    AcceptanceSource,
    DerivationInput,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CriteriaDerivation {
    pub method: DerivationMethod,
    pub actor_ref: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub producer_ref: Option<String>,
    pub rationale: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DerivationMethod {
    Manual,
    DeterministicPlanner,
    PlanTemplate,
    SpecPipeline,
    Imported,
    ImplementationDefined,
}

/// Dedicated job contract, used only when no existing canonical record expresses
/// the requirement with sufficient provenance.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct JobContract {
    pub version: String,
    pub job_contract_id: String,
    pub direction_kind: DirectionKind,
    pub statement: String,
    pub origin_refs: Vec<OriginRef>,
    pub declared_by: String,
    pub declared_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes_ref: Option<String>,
    pub job_contract_hash: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DirectionKind {
    Jtbd,
    Requirement,
    Goal,
    Problem,
    Constraint,
    ImplementationDefined,
}

/// Ledgered settlement-criteria record with attributable origin and derivation.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SettlementCriteriaRecord {
    pub version: String,
    pub criteria_id: String,
    pub criteria: SettlementCriteria,
    pub origin_refs: Vec<OriginRef>,
    pub derivation: CriteriaDerivation,
    pub declared_at: String,
    pub criteria_sha256: String,
    pub criteria_record_hash: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SettlementClaim {
    pub run_id: String,
    pub plan_item_id: String,
    pub criteria_ref: Option<String>,
    pub criteria: SettlementCriteria,
    pub execution: Option<ExecutionResult>,
    pub authority_verdicts: Vec<Verdict>,
    /// Evaluator scores keyed by `<env>.<name>`; recorded in the settlement
    /// basis as evidence (§10.6) — never standing.
    pub evaluator_scores: BTreeMap<String, f64>,
    /// Pre-computed batch evaluation result (if batch criteria set).
    pub batch: Option<BatchEvaluationResult>,
    /// True when the item's operations are all writes (no process ran). The
    /// settlement must then accept on the materialized artifacts and record a
    /// `write_only` basis, never fabricate a `Completed`/`exit 0` process
    /// result (F-10).
    pub write_only: bool,
}

/// Result of batch evaluation over a JSONL records file (§7.6).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BatchEvaluationResult {
    pub total: usize,
    pub passed: usize,
    pub pass_ratio: f64,
    pub min_pass_ratio: f64,
    pub failures: Vec<BatchFailure>,
}

/// A failing record in batch evaluation, written to quarantine (§7.6).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BatchFailure {
    pub record: Value,
    pub score: f64,
    pub evidence_ref: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SettlementStatus {
    Accepted,
    Rejected,
    Escalated,
}

/// Settlement basis values for agent delegation (spec-agent-orchestration §7/§10).
pub mod delegation_basis {
    pub const CANCELLED: &str = "cancelled";
    pub const TURN_CAP_EXCEEDED: &str = "turn_cap_exceeded";
    pub const AGENT_ENDPOINT_ERROR: &str = "agent_endpoint_error";
    pub const ACP_DISCONNECT: &str = "acp_disconnect";
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SettlementEvent {
    pub version: String,
    pub settlement_id: String,
    pub run_id: String,
    pub status: SettlementStatus,
    pub basis: Vec<String>,
    pub review_required: bool,
    pub settled_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_ref: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
}

// === M15: Thoth manager loop (E16b) ===

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ManagerJudgment {
    Satisfied,
    Progressing,
    Stalled,
    Blocked,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ManagerAction {
    /// No action taken this iteration (satisfied, or already progressing).
    Noop,
    ProposeItem,
    Escalate,
}

/// One auditable step of the Thoth manager loop (§7.6). Recorded to the
/// ledger whether or not a proposal is granted — a denied proposal is an
/// outcome, not an error.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ManagerIteration {
    pub version: String,
    pub case_id: String,
    pub iteration: u32,
    /// Case-file version consulted for this judgment.
    pub snapshot_case_version: String,
    /// Ledger head (append_ordinal of the last entry) consulted.
    pub snapshot_ledger_head: u64,
    /// Count of `settlement_recorded` case events observed at this
    /// iteration — compared against the prior iteration's count to detect
    /// "new settlement progress since the prior iteration" (§9.5).
    pub settlement_events_observed: u32,
    pub proposal_source_ref: String,
    pub proposal_source_sha256: String,
    pub judgment: ManagerJudgment,
    /// Refs (plan item IDs or `case:<id>`) that ground the judgment —
    /// never free-form narration. Must be non-empty and must resolve.
    pub rationale_claim_refs: Vec<String>,
    pub action: ManagerAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposed_item_ref: Option<String>,
    /// Set only when `action == ProposeItem`: whether authority granted it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted: Option<bool>,
    pub recorded_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ApprovalRequest {
    pub version: String,
    pub approval_id: String,
    pub run_id: String,
    pub case_id: String,
    pub decision_id: String,
    pub plan_item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_record_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_contract_ref: Option<String>,
    pub requested_at: String,
    pub expires_at: String,
    pub status: ApprovalStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

// === M4a: Settlement Declarations ===

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SettlementStrength {
    Local,
    Strong,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeclarationStatus {
    Accepted,
    Rejected,
    Escalated,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Declarer {
    pub actor_id: String,
    pub authority_ref: String,
    pub role: String,
    pub standing_basis: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct DeclarationIndependence {
    pub acting_entity_id: String,
    pub independent: bool,
    pub basis: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct DeclarationReliability {
    pub feedback_delay_ms: u64,
    pub attribution_confidence: String,
    pub gaming_exposure: String,
    pub hidden_debt_blindness: String,
    pub weight: String,
    pub basis: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SettlementDeclarationRequest {
    pub settlement_ref: String,
    pub run_id: String,
    pub case_id: String,
    pub plan_item_id: String,
    pub claim_manifest_sha256: String,
    pub criteria_ref: String,
    pub criteria_sha256: String,
    pub criteria_record_hash: String,
    pub criteria_declared_at: String,
    pub execution_started_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_contract_ref: Option<String>,
    pub origin_refs: Vec<OriginRef>,
    pub verifier_ref: String,
    pub verifier_sha256: String,
    pub acting_entity_id: String,
    pub requested_strength: SettlementStrength,
    pub declarer: Declarer,
    pub variation_tags: BTreeMap<String, String>,
    pub disruption_tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orchestration_burden: Option<String>,
    pub source_evidence_refs: Vec<String>,
    /// Immutable Thoth-claim authorship, when the underlying claim being
    /// settled was Thoth-authored (spec-adlc-thoth §7.3, §10.3). Checked
    /// against `declarer.actor_id` before acceptance (T13B).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authored_by: Option<String>,
    /// The settlement pending record this request was authorised under. Carried into the declaration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_ref: Option<String>,
    /// The `request_sha256` of that pending record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_request_sha256: Option<String>,
    /// The declared-content hash the approval was given for: `settlement_declaration_content_sha256` of this
    /// request with the authorisation fields cleared. The pending record's request hash must equal the binding of
    /// its ingress hash to this value, so a declaration is tied to the exact content that was approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_content_sha256: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SettlementDeclaration {
    pub version: String,
    pub declaration_id: String,
    pub settlement_ref: String,
    pub run_id: String,
    pub case_id: String,
    pub plan_item_id: String,
    pub claim_manifest_sha256: String,
    pub status: DeclarationStatus,
    pub strength: SettlementStrength,
    pub qualifies_for_capability: bool,
    pub criteria_ref: String,
    pub criteria_sha256: String,
    pub criteria_record_hash: String,
    pub criteria_declared_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_contract_ref: Option<String>,
    pub origin_refs: Vec<OriginRef>,
    pub verifier_ref: String,
    pub verifier_sha256: String,
    pub verification_evidence_refs: Vec<String>,
    pub declarer: Declarer,
    pub independence: DeclarationIndependence,
    pub reliability: DeclarationReliability,
    pub variation_tags: BTreeMap<String, String>,
    pub disruption_tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orchestration_burden: Option<String>,
    pub issued_at: String,
    pub source_evidence_refs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter_attestation_ref: Option<String>,
    /// Immutable Thoth-claim authorship, carried through from the request
    /// and included in `declaration_hash` (spec-adlc-thoth §7.3, §10.3,
    /// T11.7/T13B). Re-checked independently at capability-promotion time
    /// against `declarer.actor_id` — copied or replayed records that skip
    /// `declare()` still fail this re-check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authored_by: Option<String>,
    /// Authorisation provenance: the settlement pending record (`settlement_pending` in the authority ledger)
    /// this declaration was made under. Required for an external declaration; absent on local and legacy
    /// declarations. Included in `declaration_hash`, so it cannot be relabelled without changing the hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_ref: Option<String>,
    /// The `request_sha256` of the pending record named by `authorization_ref`. Binds the declaration to the
    /// exact request that was approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_request_sha256: Option<String>,
    /// The declared-content hash the approval was given for (see `SettlementDeclarationRequest`). Covered by
    /// `declaration_hash`, so it cannot be changed without changing the declaration's identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_content_sha256: Option<String>,
    pub declaration_hash: String,
}

impl SettlementDeclaration {
    /// True when an external authority made this declaration. Fail closed: naming an adapter attestation, a
    /// SWE_SEED verifier, or an authorisation reference makes a declaration external. The settlement writer
    /// and every reconciliation path use this one definition.
    pub fn is_external(&self) -> bool {
        // Strong is produced only by an external authority, so it fails closed as external.
        self.strength == SettlementStrength::Strong
            || self.adapter_attestation_ref.is_some()
            || self.verifier_ref.contains("swe_seed")
            || self.authorization_ref.is_some()
            || self.authorization_request_sha256.is_some()
    }
}

// === M4a: Capability Records ===

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    Attempted,
    Demonstrated,
    Proven,
    Metabolized,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct CapabilityCounts {
    #[serde(default)]
    pub accepted: u64,
    #[serde(default)]
    pub rejected: u64,
    #[serde(default)]
    pub escalated: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityQualifying {
    pub declaration_count: u64,
    pub total_weight: String,
    pub accepted_weight: String,
    pub regression_weight: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityVariation {
    pub required_dimensions: Vec<String>,
    pub covered_values: BTreeMap<String, Vec<String>>,
    pub coverage_ratio: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityRecovery {
    pub required_disruptions: Vec<String>,
    pub recovered_disruptions: Vec<String>,
    pub recovery_ratio: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityOrchestration {
    pub baseline_burden: Option<String>,
    pub current_burden: Option<String>,
    pub reduction: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityEvidenceSampleItem {
    pub run_id: String,
    pub settlement_status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaration_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityPromotionPolicy {
    pub version: String,
    pub name: String,
    pub capability_pattern: String,
    pub policy_sha256: String,
    pub min_declarations: u64,
    pub min_total_weight: String,
    pub min_reliability_weight: String,
    pub max_regression_weight: String,
    pub required_variation_dimensions: Vec<String>,
    pub min_distinct_values_per_dimension: u64,
    pub required_disruptions: Vec<String>,
    pub require_burden_reduction: bool,
    pub min_confidence: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityRecord {
    pub version: String,
    pub capability_name: String,
    pub first_seen: String,
    pub last_seen: String,
    pub counts: CapabilityCounts,
    pub status: CapabilityStatus,
    pub promotion_policy_ref: String,
    pub promotion_policy_sha256: String,
    pub qualifying: CapabilityQualifying,
    pub variation: CapabilityVariation,
    pub recovery: CapabilityRecovery,
    pub orchestration: CapabilityOrchestration,
    pub confidence: String,
    pub contraction_reasons: Vec<String>,
    pub evidence_sample: Vec<CapabilityEvidenceSampleItem>,
    /// The improvement recorded from settled varied comparisons (convergent governed execution #230),
    /// when an experiment campaign backs this capability. Absent for a declaration-only record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub improvement: Option<CapabilityImprovement>,
    pub rebuilt_at: String,
}

// === Capability improvement from settled varied comparisons (#230, Q30/Q37/Q40) ===

/// One contributing settlement, quoted so an operator can trace the improvement to it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityImprovementContribution {
    pub settlement_id: String,
    /// The affected comparison reference, rendered `owner:kind:identity@revision`.
    pub comparison: String,
    /// The declared independent unit this settlement belongs to.
    pub unit: String,
    /// The frozen rule that decided the settlement.
    pub rule: String,
    pub outcome: String,
}

/// One comparison excluded from the denominator, with its recorded reason under the frozen rules.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityImprovementExclusion {
    pub comparison: String,
    pub unit: String,
    pub outcome: String,
    /// The recorded exclusion reason, or `ineligible_without_recorded_reason` when none was recorded.
    pub reason: String,
}

/// The method the uncertainty uses. A binomial interval appears only for comparisons justified as
/// independent with a common rate; shared tasks or conditions are kept as whole groups; a sample that
/// cannot support an interval is reported as uninformative.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImprovementUncertaintyMethod {
    Binomial,
    WholeGroups,
    Uninformative,
}

/// The uncertainty reported beside the rate. It never adds a promotion gate.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityImprovementUncertainty {
    /// The declared independent sampling unit(s), named from the frozen protocol.
    pub unit: String,
    pub method: ImprovementUncertaintyMethod,
    /// The interval level (fixed point), e.g. `0.950000` for a binomial interval.
    pub level: String,
    pub estimate: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lower: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upper: Option<String>,
    /// The number of independent groups preserved in the calculation.
    pub groups: u64,
    /// The number of eligible comparisons in the sample.
    pub observations: u64,
    /// The limitation named when the sample cannot support an interval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limitation: Option<String>,
    /// Always false: uncertainty reporting never gates promotion.
    pub adds_promotion_gate: bool,
}

/// The capability improvement recorded by `sea-forge-capability` alone from settled experiment Tasks
/// under declared meaningful variation. It quotes its contributing settlements and the frozen rules,
/// publishes the numerator, denominator, outcome breakdown and uncertainty, and gates promotion on at
/// least three supporting settlements from separate independent units at a rate of at least 0.70.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityImprovement {
    pub version: String,
    /// The frozen floor: the least number of supporting independent units.
    pub min_supporting_units: u64,
    /// The frozen threshold: the least rate of supporting settlements (fixed point).
    pub min_rate: String,
    /// Eligible comparisons, counted once (the Q37 denominator).
    pub denominator: u64,
    /// Qualifying supportive settlements (the numerator).
    pub supporting: u64,
    pub rate: String,
    pub outcome_counts: BTreeMap<String, u64>,
    /// Every declared independent unit among the counted comparisons, sorted.
    pub independent_units: Vec<String>,
    /// The units that contributed at least one supporting settlement, each at most once.
    pub supporting_units: Vec<String>,
    /// The distinct frozen rules that decided the contributing settlements, sorted.
    pub rules: Vec<String>,
    /// The quoted contributing (supporting) settlements.
    pub contributing: Vec<CapabilityImprovementContribution>,
    /// The excluded comparisons with their recorded reasons.
    pub exclusions: Vec<CapabilityImprovementExclusion>,
    pub uncertainty: CapabilityImprovementUncertainty,
    /// Whether the improvement promotes under the frozen rules.
    pub promoted: bool,
    /// Why promotion was withheld; empty when promoted.
    pub reasons: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CapabilityDelta {
    pub attempted_capability: String,
    pub result: SettlementStatus,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Attribution {
    pub entity_id: String,
    pub process_id: String,
    pub session_id: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ArtifactRef {
    pub evidence_id: String,
    pub artifact_id: String,
    pub pre_mint_identity: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SemanticEnvelope {
    pub version: String,
    pub run_id: String,
    pub case_ref: String,
    pub intent: Intent,
    pub plan_ref: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_ref: Option<String>,
    pub authority_decisions: Vec<String>,
    pub evidence_refs: Vec<String>,
    pub settlement_ref: String,
    pub capability_delta: CapabilityDelta,
    pub attribution: Attribution,
    pub artifact_refs: Vec<ArtifactRef>,
    pub extension_refs: Vec<String>,
    pub projection_refs: Vec<ProjectionRef>,
    /// Federation origin (spec-full §7.4). Absent = local legacy, valid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MemoryKind {
    Fact,
    Decision,
    Outcome,
    Preference,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct MemoryItemProvenance {
    pub run_ids: Vec<String>,
    pub evidence_refs: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MemoryItem {
    pub version: String,
    pub memory_id: String,
    pub kind: MemoryKind,
    pub statement: String,
    pub attribution: Attribution,
    pub provenance: MemoryItemProvenance,
    pub dedup_key: String,
    pub created_at: String,
    pub last_confirmed_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionKind {
    ProjectionAdapter,
    RuntimeAdapter,
    SandboxBackend,
    EventSink,
    MemoryIndex,
    Evaluator,
    ArtifactAttestor,
    UiClient,
    NotificationAdapter,
    ImportExportAdapter,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ContractRef {
    pub schema: String,
    pub sha256: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ExtensionDescriptor {
    pub extension_id: String,
    pub kind: ExtensionKind,
    pub name: String,
    pub version: String,
    pub provider: String,
    pub capabilities: Vec<String>,
    pub authority_surface: String,
    pub input_contract: ContractRef,
    pub output_contract: ContractRef,
    pub deterministic: bool,
    pub installed_at: Option<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum ProjectionKind {
    Sea,
    Calm,
    Rdf,
    Sbvr,
    Shacl,
    Manifest,
    KgEvent,
    CapabilityRecord,
    MemoryIndex,
    CapitalRecord,
    ImplementationDefined,
    // M9 (E11) self-model projections. Appended so existing variants' Ord ranks
    // are unchanged. Persisted ONLY under the `self_model_projection` ledger
    // record_kind and `.sea-forge/self-model/`; old readers filter on
    // record_kind and never deserialize these variants. See
    // tests/projection_kind_boundary.rs for the isolation proof.
    Kg,
    SelfModelSnapshot,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProjectionStatus {
    /// Declared but never validated: recorded honestly as a projection that
    /// was produced, while no validator has run over its bytes (SUP-04 —
    /// `Declared` is the interaction model's vocabulary for "asserted, not
    /// demonstrated"). Promote to `Accepted` only when real validation runs.
    Declared,
    Accepted,
    Rejected,
    Quarantined,
    Degraded,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ProjectionRef {
    pub projection_id: String,
    pub projection_kind: ProjectionKind,
    pub source_refs: Vec<String>,
    pub adapter_ref: String,
    pub output_uri: String,
    pub output_sha256: String,
    pub status: ProjectionStatus,
    pub settlement_ref: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD_ITEM_JSON: &str = r#"{
        "plan_item_id": "a", "name": "A",
        "settlement_criteria": {"required_artifacts": [], "required_declarations": []},
        "markers": {"required": true, "repetition": false, "manual_activation": false}
    }"#;

    #[test]
    fn external_ref_absent_in_old_json_loads() {
        let item: PlanItem = serde_json::from_str(OLD_ITEM_JSON).unwrap();
        assert!(item.external_ref.is_none());
    }

    #[test]
    fn external_ref_none_is_not_serialized() {
        let item: PlanItem = serde_json::from_str(OLD_ITEM_JSON).unwrap();
        let value = serde_json::to_value(&item).unwrap();
        assert!(value.get("external_ref").is_none(), "{value}");
        let mut with_ref = item;
        with_ref.external_ref = Some(ExternalRef {
            kind: ExternalRefKind::GithubIssue,
            id: "o/r#1".into(),
            url: "https://github.com/o/r/issues/1".into(),
        });
        let value = serde_json::to_value(&with_ref).unwrap();
        assert_eq!(value["external_ref"]["kind"], "github_issue");
        let back: PlanItem = serde_json::from_value(value).unwrap();
        assert_eq!(back, with_ref);
    }

    #[test]
    fn plan_hash_unchanged_without_external_ref() {
        // The canonical bytes of an item that carries neither new field have
        // exactly the keys they had before the fields existed, so the plan's
        // canonical hash is unchanged.
        let item: PlanItem = serde_json::from_str(OLD_ITEM_JSON).unwrap();
        let value = serde_json::to_value(&item).unwrap();
        let mut expected = value.clone();
        expected.as_object_mut().unwrap().remove("external_ref");
        expected["markers"]
            .as_object_mut()
            .unwrap()
            .remove("review");
        assert_eq!(value, expected);
        assert_eq!(
            crate::canonical::canonical_bytes(&item).unwrap(),
            crate::canonical::canonical_json(&expected).unwrap()
        );
        let markers = value["markers"].as_object().unwrap();
        let mut keys: Vec<&str> = markers.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["manual_activation", "repetition", "required"]);
    }

    #[test]
    fn item_markers_review_defaults_false_in_old_json() {
        let item: PlanItem = serde_json::from_str(OLD_ITEM_JSON).unwrap();
        assert!(!item.markers.review);
        let reviewed: ItemMarkers = serde_json::from_str(r#"{"review": true}"#).unwrap();
        assert!(reviewed.review);
        assert_eq!(serde_json::to_value(&reviewed).unwrap()["review"], true);
    }
    #[test]
    fn operation_uses_tagged_snake_case_json() {
        let value = serde_json::to_value(Operation::WriteFile {
            path: "model.sea".into(),
            content_hint: "fixed".into(),
        })
        .unwrap();
        assert_eq!(value["kind"], "write_file");
    }

    #[test]
    fn agent_probe_operation_uses_additive_tag() {
        let value = serde_json::to_value(Operation::AgentProbe {
            endpoint_ref: "endpoint_local".into(),
            model: "test-model".into(),
            prompt_sha256: "sha256:prompt".into(),
        })
        .unwrap();
        assert_eq!(value["kind"], "agent_probe");
    }
    #[test]
    fn settlement_status_round_trips() {
        let value = serde_json::to_string(&SettlementStatus::Escalated).unwrap();
        assert_eq!(value, "\"escalated\"");
        assert_eq!(
            serde_json::from_str::<SettlementStatus>(&value).unwrap(),
            SettlementStatus::Escalated
        );
    }

    #[test]
    fn lifecycle_containment_uses_tagged_snake_case_json() {
        // The execution record's containment claim is externally tagged and
        // lowercase_snake, so a downstream reader can distinguish the
        // verified leaf kill from the documented cage residual.
        let value = serde_json::to_value(LifecycleContainment::CgroupLeaf {
            kill_verified: true,
        })
        .unwrap();
        assert_eq!(value["cgroup_leaf"]["kill_verified"], true);
        let value =
            serde_json::to_value(LifecycleContainment::SandboxCagePersists { survivor_count: 2 })
                .unwrap();
        assert_eq!(value["sandbox_cage_persists"]["survivor_count"], 2);
        let value = serde_json::to_value(LifecycleContainment::ProcessGroup).unwrap();
        assert_eq!(value, "process_group");
        let value =
            serde_json::to_value(LifecycleContainment::GroupTerminatedDescendantsUnverified)
                .unwrap();
        assert_eq!(value, "group_terminated_descendants_unverified");
        let result = ExecutionResult {
            status: ExecutionStatus::Completed,
            exit_code: Some(0),
            stdout_path: "artifacts/stdout.txt".into(),
            stderr_path: "artifacts/stderr.txt".into(),
            started_at: "s".into(),
            finished_at: "f".into(),
            lifecycle_containment: LifecycleContainment::CgroupLeaf {
                kill_verified: true,
            },
        };
        let value = serde_json::to_value(&result).unwrap();
        assert_eq!(
            value["lifecycle_containment"],
            serde_json::json!({ "cgroup_leaf": { "kill_verified": true } })
        );
        // Round-trips: the claim survives serialization unchanged.
        assert_eq!(
            serde_json::from_value::<ExecutionResult>(value).unwrap(),
            result
        );
    }
}

// ── M5: Spec-to-code pipeline + DomainForge projections (§7.8, §7.0b) ──

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PipelineRoute {
    SpecAuthoring,
    GeneratorAuthoring,
    Regeneration,
    LastMile,
    FullSpecToRuntime,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProofClassification {
    AuthorityOnly,
    GeneratedContract,
    FocusedSlice,
    LiveDevProof,
    ReleaseGateProof,
    EnterpriseShippable,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StageKind {
    Adr,
    Prd,
    Sds,
    Sea,
    Ast,
    Ir,
    Manifest,
    GeneratedContract,
    SemanticFixture,
    LastMileAdapter,
    RuntimeWiring,
    AcceptanceProof,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StageStatus {
    Pending,
    Accepted,
    Rejected,
    Quarantined,
    Skipped,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct StageFile {
    pub path: String,
    pub sha256: String,
    #[serde(default)]
    pub generated: bool,
    /// Predecessor-chain metadata (M5 Task 9, spec-audit-remediation ADR-003):
    /// the file's declared schema/kind identity, so a stage's declared input
    /// can be checked against the producing stage's declared output rather
    /// than trusted from array position alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_ref: Option<String>,
    /// The DomainModelRef identity (stable hash string) this file was
    /// produced under, when the stage's content depends on a validated
    /// domain model (present from the SEA stage onward).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain_model_ref: Option<String>,
    /// The pinned DomainForge version this file was produced/validated
    /// under, when applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domainforge_version: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SpecPipelineStage {
    pub stage_id: String,
    pub kind: StageKind,
    #[serde(default)]
    pub inputs: Vec<StageFile>,
    #[serde(default)]
    pub outputs: Vec<StageFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    pub status: StageStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quarantine_ref: Option<String>,
    #[serde(default)]
    pub settlement_basis: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SpecPipelineRun {
    pub version: String,
    pub pipeline_id: String,
    pub case_id: String,
    pub run_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain_model_ref: Option<crate::types::Value>,
    pub route: PipelineRoute,
    #[serde(default)]
    pub authority_refs: Vec<String>,
    #[serde(default)]
    pub evidence_refs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement_ref: Option<String>,
    pub stages: Vec<SpecPipelineStage>,
    pub proof_classification: ProofClassification,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProjectionRecord {
    pub projection_id: String,
    pub projection_kind: ProjectionKind,
    pub adapter_ref: String,
    pub case_id: String,
    pub run_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain_model_ref: Option<Value>,
    pub source_refs: Vec<String>,
    pub input_hash: String,
    pub output_refs: Vec<StageFile>,
    #[serde(default)]
    pub quarantine_refs: Vec<String>,
    pub validation: ProjectionValidation,
    #[serde(default)]
    pub authority_refs: Vec<String>,
    #[serde(default)]
    pub evidence_refs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement_ref: Option<String>,
    pub created_at: String,
    pub rebuild_hash: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ProjectionValidation {
    pub status: ProjectionStatus,
    pub validator_ref: String,
    #[serde(default)]
    pub basis: Vec<String>,
}

// ── M6: SeaCell federation bundles (§7.4) ──

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct BundleFile {
    /// Path relative to bundle root (e.g. `runs/<run_id>/plan.json`).
    pub path: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct BundleManifest {
    pub schema_version: String,
    pub bundle_id: String,
    /// Exporter cell id (`cell_<8 hex>`).
    pub cell_id: String,
    pub created_at: String,
    pub run_ids: Vec<String>,
    /// Template references carried by the bundle (e.g. `name@version`).
    #[serde(default)]
    pub templates: Vec<String>,
    pub files: Vec<BundleFile>,
}

// ---------------------------------------------------------------------------
// E15 governed delegation — transcript evidence (spec-agent-orchestration §7.4)
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DelegationTermination {
    Completed,
    TurnCapExceeded,
    Cancelled,
    EndpointError,
    AcpDisconnect,
}

/// Deterministic structural summary of a delegation transcript (spec §7.4).
/// Not model-generated — derived from the message list.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct TranscriptSummary {
    pub turn_count: u32,
    pub tool_calls: u32,
    /// Bounded excerpt of the final assistant message.
    #[serde(default)]
    pub final_excerpt: String,
}

/// Audit record of one delegation dialogue (spec §7.4).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct TranscriptEvidence {
    pub run_id: String,
    pub endpoint_ref: String,
    pub turns_used: u32,
    pub termination: DelegationTermination,
    /// SHA-256 of the redacted canonical JSONL transcript.
    pub transcript_sha256: String,
    pub summary: TranscriptSummary,
    /// Content-addressed artifact path in `full` retention mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_ref: Option<String>,
    /// Harvested proof/trace artifact refs (E17/SWE_SEED).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub harvested_refs: Vec<String>,
}

// ---------------------------------------------------------------------------
// Separation of duties: Thoth claim authorship (spec-adlc-thoth §10.3, §15).
// ---------------------------------------------------------------------------

/// The actor that authored a claim cannot settle or promote that same claim.
/// Compares immutable `authored_by` provenance against the acting identity —
/// re-labeling, copying, or replaying a claim cannot remove the binding,
/// since `authored_by` travels with the record it was set on (T11.7, T13B).
pub fn validate_claim_authorship_sod(
    authored_by: Option<&str>,
    actor_id: &str,
) -> Result<(), crate::errors::ForgeError> {
    if let Some(author) = authored_by {
        if author == actor_id {
            return Err(crate::errors::ForgeError::Plan {
                class: "sod_violation",
                message: format!(
                    "actor '{actor_id}' cannot settle or promote a claim it authored ('{author}')"
                ),
            });
        }
    }
    Ok(())
}
