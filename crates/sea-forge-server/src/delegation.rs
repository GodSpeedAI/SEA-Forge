//! Governed `agent_task` delegation service (spec-agent-orchestration §10.2, §16.1).
//!
//! Executes a multi-turn agent delegation as an ordinary governed run:
//! intent → plan → exact authority → credential → delegation loop →
//! transcript evidence → settlement.

use crate::acp_observation;
use crate::agent_probe::{commit_view, resolve_policy_path, CredentialResolver};
use crate::ServerConfig;
use sea_forge_agent::{
    deny_once, run_delegation, unless_cancelled, AcpPermissionMediator, AcpSession, AcpSpawn,
    AnthropicProvider, DelegationConfig, OpenAiCompatibleProvider, PermissionDecision,
    ProviderKind,
};
use sea_forge_authority::{AuthorityEvaluation, AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::{
    errors::ForgeError,
    ids::{self, case_id, random_id, run_id},
    types::{
        Actor, ActorRole, ApprovalRequest, ApprovalStatus, AuthorityAction, CasePlan, Declarer,
        DelegationTermination, Intent, ItemKind, Operation, PlanItem, SettlementCriteria,
        SettlementCriteriaRecord, SettlementDeclarationRequest, SettlementEvent, SettlementStatus,
        SettlementStrength, TranscriptEvidence, TranscriptSummary, Verdict,
    },
    RECORD_VERSION,
};
use sea_forge_ledger::LedgerStream;
use sea_forge_settlement::SettlementAuthority as _;
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::{oneshot, Mutex as AsyncMutex};
use zeroize::Zeroizing;

/// Governed delegation request.
#[derive(Clone, Debug)]
pub struct DelegationRequest<'a> {
    pub endpoint_id: &'a str,
    pub instruction: &'a str,
    pub model: Option<&'a str>,
    pub max_turns: u32,
    pub token_budget: Option<u64>,
    pub criteria: SettlementCriteria,
    pub policy_path: &'a str,
    pub entity: &'a str,
    pub process: &'a str,
    /// The verified role of the principal this delegation is attributed to.
    /// Every authority decision inside the episode is evaluated for this role;
    /// a hardcoded default would make role-keyed policy rules meaningless
    /// (F-08). Callers without a socket identity keep the local-operator shape.
    pub actor_role: ActorRole,
    /// Optional JSON Schema (M13 T15, spec §7.3): a schema-valid final
    /// output becomes a named evidence field and can accept an otherwise
    /// cap-terminated episode; a schema-invalid one never accepts.
    pub response_schema: Option<&'a serde_json::Value>,
    /// Effective retention mode, already resolved through the full
    /// precedence chain by the caller (M13 T16, spec §8.1).
    pub transcript_retention: sea_forge_agent::TranscriptRetentionMode,
}

impl Default for DelegationRequest<'_> {
    fn default() -> Self {
        Self {
            endpoint_id: "",
            instruction: "",
            model: None,
            max_turns: 0,
            token_budget: None,
            criteria: Default::default(),
            policy_path: "",
            entity: "",
            process: "",
            // The documented fallback for in-process callers and test fixtures
            // that never crossed the socket identity gate; production callers
            // set the verified role explicitly.
            actor_role: ActorRole::Operator,
            response_schema: None,
            transcript_retention: Default::default(),
        }
    }
}

#[derive(Clone, Default)]
pub struct AcpApprovalBroker {
    pending: Arc<AsyncMutex<std::collections::HashMap<String, oneshot::Sender<()>>>>,
}

impl AcpApprovalBroker {
    async fn register(&self, approval_id: String) -> oneshot::Receiver<()> {
        let (sender, receiver) = oneshot::channel();
        self.pending.lock().await.insert(approval_id, sender);
        receiver
    }

    /// Resolve a suspended ACP permission exactly once. Returns false for an
    /// unknown or already-resolved approval id.
    pub async fn resolve(&self, approval_id: &str) -> bool {
        self.pending
            .lock()
            .await
            .remove(approval_id)
            .is_some_and(|sender| sender.send(()).is_ok())
    }
}

/// Serializable outcome for the socket response and tests.
#[derive(Clone, Debug, Serialize)]
pub struct DelegationResult {
    pub endpoint: String,
    pub run_id: String,
    pub settlement: SettlementStatus,
    pub termination: Option<String>,
    pub transcript_sha256: Option<String>,
    pub turns_used: u32,
    pub error_class: Option<String>,
    /// ACP session id linking successor episodes after a disconnect (E17).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continuation_key: Option<String>,
    /// The exact basis of the committed `SettlementEvent` (M13 T15). Callers
    /// that record their own completion (e.g. case dispatch) must reuse this
    /// rather than construct a synthetic basis.
    #[serde(default)]
    pub basis: Vec<String>,
}

#[derive(Serialize)]
struct DelegationSettlement<'a> {
    #[serde(flatten)]
    settlement: &'a SettlementEvent,
    case_id: &'a str,
    item_id: &'a str,
}

#[derive(Serialize)]
struct DelegationTranscriptEvidence<'a> {
    #[serde(flatten)]
    evidence: &'a TranscriptEvidence,
    case_id: &'a str,
    item_id: &'a str,
}

#[derive(Serialize)]
struct DelegationRejectionEvidence<'a> {
    endpoint_ref: &'a str,
    termination: &'a str,
    case_id: &'a str,
    item_id: &'a str,
    run_id: &'a str,
}

/// Named evidence for `response_schema` validation (M13 T15, spec §7.3).
/// Records only the schema's own hash and a validity flag, never the raw
/// agent output, so a schema-invalid response never leaks its
/// non-conforming payload through this record.
#[derive(Serialize)]
struct ResponseSchemaEvidence<'a> {
    version: &'static str,
    case_id: &'a str,
    run_id: &'a str,
    item_id: &'a str,
    schema_sha256: &'a str,
    valid: bool,
}

#[derive(Serialize)]
struct AcpSessionRecord<'a> {
    version: &'static str,
    case_id: &'a str,
    run_id: &'a str,
    plan_item_id: &'a str,
    endpoint_ref: &'a str,
    continuation_key: &'a str,
    protocol_version: u32,
}

/// Identity allocated for one delegation episode.
pub struct DelegationEpisodeContext<'a> {
    case_id: &'a str,
    item_id: &'a str,
    run_id: &'a str,
}

impl<'a> DelegationEpisodeContext<'a> {
    pub fn standalone(case_id: &'a str, run_id: &'a str) -> Self {
        Self {
            case_id,
            item_id: "item_agent_task",
            run_id,
        }
    }

    pub fn planned(case_id: &'a str, item_id: &'a str, run_id: &'a str) -> Self {
        Self {
            case_id,
            item_id,
            run_id,
        }
    }
}

pub async fn execute(
    config: &ServerConfig,
    request: DelegationRequest<'_>,
    resolver: &dyn CredentialResolver,
) -> Result<DelegationResult, ForgeError> {
    let case = case_id()?;
    let run = run_id()?;
    execute_with_control(
        config,
        request,
        resolver,
        DelegationEpisodeContext::standalone(&case, &run),
        || false,
    )
    .await
}

/// Execute a delegation with a caller-owned run identity and cancellation projection.
pub async fn execute_with_control(
    config: &ServerConfig,
    request: DelegationRequest<'_>,
    resolver: &dyn CredentialResolver,
    episode: DelegationEpisodeContext<'_>,
    cancel: impl Fn() -> bool + Send + Sync + 'static,
) -> Result<DelegationResult, ForgeError> {
    execute_with_permission_broker(config, request, resolver, episode, cancel, None).await
}

pub async fn execute_with_permission_broker(
    config: &ServerConfig,
    request: DelegationRequest<'_>,
    resolver: &dyn CredentialResolver,
    episode: DelegationEpisodeContext<'_>,
    cancel: impl Fn() -> bool + Send + Sync + 'static,
    permission_broker: Option<AcpApprovalBroker>,
) -> Result<DelegationResult, ForgeError> {
    execute_under(
        None,
        config,
        request,
        resolver,
        episode,
        cancel,
        permission_broker,
    )
    .await
}

/// [`execute_with_permission_broker`] under an already loaded policy, when the
/// caller pinned one: `request.policy_path` is then not read again.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn execute_under(
    pinned: Option<&AuthorityPolicyBundle>,
    config: &ServerConfig,
    request: DelegationRequest<'_>,
    resolver: &dyn CredentialResolver,
    episode: DelegationEpisodeContext<'_>,
    cancel: impl Fn() -> bool + Send + Sync + 'static,
    permission_broker: Option<AcpApprovalBroker>,
) -> Result<DelegationResult, ForgeError> {
    let endpoint_id = request.endpoint_id;
    let instruction = request.instruction;

    let endpoint = config
        .agent
        .endpoint(endpoint_id)
        .ok_or_else(|| ForgeError::Config {
            class: "missing_config_error",
            path: config.root.join("server.yaml"),
            message: format!("agent endpoint '{endpoint_id}' not found"),
        })?;
    let snapshot = endpoint.snapshot().map_err(|message| ForgeError::Config {
        class: "schema_error",
        path: config.root.join("server.yaml"),
        message,
    })?;
    let model = check_preconditions(&snapshot, instruction, request.model, request.max_turns)
        .map_err(|unmet| ForgeError::Input(unmet.join("; ")))?;

    let run = episode.run_id;
    let case = episode.case_id;
    let item = episode.item_id;
    let ledger = LedgerStream::open(&config.root, format!("case-{case}"), "sea-forge-agent")?;

    // Intent → plan → authority chain.
    let intent = Intent {
        intent_id: random_id("int")?,
        summary: format!("Delegate to agent endpoint {endpoint_id}"),
        actor_id: request.entity.into(),
        process_id: request.process.into(),
        created_at: sea_forge_core::timefmt::now_rfc3339(),
    };
    let intent_ref = commit_view(
        &ledger,
        "intent",
        vec![case.into(), run.into()],
        &intent,
        &config.root.join("runs").join(run).join("intent.json"),
        vec![],
    )?;

    let instruction_hash = format!(
        "sha256:{}",
        hex::encode(Sha256::digest(instruction.as_bytes()))
    );
    let operation = Operation::AgentTask {
        endpoint_ref: endpoint_id.into(),
        instruction: instruction.into(),
        max_turns: request.max_turns,
        token_budget: request.token_budget,
        response_schema: request.response_schema.cloned(),
        transcript_retention: Some(
            match request.transcript_retention {
                sea_forge_agent::TranscriptRetentionMode::Full => "full",
                sea_forge_agent::TranscriptRetentionMode::Summarized => "summarized",
            }
            .into(),
        ),
    };
    let mut plan_item = PlanItem {
        external_ref: None,
        plan_item_id: item.into(),
        name: "agent_task".into(),
        operations: vec![operation],
        entry_criteria: vec![],
        entry_criteria_mode: Default::default(),
        exit_criteria: vec![],
        settlement_criteria: request.criteria.clone(),
        settlement_criteria_ref: None,
        item_kind: ItemKind::AgentTask,
        sandbox_class: None,
        parent_stage: None,
        markers: Default::default(),
        max_instances: 1,
        depends_on: vec![],
        environment: None,
        proposed_by: None,
    };
    let criteria = sea_forge_planner::derive_from_intent(
        &intent,
        &plan_item,
        request.entity,
        &intent.created_at,
    )?;
    let criteria_ref = commit_view(
        &ledger,
        "settlement_criteria",
        vec![case.into(), run.into(), item.into()],
        &criteria,
        &config.root.join("runs").join(run).join("criteria.json"),
        vec![intent_ref.entry_ulid().into()],
    )?;
    plan_item.settlement_criteria_ref = Some(criteria.criteria_id.clone());
    let plan = CasePlan {
        version: "0.2".into(),
        plan_id: random_id("plan")?,
        case_id: case.into(),
        run_id: run.into(),
        intent_id: intent.intent_id.clone(),
        items: vec![plan_item],
        template_ref: None,
        job_contract_ref: None,
    };
    let plan_ref = commit_view(
        &ledger,
        "plan",
        vec![case.into(), run.into()],
        &plan,
        &config.root.join("runs").join(run).join("plan.json"),
        vec![
            intent_ref.entry_ulid().into(),
            criteria_ref.entry_ulid().into(),
        ],
    )?;

    let action = action_for_delegation(
        &snapshot,
        endpoint_id,
        &model,
        &instruction_hash,
        request.max_turns,
        request.token_budget,
    );
    let bundle = policy_in_force(pinned, &config.root, request.policy_path)?;
    let engine = PolicyAuthorityEngine::new(bundle.clone())?;
    let actor = Actor {
        actor_id: request.entity.into(),
        // F-08: evaluated for the verified role the caller propagated, never
        // an assumed operator default.
        role: request.actor_role.clone(),
    };
    let binding = bundle.resolve_identity(&actor.actor_id, actor.role.clone());
    let decision = engine.evaluate(AuthorityEvaluation {
        actor: &actor,
        binding,
        run_id: run,
        case_id: case,
        plan_item_id: item,
        sequence: 1,
        action: &action,
        workspace_root: &config.root,
        evidence_refs: vec![
            intent_ref.entry_ulid().into(),
            criteria_ref.entry_ulid().into(),
            plan_ref.entry_ulid().into(),
        ],
        artifacts_root: None,
        timeout_secs: Some(snapshot.timeout.as_secs()),
        env_keys: Default::default(),
        opa_candidate: None,
        environment: None,
    })?;
    let decision_ref = commit_view(
        &ledger,
        "authority_decision",
        vec![run.into(), item.into()],
        &decision,
        &config.root.join("runs").join(run).join("authority.json"),
        vec![
            intent_ref.entry_ulid().into(),
            criteria_ref.entry_ulid().into(),
            plan_ref.entry_ulid().into(),
        ],
    )?;

    if decision.verdict != Verdict::Allow {
        return finish_rejected(
            &ledger,
            &config.root,
            case,
            item,
            run,
            endpoint_id,
            decision_ref.entry_ulid(),
            "authority_denied",
        );
    }
    let grant = engine.grant(&decision, &decision_ref, &action, None)?;
    let sandbox_class = grant.sandbox_class().to_string();
    // #117 D2: with a ledger signing key configured, no workload process runs as the server uid. Only the ACP
    // path launches a process; HTTP providers send requests. The refusal is a durable rejected outcome, and
    // happens before anything is authorized for execution or spawned.
    if snapshot.kind == ProviderKind::Acp
        && crate::workload_uid_guard::require_distinct_uid(config, &sandbox_class).is_err()
    {
        return finish_rejected(
            &ledger,
            &config.root,
            case,
            item,
            run,
            endpoint_id,
            decision_ref.entry_ulid(),
            crate::workload_uid_guard::REFUSAL_CLASS,
        );
    }
    // The agent works for as long as the policy lets it: a cancel by a person and
    // a withdrawal by policy end it the same way.
    // What came first is the reason on record.
    let ended_by = Arc::new(std::sync::OnceLock::new());
    let cancel = {
        let (ended_by, standing) = (Arc::clone(&ended_by), grant.standing().watch());
        move || {
            let why = if cancel() {
                "cancelled"
            } else if !standing.holds() {
                "authority_withdrawn"
            } else {
                return false;
            };
            let _ = ended_by.set(why);
            true
        }
    };
    grant.authorize(&action, run, item, &config.root)?;

    // Provider dispatch. ACP is a child-process executor with no ambient
    // credential; HTTP kinds resolve a credential via secret_access first.
    // Captured before dispatch for the SWE_SEED declaration request (M16
    // T18): `check_integrity` requires `criteria_declared_at <=
    // execution_started_at`, and `criteria.declared_at` was set above,
    // strictly before this point.
    let execution_started_at = sea_forge_core::timefmt::now_rfc3339();
    let mut continuation_key: Option<String> = None;
    let mut harvested_refs: Vec<String> = Vec::new();
    let outcome: sea_forge_agent::DelegationOutcome = if snapshot.kind == ProviderKind::Acp {
        let (out, cont, harvested) = run_acp_episode(
            &config.root,
            &snapshot,
            &bundle,
            request.entity,
            request.process,
            request.actor_role.clone(),
            run,
            case,
            item,
            instruction,
            request.max_turns,
            cancel,
            permission_broker,
            criteria.clone(),
            criteria_ref.clone(),
            &sandbox_class,
            &config.mcp_servers,
            &config.postgres,
            &config.workload_read_paths,
            &actor,
        )
        .await?;
        continuation_key = cont;
        harvested_refs = harvested;
        out
    } else {
        // Credential resolution via secret_access (HTTP only). A denial
        // commits rejection evidence + settlement and short-circuits, exactly
        // as in M13 — no provider call, no secret read.
        let credential = match snapshot.credential_ref.as_deref() {
            Some(reference) => {
                let secret_action = AuthorityAction::Reserved {
                    resource_type: "secret_access".into(),
                    resource_id: reference.into(),
                    parameters: json!({"credential_ref": reference}),
                };
                let secret_binding = bundle.resolve_identity(&actor.actor_id, actor.role.clone());
                let secret_decision = engine.evaluate(AuthorityEvaluation {
                    actor: &actor,
                    binding: secret_binding,
                    run_id: run,
                    case_id: case,
                    plan_item_id: item,
                    sequence: 2,
                    action: &secret_action,
                    workspace_root: &config.root,
                    evidence_refs: vec![decision_ref.entry_ulid().into()],
                    artifacts_root: None,
                    timeout_secs: Some(snapshot.timeout.as_secs()),
                    env_keys: Default::default(),
                    opa_candidate: None,
                    environment: None,
                })?;
                let secret_ledger =
                    LedgerStream::open(&config.root, format!("case-{case}"), "sea-forge-agent")?;
                let secret_ref = commit_view(
                    &secret_ledger,
                    "authority_decision",
                    vec![run.into(), item.into(), "secret_access".into()],
                    &secret_decision,
                    &config
                        .root
                        .join("runs")
                        .join(run)
                        .join("secret-authority.json"),
                    vec![decision_ref.entry_ulid().into()],
                )?;
                if secret_decision.verdict != Verdict::Allow {
                    return finish_rejected(
                        &secret_ledger,
                        &config.root,
                        case,
                        item,
                        run,
                        endpoint_id,
                        secret_ref.entry_ulid(),
                        "secret_access_denied",
                    );
                }
                let secret_grant =
                    engine.grant(&secret_decision, &secret_ref, &secret_action, None)?;
                secret_grant.authorize(&secret_action, run, item, &config.root)?;
                resolver.resolve(reference)?
            }
            None => Zeroizing::new(String::new()),
        };
        run_http_episode(
            &config.root,
            &snapshot,
            credential,
            run,
            case,
            item,
            instruction,
            request.max_turns,
            request.token_budget,
            cancel,
            model.clone(),
        )
        .await?
    };

    // Persist the redacted canonical transcript. Full mode stores it as a
    // public plaintext artifact; summarized mode seals it with
    // XChaCha20Poly1305 (ADR-002) and verifies the seal by decrypting it
    // immediately — a verification failure is captured here and forces the
    // settlement rejected below rather than degrading to a summary-only
    // success (M13 T16 step 4/5, spec §7.4).
    let (artifact_ref, sealed_verification_error) = if outcome.transcript.is_empty() {
        (None, None)
    } else {
        // Single producer: re-run the shared redactor/canonicalizer over the
        // (already-redacted) entries so the artifact bytes are the EXACT bytes
        // the digest commits to. `produce_transcript` is idempotent on
        // pre-redacted input; the sentinel corpus is applied once more as
        // defense in depth. This replaces the old divergent per-entry
        // `serde_json::to_string` serialization for both HTTP and ACP.
        let produced = sea_forge_agent::produce_transcript(&outcome.transcript, &[]);
        debug_assert_eq!(
            produced.sha256, outcome.transcript_sha256,
            "artifact bytes diverge from committed transcript digest"
        );
        let hex = outcome
            .transcript_sha256
            .strip_prefix("sha256:")
            .unwrap_or(&outcome.transcript_sha256);
        let relative = |path: &Path| -> String {
            path.strip_prefix(&config.root)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| path.to_string_lossy().into_owned())
        };
        match request.transcript_retention {
            sea_forge_agent::TranscriptRetentionMode::Full => {
                let artifact_path = config
                    .root
                    .join("runs")
                    .join(run)
                    .join(format!("transcript-{hex}.jsonl"));
                std::fs::create_dir_all(artifact_path.parent().unwrap())
                    .map_err(|e| ForgeError::io("create transcript artifact parent", e))?;
                std::fs::write(&artifact_path, &produced.canonical_bytes)
                    .map_err(|e| ForgeError::io("write transcript artifact", e))?;
                (Some(relative(&artifact_path)), None)
            }
            sea_forge_agent::TranscriptRetentionMode::Summarized => {
                let ciphertext_path = config
                    .root
                    .join("runs")
                    .join(run)
                    .join(format!("transcript-{hex}.sealed"));
                match crate::transcript_seal::seal_transcript(
                    &config.root,
                    run,
                    &ciphertext_path,
                    &produced.canonical_bytes,
                )
                .and_then(|sealed| {
                    crate::transcript_seal::verify_sealed_transcript(
                        &sealed,
                        &outcome.transcript_sha256,
                    )
                    .map(|()| sealed)
                }) {
                    Ok(sealed) => (Some(relative(&sealed.ciphertext_path)), None),
                    Err(_) => (
                        ciphertext_path
                            .try_exists()
                            .unwrap_or(false)
                            .then(|| relative(&ciphertext_path)),
                        Some("sealed_verification_failed".to_string()),
                    ),
                }
            }
        }
    };

    // Record transcript evidence and settle.
    let evidence = TranscriptEvidence {
        run_id: run.into(),
        endpoint_ref: endpoint_id.into(),
        turns_used: outcome.turns_used,
        termination: outcome.termination.clone(),
        transcript_sha256: outcome.transcript_sha256.clone(),
        summary: outcome.summary.clone(),
        artifact_ref: artifact_ref.clone(),
        harvested_refs,
    };
    let mut evidence_parents = vec![decision_ref.entry_ulid().into()];
    if let Some(key) = continuation_key.as_deref() {
        let session_ref = commit_view(
            &ledger,
            "acp_session",
            vec![case.into(), run.into(), item.into()],
            &AcpSessionRecord {
                version: "0.2",
                case_id: case,
                run_id: run,
                plan_item_id: item,
                endpoint_ref: endpoint_id,
                continuation_key: key,
                protocol_version: sea_forge_agent::ACP_PROTOCOL_VERSION,
            },
            &config.root.join("runs").join(run).join("acp-session.json"),
            vec![decision_ref.entry_ulid().into()],
        )?;
        evidence_parents.push(session_ref.entry_ulid().into());
    }
    let evidence_ref = commit_view(
        &ledger,
        "agent_task_evidence",
        vec![case.into(), run.into(), item.into()],
        &DelegationTranscriptEvidence {
            evidence: &evidence,
            case_id: case,
            item_id: item,
        },
        &config
            .root
            .join("runs")
            .join(run)
            .join("transcript-evidence.json"),
        evidence_parents,
    )?;

    // Schema-valid final output becomes a named evidence field (spec §7.3).
    // The evidence records only the schema's own hash and a validity flag —
    // never the raw agent output — so a schema-invalid response never leaks
    // its non-conforming payload through this record (M13 T15 step 5).
    let schema_result = request.response_schema.map(|schema| {
        sea_forge_settlement::validate_response_schema(
            schema,
            outcome.final_output.as_deref().unwrap_or_default(),
        )
    });
    let schema_evidence_ref = match request.response_schema {
        Some(schema) => {
            let schema_sha256 = format!(
                "sha256:{}",
                hex::encode(Sha256::digest(
                    serde_json::to_vec(schema).unwrap_or_default()
                ))
            );
            Some(commit_view(
                &ledger,
                "response_schema_evidence",
                vec![case.into(), run.into(), item.into()],
                &ResponseSchemaEvidence {
                    version: "0.2",
                    case_id: case,
                    run_id: run,
                    item_id: item,
                    schema_sha256: &schema_sha256,
                    valid: schema_result == Some(true),
                },
                &config
                    .root
                    .join("runs")
                    .join(run)
                    .join("response-schema-evidence.json"),
                vec![evidence_ref.entry_ulid().into()],
            )?)
        }
        None => None,
    };

    // Correlation is owned by the shared, idempotent reconciler (M16 T18):
    // it re-reads the case ledger this `agent_task_evidence` was just
    // committed to and joins it against whatever declarations already
    // exist (usually none yet — the production declaration ingress below
    // runs after settlement). The same reconciler runs again at server
    // startup and at read time, so a declaration that arrives later still
    // correlates without mutating this settlement.
    let mut settlement_parents = if evidence.harvested_refs.is_empty() {
        vec![evidence_ref.entry_ulid().into()]
    } else {
        let outcomes =
            crate::swe_seed_reconciliation::reconcile_swe_seed_declarations(&config.root, case)?;
        let correlation_ref = outcomes
            .into_iter()
            .find(|outcome| outcome.run_id == run)
            .map(|outcome| outcome.committed)
            .ok_or_else(|| {
                ForgeError::Internal("swe_seed correlation was not produced for this run".into())
            })?;
        vec![correlation_ref.entry_ulid().into()]
    };
    if let Some(schema_ref) = &schema_evidence_ref {
        settlement_parents.push(schema_ref.entry_ulid().into());
    }

    // Completion and cap-exhaustion share one evaluation: a schema-invalid
    // response never accepts; otherwise the declared agent-output literal
    // (when present) decides. `turn_cap_exceeded` always stays in the basis
    // so an accepted cap-terminated episode is still honestly labeled as one
    // (M13 T15 step 3 — cap termination accepts or rejects solely by
    // criteria, it never forces rejection nor hides how it terminated).
    let evaluate_output_criteria =
        |mut basis: Vec<String>| -> (SettlementStatus, Vec<String>, Option<String>) {
            if schema_result == Some(false) {
                basis.push("schema_invalid".into());
                return (
                    SettlementStatus::Rejected,
                    basis,
                    Some("schema_invalid".into()),
                );
            }
            match sea_forge_settlement::evaluate_agent_output(
                outcome.final_output.as_deref().unwrap_or_default(),
                request.criteria.agent_output_must_contain.as_deref(),
            ) {
                Some(false) => {
                    basis.push("agent_output_mismatch".into());
                    (
                        SettlementStatus::Rejected,
                        basis,
                        Some("agent_output_mismatch".into()),
                    )
                }
                _ => {
                    if schema_result == Some(true) {
                        basis.push("response_schema_valid".into());
                    }
                    (SettlementStatus::Accepted, basis, None)
                }
            }
        };

    let (status, basis, criteria_error) = if let Some(error_class) = &sealed_verification_error {
        // A failed seal-verification is a settlement-blocking failure on its
        // own, independent of termination/criteria — never degrade to a
        // summary-only success (M13 T16 step 5).
        (
            SettlementStatus::Rejected,
            vec![error_class.clone()],
            Some(error_class.clone()),
        )
    } else {
        match outcome.termination {
            DelegationTermination::Completed => evaluate_output_criteria(vec![
                "authority_allow".into(),
                "delegation_completed".into(),
            ]),
            DelegationTermination::TurnCapExceeded => {
                let has_criteria = request.criteria.agent_output_must_contain.is_some()
                    || request.response_schema.is_some();
                if has_criteria {
                    evaluate_output_criteria(vec!["turn_cap_exceeded".into()])
                } else {
                    (
                        SettlementStatus::Rejected,
                        vec!["turn_cap_exceeded".into()],
                        None,
                    )
                }
            }
            DelegationTermination::Cancelled => {
                let why = *ended_by.get().unwrap_or(&"cancelled");
                (SettlementStatus::Rejected, vec![why.into()], None)
            }
            DelegationTermination::EndpointError => (
                SettlementStatus::Rejected,
                vec!["agent_endpoint_error".into()],
                None,
            ),
            DelegationTermination::AcpDisconnect => (
                SettlementStatus::Rejected,
                vec!["acp_disconnect".into()],
                None,
            ),
        }
    };

    let settlement = SettlementEvent {
        version: "0.2".into(),
        settlement_id: random_id("set")?,
        run_id: run.into(),
        status: status.clone(),
        basis: basis.clone(),
        review_required: false,
        settled_at: sea_forge_core::timefmt::now_rfc3339(),
        criteria_ref: None,
    };
    commit_view(
        &ledger,
        "settlement",
        vec![run.into(), item.into()],
        &DelegationSettlement {
            settlement: &settlement,
            case_id: case,
            item_id: item,
        },
        &config.root.join("runs").join(run).join("settlement.json"),
        settlement_parents,
    )?;

    // Production SWE_SEED declaration ingress (M16 T18). Best-effort and
    // strictly after settlement: a settlement authority outage must never
    // mutate the settlement already committed above. An out-of-process
    // declaration (or a retried submission) still reconciles later via
    // `swe_seed_reconciliation::reconcile_all_cases` at server startup or
    // `verify_swe_seed_completion` at read time.
    if !evidence.harvested_refs.is_empty() {
        if let Err(error) = submit_swe_seed_declaration(
            pinned,
            &config.root,
            request.policy_path,
            request.entity,
            case,
            run,
            item,
            &criteria,
            &evidence,
            evidence_ref.entry_ulid(),
            &settlement.settlement_id,
            &execution_started_at,
            &Actor {
                actor_id: request.entity.into(),
                role: request.actor_role.clone(),
            },
        )
        .await
        {
            tracing::warn!(
                event = "swe_seed_declaration_submit_failed",
                case_id = case,
                run_id = run,
                error = %error,
                "SWE_SEED declaration submission did not complete; a later out-of-process declaration will still reconcile"
            );
        }
    }

    Ok(DelegationResult {
        endpoint: endpoint_id.into(),
        run_id: run.into(),
        settlement: status,
        termination: Some(termination_str(&outcome.termination)),
        transcript_sha256: Some(outcome.transcript_sha256),
        turns_used: outcome.turns_used,
        error_class: criteria_error.or(outcome.error_subcode),
        continuation_key,
        basis,
    })
}

/// Production SWE_SEED declaration ingress (M16 T18, spec-agent-orchestration
/// §12.3). Constructs the declaration request only from what is already
/// persisted — the committed settlement criteria and transcript evidence —
/// and calls the configured strong settlement authority through
/// `spawn_blocking` (the transport is a real, timeout-bounded subprocess
/// call). No local fallback: an unavailable authority surfaces as
/// `settlement_authority_unavailable` and this function returns without
/// declaring anything.
/// The pinned policy, else the one `policy_path` holds now.
fn policy_in_force(
    pinned: Option<&AuthorityPolicyBundle>,
    root: &Path,
    policy_path: &str,
) -> Result<AuthorityPolicyBundle, ForgeError> {
    match pinned {
        Some(bundle) => Ok(bundle.clone()),
        None => AuthorityPolicyBundle::load(&resolve_policy_path(root, policy_path)?),
    }
}

#[allow(clippy::too_many_arguments)]
async fn submit_swe_seed_declaration(
    pinned: Option<&AuthorityPolicyBundle>,
    root: &Path,
    policy_path: &str,
    entity: &str,
    case: &str,
    run: &str,
    item: &str,
    criteria: &SettlementCriteriaRecord,
    evidence: &TranscriptEvidence,
    evidence_entry_ulid: &str,
    settlement_id: &str,
    execution_started_at: &str,
    caller: &Actor,
) -> Result<(), ForgeError> {
    let bundle = policy_in_force(pinned, root, policy_path)?;
    let descriptor = bundle.strong_settlement_authority()?.clone();
    let declarer_role = descriptor
        .permitted_declarer_roles
        .first()
        .cloned()
        .ok_or_else(|| ForgeError::Config {
            class: "settlement_authority_config_error",
            path: root.join(policy_path),
            message: "strong settlement authority declares no permitted role".into(),
        })?;
    // The SWE_SEED transport is an external declarer, so this declaration must pass the settlement gate
    // (fail closed) before anything is sent to it. A refusal is committed by the gate and returned here.
    let engine = PolicyAuthorityEngine::new(bundle.clone())?;
    let ingress = sea_forge_authority::cep::VerifiedSettlementIngress::verified(
        sea_forge_authority::cep::SettlementIngress::SweSeedDeclaration,
        sea_forge_authority::cep::SettlementTransport::SweSeedAdapter,
        None,
        caller,
        vec![format!("operation:{run}")],
    )
    .map_err(|error| ForgeError::Input(format!("settlement declaration refused: {error}")))?;
    // An attempt claimed by an earlier call that never recorded its outcome is settled first, from its own
    // authorised declaration if one was appended. Only then is a new attempt gated, so nothing is declared twice.
    sea_forge_authority::cep::reconcile_operation_claims(root, case, run)
        .map_err(|error| ForgeError::Input(format!("settlement state refused: {error}")))?;
    let claim_manifest_sha256 = crate::swe_seed_reconciliation::swe_seed_claim_manifest_sha256(
        case,
        run,
        item,
        settlement_id,
        &evidence.transcript_sha256,
        &evidence.harvested_refs,
    )?;
    let verifier_sha256 = format!(
        "sha256:{}",
        hex::encode(Sha256::digest(evidence.harvested_refs.join(",").as_bytes()))
    );
    let mut source_evidence_refs = evidence.harvested_refs.clone();
    source_evidence_refs.push(evidence_entry_ulid.into());

    let mut request = SettlementDeclarationRequest {
        settlement_ref: settlement_id.into(),
        run_id: run.into(),
        case_id: case.into(),
        plan_item_id: item.into(),
        claim_manifest_sha256,
        criteria_ref: criteria.criteria_id.clone(),
        criteria_sha256: criteria.criteria_sha256.clone(),
        criteria_record_hash: criteria.criteria_record_hash.clone(),
        criteria_declared_at: criteria.declared_at.clone(),
        execution_started_at: execution_started_at.into(),
        job_contract_ref: None,
        origin_refs: criteria.origin_refs.clone(),
        verifier_ref: "swe_seed_harness".into(),
        verifier_sha256,
        acting_entity_id: entity.into(),
        requested_strength: SettlementStrength::Strong,
        declarer: Declarer {
            actor_id: descriptor.declarer_actor_id.clone(),
            authority_ref: descriptor.authority_ref.clone(),
            role: declarer_role,
            standing_basis: descriptor.standing_basis.clone(),
        },
        variation_tags: BTreeMap::new(),
        disruption_tags: vec![],
        orchestration_burden: None,
        source_evidence_refs,
        authored_by: None,
        authorization_ref: None,
        authorization_request_sha256: None,
        authorization_content_sha256: None,
    };
    // The content this request would declare is hashed before the gate, so the approval binds to it.
    let declared = sea_forge_authority::cep::settlement_declaration_content_sha256(&request)
        .map_err(|error| ForgeError::Input(format!("settlement declaration refused: {error}")))?;
    let gate = sea_forge_authority::cep::authorize_settlement_declaration(
        &engine,
        &bundle,
        root,
        sea_forge_authority::cep::SettlementOperation {
            case_id: case,
            operation_id: run,
            declared_request_sha256: &declared,
        },
        &ingress,
        time::Duration::hours(24),
    )
    .map_err(|error| ForgeError::Input(format!("settlement declaration refused: {error}")))?;
    // The claimed attempt, if the gate handed one out. Its outcome is recorded once the declaration is appended.
    let claimed = match gate {
        sea_forge_authority::cep::SettlementGate::Pending { record, .. } => {
            // Held for approval: the pending record is durable and nothing is sent to the authority.
            return Err(ForgeError::Plan {
                class: "settlement_approval_pending",
                message: format!(
                    "settlement declaration {} awaits approval; no declaration was made",
                    record.pending_id
                ),
            });
        }
        sea_forge_authority::cep::SettlementGate::Completed { pending_id, .. } => {
            return Err(ForgeError::Plan {
                class: "settlement_already_declared",
                message: format!(
                    "settlement declaration {pending_id} already completed; not declared again"
                ),
            });
        }
        sea_forge_authority::cep::SettlementGate::Resumed {
            pending_id,
            request_sha256,
            attempt,
            ..
        } => Some((pending_id, request_sha256, attempt)),
        sea_forge_authority::cep::SettlementGate::Allowed(_) => None,
    };

    if let Some((pending_id, request_sha256, _)) = claimed.as_ref() {
        request.authorization_ref = Some(pending_id.clone());
        request.authorization_request_sha256 = Some(request_sha256.clone());
        // The content the gate approved, so the declaration can be bound to it on every later read.
        request.authorization_content_sha256 = Some(declared.clone());
    }
    let echo_request = request.clone();
    // Set once the authority call is under way. Before that, a failure cannot have produced a declaration.
    let call_started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let call_started_in_task = Arc::clone(&call_started);
    let launch_root = root.to_path_buf();
    let declared = tokio::task::spawn_blocking(
        move || -> Result<sea_forge_core::types::SettlementDeclaration, ForgeError> {
            let transport = sea_forge_settlement::CommandSweSeedTransport::new(
                descriptor.command.clone(),
                descriptor.timeout_secs,
            )?
            .with_launch_evidence(launch_root);
            let authority = sea_forge_settlement::SweSeedSettlementAuthority::new(
                transport,
                &request.acting_entity_id,
            )
            .with_adapter_ref(&descriptor.authority_ref);
            call_started_in_task.store(true, std::sync::atomic::Ordering::SeqCst);
            authority.declare(&request)
        },
    )
    .await
    .map_err(|error| ForgeError::Internal(format!("swe_seed declare task panic: {error}")))
    .and_then(|declared| declared);
    let declaration = match declared {
        Ok(declaration) => declaration,
        Err(error) => {
            let started = call_started.load(std::sync::atomic::Ordering::SeqCst);
            // After the call started, an error other than "unavailable" is ambiguous: the external authority may
            // still append its declaration. The claim keeps its lease and reconciliation settles it later.
            if ambiguous_after_call(started, &error) {
                return Err(error);
            }
            settle_unrecorded_claim(root, claimed.as_ref(), &error)?;
            return Err(error);
        }
    };

    if let Err(error) =
        sea_forge_authority::cep::verify_declaration_echoes_request(&echo_request, &declaration)
    {
        if let Some((pending_id, _, attempt)) = claimed.as_ref() {
            sea_forge_authority::cep::fail_settlement_resume(
                root,
                pending_id,
                *attempt,
                "content_mismatch",
            )
            .map_err(|error| ForgeError::Input(format!("settlement claim refused: {error}")))?;
        }
        return Err(ForgeError::Plan {
            class: "settlement_content_mismatch",
            message: error.to_string(),
        });
    }
    crate::swe_seed_reconciliation::append_and_reconcile_swe_seed_declaration(
        root,
        entity,
        &declaration,
    )?;
    if let Some((pending_id, _, attempt)) = claimed {
        sea_forge_authority::cep::complete_settlement_resume(
            root,
            &pending_id,
            attempt,
            &declaration.declaration_id,
        )
        .map_err(|error| ForgeError::Input(format!("settlement completion refused: {error}")))?;
    }
    Ok(())
}

/// Whether a declare failure may still have produced a declaration. Only an error raised after the authority call
/// started can. "Unavailable" is raised only when the SWE_SEED command could not be started, so it alone proves
/// nothing was sent; a started command that timed out, exited nonzero or answered badly is
/// `settlement_authority_call_failed` and keeps the lease.
fn ambiguous_after_call(call_started: bool, error: &ForgeError) -> bool {
    call_started
        && !matches!(
            error,
            ForgeError::Plan {
                class: "settlement_authority_unavailable",
                ..
            }
        )
}

#[cfg(test)]
mod ambiguous_declare_tests {
    use super::ambiguous_after_call;
    use sea_forge_core::ForgeError;

    fn plan(class: &'static str) -> ForgeError {
        ForgeError::Plan {
            class,
            message: "x".into(),
        }
    }

    #[test]
    fn a_failure_after_the_call_started_keeps_the_lease_unless_unavailable() {
        assert!(ambiguous_after_call(
            true,
            &plan("settlement_declaration_timeout")
        ));
        assert!(ambiguous_after_call(
            true,
            &plan("settlement_authority_call_failed")
        ));
        assert!(ambiguous_after_call(
            true,
            &ForgeError::Internal("panic".into())
        ));
        assert!(!ambiguous_after_call(
            true,
            &plan("settlement_authority_unavailable")
        ));
    }

    #[test]
    fn a_failure_before_the_call_started_is_settled_at_once() {
        assert!(!ambiguous_after_call(
            false,
            &plan("settlement_declaration_timeout")
        ));
        assert!(!ambiguous_after_call(
            false,
            &ForgeError::Internal("config".into())
        ));
    }
}

/// Record the outcome of a claimed attempt whose declaration was never made. Released attempts may be claimed
/// again; failed ones are terminal.
fn settle_unrecorded_claim(
    root: &Path,
    claimed: Option<&(String, String, u32)>,
    error: &ForgeError,
) -> Result<(), ForgeError> {
    let Some((pending_id, _, attempt)) = claimed else {
        return Ok(());
    };
    let unavailable = matches!(
        error,
        ForgeError::Plan {
            class: "settlement_authority_unavailable",
            ..
        }
    );
    if unavailable {
        sea_forge_authority::cep::release_settlement_resume(root, pending_id, *attempt)
    } else {
        sea_forge_authority::cep::fail_settlement_resume(
            root,
            pending_id,
            *attempt,
            "declaration_not_made",
        )
    }
    .map_err(|error| ForgeError::Input(format!("settlement claim refused: {error}")))
}

fn termination_str(t: &DelegationTermination) -> String {
    match t {
        DelegationTermination::Completed => "completed",
        DelegationTermination::TurnCapExceeded => "turn_cap_exceeded",
        DelegationTermination::Cancelled => "cancelled",
        DelegationTermination::EndpointError => "endpoint_error",
        DelegationTermination::AcpDisconnect => "acp_disconnect",
    }
    .into()
}

/// The request-shape preconditions a delegation must meet before any record is
/// written, evaluated in one place.
///
/// Shared with [`crate::sfwp::delegation_preview`] rather than copied. The whole
/// value of a preview is that it agrees with execution about what is runnable,
/// and two copies of these rules would drift the first time one of them moved —
/// leaving the workbench confidently offering a delegation the kernel refuses,
/// or refusing one it would have run.
///
/// The two callers differ only in how much they report: execution takes the
/// first unmet rule and turns it into a `ForgeError::Input`, while the preview
/// shows every one, because an operator repairing a request wants the whole
/// list rather than one round trip per problem.
///
/// Returns the resolved model on success — resolution and validation are the
/// same step, so there is no window in which a caller holds an unchecked model.
pub(crate) fn check_preconditions(
    snapshot: &sea_forge_agent::EndpointSnapshot,
    instruction: &str,
    model: Option<&str>,
    max_turns: u32,
) -> Result<String, Vec<String>> {
    let mut unmet = Vec::new();
    if instruction.is_empty() {
        unmet.push("agent_task instruction must be non-empty".to_string());
    } else if instruction.len() > snapshot.max_request_bytes {
        unmet.push(format!(
            "agent_task instruction exceeds endpoint max_request_bytes ({})",
            snapshot.max_request_bytes
        ));
    }
    if max_turns == 0 {
        unmet.push("agent_task max_turns must be >= 1".to_string());
    }
    let model = model.unwrap_or(&snapshot.model);
    if model.is_empty() {
        unmet.push("agent_task model must not be empty".to_string());
    }
    if unmet.is_empty() {
        Ok(model.to_owned())
    } else {
        Err(unmet)
    }
}

pub(crate) fn action_for_delegation(
    endpoint: &sea_forge_agent::EndpointSnapshot,
    endpoint_ref: &str,
    model: &str,
    instruction_hash: &str,
    max_turns: u32,
    token_budget: Option<u64>,
) -> AuthorityAction {
    AuthorityAction::AgentTask {
        endpoint_ref: endpoint_ref.into(),
        descriptor_config_sha256: endpoint.descriptor_config_sha256.clone(),
        provider_kind: match &endpoint.kind {
            ProviderKind::OpenAiCompatible => "openai_compatible",
            ProviderKind::Anthropic => "anthropic",
            ProviderKind::Acp => "acp",
        }
        .into(),
        scheme: endpoint.base_url.scheme().into(),
        host: endpoint.base_url.host_str().unwrap_or_default().into(),
        port: endpoint
            .base_url
            .port_or_known_default()
            .unwrap_or_default(),
        path: endpoint.base_url.path().into(),
        model: model.into(),
        max_request_bytes: endpoint.max_request_bytes as u64,
        max_response_bytes: endpoint.max_response_bytes as u64,
        timeout_secs: endpoint.timeout.as_secs(),
        credential_ref: endpoint.credential_ref.clone(),
        instruction_sha256: instruction_hash.into(),
        max_turns,
        token_budget,
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_rejected(
    ledger: &LedgerStream,
    root: &Path,
    case: &str,
    item: &str,
    run: &str,
    endpoint: &str,
    authority_ref: &str,
    error_class: impl Into<String>,
) -> Result<DelegationResult, ForgeError> {
    let error_class = error_class.into();
    let evidence = DelegationRejectionEvidence {
        endpoint_ref: endpoint,
        termination: &error_class,
        case_id: case,
        item_id: item,
        run_id: run,
    };
    let evidence_ref = commit_view(
        ledger,
        "agent_task_evidence",
        vec![case.into(), run.into(), item.into()],
        &evidence,
        &root.join("runs").join(run).join("transcript-evidence.json"),
        vec![authority_ref.into()],
    )?;
    let settlement = SettlementEvent {
        version: "0.2".into(),
        settlement_id: random_id("set")?,
        run_id: run.into(),
        status: SettlementStatus::Rejected,
        basis: vec![error_class.clone()],
        review_required: false,
        settled_at: sea_forge_core::timefmt::now_rfc3339(),
        criteria_ref: None,
    };
    commit_view(
        ledger,
        "settlement",
        vec![run.into(), item.into()],
        &DelegationSettlement {
            settlement: &settlement,
            case_id: case,
            item_id: item,
        },
        &root.join("runs").join(run).join("settlement.json"),
        vec![evidence_ref.entry_ulid().into()],
    )?;
    Ok(DelegationResult {
        endpoint: endpoint.into(),
        run_id: run.into(),
        settlement: SettlementStatus::Rejected,
        termination: None,
        transcript_sha256: None,
        turns_used: 0,
        error_class: Some(error_class),
        continuation_key: None,
        basis: settlement.basis,
    })
}

/// HTTP-provider episode: run the delegation loop against a resolved
/// credential. Credential resolution + `secret_access` authority stays in
/// `execute_with_control` so the denial short-circuit (`finish_rejected`)
/// preserves M13 behavior exactly.
#[allow(clippy::too_many_arguments)]
async fn run_http_episode(
    root: &Path,
    snapshot: &sea_forge_agent::EndpointSnapshot,
    credential: Zeroizing<String>,
    run: &str,
    case: &str,
    item: &str,
    instruction: &str,
    max_turns: u32,
    token_budget: Option<u64>,
    cancel: impl Fn() -> bool + Send + Sync + 'static,
    model: String,
) -> Result<sea_forge_agent::DelegationOutcome, ForgeError> {
    let _ = (root, run, case, item);
    let delegation_config = DelegationConfig {
        model,
        instruction: instruction.into(),
        max_turns,
        token_budget,
        max_output_tokens: Some(snapshot.max_response_bytes.min(4096) as u32),
    };
    let outcome = match &snapshot.kind {
        ProviderKind::OpenAiCompatible => {
            let provider = OpenAiCompatibleProvider::new(snapshot.clone()).map_err(|message| {
                ForgeError::Config {
                    class: "agent_endpoint_error",
                    path: root.join("server.yaml"),
                    message,
                }
            })?;
            run_delegation(&provider, credential, &delegation_config, cancel)
                .await
                .map_err(|e| ForgeError::Internal(e.to_string()))?
        }
        ProviderKind::Anthropic => {
            let provider =
                AnthropicProvider::new(snapshot.clone()).map_err(|message| ForgeError::Config {
                    class: "agent_endpoint_error",
                    path: root.join("server.yaml"),
                    message,
                })?;
            run_delegation(&provider, credential, &delegation_config, cancel)
                .await
                .map_err(|e| ForgeError::Internal(e.to_string()))?
        }
        ProviderKind::Acp => {
            return Err(ForgeError::Internal(
                "ACP dispatched through HTTP episode path".into(),
            ));
        }
    };
    Ok(outcome)
}

/// ACP episode: spawn the CLI agent under the run grant and drive one
/// delegation through the ACP driver. No credential, no ambient environment
/// (spec §10.4, §15). Every `session/request_permission` is mediated into a
/// durable `permission_request` record + authority decision.
#[allow(clippy::too_many_arguments)]
async fn run_acp_episode(
    root: &Path,
    snapshot: &sea_forge_agent::EndpointSnapshot,
    bundle: &AuthorityPolicyBundle,
    entity: &str,
    process: &str,
    actor_role: ActorRole,
    run: &str,
    case: &str,
    item: &str,
    instruction: &str,
    max_turns: u32,
    cancel: impl Fn() -> bool + Send + Sync + 'static,
    permission_broker: Option<AcpApprovalBroker>,
    criteria: sea_forge_core::types::SettlementCriteriaRecord,
    criteria_ref: sea_forge_ledger::CommittedRecordRef,
    sandbox_class: &str,
    mcp_servers: &[crate::mcp::McpServerConfig],
    postgres: &[crate::postgres::PostgresResourceConfig],
    workload_read_paths: &[std::path::PathBuf],
    actor: &Actor,
) -> Result<
    (
        sea_forge_agent::DelegationOutcome,
        Option<String>,
        Vec<String>,
    ),
    ForgeError,
> {
    let argv: Vec<String> = snapshot.argv.clone();
    if argv.is_empty() {
        return Err(ForgeError::Config {
            class: "schema_error",
            path: root.join("server.yaml"),
            message: "acp endpoint argv is empty".into(),
        });
    }
    let env_pairs: Vec<(String, String)> = snapshot
        .env
        .iter()
        .filter_map(|e| {
            e.split_once('=')
                .map(|(k, v)| (k.to_string(), v.to_string()))
        })
        .filter(|(key, _)| !key.starts_with("SEA_FORGE_SWE_SEED_"))
        .collect();
    let workspace = root.join("runs").join(run).join("workspace");
    std::fs::create_dir_all(&workspace).map_err(|e| ForgeError::io("create acp workspace", e))?;
    // The host's own observation informs and never fails an episode.
    let (executable, before) = {
        let (argv0, env, workspace) = (argv[0].clone(), env_pairs.clone(), workspace.clone());
        tokio::task::spawn_blocking(move || {
            (
                acp_observation::executable(&argv0, &env, &workspace),
                acp_observation::snapshot(&workspace),
            )
        })
        .await
        .unwrap_or_default()
    };
    let observation_parent = criteria_ref.entry_ulid().to_string();
    let spawn = AcpSpawn {
        argv,
        env: env_pairs,
        cwd: Some(workspace.clone()),
        max_response_bytes: snapshot.max_response_bytes,
        max_transcript_bytes: snapshot
            .max_request_bytes
            .saturating_add(snapshot.max_response_bytes),
        leaf_cleanup: None,
    };
    // Brokered MCP needs a kernel-distinct workload identity to bind the
    // broker socket to; shared-UID classes would let the agent reach the
    // upstream's resources directly.
    if (!mcp_servers.is_empty() || !postgres.is_empty()) && sandbox_class != "isolated" {
        return Err(ForgeError::Config {
            class: "mcp_requires_isolated_workload",
            path: root.join("server.yaml"),
            message: format!(
                "MCP servers are offered only to isolated agents, not '{sandbox_class}'"
            ),
        });
    }
    // Holds the exclusive subordinate identity until the session ends.
    #[cfg(target_os = "linux")]
    let mut workload_identity = None;
    // The isolated workload's pid namespace lives exactly as long as this.
    #[cfg(target_os = "linux")]
    let mut workload_lifeline = None;
    #[cfg(target_os = "linux")]
    let mut mcp_listeners: Vec<crate::mcp::McpListenerGuard> = Vec::new();
    // Shared with every episode's MCP exposure gate: an exposure transition
    // revokes already-issued sessions, in any episode whose context receives
    // the label, whose scope does not admit it.
    #[cfg(target_os = "linux")]
    let db_sessions = crate::postgres::LiveSessions::shared();
    #[cfg(target_os = "linux")]
    let db_episode = db_sessions.episode(run);
    #[cfg(target_os = "linux")]
    let db_owner = db_episode.owner().to_string();
    // Database session issuance/revocation evidence, only when configured.
    let control_ledger = if postgres.is_empty() {
        None
    } else {
        Some(LedgerStream::open(
            root,
            format!("dbsessions-{run}"),
            "sea-forge-control-plane",
        )?)
    };
    // Isolated workloads (read posture, database sessions) are Linux-only;
    // elsewhere these inputs feed nothing.
    #[cfg(not(target_os = "linux"))]
    let _ = (&control_ledger, workload_read_paths, actor);
    let session = match sandbox_class {
        "local" => AcpSession::spawn(spawn)
            .map(|(session, _)| session)
            .map_err(|message| ForgeError::Config {
                class: "agent_endpoint_error",
                path: root.join("server.yaml"),
                message,
            })?,
        "jail" => {
            let artifacts = root.join("runs").join(run).join("artifacts");
            std::fs::create_dir_all(&artifacts)
                .map_err(|error| ForgeError::io("create ACP artifacts", error))?;
            let workspace_for_jail = workspace.clone();
            let argv = spawn.argv.clone();
            let env = spawn.env.clone();
            // F-24: the jail spawn blocks on process setup — run it on a
            // blocking thread instead of parking this tokio worker (the old
            // thread+mpsc shape blocked in recv() all the same).
            // A DEDICATED thread, not tokio's spawn_blocking pool: the jail
            // applies Landlock to the launching thread, which is irreversible
            // and would poison a pooled thread for every later user (a second
            // jail session could not create its cgroup leaf; the R3 cleanup
            // running there would be denied its own cgroup writes). One
            // thread per launch, joined by the await below.
            let child = tokio::task::spawn_blocking(move || {
                // Jail-class ACP agents default to network denial (fail-closed).
                // No scoped egress grant is plumbed to this path yet; the jail
                // must not open ungranted outbound/listening TCP sockets.
                //
                // The launch itself runs on a DEDICATED OS thread (created and
                // joined inside this blocking closure), never on a pooled
                // worker: the jail applies Landlock to the launching thread,
                // which is irreversible and would poison the pool — a second
                // jail session could not create its cgroup leaf, and the R3
                // unadopted-result cleanup running there would be denied its
                // own cgroup writes.
                std::thread::spawn(move || {
                    sea_forge_sandbox::jail::spawn_interactive(
                        &workspace_for_jail,
                        &artifacts,
                        &argv,
                        &workspace_for_jail,
                        &env,
                        &sea_forge_sandbox::NetworkPosture::Denied,
                    )
                    // Review pass 2 (R3): the result arms its own teardown
                    // while unadopted — cancelling this future or a failed
                    // adoption still performs the verified cleanup (leaf
                    // kill, child kill/reap) instead of dropping the child
                    // unowned.
                    .map(sea_forge_sandbox::jail::UnadoptedInteractiveJailChild::from_child)
                })
                .join()
                .map_err(|_| {
                    sea_forge_sandbox::SandboxError::new(
                        "jail_unavailable",
                        "jail launch thread panicked",
                    )
                })?
            })
            .await
            .map_err(|error| ForgeError::Internal(format!("jail spawn task panic: {error}")))??;
            let mut child = child.adopt();
            let leaf_cleanup = child.leaf_cleanup_hook();
            AcpSession::from_std_child_with_cleanup(
                child.child,
                child.stdin,
                child.stdout,
                child.stderr,
                workspace.clone(),
                snapshot.max_response_bytes,
                snapshot
                    .max_request_bytes
                    .saturating_add(snapshot.max_response_bytes),
                leaf_cleanup,
            )
            .map_err(ForgeError::Internal)?
        }
        // SEC-01/SEC-06: a dedicated subordinate host identity per agent. Any
        // missing prerequisite fails closed; there is no shared-UID fallback.
        // Linux-only: refuse everywhere else rather than silently run unisolated.
        #[cfg(not(target_os = "linux"))]
        "isolated" => {
            return Err(ForgeError::Config {
                class: "workload_isolation_unavailable",
                path: root.join("server.yaml"),
                message: "isolated execution requires Linux workload isolation on this host".into(),
            });
        }
        #[cfg(target_os = "linux")]
        "isolated" => {
            use sea_forge_sandbox::workload;
            let isolation_error = |error: sea_forge_sandbox::SandboxError| ForgeError::Config {
                class: "workload_isolation_unavailable",
                path: root.join("server.yaml"),
                message: error.to_string(),
            };
            let artifacts = root.join("runs").join(run).join("artifacts");
            std::fs::create_dir_all(&artifacts)
                .map_err(|error| ForgeError::io("create ACP artifacts", error))?;
            let pool = workload::WorkloadIdentityPool::from_host().map_err(isolation_error)?;
            let identity = pool.acquire().map_err(isolation_error)?;
            // Traverse-only path to this run's trees; every other
            // control-plane entry stays owner-only (no Landlock reliance).
            workload::prepare_traversal(&[
                root.to_path_buf(),
                root.join("runs"),
                root.join("runs").join(run),
            ])
            .map_err(isolation_error)?;
            workload::grant_exclusive_access(&workspace, &identity).map_err(isolation_error)?;
            workload::grant_exclusive_access(&artifacts, &identity).map_err(isolation_error)?;
            let helper = workload::sibling_helper().map_err(isolation_error)?;
            let mut offered = Vec::new();
            let mut granted_socket_paths = Vec::new();
            if !mcp_servers.is_empty() {
                let mcp_dir = root.join("runs").join(run).join("mcp");
                std::fs::create_dir_all(&mcp_dir)
                    .map_err(|error| ForgeError::io("create MCP socket dir", error))?;
                // Socket grants must be canonical; a symlinked root would
                // otherwise refuse every MCP-enabled launch.
                let mcp_dir = mcp_dir
                    .canonicalize()
                    .map_err(|error| ForgeError::io("canonicalize MCP socket dir", error))?;
                granted_socket_paths.push(mcp_dir.clone());
                workload::grant_exclusive_access(&mcp_dir, &identity).map_err(isolation_error)?;
                let connector =
                    workload::sibling_binary("sea-forge-mcp-connect").map_err(isolation_error)?;
                for server in mcp_servers {
                    if server.name.is_empty()
                        || !server
                            .name
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                    {
                        return Err(ForgeError::Config {
                            class: "schema_error",
                            path: root.join("server.yaml"),
                            message: "invalid MCP server name".into(),
                        });
                    }
                    let socket = mcp_dir.join(format!("{}.sock", server.name));
                    let listener = std::os::unix::net::UnixListener::bind(&socket)
                        .map_err(|error| ForgeError::io("bind MCP broker socket", error))?;
                    workload::grant_exclusive_access(&socket, &identity)
                        .map_err(isolation_error)?;
                    let gate = db_sessions.gate(root.to_path_buf());
                    mcp_listeners.push(
                        crate::mcp::serve_workload_gated(
                            listener,
                            identity.host_uid,
                            root.to_path_buf(),
                            workspace.clone(),
                            bundle.clone(),
                            actor.clone(),
                            server.clone(),
                            // Exposure follows the case across items and
                            // resumed runs (over-restricts rather than leaks).
                            Some(format!("case:{case}")),
                            Some(gate),
                        )
                        .map_err(|error| ForgeError::io("start MCP broker", error))?,
                    );
                    offered.push(json!({
                        "name": server.name,
                        "command": connector,
                        "args": [socket],
                        "env": [],
                    }));
                }
            }
            let confinement = workload::WorkloadConfinement {
                workspace_root: workspace.clone(),
                artifacts_root: artifacts,
                read_paths: workload::validate_read_paths(workload_read_paths, &[root]).map_err(
                    |error| ForgeError::Config {
                        class: "schema_error",
                        path: root.join("server.yaml"),
                        message: error.to_string(),
                    },
                )?,
                // SEC-06: pathname-socket reach is an explicit grant. The
                // workload reaches exactly the run's brokered MCP sockets
                // and the configured PostgreSQL socket directories — no
                // other pathname socket on the host.
                socket_paths: {
                    let mut granted = granted_socket_paths;
                    granted.extend(postgres.iter().map(|resource| resource.socket_dir.clone()));
                    workload::validate_socket_grants(&granted, &[root]).map_err(|error| {
                        ForgeError::Config {
                            class: "schema_error",
                            path: root.join("server.yaml"),
                            message: error.to_string(),
                        }
                    })?
                },
                network: sea_forge_sandbox::NetworkPosture::Denied,
            };
            let mut workload_env = spawn.env.clone();
            if let Some(control_ledger) = control_ledger.as_ref() {
                let engine = PolicyAuthorityEngine::new(bundle.clone())?;
                let registry =
                    crate::exposure::ExposureRegistry::open(root, "sea-forge-control-plane")?;
                let context = format!("case:{case}");
                let labels_now = || -> Result<std::collections::BTreeSet<String>, ForgeError> {
                    Ok(registry
                        .labels(&context)
                        .map_err(|error| ForgeError::Internal(error.to_string()))?
                        .into_iter()
                        .collect())
                };
                for resource in postgres {
                    let broker = crate::postgres::PostgresBroker::new(resource.clone()).map_err(
                        |error| ForgeError::Config {
                            class: "schema_error",
                            path: root.join("server.yaml"),
                            message: error.to_string(),
                        },
                    )?;
                    for scope in broker.offered_scopes().to_vec() {
                        // A context already holding labels this scope may
                        // not receive is never issued a session for it.
                        if !broker.scope_admits(&scope, &labels_now()?) {
                            control_ledger.commit_typed(
                                "database_session_refused",
                                vec![run.to_string()],
                                &json!({"resource": broker.name(), "scope": scope,
                                    "workload_uid": identity.host_uid,
                                    "reason": "exposure_not_permitted",
                                    "labels": labels_now()?}),
                                vec![],
                            )?;
                            continue;
                        }
                        let issued = broker
                            .issue(
                                &engine,
                                bundle,
                                actor,
                                control_ledger,
                                run,
                                &workspace,
                                &scope,
                                identity.host_uid,
                            )
                            .map_err(|error| ForgeError::Config {
                                class: "database_session_error",
                                path: root.join("server.yaml"),
                                message: error.to_string(),
                            })?;
                        if let Some(session) = issued {
                            workload_env.push((broker.env_key(&scope), session.conninfo()));
                            // Live access ends at expiry even mid-episode.
                            let reaper = broker.expiry_reaper(
                                &session,
                                root.to_path_buf(),
                                format!("dbsessions-{run}"),
                                run.to_string(),
                            );
                            let decision_id = session.decision_id.clone();
                            db_sessions
                                .push(
                                    &db_owner,
                                    &context,
                                    root.to_path_buf(),
                                    format!("dbsessions-{run}"),
                                    crate::postgres::PostgresBroker::new(resource.clone())
                                        .map_err(|error| ForgeError::Internal(error.to_string()))?,
                                    session,
                                    reaper,
                                )
                                .map_err(ForgeError::Internal)?;
                            // Direct database access exposes whatever the
                            // scope can read: label the case at grant time,
                            // after revoking every live session (this one
                            // included) the label is not permitted to reach.
                            if let Some(label) = broker.scope_exposure(&scope) {
                                db_sessions
                                    .transition(&registry, &context, label)
                                    .map_err(ForgeError::Internal)?;
                                registry
                                    .record(
                                        &context,
                                        label,
                                        &format!("postgres:{}/{scope}", broker.name()),
                                        &decision_id,
                                    )
                                    .map_err(|error| ForgeError::Internal(error.to_string()))?;
                            }
                        }
                    }
                }
            }
            let child = workload::spawn_interactive(
                &identity,
                &helper,
                &confinement,
                &spawn.argv,
                &workspace,
                &workload_env,
            )
            .map_err(isolation_error)?;
            workload_identity = Some(identity);
            workload_lifeline = child.lifeline;
            AcpSession::from_std_child(
                child.child,
                child.stdin,
                child.stdout,
                child.stderr,
                workspace.clone(),
                snapshot.max_response_bytes,
                snapshot
                    .max_request_bytes
                    .saturating_add(snapshot.max_response_bytes),
            )
            .map_err(ForgeError::Internal)?
            .with_mcp_servers(offered)
        }
        other => {
            return Err(ForgeError::Config {
                class: "unsupported_sandbox_class_error",
                path: root.join("server.yaml"),
                message: format!("ACP sandbox class '{other}' is unavailable"),
            });
        }
    };
    let cancel: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(cancel);
    let mediator = AcpAuthorityMediator {
        cancel: cancel.clone(),
        root: root.to_path_buf(),
        case_id: case.into(),
        run_id: run.into(),
        item_id: item.into(),
        entity: entity.into(),
        process: process.into(),
        // F-08: permission mediations are authority decisions for the
        // verified principal, so they carry its verified role.
        role: actor_role,
        bundle: Arc::new(bundle.clone()),
        timeout_secs: snapshot.timeout.as_secs(),
        decision_sequence: Arc::new(std::sync::atomic::AtomicUsize::new(3)),
        permission_broker,
        criteria,
        criteria_ref,
    };
    let per_turn = snapshot.timeout;
    // F-24: ledger scan for a prior continuation is blocking fs work.
    let resume_root = root.to_path_buf();
    let resume_case = case.to_string();
    let resume_item = item.to_string();
    let resume_snapshot_id = snapshot.id.clone();
    let prior_continuation = tokio::task::spawn_blocking(move || {
        latest_disconnected_continuation(
            &resume_root,
            &resume_case,
            &resume_item,
            &resume_snapshot_id,
        )
    })
    .await
    .map_err(|error| ForgeError::Internal(format!("continuation scan task panic: {error}")))??;
    let acp_outcome = session
        .run_episode_with_continuation(
            instruction,
            max_turns,
            per_turn,
            move || cancel(),
            &mediator,
            prior_continuation.as_deref(),
        )
        .await;
    let continuation_key = acp_outcome.continuation_key.clone();
    let claims = acp_outcome.claims.clone();
    // Credentials this episode issued to the workload are redacted from the
    // transcript like the HTTP path's endpoint credential: an agent that
    // echoes its connection string must not persist it in evidence.
    #[cfg(target_os = "linux")]
    let issued: Vec<String> = db_sessions.secrets(&db_owner);
    #[cfg(not(target_os = "linux"))]
    let issued: Vec<String> = Vec::new();
    let issued: Vec<&str> = issued.iter().map(String::as_str).collect();
    let mut outcome = acp_outcome_to_delegation(acp_outcome, &issued);
    let known_secrets: Vec<String> = issued.iter().map(|secret| (*secret).into()).collect();
    // F-24: the SWE_SEED harvest runs git subprocesses and walks the
    // workspace tree — keep that off the async worker.
    let harvest_snapshot = snapshot.clone();
    let harvest_workspace = workspace.clone();
    let harvest_run = run.to_string();
    let harvested = match tokio::task::spawn_blocking(move || {
        harvest_swe_seed(&harvest_snapshot, &harvest_workspace, &harvest_run)
    })
    .await
    {
        Ok(Ok(refs)) => refs,
        Ok(Err(_)) | Err(_) => {
            outcome.termination = DelegationTermination::EndpointError;
            outcome.error_subcode = Some("swe_seed_harvest_error".into());
            Vec::new()
        }
    };
    // Stop the brokers (killing their upstreams), revoke database sessions
    // (ending live backends), then release the slot.
    #[cfg(target_os = "linux")]
    drop(mcp_listeners);
    #[cfg(target_os = "linux")]
    if db_sessions.revoke_all(&db_owner, "episode_ended").is_err() {
        outcome.termination = DelegationTermination::EndpointError;
        outcome.error_subcode = Some("database_revocation_failed".into());
    }
    #[cfg(target_os = "linux")]
    drop(db_episode);
    // End the workload's namespace (any process the agent left behind), then
    // withdraw the slot UID's reach into this run's trees before the lock is
    // released and the UID can be issued again.
    #[cfg(target_os = "linux")]
    drop(workload_lifeline);
    #[cfg(target_os = "linux")]
    if workload_identity.is_some() {
        let run_dir = root.join("runs").join(run);
        for tree in ["workspace", "artifacts", "mcp"] {
            let path = run_dir.join(tree);
            if path.exists() && sea_forge_sandbox::workload::revoke_exclusive_access(&path).is_err()
            {
                outcome.termination = DelegationTermination::EndpointError;
                outcome.error_subcode = Some("workload_revocation_failed".into());
            }
        }
    }
    #[cfg(target_os = "linux")]
    drop(workload_identity);
    record_host_observation(
        root,
        [case, run, item],
        sandbox_class,
        executable,
        observation_parent,
        move || {
            let secrets: Vec<&str> = known_secrets.iter().map(String::as_str).collect();
            // Partial claims compare as an unfinished walk does: not at all.
            let after = if claims.truncated {
                acp_observation::Snapshot::default()
            } else {
                acp_observation::snapshot(&workspace)
            };
            let comparison =
                acp_observation::compare(&workspace, &before, &after, &claims.changed_paths());
            // Counts come from the raw names; every stored name is redacted.
            let counts = [
                comparison.changed_files.len(),
                comparison.claimed_not_observed.len(),
                comparison.observed_not_claimed.len(),
            ];
            let comparison = comparison.redacted(|name| redact_agent_text(name, &secrets));
            let agent = claims.agent.map(|(name, version)| {
                json!({
                    "name": redact_agent_text(name, &secrets),
                    "version": redact_agent_text(version, &secrets),
                })
            });
            (comparison, counts, agent)
        },
    )
    .await;
    Ok((outcome, continuation_key, harvested))
}

fn harvest_swe_seed(
    snapshot: &sea_forge_agent::EndpointSnapshot,
    workspace: &Path,
    run: &str,
) -> Result<Vec<String>, ForgeError> {
    let configured = |key: &str| {
        snapshot.env.iter().find_map(|entry| {
            entry
                .split_once('=')
                .filter(|(name, _)| *name == key)
                .map(|(_, value)| value.to_string())
        })
    };
    let repo = configured("SEA_FORGE_SWE_SEED_REPO");
    let expected_commit = configured("SEA_FORGE_SWE_SEED_COMMIT");
    match (&repo, &expected_commit) {
        (None, None) => return Ok(Vec::new()),
        (Some(_), Some(_)) => {}
        _ => {
            return Err(ForgeError::Input(
                "SWE_SEED repo and commit must be configured together".into(),
            ));
        }
    }
    let repo = std::fs::canonicalize(repo.unwrap())
        .map_err(|error| ForgeError::io("canonicalize SWE_SEED repo", error))?;
    let output = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&repo)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .output()
        .map_err(|error| ForgeError::io("verify SWE_SEED commit", error))?;
    let actual = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !output.status.success() || actual != expected_commit.unwrap() {
        return Err(ForgeError::Input("SWE_SEED commit mismatch".into()));
    }

    let harness = workspace.join(".agent-harness");
    // The workspace is workload-written: never follow a planted symlink.
    if !std::fs::symlink_metadata(&harness).is_ok_and(|meta| meta.file_type().is_dir()) {
        return Err(ForgeError::Input(
            "configured SWE_SEED run produced no .agent-harness evidence".into(),
        ));
    }
    let canonical_harness = std::fs::canonicalize(&harness)
        .map_err(|error| ForgeError::io("canonicalize SWE_SEED harness", error))?;
    let canonical_workspace = std::fs::canonicalize(workspace)
        .map_err(|error| ForgeError::io("canonicalize ACP workspace", error))?;
    let mut pending = vec![harness];
    let mut files = Vec::new();
    while let Some(path) = pending.pop() {
        for entry in std::fs::read_dir(&path)
            .map_err(|error| ForgeError::io("read SWE_SEED harness", error))?
        {
            let entry = entry.map_err(|error| ForgeError::io("read SWE_SEED entry", error))?;
            let metadata = entry
                .file_type()
                .map_err(|error| ForgeError::io("read SWE_SEED entry type", error))?;
            if metadata.is_symlink() {
                return Err(ForgeError::UnsafePath(
                    "SWE_SEED evidence may not contain symlinks".into(),
                ));
            }
            if metadata.is_dir() {
                pending.push(entry.path());
            } else if metadata.is_file() {
                files.push(entry.path());
                if files.len() > 64 {
                    return Err(ForgeError::Input(
                        "SWE_SEED evidence exceeds 64 files".into(),
                    ));
                }
            }
        }
    }
    files.sort();
    let mut refs = Vec::with_capacity(files.len());
    for path in files {
        let canonical = std::fs::canonicalize(&path)
            .map_err(|error| ForgeError::io("canonicalize SWE_SEED evidence", error))?;
        if !canonical.starts_with(&canonical_harness) {
            return Err(ForgeError::UnsafePath(
                "SWE_SEED evidence escaped .agent-harness".into(),
            ));
        }
        // Bound the read by the opened file itself (no symlink, regular
        // file, apparent size) so a sparse or swapped file cannot make the
        // launcher allocate more than the limit.
        let file = {
            #[cfg(unix)]
            use std::os::unix::fs::OpenOptionsExt;
            #[cfg(windows)]
            use std::os::windows::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(no_follow_open_flag())
                .open(&canonical)
                .map_err(|error| ForgeError::io("open SWE_SEED evidence", error))?
        };
        let metadata = file
            .metadata()
            .map_err(|error| ForgeError::io("stat SWE_SEED evidence", error))?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
            if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                return Err(ForgeError::UnsafePath(
                    "SWE_SEED evidence is a reparse point".into(),
                ));
            }
        }
        if !metadata.is_file() || metadata.len() > 1_048_576 {
            return Err(ForgeError::Input(
                "SWE_SEED evidence file exceeds 1 MiB".into(),
            ));
        }
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut std::io::Read::take(file, 1_048_577), &mut bytes)
            .map_err(|error| ForgeError::io("read SWE_SEED evidence", error))?;
        if bytes.len() > 1_048_576 {
            return Err(ForgeError::Input(
                "SWE_SEED evidence file exceeds 1 MiB".into(),
            ));
        }
        let relative = canonical
            .strip_prefix(&canonical_workspace)
            .map_err(|_| ForgeError::UnsafePath("invalid SWE_SEED evidence path".into()))?;
        refs.push(format!(
            "{run}:{}:sha256:{}",
            relative.to_string_lossy(),
            hex::encode(Sha256::digest(&bytes))
        ));
    }
    Ok(refs)
}

fn latest_disconnected_continuation(
    root: &Path,
    case: &str,
    item: &str,
    endpoint: &str,
) -> Result<Option<String>, ForgeError> {
    let ledger = LedgerStream::open(root, format!("case-{case}"), "sea-forge-agent")?;
    let entries = ledger.read_entries()?;
    for session in entries
        .iter()
        .rev()
        .filter(|entry| entry.record_kind == "acp_session")
    {
        if session.payload["plan_item_id"].as_str() != Some(item)
            || session.payload["endpoint_ref"].as_str() != Some(endpoint)
        {
            continue;
        }
        let Some(session_run) = session.payload["run_id"].as_str() else {
            continue;
        };
        let disconnected = entries.iter().any(|entry| {
            entry.record_kind == "settlement"
                && entry.payload["run_id"].as_str() == Some(session_run)
                && entry.payload["basis"]
                    .as_array()
                    .is_some_and(|basis| basis.iter().any(|value| value == "acp_disconnect"))
        });
        if disconnected {
            return Ok(session.payload["continuation_key"]
                .as_str()
                .map(str::to_owned));
        }
    }
    Ok(None)
}
/// The comparison, its three counts, and the agent's claimed name and version.
type HostComparison = (
    acp_observation::Comparison,
    [usize; 3],
    Option<serde_json::Value>,
);

/// Record what the host saw in one ACP episode (#121). Everything the agent can
/// word, file names included, goes to the details file: the ledger refuses text
/// that looks like a secret, and an agent must not be able to trigger that. A
/// failure here is logged and leaves the episode's own evidence untouched.
async fn record_host_observation(
    root: &Path,
    [case, run, item]: [&str; 3],
    sandbox_class: &str,
    executable: Option<acp_observation::Executable>,
    parent: String,
    observe: impl FnOnce() -> HostComparison + Send + 'static,
) {
    const DETAILS: &str = "acp-host-observation.json";
    let details_path = root.join("runs").join(run).join(DETAILS);
    let observed = tokio::task::spawn_blocking(move || {
        let (workspace, counts, claimed_agent) = observe();
        let details = json!({"claimed_agent": claimed_agent, "workspace": &workspace});
        let sha256 = acp_observation::write_details(&details_path, &details);
        (workspace.complete, counts, sha256)
    })
    .await;
    let committed = observed.map_err(|error| error.to_string()).and_then(
        |(complete, [changed, unobserved, unclaimed], details_sha256)| {
            LedgerStream::open(root, format!("case-{case}"), "sea-forge-agent")
                .and_then(|ledger| {
                    ledger.commit_typed(
                        "acp_host_observation",
                        vec![case.into(), run.into(), item.into()],
                        &json!({
                            "version": "0.1",
                            "case_id": case,
                            "run_id": run,
                            "plan_item_id": item,
                            "sandbox_class": sandbox_class,
                            "executable": executable,
                            "complete": complete,
                            "changed_files": changed,
                            "claimed_not_observed": unobserved,
                            "observed_not_claimed": unclaimed,
                            "details_ref": details_sha256
                                .as_ref()
                                .map(|_| format!("runs/{run}/{DETAILS}")),
                            "details_sha256": details_sha256,
                        }),
                        vec![parent],
                    )
                })
                .map_err(|error| error.to_string())
        },
    );
    if let Err(error) = committed {
        tracing::warn!(run_id = %run, %error, "ACP host observation was not recorded");
    }
}

/// Agent-supplied text through the transcript's own redaction.
fn redact_agent_text(content: String, known_secrets: &[&str]) -> String {
    let entry = sea_forge_agent::TranscriptEntry {
        role: "tool".into(),
        content,
    };
    sea_forge_agent::produce_transcript(&[entry], known_secrets)
        .entries
        .swap_remove(0)
        .content
}

/// Map an ACP driver outcome to the shared delegation outcome shape so the
/// common evidence/settlement postamble treats HTTP and ACP uniformly.
fn acp_outcome_to_delegation(
    outcome: sea_forge_agent::AcpOutcome,
    known_secrets: &[&str],
) -> sea_forge_agent::DelegationOutcome {
    let raw_entries: Vec<sea_forge_agent::TranscriptEntry> = outcome
        .transcript
        .iter()
        .map(|(role, content)| sea_forge_agent::TranscriptEntry {
            role: role.clone(),
            content: content.clone(),
        })
        .collect();
    // Route ACP through the SAME shared producer as HTTP: redact against the
    // sentinel corpus, canonicalize, and hash the exact canonical bytes BEFORE
    // any summary or artifact is derived. Previously ACP transcripts reached
    // hashing/storage with no redaction at all.
    let produced = sea_forge_agent::produce_transcript(&raw_entries, known_secrets);
    let entries = produced.entries;
    let sha = produced.sha256;
    let tool_calls = entries.iter().filter(|e| e.role == "tool").count() as u32;
    let final_excerpt = entries
        .iter()
        .rev()
        .find(|e| e.role == "assistant")
        .map(|e| {
            if e.content.len() <= 200 {
                e.content.clone()
            } else {
                // Respect char boundaries when truncating redacted UTF-8.
                let mut end = 200;
                while !e.content.is_char_boundary(end) {
                    end -= 1;
                }
                format!("{}...", &e.content[..end])
            }
        })
        .unwrap_or_default();
    let termination = match outcome.termination {
        sea_forge_agent::AcpTermination::Completed => DelegationTermination::Completed,
        sea_forge_agent::AcpTermination::Cancelled => DelegationTermination::Cancelled,
        sea_forge_agent::AcpTermination::Disconnect => DelegationTermination::AcpDisconnect,
        sea_forge_agent::AcpTermination::EndpointError => DelegationTermination::EndpointError,
        sea_forge_agent::AcpTermination::TurnCapExceeded => DelegationTermination::TurnCapExceeded,
    };
    let error_subcode = match outcome.termination {
        sea_forge_agent::AcpTermination::Disconnect => Some("acp_disconnect".into()),
        sea_forge_agent::AcpTermination::EndpointError => Some("acp_spawn_error".into()),
        _ => None,
    };
    // The final output flows into the settlement result; redact it through the
    // same corpus so a sentinel cannot leak via the result surface either.
    let final_output = outcome.final_output.map(|text| {
        sea_forge_agent::produce_transcript(
            &[sea_forge_agent::TranscriptEntry {
                role: "assistant".into(),
                content: text,
            }],
            &[],
        )
        .entries
        .swap_remove(0)
        .content
    });
    sea_forge_agent::DelegationOutcome {
        termination,
        turns_used: outcome.turns_used,
        final_output,
        transcript_sha256: sha,
        summary: TranscriptSummary {
            turn_count: outcome.turns_used,
            tool_calls,
            final_excerpt,
        },
        transcript: entries,
        error_subcode,
    }
}

/// Durable record of one ACP permission request and its SEA decision
/// (spec §10.4: bound to session episode, run, item, exact requested action,
/// and the authority decision). Appended to the case ledger whether the
/// request is granted or denied.
#[derive(Serialize)]
struct AcpPermissionRecord {
    version: &'static str,
    permission_id: String,
    case_id: String,
    run_id: String,
    plan_item_id: String,
    session_id: String,
    tool_call_id: String,
    tool_kind: String,
    options: Vec<(String, String)>,
    authority_decision_ref: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    approval_id: Option<String>,
    verdict: String,
    decided_at: String,
    raw_sha256: String,
}

/// Server-side ACP permission mediator: every `session/request_permission` is
/// turned into a canonical `sandbox_execution` authority decision and a durable
/// `permission_request` record before the driver responds to the agent.
///
/// Allow ⇒ select the first `allow_*` option; Deny/Escalate ⇒ `reject_once`
/// (portable path resolves immediately; a full approval-suspend channel plugs
/// in here without changing the driver contract).
struct AcpAuthorityMediator {
    /// Whether the agent has been stopped. Nobody's answer is awaited for it then,
    /// and the question is closed on record as not granted.
    cancel: Arc<dyn Fn() -> bool + Send + Sync>,
    root: std::path::PathBuf,
    case_id: String,
    run_id: String,
    item_id: String,
    entity: String,
    #[allow(dead_code)]
    process: String,
    /// The verified role of the delegating principal (F-08); every mediated
    /// permission decision is evaluated for this role.
    role: ActorRole,
    bundle: Arc<AuthorityPolicyBundle>,
    timeout_secs: u64,
    decision_sequence: Arc<std::sync::atomic::AtomicUsize>,
    permission_broker: Option<AcpApprovalBroker>,
    criteria: sea_forge_core::types::SettlementCriteriaRecord,
    criteria_ref: sea_forge_ledger::CommittedRecordRef,
}

pub(crate) fn append_approval_view(
    root: &Path,
    approval: &ApprovalRequest,
) -> Result<(), ForgeError> {
    // F-25.l: one owner for the journal write — the core helper appends
    // record+newline in a single write, so a concurrent approval.list can
    // never observe a torn line.
    sea_forge_core::approvals::append(root, approval)
}

impl AcpPermissionMediator for AcpAuthorityMediator {
    fn mediate<'a>(
        &'a self,
        request: sea_forge_agent::AcpPermissionRequest,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = PermissionDecision> + Send + 'a>> {
        Box::pin(async move {
            let mapped =
                sea_forge_agent::acp::KNOWN_TOOL_KINDS.contains(&request.tool_kind.as_str());
            let raw_sha256 = format!(
                "sha256:{}",
                hex::encode(Sha256::digest(
                    serde_json::to_vec(&request.raw).unwrap_or_default()
                ))
            );
            let action = AuthorityAction::Reserved {
                resource_type: "sandbox_execution".into(),
                resource_id: request.tool_kind.clone(),
                parameters: json!({
                    "tool_call_id": request.tool_call_id,
                    "tool_kind": request.tool_kind,
                    "title": request.title,
                    "options": request.options,
                    "raw_sha256": raw_sha256,
                }),
            };
            let engine = match PolicyAuthorityEngine::new((*self.bundle).clone()) {
                Ok(e) => e,
                Err(_) => return deny_once(&request),
            };
            let actor = Actor {
                actor_id: self.entity.clone(),
                role: self.role.clone(),
            };
            let binding = self
                .bundle
                .resolve_identity(&actor.actor_id, actor.role.clone());
            let ledger = match LedgerStream::open(
                &self.root,
                format!("case-{}", self.case_id),
                "sea-forge-agent",
            ) {
                Ok(l) => l,
                Err(_) => return deny_once(&request),
            };
            let sequence = self
                .decision_sequence
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let decision = match engine.evaluate(AuthorityEvaluation {
                actor: &actor,
                binding,
                run_id: &self.run_id,
                case_id: &self.case_id,
                plan_item_id: &self.item_id,
                sequence,
                action: &action,
                workspace_root: &self.root,
                evidence_refs: vec![],
                artifacts_root: None,
                timeout_secs: Some(self.timeout_secs),
                env_keys: Default::default(),
                opa_candidate: None,
                environment: None,
            }) {
                Ok(d) => d,
                Err(_) => return deny_once(&request),
            };
            let decision_ref = match commit_view(
                &ledger,
                "authority_decision",
                vec![
                    self.case_id.clone(),
                    self.run_id.clone(),
                    self.item_id.clone(),
                    "sandbox_execution".into(),
                ],
                &decision,
                &self
                    .root
                    .join("runs")
                    .join(&self.run_id)
                    .join(format!("acp-permission-{}.json", request.tool_call_id)),
                vec![],
            ) {
                Ok(r) => r,
                Err(_) => return deny_once(&request),
            };
            let permission_id = match random_id("acp") {
                Ok(id) => id,
                Err(_) => return deny_once(&request),
            };
            let mut approval = None;
            let mut approval_receiver = None;
            if decision.verdict == Verdict::Escalate {
                let count = match ledger.read_entries() {
                    Ok(entries) => entries
                        .iter()
                        .filter(|entry| entry.record_kind == "approval_request")
                        .count(),
                    Err(_) => return deny_once(&request),
                };
                let requested_at = sea_forge_core::timefmt::now();
                let request_record = ApprovalRequest {
                    version: RECORD_VERSION.into(),
                    approval_id: ids::seq_id("apr", 4, count + 1),
                    run_id: self.run_id.clone(),
                    case_id: self.case_id.clone(),
                    decision_id: decision.decision_id.clone(),
                    plan_item_id: self.item_id.clone(),
                    criteria_ref: Some(self.criteria.criteria_id.clone()),
                    criteria_sha256: Some(self.criteria.criteria_sha256.clone()),
                    criteria_record_hash: Some(self.criteria.criteria_record_hash.clone()),
                    job_contract_ref: None,
                    requested_at: sea_forge_core::timefmt::to_rfc3339(requested_at),
                    expires_at: sea_forge_core::timefmt::to_rfc3339(
                        requested_at + time::Duration::seconds(self.timeout_secs as i64),
                    ),
                    status: ApprovalStatus::Pending,
                    resolved_by: None,
                    resolved_at: None,
                    note: Some(format!(
                        "ACP permission request: {} ({})",
                        request.tool_kind, request.tool_call_id
                    )),
                };
                if let Some(broker) = &self.permission_broker {
                    approval_receiver =
                        Some(broker.register(request_record.approval_id.clone()).await);
                }
                if ledger
                    .commit_typed(
                        "approval_request",
                        vec![self.case_id.clone(), request_record.approval_id.clone()],
                        &request_record,
                        vec![decision_ref.entry_ulid().into()],
                    )
                    .is_err()
                    || append_approval_view(&self.root, &request_record).is_err()
                {
                    if let Some(broker) = &self.permission_broker {
                        let _ = broker.resolve(&request_record.approval_id).await;
                    }
                    return deny_once(&request);
                }
                approval = Some(request_record);
            }
            let record = AcpPermissionRecord {
                version: "0.2",
                permission_id: permission_id.clone(),
                case_id: self.case_id.clone(),
                run_id: self.run_id.clone(),
                plan_item_id: self.item_id.clone(),
                session_id: request.session_id.clone(),
                tool_call_id: request.tool_call_id.clone(),
                tool_kind: request.tool_kind.clone(),
                options: request.options.clone(),
                authority_decision_ref: decision_ref.entry_ulid().into(),
                approval_id: approval.as_ref().map(|value| value.approval_id.clone()),
                verdict: if mapped {
                    format!("{:?}", decision.verdict).to_lowercase()
                } else {
                    "deny_unmapped".into()
                },
                decided_at: sea_forge_core::timefmt::now_rfc3339(),
                raw_sha256,
            };
            if commit_view(
                &ledger,
                "permission_request",
                vec![
                    self.case_id.clone(),
                    self.run_id.clone(),
                    self.item_id.clone(),
                    permission_id.clone(),
                ],
                &record,
                &self
                    .root
                    .join("runs")
                    .join(&self.run_id)
                    .join(format!("permission-{}.json", request.tool_call_id)),
                vec![decision_ref.entry_ulid().into()],
            )
            .is_err()
            {
                return deny_once(&request);
            }
            if !mapped {
                return deny_once(&request);
            }
            match decision.verdict {
                Verdict::Allow => {
                    if let Some((id, _)) =
                        request.options.iter().find(|(_, k)| k.starts_with("allow"))
                    {
                        PermissionDecision::Allow {
                            option_id: id.clone(),
                        }
                    } else {
                        deny_once(&request)
                    }
                }
                Verdict::Escalate => {
                    let signalled = match approval_receiver {
                        Some(receiver) => {
                            let answer = unless_cancelled(
                                &*self.cancel,
                                tokio::time::timeout(
                                    std::time::Duration::from_secs(self.timeout_secs),
                                    receiver,
                                ),
                            )
                            .await;
                            matches!(answer, Some(Ok(Ok(()))))
                        }
                        None => false,
                    };
                    let mut effective_granted = false;
                    if let Some(mut approval) = approval {
                        let resolved = signalled.then(|| {
                            ledger.read_entries().ok().and_then(|entries| {
                                entries
                                    .iter()
                                    .cloned()
                                    .rev()
                                    .find(|entry| {
                                        entry.record_kind == "approval_resolution"
                                            && entry.payload["approval_id"].as_str()
                                                == Some(approval.approval_id.as_str())
                                    })
                                    .and_then(|entry| {
                                        serde_json::from_value::<ApprovalRequest>(
                                            entry.payload.clone(),
                                        )
                                        .ok()
                                        .map(|record| (record, entry.committed_ref()))
                                    })
                            })
                        });
                        if let Some(Some((resolved, resolution_ref))) = resolved {
                            if resolved.status == ApprovalStatus::Approved {
                                effective_granted = engine
                                    .grant_after_approval(
                                        &decision,
                                        &decision_ref,
                                        &action,
                                        &resolved,
                                        &resolution_ref,
                                        &self.criteria,
                                        &self.criteria_ref,
                                        None,
                                        &ledger,
                                    )
                                    .and_then(|grant| {
                                        grant.authorize(
                                            &action,
                                            &self.run_id,
                                            &self.item_id,
                                            &self.root,
                                        )
                                    })
                                    .is_ok();
                            }
                            approval = resolved;
                        }
                        let resolution = json!({
                            "permission_id": permission_id,
                            "approval_id": approval.approval_id,
                            "granted": effective_granted,
                            "resolved_at": approval.resolved_at,
                        });
                        if ledger
                            .commit_typed(
                                "permission_resolution",
                                vec![self.case_id.clone(), self.run_id.clone()],
                                &resolution,
                                vec![decision_ref.entry_ulid().into()],
                            )
                            .is_err()
                        {
                            return deny_once(&request);
                        }
                    }
                    if effective_granted {
                        request
                            .options
                            .iter()
                            .find(|(_, kind)| kind.starts_with("allow"))
                            .map_or_else(
                                || deny_once(&request),
                                |(id, _)| PermissionDecision::Allow {
                                    option_id: id.clone(),
                                },
                            )
                    } else {
                        deny_once(&request)
                    }
                }
                Verdict::Deny => deny_once(&request),
            }
        })
    }
}

/// Open flag that refuses to follow a final symlink: `O_NOFOLLOW` on Unix,
/// `FILE_FLAG_OPEN_REPARSE_POINT` on Windows (where the reparse check follows).
#[cfg(unix)]
fn no_follow_open_flag() -> i32 {
    rustix::fs::OFlags::NOFOLLOW.bits() as i32
}

/// See the Unix variant.
#[cfg(windows)]
fn no_follow_open_flag() -> u32 {
    0x0020_0000
}

/// `submit_swe_seed_declaration` driven end to end against a SWE_SEED command that starts and then fails. The
/// command is the policy's own `settlement_authorities` entry, so no transport fake is needed.
#[cfg(all(test, unix))]
mod started_command_failure_tests {
    use super::*;
    use sea_forge_authority::cep::{
        settlement_approval_id, settlement_pending_records, settlement_status, CepAuthorityService,
        SettlementStatus,
    };
    use sea_forge_core::types::{
        ActorRole, CriteriaDerivation, DelegationTermination, DerivationMethod, OriginRef,
        OriginRefKind, OriginRole, SettlementCriteria, SettlementCriteriaRecord, TranscriptSummary,
    };
    use std::os::unix::fs::PermissionsExt;

    fn digest<T: serde::Serialize>(value: &T) -> String {
        format!(
            "sha256:{}",
            hex::encode(Sha256::digest(serde_json::to_vec(value).unwrap()))
        )
    }

    fn criteria() -> SettlementCriteriaRecord {
        let body = SettlementCriteria {
            require_exit_zero: true,
            ..Default::default()
        };
        let mut record = SettlementCriteriaRecord {
            version: "0.2".into(),
            criteria_id: "crit_started_failure".into(),
            criteria_sha256: digest(&body),
            criteria: body,
            origin_refs: vec![OriginRef {
                kind: OriginRefKind::ImplementationDefined,
                reference: "started-command-failure-test".into(),
                sha256: "sha256:origin".into(),
                role: OriginRole::AcceptanceSource,
                evidence_refs: vec![],
                domain_model_ref: None,
            }],
            derivation: CriteriaDerivation {
                method: DerivationMethod::ImplementationDefined,
                actor_ref: "agent-x".into(),
                producer_ref: None,
                rationale: "fixture".into(),
            },
            declared_at: "2026-07-15T00:00:00Z".into(),
            criteria_record_hash: String::new(),
        };
        record.criteria_record_hash = digest(&record);
        record
    }

    fn evidence() -> TranscriptEvidence {
        TranscriptEvidence {
            run_id: "run-1".into(),
            endpoint_ref: "endpoint".into(),
            turns_used: 1,
            termination: DelegationTermination::Completed,
            transcript_sha256: "sha256:transcript".into(),
            summary: TranscriptSummary {
                turn_count: 1,
                tool_calls: 0,
                final_excerpt: String::new(),
            },
            artifact_ref: None,
            harvested_refs: vec!["proof-1".into()],
        }
    }

    async fn submit(root: &Path, caller: &Actor) -> Result<(), ForgeError> {
        submit_swe_seed_declaration(
            None,
            root,
            "policy.yaml",
            "agent-x",
            "case-1",
            "run-1",
            "item-1",
            &criteria(),
            &evidence(),
            "entry-ulid-1",
            "set-1",
            "2026-07-15T00:00:01Z",
            caller,
        )
        .await
    }

    #[tokio::test]
    async fn a_started_command_that_fails_keeps_the_claim_and_a_second_submit_does_not_call_it_again(
    ) {
        let root = tempfile::tempdir().unwrap();
        let marker = root.path().join("authority-calls");
        let command = root.path().join("authority.sh");
        // Starts (records one line), then exits nonzero.
        std::fs::write(
            &command,
            format!(
                "#!/bin/sh\necho call >> {}\ncat >/dev/null\nexit 1\n",
                marker.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&command, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(
            root.path().join("policy.yaml"),
            format!(
                "version: \"0.1\"\nsettlement_authorities:\n  - authority_ref: swe_seed_test\n    adapter: swe_seed\n    command: [\"{}\"]\n    timeout_secs: 10\n    trust_anchor_ref: test-anchor\n    declarer_actor_id: swe_seed_verifier\n    permitted_declarer_roles: [R-AA]\n    standing_basis: test-attested-verifier\n    may_issue_strong: true\nrules:\n  - name: external-settlement\n    verdict: allow\n    requires_approval: true\n    actor_role: service\n    operation_kind: settlement_declaration\n    boundary_constraints:\n      settlement_authority_class: [external]\n  - name: approve\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n",
                command.display()
            ),
        )
        .unwrap();
        let caller = Actor {
            actor_id: "agent-x".into(),
            role: ActorRole::Service,
        };
        // First submit: held for approval, the command is never started.
        let held = submit(root.path(), &caller).await.unwrap_err();
        assert!(
            format!("{held:?}").contains("settlement_approval_pending"),
            "{held:?}"
        );
        assert!(!marker.exists());
        // A different operator approves through the real resolution path.
        let bundle = AuthorityPolicyBundle::load(&root.path().join("policy.yaml")).unwrap();
        let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
        let worlds = sea_forge_domainforge::WorldRegistry::new();
        let pending_id = settlement_pending_records(root.path()).unwrap()[0]
            .pending_id
            .clone();
        CepAuthorityService {
            engine: &engine,
            bundle: &bundle,
            worlds: &worlds,
            root: root.path(),
            approval_ttl: time::Duration::hours(24),
            criteria: sea_forge_authority::cep::SettlementCriteria::default(),
        }
        .resolve_approval(
            &settlement_approval_id(&pending_id),
            true,
            &Actor {
                actor_id: "approver-y".into(),
                role: ActorRole::Operator,
            },
        )
        .unwrap();
        // The claim is taken, the command starts and fails: the lease is kept.
        let failed = submit(root.path(), &caller).await.unwrap_err();
        assert!(
            format!("{failed:?}").contains("settlement_authority_call_failed"),
            "{failed:?}"
        );
        let calls = || std::fs::read_to_string(&marker).map_or(0, |text| text.lines().count());
        assert_eq!(calls(), 1);
        assert_eq!(
            settlement_status(root.path(), &pending_id).unwrap(),
            SettlementStatus::Resuming { attempt: 1 },
            "a started command that failed keeps the claim open"
        );
        // The held claim blocks a second submit before it reaches the authority.
        assert!(submit(root.path(), &caller).await.is_err());
        assert_eq!(calls(), 1, "a held claim must not call the authority twice");
    }
}
