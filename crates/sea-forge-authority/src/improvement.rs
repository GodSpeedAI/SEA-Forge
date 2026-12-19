//! Improvement operations on the CEP path (design section 7): opening an operation whose claims are a
//! frozen contract's claims, mapping a runner report to evidence, settling with a residue, and reading
//! the settlement back as a disposition card.
//!
//! No settlement engine is written here. A report becomes ordinary CEP evidence (supported becomes one
//! supporting item, contradicted one contradicting item, unresolved no item) and CEP's own settlement
//! judges it; `CepAuthorityService::settle_improvement` only adds the contract's claims as the questions
//! asked, so a claim nobody evidenced stays unsettled.

use crate::cep::{
    allowed_operation, operation_subject, CepAuthorityError, CepAuthorityService, CepDecision,
    SettlementOutcome, SettlementReceipt, LEDGER_ID, PROFILE_VERSION,
};
use crate::contract_binding::{self, resolve_named};
use sea_forge_core::contract::{ContractClaim, Scope, PREDICTION_FILE};
use sea_forge_core::residue::{Residue, ResidueApplicability, ResidueCost};
use sea_forge_core::types::{Actor, ActorRole};
use sea_forge_ledger::{LedgerEntry, LedgerStream};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// Keys `improve open` records in the request's `claims` (recorded verbatim with the allow decision).
pub const CLAIM_IMPROVEMENT: &str = "improvement";
pub const CLAIM_VERIFIER: &str = "verifier_sha256";
pub const CLAIM_PROPOSER: &str = "proposer";

/// Refusals of an improvement settlement. Each is the prefix of an `Evidence` error.
pub const VERIFIER_DIGEST_MISMATCH: &str = "verifier_digest_mismatch";
pub const EVALUATOR_NOT_INDEPENDENT: &str = "evaluator_not_independent";
pub const NOT_AN_IMPROVEMENT: &str = "not_an_improvement_operation";
pub const REPORT_REFUSED: &str = "report_refused";
/// A report whose token usage is unknown (null) anywhere is refused, never zero-filled.
pub const USAGE_UNKNOWN: &str = "usage_unknown";
/// A plain settlement of an operation `improve open` allowed: only `settle_improvement` judges it.
pub const REQUIRES_IMPROVE_SETTLE: &str = "improvement_requires_improve_settle";

/// What `settle_improvement` takes beyond the operation: the residue to record and the runner digest the
/// report states.
#[derive(Debug, Clone)]
pub struct ImprovementSettle {
    pub residue: Residue,
    pub verifier_sha256: String,
}

fn refusal(prefix: &str, why: impl std::fmt::Display) -> CepAuthorityError {
    CepAuthorityError::Evidence(format!("{prefix}: {why}"))
}

/// Whether an allow's claims mark the operation as one `improve open` opened.
pub(crate) fn is_improvement_operation(claims: Option<&Map<String, Value>>) -> bool {
    claims.is_some_and(|c| c.contains_key(CLAIM_IMPROVEMENT))
}

/// The checks that make a settlement an improvement settlement. They run before any evidence is
/// committed (see [`settle`]) and again where the verdict is made.
pub(crate) fn check_improvement_settle(
    improvement: &ImprovementSettle,
    caller: &Actor,
    claims: Option<&Map<String, Value>>,
    contract_bound: bool,
    contract_ref: Option<&Value>,
) -> Result<(), CepAuthorityError> {
    let claim = |key: &str| claims.and_then(|c| c.get(key)).and_then(Value::as_str);
    if !contract_bound || claim(CLAIM_IMPROVEMENT).is_none() {
        return Err(refusal(
            NOT_AN_IMPROVEMENT,
            "the operation was not opened by improve open against a bound contract",
        ));
    }
    let at_open = claim(CLAIM_VERIFIER).unwrap_or_default();
    if improvement.verifier_sha256 != at_open {
        return Err(refusal(
            VERIFIER_DIGEST_MISMATCH,
            format!(
                "the report names runner {} but the operation was opened for {at_open}",
                improvement.verifier_sha256
            ),
        ));
    }
    let proposer = claim(CLAIM_PROPOSER).unwrap_or_default();
    let residue = &improvement.residue;
    if residue.proposer != proposer || residue.evaluator != caller.actor_id {
        return Err(refusal(
            REPORT_REFUSED,
            "the residue names a different proposer or evaluator than the operation",
        ));
    }
    if caller.actor_id == proposer {
        return Err(refusal(
            EVALUATOR_NOT_INDEPENDENT,
            "the evaluator is the proposer",
        ));
    }
    let scope = contract_ref
        .and_then(|r| r.get("scope"))
        .and_then(Value::as_str)
        .map_or(Ok(Scope::Owner), Scope::parse)
        .map_err(|e| refusal(REPORT_REFUSED, e))?;
    if residue.scope != scope {
        return Err(refusal(
            REPORT_REFUSED,
            "the residue's scope is not the contract's scope",
        ));
    }
    Ok(())
}

/// Register one world from a `.sea` file, under `name`, exactly as the server registers a one-file world
/// (uri = the file's name), so the same file yields the same `world_ref`. Returns the registry and the ref.
pub fn world_from_file(
    name: &str,
    path: &Path,
) -> Result<(sea_forge_domainforge::WorldRegistry, String), String> {
    use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
    let uri = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("the world file has no name")?
        .to_string();
    let content = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let set = SeaSourceSet {
        entry_uri: uri.clone(),
        files: vec![SourceFile {
            uri,
            sha256: hex::encode(Sha256::digest(content.as_bytes())),
            content,
        }],
    };
    let mut registry = WorldRegistry::new();
    let world_ref = registry
        .register_source_set(name, &set)
        .map_err(|e| e.to_string())?
        .to_string();
    Ok((registry, world_ref))
}

// ---- open -------------------------------------------------------------------------------------------

pub struct OpenParams<'a> {
    pub world_ref: &'a str,
    pub operation_id: &'a str,
    pub contract_id: &'a str,
    pub scope: &'a Scope,
    /// The decision-class row this operation is (`tool_pruning`, `library_activate`, ...). Not in the
    /// policy means the owner decides.
    pub operation_type: &'a str,
    /// The class the proposer states; triage uses the higher of this and the policy's.
    pub stated_class: Option<&'a str>,
    /// Condition name to the settlement-packet ledger entry that settled a claim of that name (DR-6).
    pub condition_receipts: &'a std::collections::BTreeMap<String, String>,
    pub proposer: &'a str,
    pub verifier_sha256: &'a str,
}

fn is_hex64(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Fields of `open` that most operations leave out.
#[derive(Debug, Clone, Default)]
pub struct OpenExtra<'a> {
    /// A rollback: the operation it reverts and the cause (`regression`, `rollback_check_failed`,
    /// `owner_objection`). Both or neither.
    pub reverts: Option<(&'a str, &'a str)>,
    /// `decision_class_hold_clear`: the operation type whose circuit-breaker hold is cleared.
    pub clears_hold: Option<&'a str>,
}

/// Open an improvement operation: resolve the contract (digest from the verified directory), send the
/// CEP `authority_request` and return the decision. The decider checks the contract again; a deny is an
/// `Ok` decision whose verdict is deny.
pub fn open(
    service: &CepAuthorityService<'_>,
    params: &OpenParams<'_>,
) -> Result<CepDecision, CepAuthorityError> {
    open_with(service, params, &OpenExtra::default())
}

/// `open`, naming what a rollback reverts or which hold a clear releases.
pub fn open_with(
    service: &CepAuthorityService<'_>,
    params: &OpenParams<'_>,
    extra: &OpenExtra<'_>,
) -> Result<CepDecision, CepAuthorityError> {
    if !is_hex64(params.verifier_sha256) {
        return Err(refusal(
            REPORT_REFUSED,
            "verifier digest must be 64 lowercase hex characters",
        ));
    }
    if let Err(denied) =
        sea_forge_core::improvement_scope::check_operation(params.operation_type, params.scope, &[])
    {
        return Err(CepAuthorityError::Evidence(denied.to_string()));
    }
    let resolved = resolve_named(params.contract_id, params.scope).map_err(|e| {
        CepAuthorityError::Evidence(format!("{}: {e}", contract_binding::CONTRACT_UNBOUND))
    })?;
    let now = sea_forge_core::timefmt::to_rfc3339_secs_z(sea_forge_core::timefmt::now());
    let op = params.operation_id;
    let envelope = json!({
        "envelope_id": format!("env-authority_request-{op}"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "authority_request",
        "created_at": now, "created_by": "sea-forge-improve",
        "scope": {"evaluation_context": "sea-forge-improve-authority_request", "world_ref": params.world_ref},
        "boundary_record": {"scope": "opening of one improvement operation",
            "included_sections": ["authority"], "excluded_sections": [],
            "known_omissions": ["the candidate is not carried"], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}")], "validation_status": "valid", "lineage_refs": [],
        "provenance": [{"provenance_id": format!("prov-{op}"), "source_system_refs": ["sea-forge-improve"],
            "producer_refs": ["sea-forge-improve"], "production_method": "governed_operation", "created_at": now}],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": format!("actor:{}", params.proposer)}],
        "transformations": [{"transformation_id": format!("tr-{op}"), "transformation_type": "capability_invocation"}],
        "references": [{"ref_id": "r1", "ref_type": "artifact_id", "target_uri_or_id": params.contract_id,
            "availability_status": "available", "integrity_status": "verifiable"}],
        "states": [{"state_id": "s1", "state_type": "declared_state", "subject_ref": format!("operation:{op}")}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": PROFILE_VERSION},
            "godspeed.authority_request": {
                "operation_id": op, "correlation_id": format!("improve-{op}"),
                "operation_kind": "action", "operation_name": "improve.open",
                "operation_type": params.operation_type,
                "scope": params.scope.to_string(),
                "stated_class": params.stated_class,
                "condition_receipts": params.condition_receipts,
                "reverts": extra.reverts.map(|(r, _)| r),
                "cause": extra.reverts.map(|(_, c)| c),
                "clears_hold": extra.clears_hold,
                "resource_id": params.contract_id,
                "claims": {
                    CLAIM_IMPROVEMENT: "1",
                    CLAIM_VERIFIER: params.verifier_sha256,
                    CLAIM_PROPOSER: params.proposer,
                },
                "contract_ref": {"id": params.contract_id, "scope": params.scope.to_string(),
                    "sha256": resolved.sha256},
            }
        }
    });
    let caller = Actor {
        actor_id: params.proposer.to_string(),
        role: ActorRole::Service,
    };
    service.decide(&envelope, &caller)
}

// ---- report -> evidence -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Supported,
    Contradicted,
    Unresolved,
}

impl Outcome {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "supported" => Some(Self::Supported),
            "contradicted" => Some(Self::Contradicted),
            "unresolved" => Some(Self::Unresolved),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Supported => "supported",
            Self::Contradicted => "contradicted",
            Self::Unresolved => "unresolved",
        }
    }
}

/// A runner report (`report.json`), reduced to what settlement reads.
#[derive(Debug)]
pub struct Report {
    pub raw: Value,
    /// SHA-256 of the report's bytes.
    pub sha256: String,
    pub contract_sha256: String,
    pub verifier_sha256: String,
    pub outcomes: BTreeMap<String, Outcome>,
}

impl Report {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let raw: Value = serde_json::from_slice(bytes).map_err(|e| format!("not JSON: {e}"))?;
        let text = |key: &str| {
            raw.get(key)
                .and_then(Value::as_str)
                .filter(|s| is_hex64(s))
                .map(str::to_string)
                .ok_or_else(|| format!("{key} must be 64 lowercase hex characters"))
        };
        let contract_sha256 = text("contract_sha256")?;
        let verifier_sha256 = text("verifier_sha256")?;
        let rules = raw
            .get("rule_outputs")
            .and_then(Value::as_object)
            .ok_or("rule_outputs must be an object")?;
        let mut outcomes = BTreeMap::new();
        for (claim, out) in rules {
            let name = out.get("outcome").and_then(Value::as_str).unwrap_or("");
            let outcome = Outcome::parse(name).ok_or_else(|| {
                format!(
                    "claim {claim}: outcome {name:?} is not supported, contradicted or unresolved"
                )
            })?;
            outcomes.insert(claim.clone(), outcome);
        }
        Ok(Self {
            sha256: hex::encode(Sha256::digest(bytes)),
            raw,
            contract_sha256,
            verifier_sha256,
            outcomes,
        })
    }
}

/// One outcome per contract claim, in contract order. A claim the report does not mention is
/// unresolved; a report claim the contract does not have is refused.
pub fn map_outcomes(
    claims: &[ContractClaim],
    report: &Report,
) -> Result<Vec<(String, Outcome)>, String> {
    if let Some(extra) = report
        .outcomes
        .keys()
        .find(|k| !claims.iter().any(|c| &c.claim_id == *k))
    {
        return Err(format!(
            "the report evaluates claim {extra}, which the contract does not have"
        ));
    }
    Ok(claims
        .iter()
        .map(|c| {
            let outcome = report
                .outcomes
                .get(&c.claim_id)
                .copied()
                .unwrap_or(Outcome::Unresolved);
            (c.claim_id.clone(), outcome)
        })
        .collect())
}

/// The evidence packet for a report: one item per supported or contradicted claim. `None` when every
/// claim is unresolved (CEP needs at least one item; nothing is evidenced).
pub fn evidence_packet(
    world_ref: &str,
    operation_id: &str,
    evaluator: &str,
    report: &Report,
    mapped: &[(String, Outcome)],
) -> Option<Value> {
    let op = operation_id;
    let now = sea_forge_core::timefmt::to_rfc3339_secs_z(sea_forge_core::timefmt::now());
    let items: Vec<Value> = mapped
        .iter()
        .filter(|(_, o)| *o != Outcome::Unresolved)
        .map(|(claim, o)| {
            json!({
                "evidence_id": format!("ev-{op}-{claim}"),
                "evidence_type": "test_result",
                "question_ref": claim,
                "target_entity_ref": "concept:runtime_execution",
                "representation_ref": format!("report:{}", report.sha256),
                "direction": if *o == Outcome::Supported { "supports" } else { "contradicts" },
                "reliability": "high",
            })
        })
        .collect();
    if items.is_empty() {
        return None;
    }
    let questions: Vec<Value> = mapped
        .iter()
        .filter(|(_, o)| *o != Outcome::Unresolved)
        .map(|(claim, _)| json!({"question_id": claim, "question_form": format!("Does the contract's claim {claim} hold?")}))
        .collect();
    let envelope = format!("env-evidence_packet-{op}-{}", &report.sha256[..12]);
    Some(json!({
        "envelope_id": envelope,
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "evidence_packet",
        "created_at": now, "created_by": evaluator,
        "scope": {"evaluation_context": "godspeed-evidence_packet", "world_ref": world_ref},
        "boundary_record": {"scope": "runner outcomes for one improvement operation",
            "included_sections": ["evidence", "questions"], "excluded_sections": [],
            "known_omissions": ["only rule outcomes are carried, not the runs"], "unknowns": [],
            "redactions": [], "compression_notes": [], "out_of_scope_entities": [],
            "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{envelope}")], "validation_status": "valid",
        "lineage_refs": [format!("report-{}", report.sha256)],
        "provenance": [{"provenance_id": format!("prov-{envelope}"), "source_system_refs": ["paired-runner"],
            "producer_refs": [evaluator], "production_method": "evidence_packaging", "created_at": now}],
        "questions": questions,
        "evidence": items,
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.evidence_packet", "profile_version": PROFILE_VERSION},
            "godspeed.evidence_packet": {"operation_id": op,
                "authority_decision_ref": format!("env-authority_decision-{op}"),
                "execution_trace_ref": format!("report-{}", report.sha256)}
        }
    }))
}

// ---- settle -----------------------------------------------------------------------------------------

/// Settings the operator supplies at settle that the report cannot.
pub struct SettleParams<'a> {
    pub operation_id: &'a str,
    pub evaluator: &'a str,
    pub report: &'a [u8],
    pub problem_key: &'a str,
    pub cause_hypothesis: &'a str,
    pub generation: &'a str,
    pub owner_minutes: f64,
    /// Overrides the candidate arm's commit named by the report.
    pub candidate_digest: Option<&'a str>,
}

#[derive(Debug)]
pub struct Settled {
    /// `accepted`, `rejected` or `escalated`.
    pub disposition: &'static str,
    pub outcome: SettlementOutcome,
    pub receipt: Option<SettlementReceipt>,
    pub residue_sha256: String,
    pub claims: Vec<(String, Outcome)>,
}

pub fn disposition_of(settlement_status: &str) -> &'static str {
    match settlement_status {
        "settled" => "accepted",
        "rejected" => "rejected",
        _ => "escalated",
    }
}

/// Unknown stays unknown: every run's `tokens` and the report's total must be numbers.
fn require_known_usage(report: &Value) -> Result<(), CepAuthorityError> {
    let unknown = |what: String| {
        refusal(
            USAGE_UNKNOWN,
            format!("{what} has unknown token usage; the report cannot be settled"),
        )
    };
    if report
        .pointer("/totals/tokens")
        .and_then(Value::as_u64)
        .is_none()
    {
        return Err(unknown("the report totals".into()));
    }
    let arms = report.get("results").and_then(Value::as_object);
    for (arm, tasks) in arms.into_iter().flatten() {
        for (task, repeats) in tasks.as_object().into_iter().flatten() {
            for (repeat, run) in repeats.as_object().into_iter().flatten() {
                if run.get("tokens").and_then(Value::as_u64).is_none() {
                    return Err(unknown(format!("run {arm}/{task}/{repeat}")));
                }
            }
        }
    }
    Ok(())
}

fn arm_totals(report: &Value, arm: &str) -> (u64, f64) {
    let Some(tasks) = report
        .pointer(&format!("/results/{arm}"))
        .and_then(Value::as_object)
    else {
        return (0, 0.0);
    };
    let mut tokens = 0u64;
    let mut seconds = 0.0;
    for repeats in tasks.values().filter_map(Value::as_object) {
        for run in repeats.values() {
            tokens += run.get("tokens").and_then(Value::as_u64).unwrap_or(0);
            seconds += run.get("seconds").and_then(Value::as_f64).unwrap_or(0.0);
        }
    }
    (tokens, seconds)
}

/// The text of the frozen `prediction.md`, as the residue copies it.
fn prediction_text(claim: &Value) -> Result<String, CepAuthorityError> {
    let parsed =
        contract_binding::ContractClaim::parse(claim).map_err(|e| refusal(REPORT_REFUSED, e))?;
    let path = sea_forge_core::contract::contracts_root()
        .join(parsed.scope.dir_name())
        .join(&parsed.id)
        .join(PREDICTION_FILE);
    std::fs::read_to_string(&path)
        .map(|t| t.trim().to_string())
        .map_err(|e| refusal(REPORT_REFUSED, format!("{}: {e}", path.display())))
}

/// Settle an improvement operation from a runner report.
///
/// Order matters: the report is checked against the open (contract, runner digest, evaluator) before any
/// evidence is committed, so a fabricated report leaves nothing behind. Then the evidence is submitted
/// and CEP settles with the residue.
pub fn settle(
    service: &CepAuthorityService<'_>,
    params: &SettleParams<'_>,
) -> Result<Settled, CepAuthorityError> {
    let op = params.operation_id;
    let report = Report::parse(params.report).map_err(|e| refusal(REPORT_REFUSED, e))?;
    let entries =
        LedgerStream::open(service.root, LEDGER_ID, "sea-forge-cep-authority")?.read_entries()?;
    let allowed = allowed_operation(&entries, op).ok_or_else(|| {
        refusal(
            NOT_AN_IMPROVEMENT,
            format!("{op} has no committed allow decision"),
        )
    })?;
    let contract_ref = allowed
        .contract_ref
        .clone()
        .ok_or_else(|| refusal(NOT_AN_IMPROVEMENT, "the operation has no contract"))?;
    let bound = allowed
        .contract_sha256
        .clone()
        .ok_or_else(|| refusal(NOT_AN_IMPROVEMENT, "the operation has no bound contract"))?;
    if report.contract_sha256 != bound {
        return Err(refusal(
            REPORT_REFUSED,
            "the report is for a different contract than the one bound at open",
        ));
    }
    let mut claim = contract_ref.clone();
    claim["sha256"] = Value::String(bound);
    let op_scope =
        sea_forge_core::improvement_scope::read_scope(claim.get("scope").and_then(Value::as_str))
            .map_err(|e| refusal("scope_violation", e))?;
    sea_forge_core::improvement_scope::check_operation("improve.settle", &op_scope, &[])
        .map_err(|d| CepAuthorityError::Evidence(d.to_string()))?;
    let resolved = contract_binding::resolve_bound_contract_full(&claim)
        .map_err(|e| refusal(contract_binding::CONTRACT_DIGEST_MISMATCH, e))?;
    let mapped = map_outcomes(&resolved.contract.criteria, &report)
        .map_err(|e| refusal(REPORT_REFUSED, e))?;
    require_known_usage(&report.raw)?;

    let claims = allowed.claims.as_ref();
    let proposer = claims
        .and_then(|c| c.get(CLAIM_PROPOSER))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let candidate = report.raw.get("candidate").and_then(Value::as_str);
    let baseline = report.raw.get("baseline").and_then(Value::as_str);
    let arm_digest = |arm: Option<&str>| {
        arm.and_then(|a| report.raw.pointer(&format!("/arms/{a}")))
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let candidate_digest = params
        .candidate_digest
        .map(str::to_string)
        .or_else(|| arm_digest(candidate))
        .ok_or_else(|| {
            refusal(
                REPORT_REFUSED,
                "the report names no candidate arm; pass the candidate digest",
            )
        })?;
    let totals = |key: &str| report.raw.pointer(&format!("/totals/{key}"));
    let (cand_tokens, cand_seconds) = candidate.map_or((0, 0.0), |a| arm_totals(&report.raw, a));
    let (base_tokens, base_seconds) = baseline.map_or((0, 0.0), |a| arm_totals(&report.raw, a));
    let has_both = candidate.is_some() && baseline.is_some();
    let text = |key: &str| {
        report
            .raw
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string()
    };
    let mut oracle: Vec<String> = Vec::new();
    if let Some(arms) = report.raw.get("results").and_then(Value::as_object) {
        for run in arms
            .values()
            .filter_map(Value::as_object)
            .flat_map(|tasks| tasks.values())
            .filter_map(Value::as_object)
            .flat_map(|repeats| repeats.values())
        {
            if let Some(d) = run.get("oracle_log_sha256").and_then(Value::as_str) {
                oracle.push(d.to_string());
            }
        }
    }
    oracle.sort();
    oracle.dedup();
    let mut evidence = vec![
        format!("report:{}", report.sha256),
        format!("runner:{}", report.verifier_sha256),
    ];
    if !oracle.is_empty() {
        evidence.push(format!(
            "oracle_logs:{}",
            hex::encode(Sha256::digest(oracle.join("\n").as_bytes()))
        ));
    }
    let residue = Residue {
        problem_key: params.problem_key.to_string(),
        cause_hypothesis: params.cause_hypothesis.to_string(),
        candidate_digest,
        prediction: prediction_text(&claim)?,
        observed: report
            .raw
            .get("rule_outputs")
            .cloned()
            .unwrap_or(Value::Null),
        cost: ResidueCost {
            tokens: totals("tokens").and_then(Value::as_u64).unwrap_or(0),
            seconds: totals("seconds").and_then(Value::as_f64).unwrap_or(0.0),
            owner_minutes: params.owner_minutes,
            tokens_delta: has_both.then(|| cand_tokens as i64 - base_tokens as i64),
            seconds_delta: has_both.then_some(cand_seconds - base_seconds),
        },
        applicability: ResidueApplicability {
            repository: text("repository"),
            model: text("model"),
            agent_command: text("agent_cmd"),
        },
        generation: params.generation.to_string(),
        proposer,
        evaluator: params.evaluator.to_string(),
        scope: resolved.contract.scope.clone(),
        evidence,
        rollback_ref: arm_digest(baseline),
    };
    let improvement = ImprovementSettle {
        residue,
        verifier_sha256: report.verifier_sha256.clone(),
    };
    let caller = Actor {
        actor_id: params.evaluator.to_string(),
        role: ActorRole::Service,
    };
    check_improvement_settle(&improvement, &caller, claims, true, Some(&contract_ref))?;

    if let Some(mut packet) =
        evidence_packet(&allowed.world_ref, op, params.evaluator, &report, &mapped)
    {
        // The packet id names the report, so an id already in the ledger is this same report
        // coming back: reuse the stored packet instead of minting one with a new clock reading.
        // Once the operation is settled, a report that left no packet of its own is a different
        // report and is refused rather than replayed.
        let key = format!(
            "cep-evidence:{}",
            packet["envelope_id"].as_str().unwrap_or_default()
        );
        let stored = entries
            .iter()
            .find(|e| e.idempotency_key.as_deref() == Some(key.as_str()));
        let settled = entries.iter().any(|e| {
            e.idempotency_key.as_deref() == Some(format!("cep-settle-final:{op}").as_str())
        });
        match stored {
            Some(done) => packet = done.payload.clone(),
            None if settled => {
                return Err(refusal(
                    REPORT_REFUSED,
                    "the operation is already settled on a different report",
                ));
            }
            None => {}
        }
        service.submit_evidence(&packet, &caller)?;
    }
    let residue_sha256 = improvement
        .residue
        .digest()
        .map_err(CepAuthorityError::from)?;
    let (outcome, receipt) = service.settle_improvement(op, &caller, &improvement)?;
    Ok(Settled {
        disposition: disposition_of(outcome.status),
        outcome,
        receipt,
        residue_sha256,
        claims: mapped,
    })
}

// ---- disposition card -------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct CardClaim {
    pub claim_id: String,
    pub outcome: &'static str,
    pub mandatory: Option<bool>,
    /// The rule's own output from the residue's `observed`, if any.
    pub observed: Value,
}

#[derive(Debug, Clone)]
pub struct Card {
    pub operation_id: String,
    /// `accepted`, `rejected` or `escalated`.
    pub disposition: &'static str,
    pub final_status: bool,
    pub settled_at: String,
    pub contract_ref: Option<String>,
    pub claims: Vec<CardClaim>,
    pub residue: Option<Value>,
    pub residue_sha256: Option<String>,
    pub ledger_entry: String,
}

fn card_of(entry: &LedgerEntry) -> Option<Card> {
    let ext = entry
        .payload
        .pointer("/extensions/godspeed.settlement_packet")?;
    let operation_id = ext.get("operation_id")?.as_str()?.to_string();
    let residue = ext.get("residue").cloned();
    let observed = residue.as_ref().and_then(|r| r.get("observed"));
    let claims = entry
        .payload
        .get("settlements")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|s| {
            let id = s
                .get("question_ref")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let obs = observed
                .and_then(|o| o.get(id))
                .cloned()
                .unwrap_or(Value::Null);
            CardClaim {
                claim_id: id.to_string(),
                outcome: match s.get("settlement_status").and_then(Value::as_str) {
                    Some("settled") => "supported",
                    Some("rejected") => "contradicted",
                    _ => "unresolved",
                },
                mandatory: obs.get("mandatory").and_then(Value::as_bool),
                observed: obs,
            }
        })
        .collect();
    let status = ext
        .get("overall_status")
        .and_then(Value::as_str)
        .unwrap_or("unsettled");
    Some(Card {
        operation_id,
        disposition: disposition_of(status),
        final_status: ext.get("final").and_then(Value::as_bool).unwrap_or(false),
        settled_at: entry.committed_at.clone(),
        contract_ref: ext
            .get("contract_sha256")
            .and_then(Value::as_str)
            .map(sea_forge_core::contract::contract_ref),
        claims,
        residue_sha256: ext
            .get("residue_sha256")
            .and_then(Value::as_str)
            .map(str::to_string),
        residue,
        ledger_entry: entry.entry_ulid.clone(),
    })
}

fn settlement_entries(root: &Path) -> Result<Vec<LedgerEntry>, String> {
    let entries = LedgerStream::open(root, LEDGER_ID, "sea-forge-cep-authority")
        .and_then(|l| l.read_entries())
        .map_err(|e| e.to_string())?;
    Ok(entries
        .iter()
        .filter(|e| e.record_kind == "settlement_packet" && operation_subject(e).is_some())
        .cloned()
        .collect())
}

/// The card of one operation: its final settlement if it has one, else the latest nonfinal one.
pub fn read_card(root: &Path, operation_id: &str) -> Result<Card, String> {
    let mut best: Option<Card> = None;
    for entry in settlement_entries(root)? {
        if operation_subject(&entry) != Some(operation_id) {
            continue;
        }
        if let Some(card) = card_of(&entry) {
            if best
                .as_ref()
                .is_none_or(|b| !b.final_status || card.final_status)
            {
                best = Some(card);
            }
        }
    }
    best.ok_or_else(|| format!("{operation_id} has no settlement with an improvement record"))
}

/// Every operation's card whose settlement was committed in the ISO week `YYYY-Www`.
pub fn week_cards(root: &Path, week: &str) -> Result<Vec<Card>, String> {
    let (year, number) = parse_iso_week(week)?;
    let mut by_op: BTreeMap<String, Card> = BTreeMap::new();
    for entry in settlement_entries(root)? {
        let Some(card) = card_of(&entry) else {
            continue;
        };
        if card.residue.is_none() {
            continue;
        }
        let when = sea_forge_core::timefmt::parse_rfc3339(&entry.committed_at)
            .map_err(|e| format!("bad committed_at {}: {e}", entry.committed_at))?
            .to_offset(time::UtcOffset::UTC)
            .date();
        let (y, w, _) = when.to_iso_week_date();
        if y != year || w != number {
            continue;
        }
        match by_op.get(&card.operation_id) {
            Some(prev) if prev.final_status && !card.final_status => {}
            _ => {
                by_op.insert(card.operation_id.clone(), card);
            }
        }
    }
    Ok(by_op.into_values().collect())
}

/// `2026-W49` to `(2026, 49)`; the week must exist in that ISO year.
pub fn parse_iso_week(week: &str) -> Result<(i32, u8), String> {
    let bad = || format!("{week:?} is not an ISO week like 2026-W49");
    let (year, number) = week.split_once("-W").ok_or_else(bad)?;
    let (year, number): (i32, u8) = (
        year.parse().map_err(|_| bad())?,
        number.parse().map_err(|_| bad())?,
    );
    time::Date::from_iso_week_date(year, number, time::Weekday::Monday).map_err(|_| bad())?;
    Ok((year, number))
}

fn number(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_f64)
        .map(|n| format!("{n:.4}"))
}

/// One page of Markdown for a card.
pub fn render_card(card: &Card) -> String {
    let mut out = String::new();
    out.push_str(&format!("## Operation {}\n\n", card.operation_id));
    out.push_str(&format!(
        "- Outcome: **{}**{}\n- Settled at: {}\n- Contract: {}\n- Ledger entry: {}\n",
        card.disposition,
        if card.final_status {
            ""
        } else {
            " (not final)"
        },
        card.settled_at,
        card.contract_ref.as_deref().unwrap_or("none"),
        card.ledger_entry,
    ));
    if let Some(digest) = &card.residue_sha256 {
        out.push_str(&format!("- Residue digest: {digest}\n"));
    }
    out.push_str("\n### Claims\n\n| Claim | Mandatory | Outcome | Detail |\n|---|---|---|---|\n");
    for c in &card.claims {
        let mandatory = c
            .mandatory
            .map_or("unknown", |m| if m { "yes" } else { "no" });
        let mut detail = Vec::new();
        if let (Some(d), Some(lo), Some(hi)) = (
            number(&c.observed, "difference"),
            number(&c.observed, "lower_bound"),
            number(&c.observed, "upper_bound"),
        ) {
            detail.push(format!("paired difference {d}, interval [{lo}, {hi}]"));
        }
        if let Some(r) = number(&c.observed, "ratio") {
            detail.push(format!("ratio {r}"));
        }
        if c.observed.get("rule").and_then(Value::as_str) == Some("regression_majority") {
            let list = |key: &str| {
                c.observed
                    .get(key)
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default()
            };
            detail.push(format!(
                "regressions: [{}]; pending: [{}]",
                list("failing"),
                list("pending")
            ));
        }
        if let Some(b) = c.observed.get("basis").and_then(Value::as_str) {
            detail.push(format!("basis {b}"));
        }
        out.push_str(&format!(
            "| {} | {mandatory} | {} | {} |\n",
            c.claim_id,
            c.outcome,
            detail.join("; ")
        ));
    }
    match &card.residue {
        None => out.push_str("\nNo residue was recorded.\n"),
        Some(r) => {
            let text = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            out.push_str(&format!(
                "\n### Cost\n\n- Tokens: {} (candidate minus baseline: {})\n- Seconds: {} (candidate minus baseline: {})\n- Owner minutes: {}\n",
                r.pointer("/cost/tokens").map_or("?".into(), Value::to_string),
                r.pointer("/cost/tokens_delta").map_or("not measured".into(), Value::to_string),
                r.pointer("/cost/seconds").map_or("?".into(), Value::to_string),
                r.pointer("/cost/seconds_delta").map_or("not measured".into(), Value::to_string),
                r.pointer("/cost/owner_minutes").map_or("?".into(), Value::to_string),
            ));
            out.push_str(&format!(
                "\n### Prediction against observation\n\nPrediction (frozen before the run):\n\n{}\n\nObserved: see the claims above.\n",
                text("prediction")
            ));
            out.push_str(&format!(
                "\n### Residue\n\n- Problem: {}\n- Cause hypothesis: {}\n- Candidate: {}\n- Proposer: {}; evaluator: {}\n- Generation: {}\n- Scope: {}\n- Applies to: {} / {} / {}\n- Rollback reference: {}\n",
                text("problem_key"),
                text("cause_hypothesis"),
                text("candidate_digest"),
                text("proposer"),
                text("evaluator"),
                text("generation"),
                text("scope"),
                r.pointer("/applicability/repository").and_then(Value::as_str).unwrap_or("?"),
                r.pointer("/applicability/model").and_then(Value::as_str).unwrap_or("?"),
                r.pointer("/applicability/agent_command").and_then(Value::as_str).unwrap_or("?"),
                r.get("rollback_ref").and_then(Value::as_str).unwrap_or("none"),
            ));
        }
    }
    out
}

/// One decision made automatically under the decision-class policy (`class:auto`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoDecision {
    pub operation_id: String,
    pub operation_type: String,
    pub scope: String,
    pub policy: String,
    pub decided_at: String,
    pub ledger_entry: String,
}

/// Every `class:auto` allow committed in the ISO week `YYYY-Www` (UTC), oldest first.
pub fn week_auto_decisions(root: &Path, week: &str) -> Result<Vec<AutoDecision>, String> {
    let (year, number) = parse_iso_week(week)?;
    let entries = LedgerStream::open(root, LEDGER_ID, "sea-forge-cep-authority")
        .and_then(|l| l.read_entries())
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for entry in entries.iter() {
        let refs = entry.payload.get("policy_refs").and_then(Value::as_array);
        let auto = entry.record_kind == "authority_decision"
            && refs.is_some_and(|r| {
                r.iter()
                    .any(|v| v.as_str() == Some(crate::decision_class::CLASS_AUTO_REF))
            });
        let Some(operation_id) = operation_subject(entry).filter(|_| auto) else {
            continue;
        };
        let when = sea_forge_core::timefmt::parse_rfc3339(&entry.committed_at)
            .map_err(|e| format!("bad committed_at {}: {e}", entry.committed_at))?
            .to_offset(time::UtcOffset::UTC)
            .date();
        let (y, w, _) = when.to_iso_week_date();
        if (y, w) != (year, number) {
            continue;
        }
        let param = |k: &str| {
            entry
                .payload
                .pointer(&format!("/action_request/action/parameters/{k}"))
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string()
        };
        out.push(AutoDecision {
            operation_id: operation_id.to_string(),
            operation_type: param("operation_type"),
            scope: param("scope"),
            policy: refs
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .find_map(|r| r.strip_prefix(crate::decision_class::POLICY_REF_PREFIX))
                .unwrap_or("none")
                .to_string(),
            decided_at: entry.committed_at.clone(),
            ledger_entry: entry.entry_ulid.clone(),
        });
    }
    Ok(out)
}

/// The weekly digest: every card of the week, or a line saying there were none.
pub fn render_digest(week: &str, cards: &[Card]) -> String {
    render_week(week, cards, &[])
}

/// The weekly digest with the week's automatic decisions listed after the cards.
pub fn render_week(week: &str, cards: &[Card], autos: &[AutoDecision]) -> String {
    let mut out = format!("# Dispositions, {week}\n\n");
    if cards.is_empty() {
        out.push_str("No improvement operation was settled this week.\n");
    }
    for card in cards {
        out.push_str(&render_card(card));
        out.push('\n');
    }
    out.push_str("## Automatic decisions (class:auto)\n\n");
    if autos.is_empty() {
        out.push_str("None this week.\n");
    } else {
        out.push_str("| Operation | Type | Scope | Decided at | Policy digest | Ledger entry |\n|---|---|---|---|---|---|\n");
        for a in autos {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} |\n",
                a.operation_id, a.operation_type, a.scope, a.decided_at, a.policy, a.ledger_entry
            ));
        }
    }
    out
}
