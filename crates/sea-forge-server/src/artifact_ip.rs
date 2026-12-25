//! Governed SFWP handlers for the artifact-IP pipeline (IP-2):
//! `artifact_submit`, `artifact_register`, `artifact_transition`, `artifact_verify`, and
//! `artifact_attest`.
//!
//! All mutating verbs require a verified socket identity and evaluate authority
//! against the cell's active/configured policy bundle (never a client-supplied
//! arbitrary filesystem path). `artifact_verify` is a read-only inspect verb.

use crate::config::ServerConfig;
use sea_forge_artifact_ip::{
    append_artifact_evidence, append_registration, append_transition, attest,
    authorize_attestation, authorize_transition, canonical_transition_action,
    commit_pending_transition, current_artifact_pin, evidence_content_sha256, load_ledger_records,
    pin_artifact_cas, read_gate_profile, registrable_artifacts, resolve_gate_profile,
    seal_pending_transition, stored_gate_profiles, validate_proposal_before_transform,
    verified_artifacts, ArtifactCandidate, ArtifactGateProfile, ArtifactPinInput,
    AttestationPolicy, DefaultArtifactAttestor, PendingArtifactTransition, TransitionInput,
    TransitionKind, TransitionProposal, TransitionToken, VerifiedArtifactRegistrationInput,
    VerifiedArtifacts, M8_RECORD_VERSION,
};
use sea_forge_authority::{AuthorityEvaluation, AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_case_runner::{
    case_ops::{
        append_case_event, append_case_run_event,
        mediation::{self, AuthorityContext},
    },
    write_json, CaseRunner,
};
use sea_forge_core::{
    errors::ForgeError,
    ids,
    types::{
        Actor, ActorRole, ApprovalRequest, ApprovalStatus, ArtifactDescriptor, ArtifactProducer,
        ArtifactStage, ArtifactType, AuthorityAction, Case, CasePlan, CaseState, EvidenceKind,
        ExecutionRequest, ExecutionResult, ExecutionStatus, Intent, ItemKind, ItemMarkers,
        LifecycleContainment, Operation, OriginRefKind, PlanItem, ReviewStatus, SettlementClaim,
        SettlementCriteria, SettlementStatus, TraceKind, Verdict,
    },
    RECORD_VERSION,
};
use sea_forge_ledger::{types::payload_hash, LedgerStream};
use sea_forge_planner::case_engine::validate_proposal;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const TRANSITION_TIMEOUT_SECS: u64 = 60;

#[derive(Deserialize)]
struct ArtifactRegisterPayload {
    evidence_id: String,
    name: String,
    version: String,
    #[serde(default)]
    rights_profile_ref: Option<String>,
    /// The case the work belongs to. Left out, it is the run or submission that made it.
    #[serde(default)]
    case_id: String,
    #[serde(default)]
    derived_from: Vec<String>,
    #[serde(default)]
    created_at: Option<String>,
}

/// Where work an operator submitted is kept, one folder per submission. It is not a run:
/// nothing was executed, and no reader may take it for one.
pub(crate) const SUBMISSIONS: &str = "submissions";
/// The same ceiling `artifact_get` reads back.
const MAX_SUBMISSION_BYTES: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArtifactSubmitPayload {
    name: String,
    artifact_type: ArtifactType,
    content: String,
    license: String,
    /// What the work was made from: file revisions, page addresses, record IDs.
    #[serde(default)]
    source_refs: Vec<String>,
}

pub(crate) struct AttestParams {
    pub artifact_id: String,
    pub ledger: String,
    pub degraded_mode: String,
    pub requester_role: String,
    pub approver_role: String,
    pub degraded_controls: Vec<String>,
}

fn resolve_cell_policy(config: &ServerConfig, root: &Path) -> Result<PathBuf, ForgeError> {
    let active = root.join(crate::active_policy::ACTIVE_POLICY);
    if active.is_file() {
        return Ok(active);
    }
    if !config.cep_authority.policy.trim().is_empty() {
        return crate::agent_probe::resolve_policy_path(root, &config.cep_authority.policy);
    }
    let local = root.join("policy.yaml");
    if local.is_file() {
        return Ok(local);
    }
    Err(ForgeError::Config {
        class: "policy_not_configured",
        path: active,
        message: "no active or configured cell policy bundle is installed".into(),
    })
}

fn parse_transition_kind(kind: &str) -> Result<TransitionKind, ForgeError> {
    match kind.trim().to_ascii_lowercase().as_str() {
        "synthesize" => Ok(TransitionKind::Synthesize),
        "productize" => Ok(TransitionKind::Productize),
        "capitalize" => Ok(TransitionKind::Capitalize),
        "demote" => Ok(TransitionKind::Demote),
        other => Err(ForgeError::Input(format!(
            "artifact_transition_error: unknown transition kind {other:?}"
        ))),
    }
}

fn unique_operation_id(tokens: &[TransitionToken]) -> Result<String, ForgeError> {
    for _ in 0..16 {
        let a = ids::random_id("op")?;
        let b = ids::random_id("x")?;
        let c = ids::random_id("x")?;
        let d = ids::random_id("x")?;
        let candidate = format!(
            "{a}{}{}{}",
            b.trim_start_matches("x_"),
            c.trim_start_matches("x_"),
            d.trim_start_matches("x_"),
        );
        if !tokens
            .iter()
            .any(|token| token.operation_id.as_deref() == Some(candidate.as_str()))
        {
            return Ok(candidate);
        }
    }
    Err(ForgeError::Internal(
        "could not allocate a unique transition operation_id".into(),
    ))
}

fn load_item_environment(
    root: &Path,
    item: &PlanItem,
) -> Result<Option<sea_forge_sandbox::environment::EnvironmentSpec>, ForgeError> {
    item.environment
        .as_deref()
        .map(|reference| sea_forge_sandbox::environment::load_pinned_environment(root, reference))
        .transpose()
}

fn resolve_item_evaluator(
    item: &PlanItem,
    environment: Option<&sea_forge_sandbox::environment::EnvironmentSpec>,
) -> Result<Option<(String, sea_forge_sandbox::environment::Evaluator)>, ForgeError> {
    item.settlement_criteria
        .evaluator
        .as_deref()
        .map(|reference| {
            let (environment_ref, evaluator_name) =
                reference.rsplit_once('.').ok_or_else(|| {
                    ForgeError::Input(format!("invalid evaluator reference {reference}"))
                })?;
            if item.environment.as_deref() != Some(environment_ref) {
                return Err(ForgeError::Config {
                    class: "environment_unavailable",
                    path: PathBuf::new(),
                    message: format!("evaluator {reference} is outside item environment"),
                });
            }
            let evaluator = environment
                .ok_or_else(|| ForgeError::Config {
                    class: "environment_unavailable",
                    path: PathBuf::new(),
                    message: format!("environment {environment_ref} was not loaded"),
                })?
                .evaluators
                .get(evaluator_name)
                .cloned()
                .ok_or_else(|| ForgeError::Config {
                    class: "environment_unavailable",
                    path: PathBuf::new(),
                    message: format!("evaluator {reference} not declared"),
                })?;
            Ok((reference.to_owned(), evaluator))
        })
        .transpose()
}

fn transition_plan(
    plan_id: &str,
    input: &TransitionInput,
    profile: &ArtifactGateProfile,
) -> Result<CasePlan, ForgeError> {
    let [evaluator] = profile.evaluator_refs.as_slice() else {
        return Err(ForgeError::Plan {
            class: "artifact_gate_error",
            message: "transition profile must declare exactly one evaluator".into(),
        });
    };
    let (environment, _) = evaluator.rsplit_once('.').ok_or_else(|| ForgeError::Plan {
        class: "artifact_gate_error",
        message: format!("invalid profile evaluator reference {evaluator}"),
    })?;
    if !profile.evaluator_thresholds.contains_key(evaluator) {
        return Err(ForgeError::Plan {
            class: "artifact_gate_error",
            message: format!("profile evaluator {evaluator} has no threshold"),
        });
    }
    Ok(CasePlan {
        version: RECORD_VERSION.into(),
        plan_id: plan_id.into(),
        case_id: "case_transition_proposal".into(),
        run_id: "run_transition_proposal".into(),
        intent_id: "int_transition_proposal".into(),
        template_ref: None,
        job_contract_ref: None,
        items: vec![PlanItem {
            external_ref: None,
            plan_item_id: "transition".into(),
            name: format!(
                "{:?} {:?} {} through {}",
                input.transition_kind, input.mode, input.result_artifact_id, profile.profile_ref
            ),
            operations: vec![],
            entry_criteria: vec![],
            entry_criteria_mode: Default::default(),
            exit_criteria: vec![],
            settlement_criteria: SettlementCriteria {
                require_approval: profile.requires_approval
                    || profile.required_settlement_strength.as_deref() == Some("strong"),
                evaluator: Some(evaluator.clone()),
                ..Default::default()
            },
            settlement_criteria_ref: None,
            item_kind: ItemKind::SandboxedTask,
            sandbox_class: Some("local".into()),
            parent_stage: None,
            markers: ItemMarkers {
                required: true,
                ..Default::default()
            },
            max_instances: 1,
            depends_on: vec![],
            environment: Some(environment.into()),
            proposed_by: None,
        }],
    })
}

/// Artifact verbs that change state are an operator's decision. The authority
/// mediation below them evaluates its caller as an operator, so any other
/// verified identity, such as a service or an agent, is refused here.
fn require_operator(caller: &Actor) -> Result<(), ForgeError> {
    if caller.role == ActorRole::Operator {
        return Ok(());
    }
    Err(ForgeError::Plan {
        class: "artifact_operator_required",
        message: format!(
            "{} is not an operator; only an operator may change artifact state",
            caller.actor_id
        ),
    })
}

/// SFWP `artifact_register`: an operator registers an artifact from ledgered
/// evidence with a mandatory rights profile (IP-2, IP-5, IP-6).
pub(crate) fn register(
    config: &ServerConfig,
    root: &Path,
    caller: &Actor,
    registration: &Value,
) -> Result<Value, ForgeError> {
    require_operator(caller)?;
    register_evidence(config, root, caller, registration)
}

/// SFWP `artifact_submit`: an operator hands over work they made, so that it can be
/// registered. It becomes evidence that these bytes exist and who submitted them. It is
/// not a run, a settlement or a verification, and its review status is `draft`.
pub(crate) fn submit(
    config: &ServerConfig,
    root: &Path,
    caller: &Actor,
    submission: &Value,
) -> Result<Value, ForgeError> {
    require_operator(caller)?;
    let payload: ArtifactSubmitPayload = serde_json::from_value(submission.clone())
        .map_err(|error| ForgeError::Input(format!("invalid artifact_submit input: {error}")))?;
    let safe_name = !payload.name.starts_with('.')
        && payload.name.len() <= 120
        && !payload.name.is_empty()
        && payload
            .name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '.' | '-' | '_'));
    if !safe_name {
        return Err(ForgeError::Input(
            "artifact name must be a plain file name of at most 120 characters".into(),
        ));
    }
    if payload.content.is_empty() || payload.content.len() > MAX_SUBMISSION_BYTES {
        return Err(ForgeError::Input(format!(
            "artifact content must be between 1 and {MAX_SUBMISSION_BYTES} bytes"
        )));
    }
    if payload.license.trim().is_empty() {
        return Err(ForgeError::Input("a license is required".into()));
    }
    // The evidence journal is read back only up to a cap, so what goes in it beside the digest is short.
    if payload.license.len() > 200
        || payload.source_refs.len() > 200
        || payload.source_refs.iter().any(|source| source.len() > 2000)
    {
        return Err(ForgeError::Input(
            "a license is at most 200 characters, and there are at most 200 sources of 2000 characters each"
                .into(),
        ));
    }
    match payload.artifact_type {
        ArtifactType::Other => {
            return Err(ForgeError::Plan {
                class: "artifact_registration_error",
                message: "ArtifactType::Other is refused at registration (IP-5)".into(),
            })
        }
        // A model that DomainForge cannot read is not a model.
        ArtifactType::SeaModel => {
            sea_forge_domainforge::load_validate(&sea_forge_domainforge::SeaSourceSet {
                entry_uri: payload.name.clone(),
                files: vec![sea_forge_domainforge::SourceFile {
                    uri: payload.name.clone(),
                    sha256: sea_forge_evidence::sha256_bytes(payload.content.as_bytes()),
                    content: payload.content.clone(),
                }],
            })?;
        }
        ArtifactType::GeneratedContract | ArtifactType::EvidenceFile => {}
    }
    let digest = sea_forge_evidence::sha256_bytes(payload.content.as_bytes());
    // The policy decides on what is submitted, not on a copy of its text.
    authorize_lifecycle(
        config,
        root,
        caller,
        "submit",
        &payload.name,
        &json!({
            "name": payload.name,
            "artifact_type": payload.artifact_type,
            "license": payload.license,
            "content_sha256": digest,
            "source_refs": payload.source_refs,
        }),
    )?;
    let stream = LedgerStream::open(root, "artifact-ip", &caller.actor_id)?;
    // Hold from the lookup to the append, so a repeated submission answers with the first.
    let _hold = stream.hold()?;
    if let Some(existing) = registrable_artifacts(root)?
        .0
        .into_iter()
        .find(|candidate| {
            candidate.content_sha256 == digest
                && candidate.name == payload.name
                && candidate.descriptor.owner == caller.actor_id
                && candidate.descriptor.license == payload.license
                && candidate.descriptor.artifact_type == payload.artifact_type
                && candidate.descriptor.source_refs == payload.source_refs
        })
    {
        return Ok(json!({"ok": true, "candidate": existing, "repeated": true}));
    }
    let submission_id = ids::random_id("sub")?;
    let folder = root.join(SUBMISSIONS).join(&submission_id);
    let artifacts = folder.join("artifacts");
    fs::create_dir_all(&artifacts)
        .map_err(|error| ForgeError::io("create submission folder", error))?;
    sea_forge_sandbox::safe_write_within(
        &artifacts,
        &artifacts.join(&payload.name),
        payload.content.as_bytes(),
    )
    .map_err(|error| ForgeError::Internal(format!("write submission: {error}")))?;
    let descriptor = ArtifactDescriptor {
        artifact_id: ids::random_id("art")?,
        artifact_type: payload.artifact_type.clone(),
        stage: Some(ArtifactStage::Cognitive),
        producer: ArtifactProducer {
            entity_id: caller.actor_id.clone(),
            process_id: "artifact_submit".into(),
            run_id: submission_id.clone(),
            plan_item_id: "submission".into(),
        },
        owner: caller.actor_id.clone(),
        license: payload.license.clone(),
        review_status: ReviewStatus::Draft,
        source_refs: payload.source_refs,
        content_sha256: digest.clone(),
        pre_mint_identity: format!(
            "ifl:hash:{}",
            bare_sha256(&sea_forge_evidence::hash_canonical(&json!({
                "artifact_type": payload.artifact_type,
                "stage": "cognitive",
                "owner": caller.actor_id,
                "license": payload.license,
                "content_sha256": digest,
            }))?)
        ),
    };
    let record = sea_forge_evidence::JsonlEvidenceWriter::create(
        &folder.join("evidence.jsonl"),
        &submission_id,
    )?
    .append(
        EvidenceKind::Artifact,
        format!("artifacts/{}", payload.name),
        Some(digest.clone()),
        submission_id.clone(),
        BTreeMap::from([("artifact".into(), serde_json::to_value(&descriptor)?)]),
    )?;
    let ledgered = append_artifact_evidence(&stream, &record)?;
    Ok(json!({
        "ok": true,
        "candidate": ArtifactCandidate {
            evidence_id: ledgered.evidence_id,
            run_id: submission_id,
            name: payload.name,
            content_sha256: digest,
            descriptor,
            artifact_id: None,
        },
        "repeated": false,
    }))
}

/// Give a gate's evaluator the exact bytes it is judging, at `artifact/<n>` in the order the
/// transition names them. Without them an evaluator could only ever judge its own command.
/// A gate never runs without them: content this cell does not hold stops the change, and whatever an
/// environment brought to that place is removed, so nothing else can be judged in their stead.
fn place_transition_sources(
    root: &Path,
    registrations: &[sea_forge_artifact_ip::ArtifactRegistrationRecord],
    sources: &[String],
    workspace: &Path,
) -> Result<(), ForgeError> {
    let folder = workspace.join("artifact");
    match fs::symlink_metadata(&folder) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(ForgeError::io("inspect artifact folder", error)),
        Ok(found) if found.is_dir() => fs::remove_dir_all(&folder)
            .map_err(|error| ForgeError::io("clear artifact folder", error))?,
        Ok(_) => fs::remove_file(&folder)
            .map_err(|error| ForgeError::io("clear artifact folder", error))?,
    }
    for (index, source) in sources.iter().enumerate() {
        let registration = registrations
            .iter()
            .find(|r| r.artifact_id == *source)
            .ok_or_else(|| ForgeError::Plan {
                class: "artifact_reference_error",
                message: format!("artifact {source} is not registered"),
            })?;
        let digest = bare_sha256(&registration.content_sha256);
        let (_, bytes) = crate::sfwp::case_mutations::artifact_content(root, digest)?;
        fs::create_dir_all(&folder).map_err(|e| ForgeError::io("create artifact folder", e))?;
        let path = folder.join((index + 1).to_string());
        sea_forge_sandbox::safe_write_within(&folder, &path, &bytes)
            .map_err(|error| ForgeError::Internal(format!("place artifact: {error}")))?;
    }
    Ok(())
}

/// SFWP `artifact_candidates`: read-only list of what an operator can choose from: the work
/// products that can be registered, the rights profiles in use, and the gates that decide
/// each stage change.
pub(crate) fn candidates(root: &Path) -> Result<Value, ForgeError> {
    let (candidates, rights_profiles) = registrable_artifacts(root)?;
    Ok(json!({
        "ok": true,
        "candidates": candidates,
        "rights_profiles": rights_profiles,
        "gates": stored_gate_profiles(root)?
            .into_iter()
            .map(|(profile, hash)| json!({"profile": profile, "hash": hash}))
            .collect::<Vec<_>>(),
    }))
}

/// Registration on an accepted criterion decision (IP-1). Settling is no artifact
/// authority: the name, rights and lineage are an operator's decision here too. The
/// evidence must be the very bytes the accepted observation measured, so one
/// acceptance cannot register another operation's work.
pub(crate) fn register_accepted(
    config: &ServerConfig,
    root: &Path,
    caller: &Actor,
    registration: &Value,
    accepted_sha256: &str,
) -> Result<Value, ForgeError> {
    require_operator(caller)?;
    let evidence_id = registration.get("evidence_id").and_then(Value::as_str);
    let evidence_sha256 = evidence_content_sha256(root, evidence_id.unwrap_or_default())?;
    if bare_sha256(&evidence_sha256) != bare_sha256(accepted_sha256) {
        return Err(ForgeError::Plan {
            class: "artifact_not_the_accepted_material",
            message: "the artifact evidence is not the material the accepted decision measured"
                .into(),
        });
    }
    register_evidence(config, root, caller, registration)
}

/// Registering and pinning change governed artifact state, so the cell policy decides
/// them like every other effect: with no `artifact_lifecycle` rule they are denied.
fn authorize_lifecycle(
    config: &ServerConfig,
    root: &Path,
    caller: &Actor,
    operation: &str,
    resource_id: &str,
    request: &Value,
) -> Result<(), ForgeError> {
    let policy_path = resolve_cell_policy(config, root)?;
    mediation::authorize_action(
        root,
        &policy_path,
        &caller.actor_id,
        &AuthorityAction::Reserved {
            resource_type: "artifact_lifecycle".into(),
            resource_id: resource_id.into(),
            parameters: json!({"operation": operation, "request": request}),
        },
    )
}

fn bare_sha256(digest: &str) -> &str {
    digest.strip_prefix("sha256:").unwrap_or(digest)
}

fn register_evidence(
    config: &ServerConfig,
    root: &Path,
    caller: &Actor,
    registration: &Value,
) -> Result<Value, ForgeError> {
    let payload: ArtifactRegisterPayload = serde_json::from_value(registration.clone())
        .map_err(|error| ForgeError::Input(format!("invalid artifact_register input: {error}")))?;
    authorize_lifecycle(
        config,
        root,
        caller,
        "register",
        &payload.evidence_id,
        registration,
    )?;
    let record = append_registration(
        root,
        &caller.actor_id,
        &payload.evidence_id,
        VerifiedArtifactRegistrationInput {
            name: payload.name,
            version: payload.version,
            rights_profile_ref: payload.rights_profile_ref,
            case_id: payload.case_id,
            derived_from: payload.derived_from,
            created_at: payload
                .created_at
                .unwrap_or_else(sea_forge_core::timefmt::now_rfc3339),
        },
    )?;
    Ok(json!({
        "ok": true,
        "registration": record,
    }))
}

/// SFWP `artifact_pin`: per-artifact compare-and-swap activation pin (X11).
pub(crate) fn pin_cas(
    config: &ServerConfig,
    root: &Path,
    caller: &Actor,
    pin: &Value,
) -> Result<Value, ForgeError> {
    require_operator(caller)?;
    let input: ArtifactPinInput = serde_json::from_value(pin.clone())
        .map_err(|error| ForgeError::Input(format!("invalid artifact_pin input: {error}")))?;
    authorize_lifecycle(config, root, caller, "pin", &input.artifact_id, pin)?;
    let record = pin_artifact_cas(root, &caller.actor_id, input)?;
    Ok(json!({
        "ok": true,
        "pin": record,
    }))
}

/// SFWP `artifact_pin_get`: read-only lookup of a registered artifact's current
/// activation pin (X11).
pub(crate) fn pin_get(root: &Path, artifact_id: &str) -> Result<Value, ForgeError> {
    let pin = current_artifact_pin(root, artifact_id)?;
    Ok(json!({
        "ok": true,
        "artifact_id": artifact_id,
        "pin": pin,
    }))
}

/// SFWP `artifact_verify`: read-only verification of the `artifact-ip` ledger
/// hash chain, stage lineage, and lifecycle state (IP-2).
pub(crate) fn verify(root: &Path, artifact_id: Option<&str>) -> Result<Value, ForgeError> {
    let VerifiedArtifacts {
        registrations,
        tokens,
        lifecycle,
        states,
    } = verified_artifacts(root, "verify")?;
    if let Some(target_id) = artifact_id {
        let registration = registrations
            .iter()
            .find(|record| record.artifact_id == target_id)
            .ok_or_else(|| ForgeError::Plan {
                class: "artifact_reference_error",
                message: format!("artifact {target_id} is not registered"),
            })?;
        let state = states.get(target_id).ok_or_else(|| ForgeError::Plan {
            class: "artifact_reference_error",
            message: format!("artifact {target_id} has no rebuilt state"),
        })?;
        let artifact_transitions: Vec<&TransitionToken> = tokens
            .iter()
            .filter(|token| {
                token.result_artifact_id == target_id
                    || token
                        .source_artifact_ids
                        .iter()
                        .any(|source| source == target_id)
            })
            .collect();
        return Ok(json!({
            "ok": true,
            "valid": true,
            "registration_count": registrations.len(),
            "transition_count": tokens.len(),
            "lifecycle_count": lifecycle.len(),
            "artifact": {
                "registration": registration,
                "state": state,
                "transitions": artifact_transitions,
            },
        }));
    }
    Ok(json!({
        "ok": true,
        "valid": true,
        "registration_count": registrations.len(),
        "transition_count": tokens.len(),
        "lifecycle_count": lifecycle.len(),
        "states": states,
        "registrations": registrations,
        "transitions": tokens,
    }))
}

/// SFWP `artifact_attest`: governed identity attestation for a registered
/// artifact (IP-2).
pub(crate) fn attest_artifact(
    config: &ServerConfig,
    root: &Path,
    caller: &Actor,
    params: AttestParams,
) -> Result<Value, ForgeError> {
    require_operator(caller)?;
    let policy_path = resolve_cell_policy(config, root)?;
    let (registrations, _) = load_ledger_records(root, &caller.actor_id)?;
    let registration = registrations
        .iter()
        .find(|registration| registration.artifact_id == params.artifact_id)
        .ok_or_else(|| ForgeError::Plan {
            class: "artifact_reference_error",
            message: format!("artifact {} is not registered", params.artifact_id),
        })?;
    let action = AuthorityAction::Reserved {
        resource_type: "attest_artifact_identity".into(),
        resource_id: registration.artifact_id.clone(),
        parameters: json!({
            "artifact_id": registration.artifact_id,
            "content_identity": registration.content_identity,
            "descriptor_hash": registration.descriptor_hash,
            "ledger": params.ledger,
            "degraded_mode": params.degraded_mode,
            "degraded_controls": params.degraded_controls,
            "requester_role": params.requester_role,
            "approver_role": params.approver_role,
        }),
    };
    let result = mediation::with_authorized_action_binding(
        root,
        &policy_path,
        &caller.actor_id,
        &action,
        |grant, decision, committed| {
            let authorization = authorize_attestation(
                grant,
                &action,
                root,
                registration,
                &params.ledger,
                &params.degraded_mode,
                params.degraded_controls.clone(),
                &decision,
                &committed,
            )?;
            attest(
                &DefaultArtifactAttestor,
                authorization,
                if params.degraded_mode == "pre_mint_only" {
                    AttestationPolicy::PreMintOnly
                } else {
                    AttestationPolicy::Required
                },
            )
        },
    )?;
    Ok(json!({
        "ok": true,
        "attestation": result,
    }))
}

/// SFWP `artifact_transition`: governed artifact stage transition through a
/// settling case, parking for external approval when required or committing the
/// transition token upon accepted settlement (IP-2).
pub(crate) fn transition_artifact(
    config: &ServerConfig,
    root: &Path,
    caller: &Actor,
    kind_str: &str,
    proposal_value: &Value,
) -> Result<Value, ForgeError> {
    require_operator(caller)?;
    let kind = parse_transition_kind(kind_str)?;
    let proposal: TransitionProposal = serde_json::from_value(proposal_value.clone())
        .map_err(|error| ForgeError::Input(format!("invalid transition proposal: {error}")))?;
    let mut input = proposal.clone().into_transition_input(
        caller.actor_id.clone(),
        sea_forge_core::timefmt::now_rfc3339(),
    );
    if input.transition_kind != kind {
        return Err(ForgeError::Input(
            "artifact_transition_error: command and input transition kinds differ".into(),
        ));
    }

    // The approval decision binds the run workspace path, and the CLI resumes the
    // case under the canonical root, so mint it under that same path.
    let root = &root
        .canonicalize()
        .map_err(|e| ForgeError::io("canonicalize state root", e))?;

    // Preflight before profile ledgering, authority records, or case creation:
    // rejected transitions leave no case, run, or token side effects.
    let (registrations, tokens) = load_ledger_records(root, &caller.actor_id)?;
    let profile = read_gate_profile(root, &input.gate_profile_ref, &input.gate_profile_hash)?;
    validate_proposal_before_transform(&input, &registrations, &tokens, &profile, || Ok(()))?;
    let operation_id = unique_operation_id(&tokens)?;
    let source_licenses = input
        .source_artifact_ids
        .iter()
        .map(|source| {
            registrations
                .iter()
                .find(|registration| registration.artifact_id == *source)
                .map(|registration| registration.license.clone())
                .ok_or_else(|| ForgeError::Plan {
                    class: "artifact_reference_error",
                    message: format!("transition source registration {source} is missing"),
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    input.evidence_refs.extend(
        registrations
            .iter()
            .filter(|registration| {
                input
                    .source_artifact_ids
                    .contains(&registration.artifact_id)
            })
            .flat_map(|registration| registration.source_evidence_refs.clone()),
    );
    input.evidence_refs.sort();
    input.evidence_refs.dedup();

    resolve_gate_profile(
        root,
        &caller.actor_id,
        &input.gate_profile_ref,
        &input.gate_profile_hash,
    )?;
    let policy_path = resolve_cell_policy(config, root)?;
    let preflight_action = canonical_transition_action(&input, &source_licenses, &profile);
    let requires_external_gate = profile.requires_approval
        || profile.required_settlement_strength.as_deref() == Some("strong");
    if !requires_external_gate {
        mediation::authorize_action(root, &policy_path, &caller.actor_id, &preflight_action)?;
    }

    let bundle = AuthorityPolicyBundle::load(&policy_path)?;
    let engine = PolicyAuthorityEngine::new(bundle.clone())?;
    sea_forge_authority::active_policy::publish_if_missing(root, || Some(bundle.clone()))?;

    let proposal_id = ids::random_id("plan")?;
    let mut plan = transition_plan(&proposal_id, &input, &profile)?;
    validate_proposal(&mut plan)?;

    let case_id = ids::case_id()?;
    plan.case_id.clone_from(&case_id);
    let case_dir = root.join("cases").join(&case_id);
    let (runs_dir, _case_events) = CaseRunner::initialize_case(&case_dir)?;
    let stream = LedgerStream::open(root, format!("case-{case_id}"), &caller.actor_id)?;
    stream.commit_typed("case_plan", vec![case_id.clone()], &plan, vec![])?;

    let intent = Intent {
        intent_id: ids::random_id("int")?,
        // People meet this as the title of a case. The plan and the grant bind the exact terms.
        summary: format!(
            "Move {} ({}) to {}, judged by {}",
            registrations
                .iter()
                .find(|registration| input
                    .source_artifact_ids
                    .contains(&registration.artifact_id))
                .map_or("an artifact", |registration| registration.name.as_str()),
            input.result_artifact_id,
            format!("{:?}", input.to_stage).to_lowercase(),
            input.gate_profile_ref,
        ),
        actor_id: caller.actor_id.clone(),
        process_id: "artifact_transition".into(),
        created_at: sea_forge_core::timefmt::now_rfc3339(),
    };
    let binding = bundle.resolve_identity(&caller.actor_id, caller.role.clone());

    let declared_at = sea_forge_core::timefmt::now_rfc3339();
    let item = plan
        .items
        .first_mut()
        .ok_or_else(|| ForgeError::Internal("transition plan is empty".into()))?;
    let mut criteria =
        sea_forge_planner::derive_from_intent(&intent, item, &caller.actor_id, &declared_at)?;
    if !input.evidence_refs.is_empty() {
        let origin = criteria
            .origin_refs
            .iter_mut()
            .find(|o| o.kind == OriginRefKind::Intent)
            .ok_or_else(|| ForgeError::Plan {
                class: "criteria_origin_missing",
                message: format!(
                    "cannot attach origin_evidence_refs: no Intent origin found in criteria {}",
                    criteria.criteria_id
                ),
            })?;
        origin.evidence_refs.clone_from(&input.evidence_refs);
        criteria.criteria_record_hash = sea_forge_planner::compute_record_hash(&criteria)?;
    }
    stream.commit_typed(
        "settlement_criteria",
        vec![case_id.clone(), criteria.criteria_id.clone()],
        &criteria,
        vec![],
    )?;
    item.settlement_criteria_ref = Some(criteria.criteria_id.clone());

    let item = plan.items[0].clone();
    let run_id = ids::run_id()?;
    let run_dir = runs_dir.join(&run_id);
    let workspace = root.join(".run-workspaces").join(&case_id).join(&run_id);
    let artifacts = run_dir.join("artifacts");
    let env_spec = load_item_environment(root, &item)?;
    let evaluator = resolve_item_evaluator(&item, env_spec.as_ref())?;
    let mut item_operations = item.operations.clone();
    if let Some((_, sea_forge_sandbox::Evaluator::Command { argv, .. })) = &evaluator {
        item_operations.push(Operation::ExecuteCommand {
            argv: argv.clone(),
            cwd: ".".into(),
        });
    }
    let environment = env_spec.as_ref().map(|spec| {
        (
            item.environment.as_deref().unwrap_or(""),
            spec.provides.commands.as_slice(),
        )
    });

    let mut approval_authority = None;
    let mut has_approval_gate = false;
    if requires_external_gate {
        let evidence = stream.commit_typed(
            "authority_evidence",
            vec![run_id.clone(), item.plan_item_id.clone()],
            &json!({"kind": "artifact_transition", "action": preflight_action}),
            vec![],
        )?;
        let decision = engine.evaluate(AuthorityEvaluation {
            actor: caller,
            binding: binding.clone(),
            run_id: &run_id,
            case_id: &case_id,
            plan_item_id: &item.plan_item_id,
            sequence: 1,
            action: &preflight_action,
            workspace_root: &workspace,
            evidence_refs: vec![evidence.entry_ulid().into()],
            artifacts_root: None,
            timeout_secs: None,
            env_keys: Default::default(),
            opa_candidate: None,
            environment: None,
        })?;
        let request = stream.commit_typed(
            "authority_request",
            vec![run_id.clone(), item.plan_item_id.clone()],
            &decision.action_request,
            vec![],
        )?;
        let committed = stream.commit_typed(
            "authority_decision",
            vec![run_id.clone(), item.plan_item_id.clone()],
            &decision,
            vec![request.entry_ulid().into()],
        )?;
        approval_authority = Some((decision, committed));
        has_approval_gate = true;
    }

    let mut op_decisions = Vec::new();
    for (sequence, operation) in item_operations.iter().enumerate() {
        let action = AuthorityAction::from(operation);
        let evidence = stream.commit_typed(
            "authority_evidence",
            vec![run_id.clone(), item.plan_item_id.clone()],
            &json!({"kind": "plan_operation", "action": action}),
            vec![],
        )?;
        let env_keys = if matches!(operation, Operation::ExecuteCommand { .. }) {
            ["PATH", "HOME"].into_iter().map(str::to_owned).collect()
        } else {
            Default::default()
        };
        let decision = engine.evaluate(AuthorityEvaluation {
            actor: caller,
            binding: binding.clone(),
            run_id: &run_id,
            case_id: &case_id,
            plan_item_id: &item.plan_item_id,
            sequence: sequence + 1 + usize::from(has_approval_gate),
            action: &action,
            workspace_root: &workspace,
            evidence_refs: vec![evidence.entry_ulid().into()],
            artifacts_root: matches!(operation, Operation::ExecuteCommand { .. })
                .then_some(artifacts.as_path()),
            timeout_secs: matches!(operation, Operation::ExecuteCommand { .. })
                .then_some(TRANSITION_TIMEOUT_SECS),
            env_keys,
            opa_candidate: None,
            environment,
        })?;
        let request = stream.commit_typed(
            "authority_request",
            vec![run_id.clone(), item.plan_item_id.clone()],
            &decision.action_request,
            vec![],
        )?;
        let committed = stream.commit_typed(
            "authority_decision",
            vec![run_id.clone(), item.plan_item_id.clone()],
            &decision,
            vec![request.entry_ulid().into()],
        )?;
        op_decisions.push((decision, committed));
    }

    if requires_external_gate
        && approval_authority
            .as_ref()
            .is_none_or(|(decision, _)| decision.verdict != Verdict::Escalate)
    {
        return Err(ForgeError::Plan {
            class: "artifact_transition_authority_error",
            message: "external transition gate requires an exact escalated decision".into(),
        });
    }

    // Only the transition's own approval gate can be parked and resumed. An evaluator
    // command that itself needs approval would park a case with no transition to resume.
    // Approving the transition would not approve the command either.
    if op_decisions
        .iter()
        .any(|(decision, _)| decision.verdict == Verdict::Escalate)
    {
        return Err(ForgeError::Plan {
            class: "artifact_transition_authority_error",
            message: "the policy escalates the transition's evaluator command; allow or deny it"
                .into(),
        });
    }

    let now = sea_forge_core::timefmt::now();
    let now_rfc = sea_forge_core::timefmt::to_rfc3339(now);
    let expires_at = sea_forge_core::timefmt::to_rfc3339(now + time::Duration::hours(24));

    let mut case = Case {
        version: RECORD_VERSION.into(),
        case_id: case_id.clone(),
        intent,
        state: CaseState::Active,
        plan_ref: plan.plan_id.clone(),
        run_ids: vec![],
        stages: vec![],
        close_reason: None,
        created_at: now_rfc.clone(),
        closed_at: None,
    };
    write_json(&case_dir.join("case.json"), &case)?;
    write_json(&case_dir.join("plan.json"), &plan)?;
    append_case_event(
        root,
        &case_id,
        &caller.actor_id,
        TraceKind::CaseCreated,
        None,
        json!({"case_id": case_id}),
    )?;

    let escalated_decision_id = approval_authority
        .as_ref()
        .filter(|(decision, _)| decision.verdict == Verdict::Escalate)
        .map(|(decision, _)| decision.decision_id.clone());

    if let Some(decision_id) = escalated_decision_id {
        let approval = ApprovalRequest {
            version: RECORD_VERSION.into(),
            approval_id: ids::seq_id("apr", 4, 1),
            run_id: run_id.clone(),
            case_id: case_id.clone(),
            decision_id: decision_id.clone(),
            plan_item_id: item.plan_item_id.clone(),
            criteria_ref: Some(criteria.criteria_id.clone()),
            criteria_sha256: Some(criteria.criteria_sha256.clone()),
            criteria_record_hash: Some(criteria.criteria_record_hash.clone()),
            job_contract_ref: None,
            requested_at: now_rfc,
            expires_at,
            status: ApprovalStatus::Pending,
            resolved_by: None,
            resolved_at: None,
            note: None,
        };
        let committed_approval = stream.commit_typed(
            "approval_request",
            vec![case_id.clone(), approval.approval_id.clone()],
            &approval,
            vec![],
        )?;
        fs::create_dir_all(&run_dir)
            .map_err(|error| ForgeError::io("create parked run directory", error))?;
        write_json(&run_dir.join("plan.json"), &plan)?;
        let mut decisions: Vec<_> = op_decisions.iter().map(|(d, _)| d).collect();
        if let Some((decision, _)) = approval_authority.as_ref() {
            decisions.push(decision);
        }
        write_json(&run_dir.join("authority.json"), &decisions)?;
        case.run_ids.push(run_id.clone());
        if let Some((decision, committed_decision)) = approval_authority {
            if decision.decision_id == decision_id {
                if committed_approval.payload_hash()
                    != payload_hash(&serde_json::to_value(&approval)?)?
                {
                    return Err(ForgeError::Internal(
                        "committed approval payload changed before pending transition".into(),
                    ));
                }
                let mut pending = PendingArtifactTransition {
                    version: M8_RECORD_VERSION.into(),
                    pending_key: String::new(),
                    case_id: case_id.clone(),
                    run_id: run_id.clone(),
                    plan_item_id: item.plan_item_id.clone(),
                    criteria_ref: criteria.criteria_id.clone(),
                    criteria_sha256: criteria.criteria_sha256.clone(),
                    criteria_record_hash: criteria.criteria_record_hash.clone(),
                    authority_decision_ref: decision.decision_id,
                    authority_decision_hash: committed_decision.payload_hash().into(),
                    authority_action_hash: sea_forge_ledger::types::hash_canonical(
                        &decision.operation,
                    )?,
                    approval_ref: approval.approval_id.clone(),
                    proposal,
                    proposal_snapshot_hash: String::new(),
                    profile_hash: String::new(),
                    created_at: sea_forge_core::timefmt::now_rfc3339(),
                };
                seal_pending_transition(&mut pending)?;
                commit_pending_transition(root, &caller.actor_id, &pending)?;
            }
        }
        crate::delegation::append_approval_view(root, &approval)?;
        case.state = CaseState::AwaitingApproval;
        write_json(&case_dir.join("case.json"), &case)?;
        return Ok(json!({
            "ok": true,
            "pending": true,
            "case_id": case_id,
            "case_state": "awaiting_approval",
            "exit_code": 5,
        }));
    }

    // Immediate non-approval transition: execute the evaluator in a sandboxed
    // episode, settle the case, and commit the transition token on acceptance.
    fs::create_dir_all(&workspace).map_err(|e| ForgeError::io("create workspace", e))?;
    fs::create_dir_all(&artifacts).map_err(|e| ForgeError::io("create artifacts", e))?;
    if let Some(spec) = &env_spec {
        sea_forge_sandbox::environment::materialize_base(spec, &workspace)?;
    }
    place_transition_sources(root, &registrations, &input.source_artifact_ids, &workspace)?;

    let allowed = op_decisions
        .iter()
        .all(|(decision, _)| decision.verdict == Verdict::Allow);
    let mut evaluator_scores = BTreeMap::new();
    let mut execution = None;
    let evaluator_index = evaluator.as_ref().map(|_| 0usize);

    if allowed {
        for (index, (operation, (decision, committed))) in
            item_operations.iter().zip(op_decisions.iter()).enumerate()
        {
            let action = AuthorityAction::from(operation);
            let grant = engine.grant(decision, committed, &action, None)?;
            if let Operation::ExecuteCommand { .. } = operation {
                let mut env = BTreeMap::new();
                if let Ok(value) = std::env::var("PATH") {
                    env.insert("PATH".into(), value);
                }
                if let Ok(value) = std::env::var("HOME") {
                    env.insert("HOME".into(), value);
                }
                let result = CaseRunner::run_sandboxed_episode(|| {
                    sea_forge_runtime::execute(
                        grant,
                        &ExecutionRequest {
                            plan_item_id: item.plan_item_id.clone(),
                            operation: operation.clone(),
                            timeout_secs: TRANSITION_TIMEOUT_SECS,
                            env,
                            compensating_controls: decision.compensating_controls.clone(),
                        },
                        &run_id,
                        &workspace,
                        &artifacts,
                    )
                })?;
                if Some(index) == evaluator_index {
                    let (reference, eval) = evaluator
                        .as_ref()
                        .ok_or_else(|| ForgeError::Internal("missing resolved evaluator".into()))?;
                    let sea_forge_sandbox::Evaluator::Command { score_from, .. } = eval;
                    let score = sea_forge_sandbox::environment::parse_evaluator_score(
                        score_from, &result, &run_dir,
                    )?;
                    evaluator_scores.insert(reference.clone(), score);
                }
                execution = Some(result);
            }
        }
    }

    if execution.is_none() && allowed {
        execution = Some(ExecutionResult {
            status: ExecutionStatus::Completed,
            exit_code: Some(0),
            stdout_path: "artifacts/stdout.txt".into(),
            stderr_path: "artifacts/stderr.txt".into(),
            started_at: sea_forge_core::timefmt::now_rfc3339(),
            finished_at: sea_forge_core::timefmt::now_rfc3339(),
            lifecycle_containment: LifecycleContainment::NoProcess,
        });
        for name in ["stdout.txt", "stderr.txt"] {
            fs::write(artifacts.join(name), b"")
                .map_err(|e| ForgeError::io("write empty artifact log", e))?;
        }
    }

    let settlement = sea_forge_settlement::settle(
        &SettlementClaim {
            run_id: run_id.clone(),
            plan_item_id: item.plan_item_id.clone(),
            criteria_ref: item.settlement_criteria_ref.clone(),
            criteria: item.settlement_criteria.clone(),
            execution,
            authority_verdicts: op_decisions
                .iter()
                .map(|(decision, _)| decision.verdict.clone())
                .collect(),
            evaluator_scores,
            batch: None,
            write_only: false,
        },
        &workspace,
        &run_dir,
    )?;
    stream.commit_typed(
        "settlement_event",
        vec![
            case_id.clone(),
            run_id.clone(),
            settlement.settlement_id.clone(),
        ],
        &settlement,
        vec![],
    )?;
    write_json(&run_dir.join("settlement.json"), &settlement)?;
    // The case horizon reads an item's standing from its events.
    append_case_run_event(
        root,
        &case_id,
        &run_id,
        &caller.actor_id,
        TraceKind::SettlementRecorded,
        &item.plan_item_id,
        json!({"run_id": run_id, "status": settlement.status}),
    )?;
    append_case_run_event(
        root,
        &case_id,
        &run_id,
        &caller.actor_id,
        if settlement.status == SettlementStatus::Accepted {
            TraceKind::ItemCompleted
        } else {
            TraceKind::ItemFailed
        },
        &item.plan_item_id,
        json!({"run_id": run_id, "settlement": settlement.status}),
    )?;
    case.run_ids.push(run_id.clone());
    case.state = if settlement.status == SettlementStatus::Accepted {
        CaseState::Completed
    } else {
        CaseState::Terminated
    };
    case.closed_at = Some(sea_forge_core::timefmt::now_rfc3339());
    write_json(&case_dir.join("case.json"), &case)?;

    if settlement.status != SettlementStatus::Accepted {
        // The basis is SEA-Forge's own reason codes, so the person learns what stood in the way.
        return Err(ForgeError::Input(format!(
            "artifact_transition_error: governed transition settlement was not accepted ({})",
            settlement.basis.join(", ")
        )));
    }

    input.case_id = case_id;
    input.run_id = run_id;
    input.operation_id = Some(operation_id);
    input.criteria_ref = criteria.criteria_id;
    input.settlement_ref = settlement.settlement_id;
    input.authority_decision_refs.clear();
    let final_action = canonical_transition_action(&input, &source_licenses, &profile);
    let final_run_id = input.run_id.clone();
    let final_case_id = input.case_id.clone();
    let token = mediation::with_authorized_action_in_context(
        root,
        &policy_path,
        &caller.actor_id,
        &final_action,
        AuthorityContext {
            run_id: &final_run_id,
            case_id: &final_case_id,
            plan_item_id: "transition",
            sequence: 2,
        },
        |grant, decision_id| {
            let authorization = authorize_transition(
                grant,
                &final_action,
                root,
                &caller.actor_id,
                &input,
                &source_licenses,
                &profile,
                decision_id,
                &input.run_id,
                &input.case_id,
                "transition",
            )?;
            append_transition(authorization, input, &registrations, &tokens, &profile)
        },
    )?;

    Ok(json!({
        "ok": true,
        "pending": false,
        "token": token,
        "exit_code": 0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gate judges registered work or does not run: an unknown source stops it, and a file an environment
    /// brought to that place is never left there to be judged instead.
    #[test]
    fn a_gate_is_never_given_other_bytes() {
        let root = tempfile::tempdir().unwrap();
        let workspace = root.path().join("workspace");
        let shadow = workspace.join("artifact").join("1");
        fs::create_dir_all(shadow.parent().unwrap()).unwrap();
        fs::write(&shadow, "a model nobody registered").unwrap();
        let unknown = ["art_unknown".to_string()];
        assert!(place_transition_sources(root.path(), &[], &unknown, &workspace).is_err());
        assert!(!shadow.exists());
    }
}
