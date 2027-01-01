//! CEP authority loop, SEA-Forge side (CEP/world_ref migration, Stage 6).
//!
//! A Cognate `authority_request` envelope is parsed fail-closed, its pinned
//! world must be registered (Stage 4), and the operation is evaluated by the
//! real [`PolicyAuthorityEngine`] as a reserved `cognate_action` /
//! `cognate_capability` surface. The resulting [`AuthorityDecision`] is
//! committed append-only before it is returned as a CEP `authority_decision`
//! envelope. Dispositions are never collapsed to a boolean, and boundary /
//! degraded decisions keep their constraints, policy basis and controls.
//!
//! The evaluated actor is the *verified caller* supplied by the server's
//! identity gate. The envelope's subject is recorded, never trusted for role.

mod command_launch;
pub use command_launch::{CommandLaunch, GroupLiveness};
mod declaration_authority;
pub use declaration_authority::{
    declaration_content_hash, is_external_declaration, read_all_declarations,
    read_case_declarations, reconcile_operation_claims, settle_failed_resume_attempt,
    verify_case_declarations, AttemptSettlement, DeclarationAuthorization, DeclarationRefusal,
};
mod obligation;
mod world_pin;
pub use obligation::{
    argv_digest, judge, obligation_of, ClosureAck, Obligation, ObligationSource, RunResult,
    SourceRow, CLOSURE_KIND, DEFAULT_CLOSE_GRACE_S,
};
pub use world_pin::{
    proposal_digest, repin_digest, PinRecord, PinRefusal, PinState, PromoteRequest, RepinRequest,
    ATTEMPTS_PER_ACTOR_PER_HOUR, CLAIM_HELDOUT_RULE, CLAIM_MATRIX_ID, CLAIM_PROPOSAL_DIGEST,
    CLAIM_REPIN_DIGEST, PIN_ATTEMPT_KIND, PIN_DECLINED_KIND, PIN_KIND,
};

use crate::contract_binding;
use crate::decision_class::{
    classify, Class, DecisionClassPolicy, CLASS_AUTO_REF, HOLD_CLEAR, OWNER_CLASS,
};
use crate::{AuthorityEvaluation, AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::errors::ForgeError;
use sea_forge_core::types::{
    Actor, AuthorityAction, AuthorityDecision, NormalizedDisposition, SettlementDeclaration,
    SettlementDeclarationRequest, Verdict,
};
use sea_forge_domainforge::WorldRegistry;
use sea_forge_ledger::signing::SigningKey;
use sea_forge_ledger::types::MmrState;
use sea_forge_ledger::{
    CommittedRecordRef, Entries, LedgerCheckpoint, LedgerEntry, LedgerStream, MerkleProof,
};
use serde_json::{json, Value};
use std::fmt;
use std::path::Path;
use time::Duration;

pub const REQUEST_PROFILE: &str = "godspeed.authority_request";
/// Record kind and idempotency-key prefix of the committed decision envelope (#190).
pub const ENVELOPE_KIND: &str = "authority_decision_envelope";
/// Ledger kind of the receipt attestation: its payload is exactly the allowlisted receipt projection (#117 D1').
pub const SETTLEMENT_RECEIPT_KIND: &str = "settlement_receipt";
const SETTLEMENT_RECEIPT_KEY: &str = "settlement-receipt:";
const ENVELOPE_KEY: &str = "authority_decision_envelope:";
pub const DECISION_PROFILE: &str = "godspeed.authority_decision";
pub const PROFILE_VERSION: &str = "1.0.0";
pub const MAX_ENVELOPE_BYTES: usize = 64 * 1024;
pub const LEDGER_ID: &str = "cognate-authority";
/// Evidence and settlement packets may carry many items; still bounded.
pub const MAX_PACKET_BYTES: usize = 256 * 1024;

/// Settlement criteria, declared in cell configuration and bound into every allow decision when it is made,
/// so settlement cannot later be judged against different criteria than the ones in force at decision time.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SettlementCriteria {
    /// Supporting evidence items needed (at or above `min_reliability`) for a question to settle.
    pub min_supporting: u32,
    /// `low` < `medium` < `high`.
    pub min_reliability: String,
}

impl Default for SettlementCriteria {
    fn default() -> Self {
        Self {
            min_supporting: 1,
            min_reliability: "medium".into(),
        }
    }
}

fn reliability_rank(value: &str) -> Option<u8> {
    match value {
        "low" => Some(1),
        "medium" => Some(2),
        "high" => Some(3),
        _ => None,
    }
}

impl SettlementCriteria {
    pub fn sha256(&self) -> String {
        use sha2::{Digest, Sha256};
        let bytes = serde_json::to_vec(&json!({
            "min_supporting": self.min_supporting,
            "min_reliability": self.min_reliability,
        }))
        .unwrap_or_default();
        format!("sha256:{}", hex::encode(Sha256::digest(bytes)))
    }
    /// Valid criteria: at least one supporting item and a known reliability level.
    pub fn validate(&self) -> Result<(), String> {
        if self.min_supporting == 0 {
            return Err("min_supporting must be at least 1".into());
        }
        if reliability_rank(&self.min_reliability).is_none() {
            return Err("min_reliability must be low, medium or high".into());
        }
        Ok(())
    }
}

const FIELD_MAX: usize = 256;

/// The longest reference SEA generates from an operation id is the settlement envelope id,
/// `env-settlement_packet-{operation_id}-{12 hex}`. Capping the operation id here guarantees that every
/// accepted operation id yields references that fit [`FIELD_MAX`], so a final settlement is always projectable.
const SETTLEMENT_ENVELOPE_AFFIX_BYTES: usize = "env-settlement_packet-".len() + 1 + 12;
pub const MAX_OPERATION_ID_BYTES: usize = FIELD_MAX - SETTLEMENT_ENVELOPE_AFFIX_BYTES;

/// Deny reason: an admission binding that does not satisfy the frozen evidence-chain contract, or whose
/// claimed criterion digest does not name the criterion reference it was computed from.
pub const ADMISSION_BINDING_INVALID: &str = "admission_binding_invalid";
/// Deny reason: the binding's authenticated principal is not the caller the identity gate resolved.
pub const ADMISSION_BINDING_PRINCIPAL_MISMATCH: &str = "admission_binding_principal_mismatch";
/// Deny reason: the binding's approval reference is unknown, or is not an approved approval.
pub const ADMISSION_BINDING_UNAPPROVED: &str = "admission_binding_unapproved";
/// Deny reason: the binding's approval reference resolves to an approved approval, but that approval
/// was granted for a different operation, subject, world or requester than the binding's operation.
/// An approval for one operation never authorises another.
pub const ADMISSION_BINDING_SCOPE_MISMATCH: &str = "admission_binding_scope_mismatch";
/// Settlement refusal: the criterion digest presented for this attempt is not the one bound at allow.
pub const CRITERION_DIGEST_MISMATCH: &str = "criterion_digest_mismatch";
/// Deny reason: this admission relies on evidence that later lost its qualification (#223, Q44/Q48).
/// The reason names the loss.
pub const RELIANCE_DISQUALIFIED: &str = "reliance_disqualified";

/// Why a request was refused before any decision existed. Never an allow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CepAuthorityError {
    Oversize(usize),
    Malformed(&'static str),
    WrongKind(String),
    WrongProfile(String),
    World(String),
    /// An approval that does not exist, is not approved, expired, was used, or names another operation.
    Approval(String),
    /// Evidence or settlement refused: broken chain, wrong world, no allow decision, criteria changed, policy.
    Evidence(String),
    /// Settlement is not yet decidable: the obligation's window is still open, or its closure is not
    /// recorded yet. Nothing is written. A client may retry later; this is not a refusal of the evidence.
    SettlementPending(String),
    /// A world transition whose facts do not hold: unregistered or identical worlds, or claims that
    /// contradict what SEA-Forge recomputes from the registered identities.
    Transition(String),
    /// The request's `claims` are not a bounded, flat map of plain keys to strings or numbers.
    Claims(String),
    /// A loss of qualification was refused: malformed input, or the caller has no authority for the
    /// `qualification_loss` surface (#223).
    Qualification(String),
    Internal(String),
    /// A settlement receipt was refused. Carries only a code with a fixed public message.
    Receipt(ReceiptRefusal),
}

/// Why a settlement receipt was not projected. The codes are stable and carry no stored text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiptRefusal {
    /// The settlement was already made (or won concurrently); a receipt is the first-call response only.
    Replay,
    /// The settlement is not final. Refused before any settlement packet is committed.
    NonFinal,
    /// The governing history failed chain, MMR or record verification.
    IntegrityFailed,
    /// The settlement, its ALLOW decision or its evidence disagree on operation, world or references.
    ReferenceMismatch,
}

impl ReceiptRefusal {
    pub fn code(self) -> &'static str {
        match self {
            Self::Replay => "receipt_replay_refused",
            Self::NonFinal => "receipt_nonfinal_refused",
            Self::IntegrityFailed => "receipt_integrity_failed",
            Self::ReferenceMismatch => "receipt_reference_mismatch",
        }
    }

    /// A fixed public sentence; never stored payload text.
    pub fn message(self) -> &'static str {
        match self {
            Self::Replay => "a settlement receipt is returned only for the first final settlement of an operation",
            Self::NonFinal => "a settlement receipt is issued only for a final settlement",
            Self::IntegrityFailed => "the settlement history could not be verified",
            Self::ReferenceMismatch => "the settlement and its governing records do not agree",
        }
    }
}

impl fmt::Display for CepAuthorityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Oversize(n) => write!(
                f,
                "authority request is {n} bytes; limit {MAX_ENVELOPE_BYTES}"
            ),
            Self::Malformed(what) => write!(f, "malformed authority request: {what}"),
            Self::WrongKind(k) => write!(f, "expected envelope_kind authority_request, got {k}"),
            Self::WrongProfile(p) => write!(
                f,
                "expected profile {REQUEST_PROFILE}@{PROFILE_VERSION}, got {p}"
            ),
            Self::World(m) => write!(f, "world refused: {m}"),
            Self::Approval(m) => write!(f, "approval refused: {m}"),
            Self::Evidence(m) => write!(f, "evidence or settlement refused: {m}"),
            Self::SettlementPending(m) => write!(f, "settlement pending: {m}"),
            Self::Transition(m) => write!(f, "world transition refused: {m}"),
            Self::Claims(m) => write!(f, "malformed authority request: claims {m}"),
            Self::Qualification(m) => write!(f, "qualification loss refused: {m}"),
            Self::Internal(m) => write!(f, "{m}"),
            Self::Receipt(r) => f.write_str(r.message()),
        }
    }
}

impl std::error::Error for CepAuthorityError {}

impl From<ForgeError> for CepAuthorityError {
    fn from(e: ForgeError) -> Self {
        Self::Internal(e.to_string())
    }
}

impl CepAuthorityError {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Oversize(_) => "cep_request_oversize",
            Self::Malformed(_) | Self::WrongKind(_) | Self::WrongProfile(_) | Self::Claims(_) => {
                "cep_request_invalid"
            }
            Self::World(_) => "cep_world_refused",
            Self::Approval(_) => "cep_approval_refused",
            Self::Evidence(_) => "cep_evidence_refused",
            Self::SettlementPending(_) => "cep_settlement_pending",
            Self::Transition(_) => "cep_transition_refused",
            Self::Qualification(_) => "cep_qualification_refused",
            Self::Internal(_) => "cep_authority_internal",
            Self::Receipt(r) => r.code(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationKind {
    Action,
    Capability,
    /// Moves work from one immutable semantic world to another (Stage 10).
    WorldTransition,
    /// Gives a device the right to act for an operator. A kind of its own, so that no rule about capabilities
    /// or actions can allow it, and a server that does not know it refuses it.
    DeviceEnrollment,
}

impl OperationKind {
    fn resource_type(&self) -> &'static str {
        match self {
            Self::Action => "cognate_action",
            Self::Capability => "cognate_capability",
            Self::WorldTransition => "world_transition",
            Self::DeviceEnrollment => "device_enrollment",
        }
    }
}

/// The validated, typed content of an `authority_request` envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedRequest {
    pub envelope_id: String,
    pub world_ref: String,
    pub operation_id: String,
    pub correlation_id: String,
    pub subject_actor_ref: String,
    pub kind: OperationKind,
    pub operation_name: String,
    pub resource_id: String,
    /// Set when this request revalidates an escalation that has since been approved.
    pub approval_ref: Option<String>,
    pub lineage_refs: Vec<String>,
    /// The ledger entry of the allowed world transition that licenses a lineage reaching across worlds. It is the
    /// entry (a unique ULID), not the `decision_id`, which is only unique within one operation.
    pub transition_ref: Option<String>,
    /// Set for `OperationKind::WorldTransition`: the facts SEA-Forge recomputed, not the sender's claims.
    pub transition: Option<VerifiedTransition>,
    /// The requester's assertions about this operation (`claims` in the request profile), recorded verbatim
    /// with the decision. Never an input to the verdict.
    pub claims: Option<serde_json::Map<String, Value>>,
    /// The frozen contract this operation names (`{id, scope?, sha256}`), as sent. Checked by `bind_contract`,
    /// never trusted: a malformed value is a deny, not a parse error.
    pub contract_ref: Option<Value>,
    /// The admission binding this request carries (`cge.admission-binding.v1`), as sent. Validated by
    /// `bind_criterion`, never trusted blind: it is recorded with the allow, exposed by the envelope and
    /// re-read at settlement.
    pub admission_binding: Option<Value>,
    /// The scope the operation runs in (`owner`, `global`, `client:<id>`): stated, else the contract's, else owner.
    pub scope: sea_forge_core::contract::Scope,
    /// What kind of improvement operation this is (a row of the decision-class policy). Defaults to the operation name.
    pub operation_type: String,
    /// The class the proposer states. Triage uses the higher of this and the policy's.
    pub stated_class: Option<String>,
    /// Condition name to the ledger entry of a settlement packet the requester cites for it (DR-6).
    pub condition_receipts: std::collections::BTreeMap<String, String>,
    /// A rollback names the operation it reverts and why (`regression`, `rollback_check_failed`,
    /// `owner_objection`); both or neither (#170).
    pub reverts: Option<String>,
    pub cause: Option<String>,
    /// For `decision_class_hold_clear`: the operation type whose hold is cleared.
    pub clears_hold: Option<String>,
    /// The W3C trace-id part (32 hex, lowercase) the requester carried in the
    /// `godspeed.authority_request` extension (#142 S6, R2: SEA fields carry the trace-id part
    /// only). Correlation metadata only: never an input to the verdict. A malformed value is
    /// ignored as absent (the same posture as the traceparent header parse upstream).
    pub trace_id: Option<String>,
}

impl ParsedRequest {
    /// Triage, and the circuit breaker's records, apply to improvement operations only.
    fn is_improvement(&self) -> bool {
        self.contract_ref.is_some()
            || self.operation_type == sea_forge_core::improvement_scope::LIBRARY_ACTIVATE
            || self.operation_type == HOLD_CLEAR
    }
}

/// Most claims one request may carry, and the longest claim string (mirrors Cognate's bounds).
pub const MAX_CLAIMS: usize = 16;
pub const MAX_CLAIM_LENGTH: usize = 512;

fn parse_claims(
    envelope: &Value,
    ns: &str,
) -> Result<Option<serde_json::Map<String, Value>>, CepAuthorityError> {
    let Some(raw) = envelope.pointer(&format!("{ns}/claims")) else {
        return Ok(None);
    };
    if raw.is_null() {
        return Ok(None);
    }
    let invalid = CepAuthorityError::Claims;
    let map = raw
        .as_object()
        .ok_or_else(|| invalid("must be an object".into()))?;
    if map.is_empty() || map.len() > MAX_CLAIMS {
        return Err(invalid(format!("must hold 1 to {MAX_CLAIMS} entries")));
    }
    for (key, value) in map {
        let plain = key.len() <= 64
            && key.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && key
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !plain {
            return Err(invalid(format!(
                "key {key:?} must match [a-z][a-z0-9_]{{0,63}}"
            )));
        }
        match value {
            Value::String(text) if !text.is_empty() && text.chars().count() <= MAX_CLAIM_LENGTH => {}
            Value::Number(_) => {}
            _ => return Err(invalid(format!("{key} must be a non-empty string of at most {MAX_CLAIM_LENGTH} characters or a number"))),
        }
    }
    Ok(Some(map.clone()))
}

/// A decision about a device is about one exact device. Without the digest of what is enrolled the same yes would fit any other.
fn require_device_digest(
    claims: Option<&serde_json::Map<String, Value>>,
) -> Result<(), CepAuthorityError> {
    let named = claims
        .and_then(|c| c.get("operation_digest"))
        .and_then(Value::as_str)
        .and_then(|d| d.strip_prefix("sha256:"))
        .is_some_and(|hex| {
            hex.len() == 64
                && hex
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        });
    if named {
        Ok(())
    } else {
        Err(CepAuthorityError::Claims(
            "a device_enrollment request must carry operation_digest as sha256: and 64 lowercase hex digits".into(),
        ))
    }
}

/// A valid trace correlation id (#142 S6): exactly 32 hex characters, stored lowercase (the
/// W3C trace-id part only, R2). Anything else — wrong length, non-hex, non-string — is `None`:
/// ignored as absent, never a request failure.
pub fn parse_trace_id(value: Option<&Value>) -> Option<String> {
    let text = value.and_then(Value::as_str)?;
    if text.len() == 32 && text.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(text.to_ascii_lowercase())
    } else {
        None
    }
}

/// The `trace_id` an authority-request envelope carries in its
/// `godspeed.authority_request` extension, validated by [`parse_trace_id`].
pub fn envelope_trace_id(envelope: &Value) -> Option<String> {
    parse_trace_id(envelope.pointer("/extensions/godspeed.authority_request/trace_id"))
}

/// The case an admission binding names, for the evaluation record (#142 S6, R3 scoped): the
/// case segment of the verified assignment (`assign:<case>:<plan_item>:<n>:<k>`), else the
/// case of `case_or_plan_item` (`<case>/<item>`). Only a binding that passes
/// `validate_admission_binding` yields a case — an unverified claim never reaches a record —
/// and `None` keeps the legacy `"cognate"` evaluation case byte-identical.
pub fn binding_case_id(binding: &Value) -> Option<String> {
    let binding: crate::evidence_chain::AdmissionBinding =
        serde_json::from_value(binding.clone()).ok()?;
    crate::evidence_chain::validate_admission_binding(&binding).ok()?;
    if let Some(assignment) = &binding.verified_assignment {
        if let Some(case) = assignment
            .identity
            .strip_prefix("assign:")
            .and_then(|rest| rest.split_once(':'))
            .map(|(case, _)| case)
            .filter(|case| !case.is_empty() && !case.contains('/'))
        {
            return Some(case.to_string());
        }
    }
    binding
        .case_or_plan_item
        .as_deref()
        .and_then(|text| text.split_once('/'))
        .map(|(case, _)| case)
        .filter(|case| !case.is_empty())
        .map(str::to_string)
}

/// The verified-assignment identity an admission binding carries, verbatim, when present.
/// Log correlation only (#142 S6): copied from the request as sent, never an authority input.
pub fn admission_binding_assignment_id(binding: &Value) -> Option<String> {
    binding
        .pointer("/verified_assignment/identity")
        .and_then(Value::as_str)
        .filter(|identity| !identity.is_empty())
        .map(str::to_string)
}

pub const TRANSITION_KINDS: [&str; 4] = [
    "semantic_change",
    "source_edit_only",
    "compiler_upgrade",
    "migration",
];
pub const COMPATIBILITIES: [&str; 4] = ["compatible", "backward_compatible", "breaking", "unknown"];
const TRANSITION_NS: &str = "/extensions/godspeed.world_transition";

/// A requested move between two registered worlds, with the facts SEA-Forge verified itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedTransition {
    pub source_world_ref: String,
    pub target_world_ref: String,
    pub transition_kind: String,
    pub reason: String,
    /// Recorded as `compatible` when the closures are equal (provable). Otherwise the sender's claim, which
    /// SEA-Forge cannot check (DomainForge has no world-level diff); `unknown` when none was given.
    pub compatibility: String,
    /// Recomputed from the two registered identities, never taken from the request.
    pub semantic_closure_equal: bool,
    pub semantic_diff_ref: Option<String>,
    pub migration_ref: Option<String>,
    pub evidence_refs: Vec<String>,
}

impl VerifiedTransition {
    /// A move across a semantic change is never allowed without a human approval, whatever policy says.
    pub fn needs_approval(&self) -> bool {
        !self.semantic_closure_equal
    }

    /// The record, shaped exactly as cep's `world-transition.v1` (the schema forbids extra fields).
    pub fn record(&self, authority_decision_ref: Option<&str>) -> Value {
        let mut rec = json!({
            "source_world_ref": self.source_world_ref,
            "target_world_ref": self.target_world_ref,
            "transition_kind": self.transition_kind,
            "reason": self.reason,
            "compatibility": self.compatibility,
            "semantic_closure_equal": self.semantic_closure_equal,
        });
        if let Some(r) = &self.semantic_diff_ref {
            rec["semantic_diff_ref"] = json!(r);
        }
        if let Some(r) = &self.migration_ref {
            rec["migration_ref"] = json!(r);
        }
        if let Some(r) = authority_decision_ref {
            rec["authority_decision_ref"] = json!(r);
        }
        if !self.evidence_refs.is_empty() {
            rec["evidence_refs"] = json!(self.evidence_refs);
        }
        rec
    }
}

fn optional_text(
    envelope: &Value,
    pointer: &str,
    what: &'static str,
) -> Result<Option<String>, CepAuthorityError> {
    match envelope.pointer(pointer) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => Ok(Some(text(envelope, pointer, what)?.to_string())),
    }
}

/// Parse and verify the transition a `world_transition` request asks for. Every refusal happens before any
/// ledger write.
fn verify_transition(
    envelope: &Value,
    source_world_ref: &str,
    worlds: &WorldRegistry,
) -> Result<VerifiedTransition, CepAuthorityError> {
    let target = text(
        envelope,
        &format!("{TRANSITION_NS}/target_world_ref"),
        "world_transition.target_world_ref",
    )?;
    let (source_world, source_identity) = worlds
        .require(source_world_ref)
        .map_err(|e| CepAuthorityError::Transition(format!("source world: {e}")))?;
    let (target_world, target_identity) = worlds
        .require(target)
        .map_err(|e| CepAuthorityError::Transition(format!("target world: {e}")))?;
    if source_world.to_string() == target_world.to_string() {
        return Err(CepAuthorityError::Transition(
            "source and target are the same world; a transition must move somewhere".into(),
        ));
    }
    if worlds.is_prior(&target_world.to_string()) {
        return Err(CepAuthorityError::Transition(format!(
            "target world {target_world} is a prior identity; work moves only into a current world"
        )));
    }
    let closure_equal =
        source_identity.semantic_closure_hash == target_identity.semantic_closure_hash;
    match envelope.pointer(&format!("{TRANSITION_NS}/semantic_closure_equal")) {
        None | Some(Value::Null) => {}
        Some(Value::Bool(claimed)) if *claimed == closure_equal => {}
        Some(_) => {
            return Err(CepAuthorityError::Transition(
                "the claimed semantic_closure_equal contradicts the registered worlds".into(),
            ))
        }
    }
    let kind = text(
        envelope,
        &format!("{TRANSITION_NS}/transition_kind"),
        "world_transition.transition_kind",
    )?;
    if !TRANSITION_KINDS.contains(&kind) {
        return Err(CepAuthorityError::Malformed(
            "world_transition.transition_kind is not a known kind",
        ));
    }
    // A source_edit_only never changes the producer: a producer change is an upgrade, and must say so.
    if kind == "source_edit_only"
        && (source_identity.producer != target_identity.producer
            || source_identity.producer_version != target_identity.producer_version)
    {
        return Err(CepAuthorityError::Transition(format!(
            "transition_kind source_edit_only is misdeclared: the producer changed ({} {} to {} {}); a producer change is a compiler_upgrade",
            source_identity.producer,
            source_identity.producer_version,
            target_identity.producer,
            target_identity.producer_version
        )));
    }
    // A compiler_upgrade keeps every meaning-bearing identity field equal and changes only the producer version.
    // The first differing field is named, so the refusal says exactly what moved.
    if kind == "compiler_upgrade" {
        let equal = [
            (
                "semantic_closure_hash",
                source_identity.semantic_closure_hash == target_identity.semantic_closure_hash,
            ),
            (
                "source_set_hash",
                source_identity.source_set_hash == target_identity.source_set_hash,
            ),
            (
                "semantic_pack_set_hash",
                source_identity.semantic_pack_set_hash == target_identity.semantic_pack_set_hash,
            ),
            (
                "registry_content_hash",
                source_identity.registry_content_hash == target_identity.registry_content_hash,
            ),
            (
                "identity_scheme_version",
                source_identity.identity_scheme_version == target_identity.identity_scheme_version,
            ),
            (
                "language_schema_version",
                source_identity.language_schema_version == target_identity.language_schema_version,
            ),
            (
                "compiler_interpretation_version",
                source_identity.compiler_interpretation_version
                    == target_identity.compiler_interpretation_version,
            ),
            (
                "canonicalization_version",
                source_identity.canonicalization_version
                    == target_identity.canonicalization_version,
            ),
            (
                "producer",
                source_identity.producer == target_identity.producer,
            ),
        ];
        if let Some((field, _)) = equal.iter().find(|(_, same)| !same) {
            return Err(CepAuthorityError::Transition(format!(
                "transition_kind compiler_upgrade is misdeclared: {field} differs between the registered worlds; a compiler_upgrade may change only producer_version"
            )));
        }
        if source_identity.producer_version == target_identity.producer_version {
            return Err(CepAuthorityError::Transition(format!(
                "transition_kind compiler_upgrade is misdeclared: producer_version is {} on both sides, so this is not an upgrade",
                source_identity.producer_version
            )));
        }
    }
    let misdeclared = match kind {
        "source_edit_only" | "compiler_upgrade" => !closure_equal,
        "semantic_change" => closure_equal,
        _ => false,
    };
    if misdeclared {
        return Err(CepAuthorityError::Transition(format!(
            "transition_kind {kind} contradicts the registered worlds (semantic closure {})",
            if closure_equal { "equal" } else { "differs" }
        )));
    }
    let claimed = optional_text(
        envelope,
        &format!("{TRANSITION_NS}/compatibility"),
        "world_transition.compatibility",
    )?;
    if let Some(c) = &claimed {
        if !COMPATIBILITIES.contains(&c.as_str()) {
            return Err(CepAuthorityError::Malformed(
                "world_transition.compatibility is not a known value",
            ));
        }
    }
    let compatibility = if closure_equal {
        "compatible".to_string()
    } else {
        claimed.unwrap_or_else(|| "unknown".into())
    };
    let mut evidence_refs = match envelope.pointer(&format!("{TRANSITION_NS}/evidence_refs")) {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) if items.len() <= 32 => items
            .iter()
            .map(|v| {
                v.as_str()
                    .filter(|s| !s.is_empty() && s.len() <= FIELD_MAX)
                    .map(str::to_string)
                    .ok_or(CepAuthorityError::Malformed(
                        "world_transition.evidence_refs must be short non-empty strings",
                    ))
            })
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => {
            return Err(CepAuthorityError::Malformed(
                "world_transition.evidence_refs must be an array of at most 32",
            ))
        }
    };
    if kind == "compiler_upgrade" {
        // SEA-Forge's own recomputed facts, recorded where the CEP record allows free strings.
        evidence_refs.push(format!(
            "domainforge.producer_version.source:{}",
            source_identity.producer_version
        ));
        evidence_refs.push(format!(
            "domainforge.producer_version.target:{}",
            target_identity.producer_version
        ));
    }
    Ok(VerifiedTransition {
        source_world_ref: source_world.to_string(),
        target_world_ref: target_world.to_string(),
        transition_kind: kind.to_string(),
        reason: text(
            envelope,
            &format!("{TRANSITION_NS}/reason"),
            "world_transition.reason",
        )?
        .to_string(),
        compatibility,
        semantic_closure_equal: closure_equal,
        semantic_diff_ref: optional_text(
            envelope,
            &format!("{TRANSITION_NS}/semantic_diff_ref"),
            "world_transition.semantic_diff_ref",
        )?,
        migration_ref: optional_text(
            envelope,
            &format!("{TRANSITION_NS}/migration_ref"),
            "world_transition.migration_ref",
        )?,
        evidence_refs,
    })
}

fn text<'a>(
    value: &'a Value,
    pointer: &str,
    what: &'static str,
) -> Result<&'a str, CepAuthorityError> {
    let s = value
        .pointer(pointer)
        .and_then(Value::as_str)
        .ok_or(CepAuthorityError::Malformed(what))?;
    if s.is_empty() || s.len() > FIELD_MAX || s.chars().any(char::is_control) {
        return Err(CepAuthorityError::Malformed(what));
    }
    Ok(s)
}

/// Parse an `authority_request`. World binding is checked by the caller's registry.
pub fn parse_request(
    envelope: &Value,
    worlds: &WorldRegistry,
) -> Result<ParsedRequest, CepAuthorityError> {
    let size = serde_json::to_vec(envelope)
        .map(|v| v.len())
        .unwrap_or(usize::MAX);
    if size > MAX_ENVELOPE_BYTES {
        return Err(CepAuthorityError::Oversize(size));
    }
    let kind = text(envelope, "/envelope_kind", "envelope_kind")?;
    if kind != "authority_request" {
        return Err(CepAuthorityError::WrongKind(kind.to_string()));
    }
    let profile = format!(
        "{}@{}",
        text(
            envelope,
            "/extensions/cep.profile/profile_id",
            "extensions.cep.profile.profile_id"
        )?,
        text(
            envelope,
            "/extensions/cep.profile/profile_version",
            "extensions.cep.profile.profile_version"
        )?
    );
    if profile != format!("{REQUEST_PROFILE}@{PROFILE_VERSION}") {
        return Err(CepAuthorityError::WrongProfile(profile));
    }
    let world_ref = text(envelope, "/scope/world_ref", "scope.world_ref")?;
    let (world, _) = worlds
        .require(world_ref)
        .map_err(|e| CepAuthorityError::World(e.to_string()))?;
    let ns = "/extensions/godspeed.authority_request";
    let operation_kind =
        match text(envelope, &format!("{ns}/operation_kind"), "operation_kind")? {
            "action" => OperationKind::Action,
            "capability" => OperationKind::Capability,
            "world_transition" => OperationKind::WorldTransition,
            "device_enrollment" => OperationKind::DeviceEnrollment,
            _ => return Err(CepAuthorityError::Malformed(
                "operation_kind must be action, capability, world_transition or device_enrollment",
            )),
        };
    let claims = parse_claims(envelope, ns)?;
    if operation_kind == OperationKind::DeviceEnrollment {
        require_device_digest(claims.as_ref())?;
        // An approval is kept for an operation and a resource, not for one device: spent here it would fit any other one.
        if envelope.pointer(&format!("{ns}/approval_id")).is_some() {
            return Err(CepAuthorityError::Approval(
                "an approval cannot be used for a device_enrollment".into(),
            ));
        }
    }
    // A prior identity is a place to move work out of, never to act in: only a world_transition may name it.
    if operation_kind != OperationKind::WorldTransition && worlds.is_prior(&world.to_string()) {
        return Err(CepAuthorityError::World(format!(
            "{world} is a prior identity; governed actions run only in a current world, so move the work out with an allowed world_transition first"
        )));
    }
    let transition = if operation_kind == OperationKind::WorldTransition {
        let t = verify_transition(envelope, &world.to_string(), worlds)?;
        // An approval is bound to resource_id, so for a transition it must be the target world: an
        // approval for one move can never be spent on another.
        if text(envelope, &format!("{ns}/operation_name"), "operation_name")? != "transition" {
            return Err(CepAuthorityError::Malformed(
                "operation_name must be transition for a world_transition",
            ));
        }
        if text(envelope, &format!("{ns}/resource_id"), "resource_id")? != t.target_world_ref {
            return Err(CepAuthorityError::Malformed(
                "resource_id must be the target world_ref for a world_transition",
            ));
        }
        Some(t)
    } else {
        None
    };
    let contract_ref = match envelope.pointer(&format!("{ns}/contract_ref")) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.clone()),
    };
    // Kept raw so a malformed binding is a deny with its own reason, not a parse error that appends nothing.
    let admission_binding = match envelope.pointer(&format!("{ns}/admission_binding")) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.clone()),
    };
    let scope = parse_scope(envelope, ns, contract_ref.as_ref())?;
    let operation_name =
        text(envelope, &format!("{ns}/operation_name"), "operation_name")?.to_string();
    let operation_type = match envelope.pointer(&format!("{ns}/operation_type")) {
        None | Some(Value::Null) => operation_name.clone(),
        Some(_) => text(envelope, &format!("{ns}/operation_type"), "operation_type")?.to_string(),
    };
    let stated_class = match envelope.pointer(&format!("{ns}/stated_class")) {
        None | Some(Value::Null) => None,
        Some(_) => Some(text(envelope, &format!("{ns}/stated_class"), "stated_class")?.to_string()),
    };
    let condition_receipts = parse_condition_receipts(envelope, ns)?;
    let optional = |key: &'static str| -> Result<Option<String>, CepAuthorityError> {
        match envelope.pointer(&format!("{ns}/{key}")) {
            None | Some(Value::Null) => Ok(None),
            Some(_) => Ok(Some(
                text(envelope, &format!("{ns}/{key}"), key)?.to_string(),
            )),
        }
    };
    let reverts = optional("reverts")?;
    let cause = optional("cause")?;
    let clears_hold = optional("clears_hold")?;
    if reverts.is_some() != cause.is_some() {
        return Err(CepAuthorityError::Malformed(
            "a rollback names both what it reverts and its cause",
        ));
    }
    if cause
        .as_deref()
        .is_some_and(|c| !crate::decision_holds::CAUSES.contains(&c))
    {
        return Err(CepAuthorityError::Malformed(
            "cause must be regression, rollback_check_failed or owner_objection",
        ));
    }
    if reverts
        .as_ref()
        .is_some_and(|r| r.len() > MAX_OPERATION_ID_BYTES)
    {
        return Err(CepAuthorityError::Malformed("reverts"));
    }
    if (operation_type == HOLD_CLEAR) != clears_hold.is_some() {
        return Err(CepAuthorityError::Malformed(
            "clears_hold is required by, and only valid for, decision_class_hold_clear",
        ));
    }
    // Correlation only, never a verdict input: a malformed trace_id is ignored as absent.
    let trace_id = envelope_trace_id(envelope);
    Ok(ParsedRequest {
        reverts,
        cause,
        clears_hold,
        scope,
        operation_type,
        stated_class,
        condition_receipts,
        envelope_id: text(envelope, "/envelope_id", "envelope_id")?.to_string(),
        world_ref: world.to_string(),
        operation_id: {
            let op = text(envelope, &format!("{ns}/operation_id"), "operation_id")?;
            if op.len() > MAX_OPERATION_ID_BYTES {
                return Err(CepAuthorityError::Malformed("operation_id"));
            }
            op.to_string()
        },
        correlation_id: text(envelope, &format!("{ns}/correlation_id"), "correlation_id")?
            .to_string(),
        subject_actor_ref: text(
            envelope,
            "/authority/0/subject_actor_ref",
            "authority[0].subject_actor_ref",
        )?
        .to_string(),
        kind: operation_kind,
        operation_name: text(envelope, &format!("{ns}/operation_name"), "operation_name")?
            .to_string(),
        resource_id: text(envelope, &format!("{ns}/resource_id"), "resource_id")?.to_string(),
        approval_ref: match envelope.pointer(&format!("{ns}/approval_id")) {
            None | Some(Value::Null) => None,
            Some(_) => {
                Some(text(envelope, &format!("{ns}/approval_id"), "approval_id")?.to_string())
            }
        },
        lineage_refs: lineage_refs_of(envelope)?,
        transition_ref: match envelope.pointer(&format!("{ns}/transition_ref")) {
            None | Some(Value::Null) => None,
            Some(_) => {
                Some(text(envelope, &format!("{ns}/transition_ref"), "transition_ref")?.to_string())
            }
        },
        transition,
        claims,
        contract_ref,
        admission_binding,
        trace_id,
    })
}

/// The operation's scope: `scope` if stated, else the contract_ref's, else owner. A stated scope that
/// disagrees with the contract's is malformed.
fn parse_scope(
    envelope: &Value,
    ns: &str,
    contract_ref: Option<&Value>,
) -> Result<sea_forge_core::contract::Scope, CepAuthorityError> {
    use sea_forge_core::contract::Scope;
    let parse = |t: &str| {
        Scope::parse(t)
            .map_err(|_| CepAuthorityError::Malformed("scope must be owner, global or client:<id>"))
    };
    let stated = match envelope.pointer(&format!("{ns}/scope")) {
        None | Some(Value::Null) => None,
        Some(v) => Some(parse(
            v.as_str().ok_or(CepAuthorityError::Malformed("scope"))?,
        )?),
    };
    // A contract_ref without a scope names an owner contract; a malformed scope is the binder's to deny.
    let from_contract = contract_ref.and_then(|c| match c.get("scope") {
        None | Some(Value::Null) => Some(Scope::Owner),
        Some(v) => v.as_str().and_then(|t| Scope::parse(t).ok()),
    });
    match (stated, from_contract) {
        (Some(a), Some(b)) if a != b => Err(CepAuthorityError::Malformed(
            "scope differs from the contract_ref scope",
        )),
        (Some(a), _) => Ok(a),
        (None, Some(b)) => Ok(b),
        (None, None) => Ok(Scope::Owner),
    }
}

fn parse_condition_receipts(
    envelope: &Value,
    ns: &str,
) -> Result<std::collections::BTreeMap<String, String>, CepAuthorityError> {
    let malformed_receipts = || {
        CepAuthorityError::Malformed(
            "condition_receipts must map condition names to ledger entry ids",
        )
    };
    let Some(raw) = envelope.pointer(&format!("{ns}/condition_receipts")) else {
        return Ok(Default::default());
    };
    if raw.is_null() {
        return Ok(Default::default());
    }
    let map = raw
        .as_object()
        .filter(|m| m.len() <= 32)
        .ok_or_else(malformed_receipts)?;
    map.iter()
        .map(|(k, v)| match v.as_str() {
            Some(id) if k.len() <= 96 && !id.is_empty() && id.len() <= 64 => {
                Ok((k.clone(), id.to_string()))
            }
            _ => Err(malformed_receipts()),
        })
        .collect()
}

#[derive(Debug)]
pub struct CepDecision {
    /// The committed `authority_decision_envelope` payload (read back from the ledger on re-delivery).
    pub envelope: Value,
    pub decision: AuthorityDecision,
    /// The `authority_decision` entry.
    pub committed: CommittedRecordRef,
    /// The `authority_decision_envelope` entry that authenticates `envelope`.
    pub envelope_committed: CommittedRecordRef,
}

/// What lets a verifier check a decision envelope without trusting the transport (#190 D3/D4): the envelope's
/// ledger entry, a fresh signed checkpoint, and the MMR inclusion of that entry under the checkpoint root.
/// `inclusion` reaches the MMR peak containing the entry (the ledger's `prove_entry`); `mmr` is the MMR state
/// whose `stream_root` is `checkpoint.mmr_root`, so the peak is bound to the signed root.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DecisionProof {
    pub entry: LedgerEntry,
    pub checkpoint: LedgerCheckpoint,
    pub inclusion: MerkleProof,
    pub mmr: MmrState,
}

/// Failure injection for tests of the post-decision envelope append. Per thread, so parallel tests never see
/// each other's arming; compiled only into this crate's tests and the `test-seams` feature.
#[cfg(any(test, feature = "test-seams"))]
#[doc(hidden)]
pub mod test_seam {
    use std::cell::Cell;

    thread_local! {
        static FAIL_NEXT_ENVELOPE: Cell<bool> = const { Cell::new(false) };
        static FAIL_NEXT_CLEAR: Cell<bool> = const { Cell::new(false) };
    }

    /// Make the next hold-clear write after an approval-use commit on this thread fail once.
    pub fn fail_next_hold_clear() {
        FAIL_NEXT_CLEAR.with(|f| f.set(true));
    }

    pub(super) fn take_clear_failure() -> bool {
        FAIL_NEXT_CLEAR.with(|f| f.replace(false))
    }

    /// Make the next envelope append on this thread fail once.
    pub fn fail_next_envelope_append() {
        FAIL_NEXT_ENVELOPE.with(|f| f.set(true));
    }

    pub(super) fn take_envelope_failure() -> bool {
        FAIL_NEXT_ENVELOPE.with(|f| f.replace(false))
    }
}

/// What a read-only preview says the authority would do. It is **not** an authority decision: nothing is
/// recorded, so there is no ledger entry behind it, and it is never accepted as authority input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewOutcome {
    WouldAllow,
    WouldDeny,
    RequiresApproval,
    /// The preview could not be computed. Callers must treat this as "not allowed".
    Indeterminate,
}

impl PreviewOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WouldAllow => "would_allow",
            Self::WouldDeny => "would_deny",
            Self::RequiresApproval => "requires_approval",
            Self::Indeterminate => "indeterminate",
        }
    }
}

/// The result of [`CepAuthorityService::preview`]: an outcome plus stable reason codes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CepPreview {
    pub outcome: PreviewOutcome,
    pub reasons: Vec<String>,
}

impl CepPreview {
    fn indeterminate(reason: impl Into<String>) -> Self {
        Self {
            outcome: PreviewOutcome::Indeterminate,
            reasons: vec![reason.into()],
        }
    }
}

pub struct CepAuthorityService<'a> {
    pub engine: &'a PolicyAuthorityEngine,
    pub bundle: &'a AuthorityPolicyBundle,
    pub worlds: &'a WorldRegistry,
    pub root: &'a Path,
    /// How long an escalation stays approvable.
    pub approval_ttl: Duration,
    pub criteria: SettlementCriteria,
}

/// One allowed world transition. `record` validates against cep's `world-transition.v1`.
#[derive(Debug, Clone, PartialEq)]
pub struct TransitionFact {
    pub operation_id: String,
    pub decision_id: String,
    pub requester: String,
    /// Set when a human approval was spent on this move.
    pub approval_id: Option<String>,
    pub ledger_entry: String,
    pub record: Value,
}

impl TransitionFact {
    pub fn to_json(&self) -> Value {
        json!({
            "operation_id": self.operation_id,
            "decision_id": self.decision_id,
            "requester": self.requester,
            "approval_id": self.approval_id,
            "ledger_entry": self.ledger_entry,
            "record": self.record,
        })
    }
}

/// Where an escalation stands, derived from the append-only ledger and nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalState {
    Pending,
    Approved,
    Rejected,
    Expired,
    Used,
}

impl ApprovalState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Expired => "expired",
            Self::Used => "used",
        }
    }
}

/// One escalation and what has happened to it since.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalStanding {
    pub approval_id: String,
    pub state: ApprovalState,
    pub requester: String,
    pub world_ref: String,
    pub kind: String,
    pub operation_name: String,
    pub resource_id: String,
    pub subject_actor_ref: String,
    /// The `execution_profile_digest` claim the escalated request carried, if any: an approval is spent only on it.
    pub execution_profile_digest: Option<String>,
    pub original_request_envelope_id: String,
    pub escalation_entry: String,
    pub expires_at: time::OffsetDateTime,
    pub resolved_by: Option<String>,
}

impl ApprovalStanding {
    pub fn to_json(&self) -> Value {
        json!({
            "approval_id": self.approval_id,
            "state": self.state.as_str(),
            "requester": self.requester,
            "world_ref": self.world_ref,
            "operation_kind": self.kind,
            "operation_name": self.operation_name,
            "resource_id": self.resource_id,
            "subject_actor_ref": self.subject_actor_ref,
            "request_ref": self.original_request_envelope_id,
            "expires_at": sea_forge_core::timefmt::to_rfc3339(self.expires_at),
            "resolved_by": self.resolved_by,
        })
    }
}

fn approval_id_for(operation_id: &str) -> String {
    format!("apr-{operation_id}")
}

/// The action a request asks for, as the decision records it. It is also what a retry is compared against.
/// What a decision means to a preview. Only an unconditional allow is `WouldAllow`: a boundary or degraded
/// disposition carries constraints a preview cannot show the caller, so it is `Indeterminate`.
fn preview_outcome_of(decision: &AuthorityDecision) -> PreviewOutcome {
    match decision.verdict {
        Verdict::Allow if decision.normalized_disposition == NormalizedDisposition::Allow => {
            PreviewOutcome::WouldAllow
        }
        Verdict::Allow => PreviewOutcome::Indeterminate,
        Verdict::Deny => PreviewOutcome::WouldDeny,
        Verdict::Escalate if approvable(decision) => PreviewOutcome::RequiresApproval,
        Verdict::Escalate => PreviewOutcome::Indeterminate,
    }
}

/// `lineage_refs`, every member a string. An absent field is empty; a non-array or a non-string member is
/// refused, never dropped: a dropped member would skip the cross-world check it exists to feed (#111).
fn lineage_refs_of(envelope: &Value) -> Result<Vec<String>, CepAuthorityError> {
    match envelope.get("lineage_refs") {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| {
                v.as_str()
                    .filter(|t| !t.is_empty() && !t.chars().any(char::is_control))
                    .map(str::to_string)
                    .ok_or(CepAuthorityError::Malformed(
                        "lineage_refs members must be non-empty strings",
                    ))
            })
            .collect(),
        Some(_) => Err(CepAuthorityError::Malformed(
            "lineage_refs must be an array of strings",
        )),
    }
}

fn request_action(request: &ParsedRequest) -> AuthorityAction {
    let mut parameters = json!({
        "operation_name": request.operation_name,
        "operation_id": request.operation_id,
        "world_ref": request.world_ref,
        "subject_actor_ref": request.subject_actor_ref,
        "request_envelope_id": request.envelope_id,
    });
    if let Some(t) = &request.transition {
        // The verified facts travel in the committed decision, so the ledger alone can answer what moved.
        parameters["transition"] = t.record(None);
    }
    if let Some(claims) = &request.claims {
        // Recorded with the decision, so the ledger alone shows what the requester asserted when it asked.
        parameters["claims"] = Value::Object(claims.clone());
    }
    if let Some(c) = &request.contract_ref {
        // Recorded with the decision so settlement can resolve the same contract again.
        parameters["contract_ref"] = c.clone();
    }
    if let Some(binding) = &request.admission_binding {
        // Recorded with the allow so the envelope exposes the binding and settlement re-reads its digest.
        parameters["admission_binding"] = binding.clone();
    }
    if let Some(trace_id) = &request.trace_id {
        // Beside world_ref/scope (#142 S6): the ledger alone joins the decision to the caller's trace.
        parameters["trace_id"] = json!(trace_id);
    }
    if request.is_improvement() {
        // The triage inputs, so the ledger alone shows which class table row and scope applied.
        parameters["operation_type"] = json!(request.operation_type);
        parameters["scope"] = json!(request.scope.to_string());
    }
    if let (Some(reverts), Some(cause)) = (&request.reverts, &request.cause) {
        // What a rollback reverts and why, read back when it settles (the circuit breaker).
        parameters["reverts"] = json!(reverts);
        parameters["cause"] = json!(cause);
    }
    if let Some(t) = &request.clears_hold {
        parameters["clears_hold"] = json!(t);
    }
    AuthorityAction::Reserved {
        resource_type: request.kind.resource_type().to_string(),
        resource_id: request.resource_id.clone(),
        parameters,
    }
}

fn escalation_key(operation_id: &str) -> String {
    format!("cep:{operation_id}")
}

/// Turn `decision` into a deny with one reason code, clearing everything an allow or escalate carried.
fn deny(decision: &mut AuthorityDecision, code: &str, reason: String) {
    decision.verdict = Verdict::Deny;
    decision.outcome = Verdict::Deny;
    decision.normalized_disposition = NormalizedDisposition::Deny;
    decision.reason_codes = vec![code.into()];
    decision.reason = reason;
    decision.required_next_steps.clear();
    decision.approval_request_id = None;
    decision.boundary_constraints.clear();
    decision.compensating_controls.clear();
}

/// The settlement packet ledger entry `entry_id`, if it is one.
fn packet_entry<'a>(entries: &'a Entries, entry_id: &str) -> Option<&'a LedgerEntry> {
    entries
        .iter()
        .find(|e| e.entry_ulid == entry_id && e.record_kind == "settlement_packet")
}

/// The scope a settled operation ran in: its residue's, else its contract's, else owner.
fn packet_scope(entries: &Entries, entry: &LedgerEntry) -> Option<sea_forge_core::contract::Scope> {
    use sea_forge_core::contract::Scope;
    let ext = "/extensions/godspeed.settlement_packet";
    if let Some(s) = entry
        .payload
        .pointer(&format!("{ext}/residue/scope"))
        .and_then(Value::as_str)
    {
        return Scope::parse(s).ok();
    }
    let op = operation_subject(entry)?;
    match allowed_operation(entries, op)?
        .contract_ref
        .as_ref()
        .and_then(|c| c.get("scope"))
    {
        None | Some(Value::Null) => Some(Scope::Owner),
        Some(v) => Scope::parse(v.as_str()?).ok(),
    }
}

fn receipt_scope(entries: &Entries, entry_id: &str) -> Option<sea_forge_core::contract::Scope> {
    packet_scope(entries, packet_entry(entries, entry_id)?)
}

/// DR-6: a condition holds when the request cites the final, settled packet of another operation
/// that settled a claim of this name as supported, in the request's scope.
fn condition_holds(
    entries: &Entries,
    name: &str,
    entry_id: &str,
    scope: &sea_forge_core::contract::Scope,
    own_operation: &str,
) -> bool {
    let Some(entry) = packet_entry(entries, entry_id) else {
        return false;
    };
    let ext = "/extensions/godspeed.settlement_packet";
    let p = &entry.payload;
    operation_subject(entry).is_some_and(|op| op != own_operation)
        // Only an improvement settlement is evidence for a condition: its allow bound a contract and
        // its packet carries the residue. A throwaway operation's packet may name any question.
        && p.pointer(&format!("{ext}/residue")).is_some_and(|r| !r.is_null())
        && operation_subject(entry)
            .and_then(|op| allowed_operation(entries, op))
            .is_some_and(|a| {
                a.contract_sha256.is_some()
                    && crate::improvement::is_improvement_operation(a.claims.as_ref())
            })
        && entry
            .idempotency_key
            .as_deref()
            .is_some_and(|k| k.starts_with(SETTLE_SUFFIX_FINAL))
        && p.pointer(&format!("{ext}/overall_status"))
            .and_then(Value::as_str)
            == Some("settled")
        && p.get("settlements")
            .and_then(Value::as_array)
            .is_some_and(|all| {
                all.iter().any(|s| {
                    s.get("question_ref").and_then(Value::as_str) == Some(name)
                        && s.get("settlement_status").and_then(Value::as_str) == Some("settled")
                })
            })
        // The CEP settlement record is closed: the per-question epistemic status lives in the
        // profile extension, keyed by question.
        && p.pointer(&format!("{ext}/question_epistemic"))
            .and_then(|q| q.get(name))
            .and_then(Value::as_str)
            == Some("supported")
        && packet_scope(entries, entry).as_ref() == Some(scope)
}

fn resolve_key(approval_id: &str) -> String {
    format!("cep-approval-resolve:{approval_id}")
}

fn use_key(approval_id: &str) -> String {
    format!("cep-approval-use:{approval_id}")
}

/// Only a policy-driven escalation (a rule that requires approval) can be satisfied by one. Escalations
/// caused by unresolved identity, an active opaque constraint, or an unavailable engine cannot.
fn approvable(decision: &AuthorityDecision) -> bool {
    decision.verdict == Verdict::Escalate
        && decision
            .reason_codes
            .iter()
            .any(|c| c == "policy_escalate" || c == OWNER_CLASS)
        && decision.reason_codes.iter().all(|c| {
            matches!(
                c.as_str(),
                "policy_escalate" | "candidate_resolution" | OWNER_CLASS
            )
        })
}

fn text_at(value: &Value, pointer: &str) -> String {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn find_entry<'e>(entries: &'e Entries, key: &str) -> Option<&'e LedgerEntry> {
    entries.with_key(key).next()
}

impl CepAuthorityService<'_> {
    fn ledger(&self) -> Result<LedgerStream, CepAuthorityError> {
        Ok(LedgerStream::open(
            self.root,
            LEDGER_ID,
            "sea-forge-cep-authority",
        )?)
    }

    fn ledger_existing(&self) -> Result<Option<LedgerStream>, CepAuthorityError> {
        let stream = LedgerStream::open_existing(self.root, LEDGER_ID, "sea-forge-cep-authority")?;
        if !stream.entries_path().exists() {
            return Ok(None);
        }
        Ok(Some(stream))
    }

    /// The standing of one approval, from the ledger. `None` if no such approvable escalation exists.
    fn standing_in(
        &self,
        entries: &Entries,
        approval_id: &str,
        now: time::OffsetDateTime,
    ) -> Option<ApprovalStanding> {
        if approval_id.starts_with("apr-")
            && approval_id[4..].starts_with(SETTLEMENT_PENDING_PREFIX)
        {
            return settlement_standing_in(entries, approval_id, now);
        }
        let operation_id = approval_id.strip_prefix("apr-")?;
        let entry = find_entry(entries, &escalation_key(operation_id))?;
        let decision: AuthorityDecision = serde_json::from_value(entry.payload.clone()).ok()?;
        if !approvable(&decision) {
            return None;
        }
        let action = serde_json::to_value(&decision.action_request.action).ok()?;
        let committed_at = sea_forge_core::timefmt::parse_rfc3339_exact(&entry.committed_at)
            .ok()?
            .to_offset(time::UtcOffset::UTC);
        let expires_at = committed_at + self.approval_ttl;
        let resolution = find_entry(entries, &resolve_key(approval_id));
        let state = if find_entry(entries, &use_key(approval_id)).is_some() {
            ApprovalState::Used
        } else if let Some(resolved) = resolution {
            match resolved
                .payload
                .pointer("/action_request/action/parameters/resolution")
                .and_then(Value::as_str)
            {
                Some("approved") => ApprovalState::Approved,
                _ => ApprovalState::Rejected,
            }
        } else {
            ApprovalState::Pending
        };
        // An approval nobody acted on in time lapses; one that was granted stays granted until used or its
        // own window closes, so an approval cannot outlive its window either.
        let state = match state {
            ApprovalState::Pending | ApprovalState::Approved if now >= expires_at => {
                ApprovalState::Expired
            }
            other => other,
        };
        Some(ApprovalStanding {
            approval_id: approval_id.to_string(),
            state,
            requester: text_at(&entry.payload, "/action_request/actor/actor_id"),
            world_ref: text_at(&action, "/parameters/world_ref"),
            kind: text_at(&action, "/resource_type"),
            operation_name: text_at(&action, "/parameters/operation_name"),
            resource_id: text_at(&action, "/resource_id"),
            subject_actor_ref: text_at(&action, "/parameters/subject_actor_ref"),
            execution_profile_digest: action
                .pointer("/parameters/claims/execution_profile_digest")
                .and_then(Value::as_str)
                .map(str::to_string),
            original_request_envelope_id: decision
                .audit_record
                .evidence_refs
                .iter()
                .find_map(|r| r.strip_prefix("cep:"))
                .unwrap_or_default()
                .to_string(),
            escalation_entry: entry.entry_ulid.clone(),
            expires_at,
            resolved_by: resolution.map(|r| text_at(&r.payload, "/action_request/actor/actor_id")),
        })
    }

    /// Every world transition that was allowed, oldest first, read back from the ledger and nothing else.
    /// A transition exists exactly when its allow decision does: there is no second fact to drift from it.
    pub fn transitions(&self) -> Result<Vec<TransitionFact>, CepAuthorityError> {
        let entries = self.ledger()?.read_entries()?;
        Ok(transitions_in(&entries))
    }
}

/// [`CepAuthorityService::transitions`] over entries already read, so a read-only caller never opens a
/// writable ledger.
fn transitions_in(entries: &Entries) -> Vec<TransitionFact> {
    {
        let mut out = Vec::new();
        for entry in entries {
            let Some(key) = entry.idempotency_key.as_deref() else {
                continue;
            };
            if !(key.starts_with("cep:") || key.starts_with("cep-approval-use:")) {
                continue;
            }
            let Ok(decision) = serde_json::from_value::<AuthorityDecision>(entry.payload.clone())
            else {
                continue;
            };
            if decision.verdict != Verdict::Allow
                || decision.normalized_disposition != NormalizedDisposition::Allow
            {
                continue;
            }
            let Ok(Value::Object(action)) = serde_json::to_value(&decision.action_request.action)
            else {
                continue;
            };
            let action = Value::Object(action);
            if text_at(&action, "/resource_type") != "world_transition" {
                continue;
            }
            let Some(mut record) = action.pointer("/parameters/transition").cloned() else {
                continue;
            };
            // The ledger entry, not `decision_id`: that is only unique within one operation ("auth_01" recurs).
            record["authority_decision_ref"] = json!(entry.entry_ulid);
            out.push(TransitionFact {
                operation_id: text_at(&action, "/parameters/operation_id"),
                decision_id: decision.decision_id.clone(),
                requester: text_at(&entry.payload, "/action_request/actor/actor_id"),
                approval_id: decision
                    .policy_refs
                    .iter()
                    .find_map(|r| r.strip_prefix("approval:"))
                    .map(str::to_string),
                ledger_entry: entry.entry_ulid.clone(),
                record,
            });
        }
        out
    }
}

impl CepAuthorityService<'_> {
    /// A lineage stays in one world. If a request cites an envelope this authority decided in another world, the
    /// only thing that licenses that is an allowed transition from that world to this one, cited as
    /// `transition_ref`. Work already decided stays pinned to its world and is never re-pinned; a request in the
    /// new world carries it forward explicitly. Cited ids this ledger never decided are not judged here.
    ///
    /// Takes the ledger `entries` it judges against (read once by the caller), so a read-only preview never
    /// opens a writable ledger here.
    fn check_lineage_worlds(
        &self,
        request: &ParsedRequest,
        entries: &Entries,
    ) -> Result<(), CepAuthorityError> {
        if request.lineage_refs.is_empty() {
            return Ok(());
        }
        let mut crossed: Vec<String> = Vec::new();
        for entry in entries {
            let Ok(decision) = serde_json::from_value::<AuthorityDecision>(entry.payload.clone())
            else {
                continue;
            };
            let cited = decision.audit_record.evidence_refs.iter().any(|r| {
                r.strip_prefix("cep:")
                    .is_some_and(|id| request.lineage_refs.iter().any(|l| l == id))
            });
            if !cited {
                continue;
            }
            let Ok(action) = serde_json::to_value(&decision.action_request.action) else {
                continue;
            };
            let world = text_at(&action, "/parameters/world_ref");
            if !world.is_empty() && world != request.world_ref && !crossed.contains(&world) {
                crossed.push(world);
            }
        }
        if crossed.is_empty() {
            return Ok(());
        }
        let Some(transition_ref) = &request.transition_ref else {
            return Err(CepAuthorityError::Transition(format!(
                "lineage reaches into {}; moving work between worlds needs an allowed world transition cited as transition_ref",
                crossed.join(", ")
            )));
        };
        let transitions = transitions_in(entries);
        let licensed = transitions
            .iter()
            .find(|t| &t.ledger_entry == transition_ref)
            .ok_or_else(|| {
                CepAuthorityError::Transition(format!(
                    "{transition_ref} is not an allowed world transition"
                ))
            })?;
        let target = text_at(&licensed.record, "/target_world_ref");
        let source = text_at(&licensed.record, "/source_world_ref");
        if target != request.world_ref || crossed.iter().any(|w| *w != source) {
            return Err(CepAuthorityError::Transition(format!(
                "{transition_ref} moves {source} to {target}, which does not cover a lineage from {} into {}",
                crossed.join(", "),
                request.world_ref
            )));
        }
        Ok(())
    }

    /// Every escalation that can be approved, with its current standing.
    pub fn list_approvals(&self) -> Result<Vec<ApprovalStanding>, CepAuthorityError> {
        let entries = self.ledger()?.read_entries()?;
        let now = sea_forge_core::timefmt::now();
        let ids: Vec<String> = entries
            .iter()
            // Only an escalation can be approved, and most decisions are none.
            .filter(|e| e.payload.get("verdict").and_then(Value::as_str) == Some("escalate"))
            .filter_map(|e| {
                e.idempotency_key
                    .as_deref()?
                    .strip_prefix("cep:")
                    .map(approval_id_for)
            })
            .chain(entries.iter().filter_map(|e| {
                (e.record_kind == SETTLEMENT_PENDING_KIND)
                    .then(|| {
                        e.payload
                            .get("pending_id")?
                            .as_str()
                            .map(settlement_approval_id)
                    })
                    .flatten()
            }))
            .collect();
        Ok(ids
            .iter()
            .filter_map(|id| self.standing_in(&entries, id, now))
            .collect())
    }

    /// An allow carries the settlement criteria in force now; settlement is later judged against exactly these.
    fn bind_criteria(&self, decision: &mut AuthorityDecision) {
        if decision.verdict == Verdict::Allow {
            decision
                .policy_refs
                .push(format!("settlement-criteria:{}", self.criteria.sha256()));
        }
    }

    /// An operation that carries an admission binding is on the evidence-eligible path. The binding is
    /// validated against the frozen contract, the authenticated caller and a real, approved approval
    /// *before* the allow stands; then its criterion digest is bound beside the contract and world
    /// bindings, and the allow carries `criterion-binding:<sha256>`. A missing link, a mismatched claimed
    /// digest, an unapproved reference or a principal that is not the caller denies the operation with a
    /// distinct reason, and nothing but that refusal is written.
    fn bind_criterion(
        &self,
        request: &ParsedRequest,
        caller: &Actor,
        entries: &Entries,
        decision: &mut AuthorityDecision,
    ) {
        let Some(raw) = &request.admission_binding else {
            return;
        };
        if decision.verdict == Verdict::Deny {
            // Another check already refused this operation; its refusal stands.
            return;
        }
        let binding: crate::evidence_chain::AdmissionBinding =
            match serde_json::from_value(raw.clone()) {
                Ok(binding) => binding,
                Err(e) => {
                    return deny(
                        decision,
                        ADMISSION_BINDING_INVALID,
                        format!("{ADMISSION_BINDING_INVALID}: {e}"),
                    )
                }
            };
        if let Err(e) = crate::evidence_chain::validate_admission_binding(&binding) {
            return deny(
                decision,
                ADMISSION_BINDING_INVALID,
                format!("{ADMISSION_BINDING_INVALID}: {e}"),
            );
        }
        if binding.principal != caller.actor_id {
            return deny(
                decision,
                ADMISSION_BINDING_PRINCIPAL_MISMATCH,
                format!(
                    "{ADMISSION_BINDING_PRINCIPAL_MISMATCH}: the binding principal {} is not the authenticated caller {}",
                    binding.principal, caller.actor_id
                ),
            );
        }
        match self.standing_in(
            entries,
            &binding.approval_ref,
            sea_forge_core::timefmt::now(),
        ) {
            Some(standing) if standing.state == ApprovalState::Approved => {
                // An approved escalation for one operation, subject, world or requester must not
                // license a binding submitted for another. The approval is resolved to its recorded
                // scope here, before it is accepted, so a request that supplies the approval only
                // inside the binding does not skip the requester/world/operation checks the outer
                // approval path applies.
                let same = standing.world_ref == request.world_ref
                    && standing.kind == request.kind.resource_type()
                    && standing.operation_name == request.operation_name
                    && standing.resource_id == request.resource_id
                    && standing.subject_actor_ref == request.subject_actor_ref
                    && standing.execution_profile_digest.as_deref()
                        == request
                            .claims
                            .as_ref()
                            .and_then(|claims| claims.get("execution_profile_digest"))
                            .and_then(Value::as_str)
                    && standing.requester == caller.actor_id;
                if !same {
                    return deny(
                        decision,
                        ADMISSION_BINDING_SCOPE_MISMATCH,
                        format!(
                            "{ADMISSION_BINDING_SCOPE_MISMATCH}: {} was granted for a different operation, subject, world or requester",
                            binding.approval_ref
                        ),
                    );
                }
            }
            Some(standing) => {
                return deny(
                    decision,
                    ADMISSION_BINDING_UNAPPROVED,
                    format!(
                        "{ADMISSION_BINDING_UNAPPROVED}: {} is {}, not approved",
                        binding.approval_ref,
                        standing.state.as_str()
                    ),
                )
            }
            None => {
                return deny(
                    decision,
                    ADMISSION_BINDING_UNAPPROVED,
                    format!(
                        "{ADMISSION_BINDING_UNAPPROVED}: {} is not a known approval",
                        binding.approval_ref
                    ),
                )
            }
        }
        // #223, Q44/Q48: resolve the CURRENT qualification of every prior evidence reference this
        // admission relies on. A loss of qualification recorded through the authority path refuses
        // the reliance, naming the loss — whatever the policy verdict, so an approval can never
        // license reliance on stale, missing or invalid evidence.
        let facts = crate::qualification::qualification_losses_in(entries);
        for reference in &binding.relies_on {
            if let crate::qualification::Qualification::Disqualified(fact) =
                crate::qualification::resolve_qualification(&facts, reference)
            {
                return deny(
                    decision,
                    RELIANCE_DISQUALIFIED,
                    format!(
                        "{RELIANCE_DISQUALIFIED}: reliance on {} is refused ({}): {} [loss {}]",
                        crate::qualification::evidence_label(reference),
                        fact.loss.state.as_str(),
                        fact.loss.reason,
                        fact.loss_ref
                    ),
                );
            }
        }
        if decision.verdict == Verdict::Allow {
            let reference = format!("criterion-binding:{}", binding.criterion_digest.sha256);
            if !decision.policy_refs.contains(&reference) {
                decision.policy_refs.push(reference);
            }
        }
    }

    /// An operation that names a contract is allowed only if SEA-Forge itself resolves it: under the contracts
    /// root, owned by the contracts account, hashing to the claimed digest. Any failure denies it
    /// (`contract_unbound`), whatever policy said, and an allow carries `contract:<sha256>`.
    fn bind_contract(&self, request: &ParsedRequest, decision: &mut AuthorityDecision) {
        let Some(claimed) = &request.contract_ref else {
            return;
        };
        match contract_binding::resolve_bound_contract(claimed) {
            Ok(digest) => {
                let r = sea_forge_core::contract::contract_ref(&digest);
                if decision.verdict == Verdict::Allow && !decision.policy_refs.contains(&r) {
                    decision.policy_refs.push(r);
                }
            }
            Err(e) => deny(
                decision,
                contract_binding::CONTRACT_UNBOUND,
                format!("{}: {e}", contract_binding::CONTRACT_UNBOUND),
            ),
        }
    }

    /// Scope rules (#171): a client-scoped operation is `client_scope_unavailable`; `library_activate`
    /// needs global scope and no client evidence (`scope_violation`). Either denies, whatever policy said.
    fn check_scope(
        &self,
        request: &ParsedRequest,
        entries: &Entries,
        decision: &mut AuthorityDecision,
    ) {
        if decision.verdict == Verdict::Deny {
            return;
        }
        // A cited receipt that is missing or has an unparsable scope is visible nowhere: deny.
        let mut evidence = Vec::new();
        for (name, id) in &request.condition_receipts {
            match receipt_scope(entries, id) {
                Some(scope) => evidence.push(scope),
                None => {
                    deny(
                        decision,
                        "scope_violation",
                        format!("scope_violation: receipt {id} cited for {name} is missing or has no readable scope"),
                    );
                    return;
                }
            }
        }
        if let Err(d) = sea_forge_core::improvement_scope::check_operation(
            &request.operation_type,
            &request.scope,
            &evidence,
        ) {
            deny(decision, d.reason(), d.to_string());
        }
    }

    /// Decision triage (#169): on an allow of an improvement operation, raise to the owner unless the
    /// policy classes it two-way and every automatic condition has a settled claim in this scope.
    /// Never touches a deny or an escalate.
    fn triage(
        &self,
        request: &ParsedRequest,
        entries: &Entries,
        holds: &dyn Fn() -> Result<std::collections::BTreeSet<String>, ForgeError>,
        decision: &mut AuthorityDecision,
    ) {
        if decision.verdict != Verdict::Allow {
            return;
        }
        if !request.is_improvement() {
            return;
        }
        // A stream that cannot be read holds every type: holds only raise, so fail closed.
        let holds =
            holds().unwrap_or_else(|_| std::iter::once(request.operation_type.clone()).collect());
        let policy = DecisionClassPolicy::load().ok();
        let class = classify(
            policy.as_ref(),
            &request.operation_type,
            request.stated_class.as_deref(),
            &holds,
            |name| {
                request.condition_receipts.get(name).is_some_and(|id| {
                    condition_holds(entries, name, id, &request.scope, &request.operation_id)
                })
            },
        );
        match class {
            Class::Auto => {
                decision.policy_refs.push(CLASS_AUTO_REF.into());
                if let Some(p) = &policy {
                    decision.policy_refs.push(p.policy_ref());
                }
            }
            Class::Owner(why) => {
                decision.verdict = Verdict::Escalate;
                decision.outcome = Verdict::Escalate;
                decision.normalized_disposition = NormalizedDisposition::Escalate;
                decision.reason_codes = vec![OWNER_CLASS.into()];
                decision.reason = format!("{}: {why}", OWNER_CLASS);
                decision.required_next_steps = vec!["approve_owner_class".into()];
                decision.approval_request_id = Some(approval_id_for(&request.operation_id));
                decision.boundary_constraints.clear();
                decision.compensating_controls.clear();
                if let Some(p) = &policy {
                    decision.policy_refs.push(p.policy_ref());
                }
            }
        }
    }

    /// Record one loss of qualification through the authority path (#223, Q44/Q48), linked to the
    /// affected evidence. Policy must allow the `qualification_loss` surface for the caller; a
    /// refusal writes nothing. The fact is appended idempotently: a duplicate delivery commits one
    /// record. Returns the committed fact, which names the loss.
    pub fn record_qualification_loss(
        &self,
        caller: &Actor,
        evidence: crate::evidence_chain::RecordRef,
        state: crate::qualification::LossState,
        reason: &str,
    ) -> Result<crate::qualification::QualificationFact, CepAuthorityError> {
        let loss = crate::qualification::QualificationLoss::new(evidence, state, reason);
        loss.validate()
            .map_err(|e| CepAuthorityError::Qualification(format!("invalid loss: {e}")))?;
        let decision = evaluate_gate(
            self.engine,
            self.bundle,
            self.root,
            "qualification_loss",
            json!({
                "evidence": loss.evidence,
                "state": loss.state.as_str(),
            }),
            &loss.evidence.identity,
            caller,
        )?;
        if decision.verdict != Verdict::Allow {
            return Err(CepAuthorityError::Qualification(format!(
                "the caller {} has no authority to record a loss of qualification: {}",
                caller.actor_id, decision.reason
            )));
        }
        let committed =
            crate::qualification::record_qualification_loss(self.root, &caller.actor_id, &loss)?;
        Ok(crate::qualification::QualificationFact {
            loss,
            loss_ref: committed.entry_ulid().to_string(),
        })
    }

    fn evaluate_with(
        &self,
        engine: &PolicyAuthorityEngine,
        request: &ParsedRequest,
        caller: &Actor,
    ) -> Result<AuthorityDecision, CepAuthorityError> {
        let action = request_action(request);
        let binding = self
            .bundle
            .resolve_identity(&caller.actor_id, caller.role.clone());
        // R3 scoped (#142 S6): a present, validated admission binding names the case; anything
        // else keeps the legacy "cognate" evaluation case byte-identical.
        let derived_case = request.admission_binding.as_ref().and_then(binding_case_id);
        let case_id = derived_case.as_deref().unwrap_or("cognate");
        Ok(engine.evaluate(AuthorityEvaluation {
            actor: caller,
            binding,
            run_id: &request.correlation_id,
            case_id,
            plan_item_id: &request.operation_id,
            sequence: 1,
            action: &action,
            workspace_root: self.root,
            evidence_refs: vec![format!("cep:{}", request.envelope_id)],
            artifacts_root: None,
            timeout_secs: None,
            env_keys: Default::default(),
            opa_candidate: None,
            environment: None,
        })?)
    }

    /// A request whose operation already has a committed decision is a retry: the decision's clock readings
    /// are not the request's, so evaluating again would write a different payload under the same key. Return
    /// the stored decision unchanged when it answered this same request, refuse when it answered another.
    fn replay_decision(
        &self,
        ledger: &LedgerStream,
        envelope: &Value,
        request: &ParsedRequest,
    ) -> Result<Option<CepDecision>, CepAuthorityError> {
        let key = escalation_key(&request.operation_id);
        let entries = ledger.read_entries()?;
        let Some(entry) = entries.of_kind("authority_decision", &key) else {
            return Ok(None);
        };
        let stored: AuthorityDecision = serde_json::from_value(entry.payload.clone())
            .map_err(|e| CepAuthorityError::Internal(format!("stored decision unreadable: {e}")))?;
        if stored.operation != request_action(request) {
            return Err(CepAuthorityError::Internal(format!(
                "ledger_integrity_error: operation {} already has a decision for a different request",
                request.operation_id
            )));
        }
        let mut note = ApprovalNote::default();
        if approvable(&stored) {
            note.approval_id = Some(approval_id_for(&request.operation_id));
            note.issued_expires_at = Some(sea_forge_core::timefmt::to_rfc3339_secs_z(
                sea_forge_core::timefmt::now() + self.approval_ttl,
            ));
        }
        let committed = committed_ref(entry);
        drop(entries);
        let out = decision_envelope(envelope, request, &stored, committed.entry_ulid(), &note)?;
        Ok(Some(self.seal_envelope(ledger, out, stored, committed)?))
    }

    /// Checkpoint the ledger with `key` and prove the decision's envelope entry against that checkpoint. The
    /// ledger does both from one snapshot under one exclusive stream lock (`checkpoint_and_prove`), so a
    /// concurrent append or checkpoint can neither break the checkpoint chain nor move the MMR under the proof.
    pub fn prove_decision(
        &self,
        decision: &CepDecision,
        key: &SigningKey,
        key_id: &str,
    ) -> Result<DecisionProof, CepAuthorityError> {
        self.prove_entry(decision.envelope_committed.entry_ulid(), key, key_id)
    }

    /// Prove a settlement receipt (#117 D1'). The proof is over a `settlement_receipt` attestation entry whose
    /// payload is exactly the receipt projection, never over the settlement packet: an entry hash commits to
    /// its payload, so a proof over the packet would hand its evidence and criteria to the receipt consumer.
    /// `projection` is the wire receipt (the JSON the consumer receives, minus `proof`); it must bind `receipt`.
    pub fn prove_settlement(
        &self,
        receipt: &SettlementReceipt,
        projection: &Value,
        key: &SigningKey,
        key_id: &str,
    ) -> Result<DecisionProof, CepAuthorityError> {
        let bound = |field: &str, expected: &str| {
            projection.get(field).and_then(Value::as_str) == Some(expected)
        };
        if !(bound("operation_id", &receipt.operation_id)
            && bound("ledger_id", &receipt.ledger_id)
            && bound("ledger_entry", &receipt.ledger_entry)
            && bound("payload_hash", &receipt.payload_hash)
            && bound("envelope_id", &receipt.envelope_id))
        {
            return Err(CepAuthorityError::Internal(
                "ledger_integrity_error: receipt projection does not bind the receipt".into(),
            ));
        }
        self.prove_settlement_projection(projection, key, key_id)
    }

    /// Prove a stored receipt projection (recovery entry point, #117 D6): create the attestation entry if a
    /// crash left it missing, then checkpoint and prove it. Never re-executes the settlement and never appends
    /// an authority decision.
    pub fn prove_settlement_projection(
        &self,
        projection: &Value,
        key: &SigningKey,
        key_id: &str,
    ) -> Result<DecisionProof, CepAuthorityError> {
        let attestation = self.ensure_settlement_receipt_entry(projection)?;
        self.prove_entry(attestation.entry_ulid(), key, key_id)
    }

    /// Read-only proof lookup for an already-committed `settlement_receipt` attestation entry
    /// matching `projection`. Appends neither attestation entries nor checkpoints; returns `Ok(None)`
    /// when no matching committed attestation or covering checkpoint exists.
    pub fn inspect_settlement_proof(
        &self,
        settlement_ulid: &str,
        projection: &Value,
    ) -> Result<Option<DecisionProof>, CepAuthorityError> {
        let Some(ledger) = self.ledger_existing()? else {
            return Ok(None);
        };
        let entries = ledger.verified_snapshot_locked()?;
        let key = format!("{SETTLEMENT_RECEIPT_KEY}{settlement_ulid}");
        let Some(attestation) = entries
            .with_key(&key)
            .find(|e| e.record_kind == SETTLEMENT_RECEIPT_KIND && e.payload == *projection)
        else {
            return Ok(None);
        };
        let Some((entry, checkpoint, inclusion, mmr)) =
            ledger.prove_entry_at_committed_checkpoint(&attestation.entry_ulid)?
        else {
            return Ok(None);
        };
        let bound = mmr.root()? == checkpoint.mmr_root
            && mmr.peaks.iter().any(|peak| {
                sea_forge_ledger::types::verify_proof(&entry.entry_hash, peak, &inclusion)
            });
        if !bound {
            return Err(CepAuthorityError::Internal(
                "ledger_integrity_error: inclusion proof does not reach the checkpoint root".into(),
            ));
        }
        Ok(Some(DecisionProof {
            entry,
            checkpoint,
            inclusion,
            mmr,
        }))
    }

    /// Return the already-committed `settlement_receipt` attestation payload for `settlement_ulid`, if any,
    /// so replays under a changed server profile reuse the committed projection rather than rebuilding a conflicting one.
    pub fn committed_settlement_receipt_projection(
        &self,
        settlement_ulid: &str,
    ) -> Result<Option<Value>, CepAuthorityError> {
        let Some(ledger) = self.ledger_existing()? else {
            return Ok(None);
        };
        let entries = ledger.verified_snapshot_locked()?;
        let key = format!("{SETTLEMENT_RECEIPT_KEY}{settlement_ulid}");
        let found = entries
            .with_key(&key)
            .find(|e| e.record_kind == SETTLEMENT_RECEIPT_KIND)
            .map(|e| e.payload.clone());
        Ok(found)
    }

    /// Idempotently append the `settlement_receipt` attestation for the committed settlement the projection
    /// names. The settlement entry is re-read and must match the projection (kind, operation, payload hash,
    /// envelope id); otherwise nothing is written. Two calls, or a call after a crash, yield one entry.
    pub fn ensure_settlement_receipt_entry(
        &self,
        projection: &Value,
    ) -> Result<CommittedRecordRef, CepAuthorityError> {
        let text = |key: &str| {
            projection
                .get(key)
                .and_then(Value::as_str)
                .ok_or_else(|| mismatch_error("projection field missing"))
        };
        let (operation_id, settlement_ulid) = (text("operation_id")?, text("ledger_entry")?);
        let ledger = self.ledger()?;
        // A verified, locked read: the attestation must never bind to unverified ledger history.
        let settlement = ledger
            .verified_snapshot_locked()
            .map_err(|_| mismatch_error("ledger history failed verification"))?
            .iter()
            .find(|e| e.entry_ulid == settlement_ulid)
            .cloned()
            .ok_or_else(|| mismatch_error("settlement entry not found"))?;
        if settlement.record_kind != "settlement_packet"
            || settlement.ledger_id != text("ledger_id")?
            || settlement.payload_hash != text("payload_hash")?
            || settlement
                .payload
                .pointer("/envelope_id")
                .and_then(Value::as_str)
                != Some(text("envelope_id")?)
            || settlement.subject_refs != ["cognate", operation_id]
            || settlement.idempotency_key.as_deref()
                != Some(format!("{SETTLE_SUFFIX_FINAL}{operation_id}").as_str())
        {
            return Err(mismatch_error(
                "receipt projection does not bind the settlement",
            ));
        }
        Ok(ledger.commit_typed_once(
            SETTLEMENT_RECEIPT_KIND,
            format!("{SETTLEMENT_RECEIPT_KEY}{settlement_ulid}"),
            vec![operation_id.to_string(), settlement_ulid.to_string()],
            projection,
            vec![],
        )?)
    }

    fn prove_entry(
        &self,
        ulid: &str,
        key: &SigningKey,
        key_id: &str,
    ) -> Result<DecisionProof, CepAuthorityError> {
        let ledger = self.ledger()?;
        let (entry, checkpoint, inclusion, mmr) = ledger.checkpoint_and_prove(key, key_id, ulid)?;
        // The proof reaches one peak; the peak must be in the MMR state that hashes to the signed root.
        let bound = mmr.root()? == checkpoint.mmr_root
            && mmr.peaks.iter().any(|peak| {
                sea_forge_ledger::types::verify_proof(&entry.entry_hash, peak, &inclusion)
            });
        if !bound {
            return Err(CepAuthorityError::Internal(
                "ledger_integrity_error: inclusion proof does not reach the checkpoint root".into(),
            ));
        }
        Ok(DecisionProof {
            entry,
            checkpoint,
            inclusion,
            mmr,
        })
    }

    /// Refuse, before any ledger side effect, a request whose decision envelope the ledger would refuse (its
    /// redaction policy): the envelope copies request fields, so a secret sentinel in them would otherwise
    /// commit the decision and then fail the envelope append.
    fn precheck_envelope(
        &self,
        envelope: &Value,
        request: &ParsedRequest,
        decision: &AuthorityDecision,
        note: &ApprovalNote,
    ) -> Result<(), CepAuthorityError> {
        let draft = decision_envelope(envelope, request, decision, "pending", note)?;
        sea_forge_ledger::types::check_redaction(&draft)?;
        Ok(())
    }

    /// A retry of an approval-bearing request whose approval-use decision already committed (the envelope append
    /// failed after it): the approval is `Used`, so the normal path would refuse. Return the committed decision
    /// through `seal_envelope` (idempotent) without consuming the approval again. `None` when no approval-use
    /// decision exists for this exact operation and requester.
    fn recover_approval_use(
        &self,
        ledger: &LedgerStream,
        envelope: &Value,
        request: &ParsedRequest,
        caller: &Actor,
        approval_id: &str,
    ) -> Result<Option<CepDecision>, CepAuthorityError> {
        let entries = ledger.read_entries()?;
        let Some(entry) = find_entry(&entries, &use_key(approval_id)) else {
            return Ok(None);
        };
        let stored: AuthorityDecision = serde_json::from_value(entry.payload.clone())
            .map_err(|e| CepAuthorityError::Internal(format!("stored decision unreadable: {e}")))?;
        let same = stored.operation == request_action(request)
            && entry.subject_refs.get(1).map(String::as_str) == Some(request.operation_id.as_str())
            && text_at(&entry.payload, "/action_request/actor/actor_id") == caller.actor_id;
        if !same {
            return Ok(None);
        }
        let standing = self
            .standing_in(&entries, approval_id, sea_forge_core::timefmt::now())
            .ok_or_else(|| {
                CepAuthorityError::Approval(format!(
                    "{approval_id} is not an approvable escalation"
                ))
            })?;
        let mut note = ApprovalNote {
            approval_id: Some(approval_id.to_string()),
            approved_by: standing.resolved_by.clone(),
            consumed: true,
            ..ApprovalNote::default()
        };
        note.lineage
            .push(standing.original_request_envelope_id.clone());
        let committed = committed_ref(entry);
        Ok(Some(self.complete_approval_use(
            ledger,
            envelope,
            request,
            stored,
            committed,
            &note,
            approval_id,
        )?))
    }

    /// Everything that follows the committed approval-use decision, each step idempotent so the first delivery
    /// and a recovery retry run the same code: the owner's approval of a hold clear is the clear (#170), then the
    /// envelope is sealed.
    #[allow(clippy::too_many_arguments)]
    fn complete_approval_use(
        &self,
        ledger: &LedgerStream,
        envelope: &Value,
        request: &ParsedRequest,
        decision: AuthorityDecision,
        committed: CommittedRecordRef,
        note: &ApprovalNote,
        approval_id: &str,
    ) -> Result<CepDecision, CepAuthorityError> {
        if let Some(held) = request
            .clears_hold
            .as_deref()
            .filter(|_| request.operation_type == HOLD_CLEAR)
        {
            #[cfg(any(test, feature = "test-seams"))]
            if test_seam::take_clear_failure() {
                return Err(CepAuthorityError::Internal(
                    "injected hold clear failure".into(),
                ));
            }
            crate::decision_holds::append_clear(
                self.root,
                held,
                &request.operation_id,
                approval_id,
            )?;
        }
        let out = decision_envelope(envelope, request, &decision, committed.entry_ulid(), note)?;
        self.seal_envelope(ledger, out, decision, committed)
    }

    /// Commit the built envelope as `authority_decision_envelope`, once per decision entry (D1 of #190). A
    /// re-delivery returns the committed payload, never the rebuilt one (its `created_at` differs), so the
    /// envelope a caller holds is always the one the ledger authenticates.
    fn seal_envelope(
        &self,
        ledger: &LedgerStream,
        built: Value,
        decision: AuthorityDecision,
        committed: CommittedRecordRef,
    ) -> Result<CepDecision, CepAuthorityError> {
        let key = format!("{ENVELOPE_KEY}{}", committed.entry_ulid());
        let find = || -> Result<Option<LedgerEntry>, CepAuthorityError> {
            Ok(ledger.read_entries()?.of_kind(ENVELOPE_KIND, &key).cloned())
        };
        let entry = match find()? {
            Some(entry) => entry,
            None => {
                let subjects = vec![
                    built["extensions"]["godspeed.authority_decision"]["operation_id"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    committed.entry_ulid().to_string(),
                ];
                #[cfg(any(test, feature = "test-seams"))]
                if test_seam::take_envelope_failure() {
                    return Err(CepAuthorityError::Internal(
                        "injected envelope append failure".into(),
                    ));
                }
                match ledger.commit_typed_once(ENVELOPE_KIND, key.clone(), subjects, &built, vec![])
                {
                    Ok(done) => {
                        return Ok(CepDecision {
                            envelope: built,
                            decision,
                            committed,
                            envelope_committed: done,
                        })
                    }
                    // A concurrent delivery won the race with a different `created_at`: use its record.
                    Err(error) => find()?.ok_or(error)?,
                }
            }
        };
        Ok(CepDecision {
            envelope: entry.payload.clone(),
            decision,
            committed,
            envelope_committed: entry.committed_ref(),
        })
    }

    /// The read phase of [`Self::decide`], shared with [`Self::preview`]: evaluate policy on `engine`, bind
    /// the contract and criterion, check scope, apply the world-transition floor and decision triage. It
    /// writes nothing; `holds` supplies the standing circuit-breaker holds. Returns the decision and whether
    /// the floor turned a policy allow into an approvable escalation (or would have, under an approval).
    fn read_phase(
        &self,
        engine: &PolicyAuthorityEngine,
        request: &ParsedRequest,
        caller: &Actor,
        entries: &Entries,
        holds: &dyn Fn() -> Result<std::collections::BTreeSet<String>, ForgeError>,
    ) -> Result<(AuthorityDecision, bool), CepAuthorityError> {
        let mut decision = self.evaluate_with(engine, request, caller)?;
        self.bind_contract(request, &mut decision);
        // Bind the approved criterion before any other allow path can run, so a bad binding denies the
        // operation and is never overridden (an approval branch only acts on an escalation or floor allow).
        self.bind_criterion(request, caller, entries, &mut decision);
        self.check_scope(request, entries, &mut decision);

        // Floor: a move across a semantic change needs a human whatever policy says. A policy allow becomes an
        // approvable escalation; a deny stays a deny.
        let floor = request
            .transition
            .as_ref()
            .is_some_and(VerifiedTransition::needs_approval);
        let floor_allow = floor && decision.verdict == Verdict::Allow;
        if floor_allow && request.approval_ref.is_none() {
            decision.verdict = Verdict::Escalate;
            decision.outcome = Verdict::Escalate;
            decision.normalized_disposition = NormalizedDisposition::Escalate;
            decision.reason_codes = vec!["policy_escalate".into()];
            decision.reason = "world_transition_requires_approval".into();
            decision.required_next_steps = vec!["approve_world_transition".into()];
            decision.approval_request_id = Some(approval_id_for(&request.operation_id));
            decision.boundary_constraints.clear();
            decision.compensating_controls.clear();
            decision
                .policy_refs
                .push("floor:semantic_closure_differs".into());
        }

        self.triage(request, entries, holds, &mut decision);
        Ok((decision, floor_allow))
    }

    /// Decide one request as the verified `caller`. The decision is committed
    /// before it is returned. A request that carries an `approval_id` revalidates
    /// an earlier escalation: the approval must exist, be approved, unexpired,
    /// unused and for exactly this operation, and policy is evaluated again now.
    pub fn decide(
        &self,
        envelope: &Value,
        caller: &Actor,
    ) -> Result<CepDecision, CepAuthorityError> {
        let request = parse_request(envelope, self.worlds)?;
        let ledger = self.ledger()?;
        if !request.lineage_refs.is_empty() {
            self.check_lineage_worlds(&request, &*ledger.read_entries()?)?;
        }
        if request.approval_ref.is_none() {
            if let Some(replay) = self.replay_decision(&ledger, envelope, &request)? {
                return Ok(replay);
            }
        }
        if let Some(approval_id) = &request.approval_ref {
            if let Some(recovered) =
                self.recover_approval_use(&ledger, envelope, &request, caller, approval_id)?
            {
                return Ok(recovered);
            }
        }
        let phase_entries = ledger.read_entries()?;
        let (mut decision, floor_allow) =
            self.read_phase(self.engine, &request, caller, &phase_entries, &|| {
                crate::decision_holds::active(self.root)
            })?;
        drop(phase_entries);
        let mut note = ApprovalNote::default();

        if let Some(approval_id) = &request.approval_ref {
            let entries = ledger.read_entries()?;
            let standing = self
                .standing_in(&entries, approval_id, sea_forge_core::timefmt::now())
                .ok_or_else(|| {
                    CepAuthorityError::Approval(format!(
                        "{approval_id} is not an approvable escalation"
                    ))
                })?;
            if standing.state != ApprovalState::Approved {
                return Err(CepAuthorityError::Approval(format!(
                    "{approval_id} is {}, not approved",
                    standing.state.as_str()
                )));
            }
            let same = standing.world_ref == request.world_ref
                && standing.kind == request.kind.resource_type()
                && standing.operation_name == request.operation_name
                && standing.resource_id == request.resource_id
                && standing.subject_actor_ref == request.subject_actor_ref
                && standing.execution_profile_digest.as_deref()
                    == request
                        .claims
                        .as_ref()
                        .and_then(|claims| claims.get("execution_profile_digest"))
                        .and_then(Value::as_str)
                && standing.requester == caller.actor_id;
            if !same {
                return Err(CepAuthorityError::Approval(format!(
                    "{approval_id} was granted for a different operation, subject, world or requester"
                )));
            }
            if !request
                .lineage_refs
                .contains(&standing.original_request_envelope_id)
            {
                return Err(CepAuthorityError::Approval(
                    "request lineage does not include the escalated request".into(),
                ));
            }
            note.approval_id = Some(approval_id.clone());
            note.approved_by = standing.resolved_by.clone();
            note.lineage
                .push(standing.original_request_envelope_id.clone());
            // An approval satisfies a policy-driven escalation. It never overrides a deny, and it adds
            // nothing when policy now allows outright.
            if approvable(&decision) || floor_allow {
                decision.verdict = Verdict::Allow;
                decision.outcome = Verdict::Allow;
                decision.normalized_disposition = NormalizedDisposition::Allow;
                decision.reason_codes = vec!["approved_escalation".into()];
                decision.reason = "approved_escalation".into();
                // An owner's approval is not an automatic decision.
                decision.policy_refs.retain(|r| r != CLASS_AUTO_REF);
                decision.required_next_steps.clear();
                decision.approval_request_id = None;
                // An approved allow on a boundary rule is still bound by its constraints (an execution-profile
                // rule by its one digest), so it stays a boundary decision and the envelope exports them.
                if !decision.boundary_constraints.is_empty() {
                    decision.normalized_disposition = NormalizedDisposition::Boundary;
                }
                decision.policy_refs.push(format!("approval:{approval_id}"));
                self.bind_contract(&request, &mut decision);
                self.bind_criteria(&mut decision);
                // The approved escalation turns the decision into an allow; re-bind the criterion now
                // that the verdict is Allow, so an evidence-eligible operation approved this way also
                // records `criterion-binding:<sha256>` in the decision's policy references (SPEC #201
                // §7.2.2). The binding was already validated above; this only records it on the allow.
                self.bind_criterion(&request, caller, &entries, &mut decision);
                drop(entries);
                self.precheck_envelope(
                    envelope,
                    &request,
                    &decision,
                    &ApprovalNote {
                        consumed: true,
                        ..note.clone()
                    },
                )?;
                let committed = ledger
                    .commit_typed_new(
                        "authority_decision",
                        use_key(approval_id),
                        vec!["cognate".into(), request.operation_id.clone()],
                        &decision,
                        vec![standing.escalation_entry.clone()],
                    )
                    .map_err(|_| {
                        CepAuthorityError::Approval(format!("{approval_id} was already used"))
                    })?;
                note.consumed = true;
                return self.complete_approval_use(
                    &ledger,
                    envelope,
                    &request,
                    decision,
                    committed,
                    &note,
                    approval_id,
                );
            }
        }

        self.bind_criteria(&mut decision);
        if approvable(&decision) {
            let approval_id = approval_id_for(&request.operation_id);
            note.approval_id = Some(approval_id);
            note.issued_expires_at = Some(sea_forge_core::timefmt::to_rfc3339_secs_z(
                sea_forge_core::timefmt::now() + self.approval_ttl,
            ));
        }
        self.precheck_envelope(envelope, &request, &decision, &note)?;
        let committed = ledger.commit_typed_once(
            "authority_decision",
            escalation_key(&request.operation_id),
            vec!["cognate".into(), request.operation_id.clone()],
            &decision,
            vec![],
        )?;
        let out = decision_envelope(envelope, &request, &decision, committed.entry_ulid(), &note)?;
        self.seal_envelope(&ledger, out, decision, committed)
    }

    /// Preview [`Self::decide`] for `caller` without recording anything. This is **not** an authority
    /// claim: the answer carries no ledger entry and `decide` never reads it. It runs the same read phase
    /// as `decide` on a fresh engine against a ledger opened without creating anything, so no record, no
    /// directory, no `issued_decisions` entry on the live engine and no approval use is produced.
    /// Fail-closed: every error, an approval-bearing request, or a conflicting recorded decision gives
    /// `Indeterminate`; only a computed policy allow gives `WouldAllow`.
    pub fn preview(&self, envelope: &Value, caller: &Actor) -> CepPreview {
        match self.preview_inner(envelope, caller) {
            Ok(preview) => preview,
            Err(error) => CepPreview::indeterminate(error.class()),
        }
    }

    /// The decision ledger's entries for a preview: verified against their chain and read under the shared
    /// stream lock, without creating anything. A stream that does not exist yet is empty history; a stream
    /// that exists but cannot be inspected, locked or verified is an error.
    fn preview_snapshot(&self) -> Result<std::sync::Arc<Entries>, CepAuthorityError> {
        Ok(crate::decision_holds::verified_entries_or_empty(
            self.root, LEDGER_ID,
        )?)
    }

    fn preview_inner(
        &self,
        envelope: &Value,
        caller: &Actor,
    ) -> Result<CepPreview, CepAuthorityError> {
        let request = parse_request(envelope, self.worlds)?;
        if request.approval_ref.is_some() {
            // Spending an approval is a commit; its outcome is not previewable.
            return Ok(CepPreview::indeterminate("approval_use_not_previewable"));
        }
        // One verified, non-creating snapshot for the whole read phase: history that cannot be read or
        // fails its chain is an error (never "no history"), and every check sees the same generation.
        let entries = self.preview_snapshot()?;
        self.check_lineage_worlds(&request, &entries)?;
        // Read the holds stream for every operation type: damage is an error, never an empty set.
        let holds = crate::decision_holds::active_read_only(self.root)?;
        let key = escalation_key(&request.operation_id);
        // Always evaluate now: a preview never reports more than a fresh evaluation supports, so an
        // allow recorded earlier cannot outlive a role, scope or policy change that would now refuse it.
        let engine = PolicyAuthorityEngine::new(self.bundle.clone())?;
        let (mut fresh, _) =
            self.read_phase(&engine, &request, caller, &entries, &|| Ok(holds.clone()))?;
        self.bind_criteria(&mut fresh);
        self.precheck_envelope(envelope, &request, &fresh, &ApprovalNote::default())?;
        // The commit also redaction-checks the serialized decision, which carries the claims.
        sea_forge_ledger::types::check_redaction(
            &serde_json::to_value(&fresh).map_err(ForgeError::from)?,
        )?;
        let decision = if let Some(entry) = entries.of_kind("authority_decision", &key) {
            // A retry returns the recorded decision; preview says the same, but only to the actor that
            // asked, and only while a fresh evaluation still agrees with it.
            let stored: AuthorityDecision =
                serde_json::from_value(entry.payload.clone()).map_err(|e| {
                    CepAuthorityError::Internal(format!("stored decision unreadable: {e}"))
                })?;
            if stored.operation != request_action(&request) {
                return Ok(CepPreview::indeterminate("ledger_integrity_error"));
            }
            if text_at(&entry.payload, "/action_request/actor/actor_id") != caller.actor_id {
                return Ok(CepPreview::indeterminate("recorded_for_another_actor"));
            }
            if preview_outcome_of(&stored) != preview_outcome_of(&fresh) {
                return Ok(CepPreview::indeterminate("recorded_decision_diverges"));
            }
            stored
        } else {
            fresh
        };
        let reasons = decision.reason_codes.clone();
        let outcome = preview_outcome_of(&decision);
        Ok(CepPreview { outcome, reasons })
    }

    /// Resolve an escalation as the verified `resolver`. The requester can never resolve their own request:
    /// that is checked here, before and independent of policy. Otherwise the policy engine decides whether
    /// this actor may resolve it (a rule for `approval_resolution`).
    pub fn resolve_approval(
        &self,
        approval_id: &str,
        approve: bool,
        resolver: &Actor,
    ) -> Result<Value, CepAuthorityError> {
        let ledger = self.ledger()?;
        let entries = ledger.read_entries()?;
        let Some(standing) =
            self.standing_in(&entries, approval_id, sea_forge_core::timefmt::now())
        else {
            drop(entries);
            if approval_id.starts_with("apr-")
                && approval_id[4..].starts_with(SETTLEMENT_PENDING_PREFIX)
            {
                // A forged or unknown settlement approval is refused and audited.
                ledger.commit_typed(
                    SETTLEMENT_APPROVAL_REFUSED_KIND,
                    vec!["cognate".into(), approval_id.to_string()],
                    &json!({"approval_id": approval_id, "resolver_id": resolver.actor_id, "reason": "unknown_settlement_approval"}),
                    vec![],
                )?;
            }
            return Err(CepAuthorityError::Approval(format!(
                "{approval_id} is not an approvable escalation"
            )));
        };
        drop(entries);
        if resolver.actor_id == standing.requester {
            // Audit the attempt before refusing. Policy is not evaluated for self-resolution.
            #[derive(serde::Serialize)]
            struct SelfResolutionRefusal<'a> {
                approval_id: &'a str,
                requester_id: &'a str,
                resolver_id: &'a str,
                reason: &'static str,
            }
            ledger.commit_typed(
                "approval_self_resolution_refused",
                vec!["cognate".into(), approval_id.to_string()],
                &SelfResolutionRefusal {
                    approval_id,
                    requester_id: &standing.requester,
                    resolver_id: &resolver.actor_id,
                    reason: "self_approval_refused",
                },
                vec![standing.escalation_entry.clone()],
            )?;
            return Err(CepAuthorityError::Approval(format!(
                "self_approval_refused: {} requested {approval_id} and may not resolve it",
                standing.requester
            )));
        }
        if standing.state != ApprovalState::Pending {
            return Err(CepAuthorityError::Approval(format!(
                "{approval_id} is {}, not pending",
                standing.state.as_str()
            )));
        }
        let resolution = if approve { "approved" } else { "rejected" };
        let action = AuthorityAction::Reserved {
            resource_type: "approval_resolution".into(),
            resource_id: approval_id.to_string(),
            parameters: json!({
                "approval_id": approval_id,
                "original_decision_id": standing.escalation_entry,
                "requester_id": standing.requester,
                "resolution": resolution,
                "required_approver_roles": [],
            }),
        };
        let binding = self
            .bundle
            .resolve_identity(&resolver.actor_id, resolver.role.clone());
        let decision = self.engine.evaluate(AuthorityEvaluation {
            actor: resolver,
            binding,
            run_id: approval_id,
            case_id: "cognate",
            plan_item_id: approval_id,
            sequence: 1,
            action: &action,
            workspace_root: self.root,
            evidence_refs: vec![format!("approval:{approval_id}")],
            artifacts_root: None,
            timeout_secs: None,
            env_keys: Default::default(),
            opa_candidate: None,
            environment: None,
        })?;
        if decision.verdict != Verdict::Allow {
            // The attempt is governance-relevant: record the refusal, then refuse.
            ledger.commit_typed(
                "authority_decision",
                vec!["cognate".into(), approval_id.to_string()],
                &decision,
                vec![standing.escalation_entry.clone()],
            )?;
            return Err(CepAuthorityError::Approval(format!(
                "{} may not resolve {approval_id}: {}",
                resolver.actor_id, decision.reason
            )));
        }
        let committed = ledger
            .commit_typed_new(
                "authority_decision",
                resolve_key(approval_id),
                vec!["cognate".into(), approval_id.to_string()],
                &decision,
                vec![standing.escalation_entry.clone()],
            )
            .map_err(|_| {
                CepAuthorityError::Approval(format!("{approval_id} was already resolved"))
            })?;
        Ok(json!({
            "ok": true,
            "approval_id": approval_id,
            "state": resolution,
            "resolved_by": resolver.actor_id,
            "ledger_entry": committed.entry_ulid(),
        }))
    }
}

/// What an accepted evidence packet came to.
#[derive(Debug)]
pub struct EvidenceAck {
    pub operation_id: String,
    pub envelope_id: String,
    pub items: usize,
    pub committed: CommittedRecordRef,
    /// The evidence source every item was checked against, or `None` when any item was taken as stated.
    pub corroborated_by: Option<&'static str>,
}

/// Where an evidence item's original record can be read back, so a packet is checked against what the
/// evidence source itself recorded rather than believed as submitted.
pub trait EvidenceSource {
    /// The source's name, recorded with the evidence (`realitytrace`).
    fn name(&self) -> &'static str;
    /// The item exactly as the source recorded it, after checking that the source's own record is intact.
    /// `Err` says why the item cannot be corroborated.
    fn recorded_item(&self, item: &Value) -> Result<Value, String>;
}

/// How `authority_evidence` treats a packet's items.
pub enum Corroboration<'a> {
    /// Items are taken as stated (no evidence source configured).
    None,
    /// Every item whose `source` is the configured source's name must match its recorded original; with
    /// `required`, an item from any other source is refused.
    Source {
        source: &'a dyn EvidenceSource,
        required: bool,
    },
}

/// Fields a packet item must carry exactly as the evidence source recorded them. Direction and reliability
/// decide settlement, so they must be present in the original.
const CORROBORATED_FIELDS: [&str; 7] = [
    "evidence_id",
    "evidence_type",
    "question_ref",
    "representation_ref",
    "relevance",
    "reliability",
    "direction",
];

fn corroborate(
    items: &[EvidenceItem],
    how: &Corroboration<'_>,
) -> Result<Option<&'static str>, CepAuthorityError> {
    let Corroboration::Source { source, required } = how else {
        return Ok(None);
    };
    // The packet is marked corroborated only when every item was checked; a packet with any item taken
    // as stated must never count later as corroborated evidence.
    let mut every_item_checked = true;
    for item in items {
        let from = item.raw.get("source").and_then(Value::as_str).unwrap_or("");
        if from != source.name() {
            if *required {
                return Err(CepAuthorityError::Evidence(format!(
                    "evidence {} is not from {}; this cell settles only on corroborated evidence",
                    item.id,
                    source.name()
                )));
            }
            every_item_checked = false;
            continue;
        }
        let recorded = source.recorded_item(&item.raw).map_err(|why| {
            CepAuthorityError::Evidence(format!(
                "evidence {} cannot be corroborated against {}: {why}",
                item.id,
                source.name()
            ))
        })?;
        for field in ["direction", "reliability"] {
            if recorded.get(field).and_then(Value::as_str).is_none() {
                return Err(CepAuthorityError::Evidence(format!(
                    "{}'s record of evidence {} has no {field}",
                    source.name(),
                    item.id
                )));
            }
        }
        for field in CORROBORATED_FIELDS {
            if let Some(original) = recorded.get(field) {
                if item.raw.get(field) != Some(original) {
                    return Err(CepAuthorityError::Evidence(format!(
                        "evidence {}: {field} differs from what {} recorded",
                        item.id,
                        source.name()
                    )));
                }
            }
        }
    }
    Ok(every_item_checked.then(|| source.name()))
}

/// The allowlisted, non-sensitive fields of a verified final settlement. Nothing else leaves SEA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlementReceipt {
    pub operation_id: String,
    pub subject_refs: Vec<String>,
    /// Read from the committed ALLOW decision, and equal to the settlement's and every evidence row's.
    pub world_ref: String,
    /// Resolved from the committed ALLOW decision's own operation field.
    pub authority_decision_ref: String,
    pub issuer: String,
    pub status: String,
    pub final_status: bool,
    pub ledger_id: String,
    pub ledger_entry: String,
    pub payload_hash: String,
    pub envelope_id: String,
    /// The digest of the residue the settlement carries (improvement operations only). Absent otherwise.
    pub residue_sha256: Option<String>,
    /// The criteria digest the settlement was judged against (bound into the allow decision).
    pub criteria_sha256: String,
    /// The evidence items the settlement was judged from, in packet order. Empty for an obligation
    /// settlement, whose evidence is RealityTrace's own ledger.
    pub evidence_refs: Vec<String>,
    /// The judge word: `supported`, `contradicted`, `inconsistent` or `unresolved`.
    pub epistemic_status: String,
}

/// `world:<name>@sha256:<64 lowercase hex>`.
pub fn is_world_ref(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("world:") else {
        return false;
    };
    let Some((name, digest)) = rest.rsplit_once("@sha256:") else {
        return false;
    };
    !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && digest.len() == 64
        && digest.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// An envelope reference: bounded, printable, no whitespace.
fn is_envelope_ref(text: &str) -> bool {
    !text.is_empty() && text.len() <= FIELD_MAX && text.chars().all(|c| c.is_ascii_graphic())
}

fn allowed_asserts_obligation(allowed: &AllowedOperation) -> bool {
    allowed
        .claims
        .as_ref()
        .is_some_and(|c| c.contains_key("modality"))
}

fn lineage_of(packet: &Value) -> Vec<&str> {
    packet
        .get("lineage_refs")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// The fields a receipt is projected from, taken from a settlement packet that passed
/// [`packet_receipt_fields`].
pub struct PacketFields {
    pub issuer: String,
    pub envelope_id: String,
    pub status: String,
    pub finality: bool,
}

/// The ONE predicate for "this settlement packet can be projected as a receipt": lineage bounds and shape,
/// envelope id shape, the status set, issuer, profile, and agreement with the committed ALLOW decision.
/// It runs on the packet about to be committed (so an unprojectable settlement is refused instead of
/// committed and then permanently unobtainable) and again on the packet that was committed. A final
/// settlement whose disposition is neither settled nor rejected (an inconsistent obligation) is `NonFinal`.
///
/// The decision reference is the deterministic `env-authority_decision-{operation}` of the operation id
/// that the committed ALLOW row names in its own `parameters.operation_id`; the row does not store the
/// envelope id itself, so what is bound here is that operation, not a stored string.
pub fn packet_receipt_fields(
    packet: &Value,
    operation_id: &str,
    allowed: &AllowedOperation,
) -> Result<PacketFields, ReceiptRefusal> {
    let mismatch = ReceiptRefusal::ReferenceMismatch;
    let ext = "/extensions/godspeed.settlement_packet";
    let text = |pointer: &str| {
        packet
            .pointer(pointer)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty() && s.len() <= FIELD_MAX && !s.chars().any(char::is_control))
    };
    let op = text(&format!("{ext}/operation_id")).ok_or(mismatch)?;
    let world = text("/scope/world_ref").ok_or(mismatch)?;
    let decision_ref = text(&format!("{ext}/authority_decision_ref")).ok_or(mismatch)?;
    let issuer = text("/created_by").ok_or(mismatch)?;
    let envelope_id = text("/envelope_id").ok_or(mismatch)?;
    let status = text(&format!("{ext}/overall_status")).ok_or(mismatch)?;
    let finality = packet
        .pointer(&format!("{ext}/final"))
        .and_then(Value::as_bool)
        .ok_or(mismatch)?;
    if !finality {
        return Err(ReceiptRefusal::NonFinal);
    }
    if status == "unsettled" {
        return Err(ReceiptRefusal::NonFinal);
    }
    let lineage = lineage_of(packet);
    let lineage_ok = if allowed_asserts_obligation(allowed) {
        // An obligation settles from RealityTrace's ledger: its lineage is exactly its ALLOW decision.
        lineage == [allowed.decision_envelope_id.as_str()]
    } else {
        !lineage.is_empty() && lineage.iter().all(|r| is_envelope_ref(r))
    };
    if op != operation_id
        || op.len() > MAX_OPERATION_ID_BYTES
        || issuer != "sea-forge-authority"
        || !matches!(status, "settled" | "rejected")
        || packet.get("envelope_kind").and_then(Value::as_str) != Some("settlement_packet")
        || packet
            .pointer("/extensions/cep.profile/profile_id")
            .and_then(Value::as_str)
            != Some("godspeed.settlement_packet")
        || packet
            .pointer("/extensions/cep.profile/profile_version")
            .and_then(Value::as_str)
            != Some(PROFILE_VERSION)
        || world != allowed.world_ref
        || decision_ref != allowed.decision_envelope_id
        || !is_world_ref(world)
        || !is_envelope_ref(decision_ref)
        || !is_envelope_ref(envelope_id)
        || !envelope_id.starts_with(&format!("env-settlement_packet-{operation_id}-"))
        || !lineage_ok
    {
        return Err(mismatch);
    }
    Ok(PacketFields {
        issuer: issuer.to_string(),
        envelope_id: envelope_id.to_string(),
        status: status.to_string(),
        finality,
    })
}

impl CepAuthorityService<'_> {
    /// Everything about a receipt that can be decided before the settlement commits, so a settlement that
    /// could never be projected is refused rather than committed and then permanently unobtainable: the
    /// history verifies, the ALLOW decision exists with a well-formed world and decision reference, the
    /// operation id fits, and (for evidence settlement) every evidence packet is for that same world.
    fn receipt_preflight(&self, operation_id: &str) -> Result<(), CepAuthorityError> {
        let refused = |r| CepAuthorityError::Receipt(r);
        let ledger = self
            .ledger()
            .map_err(|_| refused(ReceiptRefusal::IntegrityFailed))?;
        let entries = ledger
            .verified_snapshot_locked()
            .map_err(|_| refused(ReceiptRefusal::IntegrityFailed))?;
        let mismatch = || refused(ReceiptRefusal::ReferenceMismatch);
        let allowed = allowed_operation(&entries, operation_id).ok_or_else(mismatch)?;
        if operation_id.len() > MAX_OPERATION_ID_BYTES
            || !is_world_ref(&allowed.world_ref)
            || !is_envelope_ref(&allowed.decision_envelope_id)
        {
            return Err(mismatch());
        }
        if allowed
            .claims
            .as_ref()
            .is_none_or(|c| !c.contains_key("modality"))
        {
            let packets_agree = entries
                .with_subject(operation_id)
                .filter(|e| {
                    e.record_kind == "evidence_packet" && operation_subject(e) == Some(operation_id)
                })
                .all(|e| {
                    e.payload
                        .pointer("/scope/world_ref")
                        .and_then(Value::as_str)
                        == Some(allowed.world_ref.as_str())
                });
            if !packets_agree {
                return Err(mismatch());
            }
        }
        Ok(())
    }

    /// Verify the governing history against ONE pinned, locked read of the authority ledger, then project.
    fn receipt_of(
        &self,
        operation_id: &str,
        outcome: &SettlementOutcome,
    ) -> Result<SettlementReceipt, CepAuthorityError> {
        let refused = |r| CepAuthorityError::Receipt(r);
        if outcome.replayed {
            return Err(refused(ReceiptRefusal::Replay));
        }
        if !outcome.final_status {
            return Err(refused(ReceiptRefusal::NonFinal));
        }
        // The ledger id is checked before anything is opened.
        if outcome.committed.ledger_id() != LEDGER_ID {
            return Err(refused(ReceiptRefusal::ReferenceMismatch));
        }
        let ledger = self
            .ledger()
            .map_err(|_| refused(ReceiptRefusal::IntegrityFailed))?;
        let entries = ledger
            .verified_snapshot_locked()
            .map_err(|_| refused(ReceiptRefusal::IntegrityFailed))?;
        let mismatch = || refused(ReceiptRefusal::ReferenceMismatch);
        let entry = entries
            .iter()
            .find(|e| e.entry_ulid == outcome.committed.entry_ulid())
            .ok_or_else(|| refused(ReceiptRefusal::IntegrityFailed))?;
        if entry.committed_ref() != outcome.committed
            || entry.record_kind != "settlement_packet"
            || entry.idempotency_key.as_deref()
                != Some(format!("{SETTLE_SUFFIX_FINAL}{operation_id}").as_str())
            || entry.subject_refs != ["cognate", operation_id]
        {
            return Err(mismatch());
        }
        let allowed = allowed_operation(&entries, operation_id).ok_or_else(mismatch)?;
        let packet = &entry.payload;
        let fields = packet_receipt_fields(packet, operation_id, &allowed).map_err(refused)?;
        if fields.status != outcome.status || fields.finality != outcome.final_status {
            return Err(mismatch());
        }
        // An evidence settlement's lineage names evidence packets: each is a committed row of this
        // operation, for the same world as the decision. (An obligation's lineage is its decision;
        // `packet_receipt_fields` checked that.)
        if !allowed_asserts_obligation(&allowed) {
            for reference in lineage_of(packet) {
                let backed = entries.iter().any(|e| {
                    e.record_kind == "evidence_packet"
                        && operation_subject(e) == Some(operation_id)
                        && e.payload.pointer("/envelope_id").and_then(Value::as_str)
                            == Some(reference)
                        && e.payload
                            .pointer("/scope/world_ref")
                            .and_then(Value::as_str)
                            == Some(allowed.world_ref.as_str())
                });
                if !backed {
                    return Err(mismatch());
                }
            }
        }
        Ok(SettlementReceipt {
            operation_id: operation_id.to_string(),
            subject_refs: entry.subject_refs.clone(),
            world_ref: allowed.world_ref.clone(),
            authority_decision_ref: allowed.decision_envelope_id.clone(),
            issuer: fields.issuer,
            status: fields.status,
            final_status: fields.finality,
            ledger_id: entry.ledger_id.clone(),
            ledger_entry: entry.entry_ulid.clone(),
            payload_hash: entry.payload_hash.clone(),
            envelope_id: fields.envelope_id,
            residue_sha256: residue_digest_of(packet)?,
            criteria_sha256: packet
                .pointer("/extensions/godspeed.settlement_packet/criteria_sha256")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| allowed.criteria_sha256.clone())
                .unwrap_or_default(),
            evidence_refs: packet
                .get("evidence")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|i| i.get("evidence_id").and_then(Value::as_str))
                .map(str::to_string)
                .collect(),
            epistemic_status: packet
                .pointer("/extensions/godspeed.settlement_packet/epistemic_status")
                .and_then(Value::as_str)
                .unwrap_or("unresolved")
                .to_string(),
        })
    }
}

/// The residue digest a settlement packet carries, after recomputing it from the residue body: a packet
/// whose stated digest is not the digest of its residue is not projected.
fn residue_digest_of(packet: &Value) -> Result<Option<String>, CepAuthorityError> {
    let ext = "/extensions/godspeed.settlement_packet";
    let stated = packet
        .pointer(&format!("{ext}/residue_sha256"))
        .and_then(Value::as_str);
    let body = packet.pointer(&format!("{ext}/residue"));
    match (stated, body) {
        (None, None) => Ok(None),
        (Some(stated), Some(body)) => {
            let actual = sea_forge_core::residue::residue_value_digest(body)?;
            if actual == stated {
                Ok(Some(actual))
            } else {
                Err(CepAuthorityError::Receipt(
                    ReceiptRefusal::ReferenceMismatch,
                ))
            }
        }
        _ => Err(CepAuthorityError::Receipt(
            ReceiptRefusal::ReferenceMismatch,
        )),
    }
}

/// A settlement, with the packet that expresses it.
#[derive(Debug)]
pub struct SettlementOutcome {
    pub status: &'static str,
    pub final_status: bool,
    pub envelope: Value,
    pub committed: CommittedRecordRef,
    /// True when this call returned an earlier final settlement rather than making a new one.
    pub replayed: bool,
}

pub(crate) const SETTLE_SUFFIX_FINAL: &str = "cep-settle-final:";

fn id_text(value: &Value, pointer: &str, what: &'static str) -> Result<String, CepAuthorityError> {
    let s = value
        .pointer(pointer)
        .and_then(Value::as_str)
        .ok_or(CepAuthorityError::Malformed(what))?;
    if s.is_empty() || s.len() > FIELD_MAX || s.chars().any(char::is_control) {
        return Err(CepAuthorityError::Malformed(what));
    }
    Ok(s.to_string())
}

/// An item of a packet's `evidence` array, reduced to what settlement reads.
#[derive(Debug, Clone)]
struct EvidenceItem {
    raw: Value,
    id: String,
    question: String,
    direction: String,
    reliability: String,
}

fn parse_items(packet: &Value) -> Result<Vec<EvidenceItem>, CepAuthorityError> {
    let items = packet
        .get("evidence")
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty())
        .ok_or(CepAuthorityError::Malformed(
            "evidence must be a non-empty array",
        ))?;
    items
        .iter()
        .map(|raw| {
            let direction = raw
                .get("direction")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            if !matches!(direction, "supports" | "contradicts" | "unknown") {
                return Err(CepAuthorityError::Malformed(
                    "evidence direction must be supports, contradicts or unknown",
                ));
            }
            Ok(EvidenceItem {
                raw: raw.clone(),
                id: id_text(raw, "/evidence_id", "evidence_id")?,
                question: id_text(raw, "/question_ref", "evidence question_ref")?,
                direction: direction.to_string(),
                reliability: raw
                    .get("reliability")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            })
        })
        .collect()
}

/// A committed ALLOW decision for `operation_id`: the only thing evidence may hang from.
pub struct AllowedOperation {
    pub world_ref: String,
    pub criteria_sha256: Option<String>,
    /// The `contract:<sha256>` bound at allow, and the `contract_ref` it was resolved from.
    pub contract_sha256: Option<String>,
    pub contract_ref: Option<Value>,
    /// The approved criterion digest bound at allow (`criterion-binding:<sha256>`), when the operation was
    /// admitted on the evidence-eligible path. Settlement refuses a different digest presented afterwards.
    pub criterion_digest: Option<String>,
    /// The prior evidence the admission binding relies on (#223, Q44/Q48), as recorded at allow.
    /// Empty for an admission that relies on nothing already recorded.
    pub relies_on: Vec<crate::evidence_chain::RecordRef>,
    pub decision_envelope_id: String,
    pub claims: Option<serde_json::Map<String, Value>>,
    /// A rollback's reverted operation and cause, as recorded with its allow (#170).
    pub rollback: Option<(String, String)>,
}

/// The operation a record is about: the second subject of a `["cognate", <operation>, ..]` record. Lookups
/// match this field exactly. The fixed `cognate` marker, the corroboration subjects and approval ids are
/// never operations, so an operation id equal to any of them selects nothing it does not own.
pub fn operation_subject(entry: &LedgerEntry) -> Option<&str> {
    match entry.subject_refs.as_slice() {
        [marker, operation, ..] if marker == "cognate" => Some(operation.as_str()),
        _ => None,
    }
}

pub fn allowed_operation(entries: &Entries, operation_id: &str) -> Option<AllowedOperation> {
    entries.with_subject(operation_id).find_map(|entry| {
        let key = entry.idempotency_key.as_deref()?;
        if entry.record_kind != "authority_decision"
            || !(key.starts_with("cep:") || key.starts_with("cep-approval-use:"))
            || operation_subject(entry) != Some(operation_id)
        {
            return None;
        }
        let decision: AuthorityDecision = serde_json::from_value(entry.payload.clone()).ok()?;
        if decision.verdict != Verdict::Allow {
            return None;
        }
        let action = serde_json::to_value(&decision.action_request.action).ok()?;
        // The decision's own operation field must agree with the row's subject.
        if action
            .pointer("/parameters/operation_id")
            .and_then(Value::as_str)
            != Some(operation_id)
        {
            return None;
        }
        Some(AllowedOperation {
            world_ref: text_at(&action, "/parameters/world_ref"),
            criteria_sha256: decision
                .policy_refs
                .iter()
                .find_map(|r| r.strip_prefix("settlement-criteria:"))
                .map(str::to_string),
            contract_sha256: decision
                .policy_refs
                .iter()
                .find_map(|r| r.strip_prefix("contract:"))
                .map(str::to_string),
            contract_ref: action.pointer("/parameters/contract_ref").cloned(),
            criterion_digest: action
                .pointer("/parameters/admission_binding/criterion_digest/sha256")
                .and_then(Value::as_str)
                .map(str::to_string),
            relies_on: action
                .pointer("/parameters/admission_binding/relies_on")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default(),
            rollback: action
                .pointer("/parameters/reverts")
                .and_then(Value::as_str)
                .zip(action.pointer("/parameters/cause").and_then(Value::as_str))
                .map(|(r, c)| (r.to_string(), c.to_string())),
            decision_envelope_id: format!("env-authority_decision-{operation_id}"),
            claims: action
                .pointer("/parameters/claims")
                .and_then(Value::as_object)
                .cloned(),
        })
    })
}

impl CepAuthorityService<'_> {
    /// Evaluate the `evidence_mutation` surface for `caller`. A refusal is committed (it is governance-relevant)
    /// and returned as an error.
    fn gate(
        &self,
        ledger: &LedgerStream,
        surface: &str,
        operation_id: &str,
        caller: &Actor,
    ) -> Result<(), CepAuthorityError> {
        let parameters = json!({ "operation_id": operation_id, "surface": surface });
        commit_gate_decision(
            self.engine,
            self.bundle,
            self.root,
            ledger,
            surface,
            parameters,
            operation_id,
            caller,
        )
    }

    /// The gate for a settlement declaration. The class is derived from the verified ingress, never passed in.
    fn gate_settlement_declaration(
        &self,
        ledger: &LedgerStream,
        operation_id: &str,
        ingress: &VerifiedSettlementIngress<'_>,
    ) -> Result<(), CepAuthorityError> {
        let class = derive_settlement_authority_class(ingress);
        commit_gate_decision(
            self.engine,
            self.bundle,
            self.root,
            ledger,
            "settlement_declaration",
            settlement_parameters(operation_id, class),
            operation_id,
            ingress.caller(),
        )
    }

    /// Re-run the settlement gate a live `settle` / `closure` uses, for a caller about to be handed a STORED
    /// settlement outcome. It executes nothing and reads nothing back: it only answers whether `caller` is
    /// authorized now. The gate records its own decision, as every gate call does.
    pub fn authorize_settlement_replay(
        &self,
        operation_id: &str,
        caller: &Actor,
    ) -> Result<(), CepAuthorityError> {
        let ledger = self.ledger()?;
        let ingress = VerifiedSettlementIngress::verified(
            SettlementIngress::CepSettlement,
            SettlementTransport::None,
            None,
            caller,
            vec![format!("operation:{operation_id}")],
        )?;
        self.gate_settlement_declaration(&ledger, operation_id, &ingress)
    }

    /// The receipt of an operation's committed final settlement, rebuilt from the ledger alone, for the
    /// ADMITTING caller of a settle_receipt whose server died after the commit and before the response was
    /// stored (#117 D6, owner ruling 5). Executes and appends nothing. Fails closed with
    /// `ReferenceMismatch` unless ALL hold: exactly one final settlement exists for the operation, and the
    /// settlement packet's own `declared_by` is `caller`. A settlement another actor made is never handed to this caller.
    pub fn recover_settlement_receipt(
        &self,
        operation_id: &str,
        caller: &Actor,
    ) -> Result<SettlementReceipt, CepAuthorityError> {
        let mismatch = || CepAuthorityError::Receipt(ReceiptRefusal::ReferenceMismatch);
        let ledger = self.ledger()?;
        let entries = ledger
            .verified_snapshot_locked()
            .map_err(|_| CepAuthorityError::Receipt(ReceiptRefusal::IntegrityFailed))?;
        let key = format!("{SETTLE_SUFFIX_FINAL}{operation_id}");
        let mut finals = entries
            .with_key(&key)
            .filter(|e| e.record_kind == "settlement_packet");
        let (Some(settlement), None) = (finals.next(), finals.next()) else {
            return Err(mismatch());
        };
        // The packet names who declared it (both the evidence and the obligation settlement write
        // `declared_by`). Under concurrent settles another actor's gate ALLOW can sit between the winner's
        // gate and its packet, so the packet itself, not the ledger order, says who settled.
        let declared_by = settlement
            .payload
            .pointer("/extensions/godspeed.settlement_packet/declared_by")
            .and_then(Value::as_str);
        if declared_by != Some(caller.actor_id.as_str()) {
            return Err(mismatch());
        }
        // A server that stopped after the final packet committed but before `record_rollback` ran owes the
        // circuit-breaker hold of a for-cause rollback. Completing it is idempotent (one hold per rollback
        // operation) and appends nothing for any other settlement or once the hold exists.
        if let Some(allowed) = allowed_operation(&entries, operation_id) {
            self.record_rollback(&entries, operation_id, &allowed)?;
        }
        self.receipt_of(
            operation_id,
            &SettlementOutcome {
                status: settlement_status_of(&settlement.payload),
                final_status: true,
                envelope: settlement.payload.clone(),
                committed: committed_ref(settlement),
                replayed: false,
            },
        )
    }

    /// Read-only inspection of an operation's committed final settlement receipt for `caller`.
    /// Unlike `recover_settlement_receipt`, never appends rollback holds or mutates durable state.
    pub fn inspect_settlement_receipt(
        &self,
        operation_id: &str,
        caller: &Actor,
    ) -> Result<SettlementReceipt, CepAuthorityError> {
        let mismatch = || CepAuthorityError::Receipt(ReceiptRefusal::ReferenceMismatch);
        let Some(ledger) = self.ledger_existing()? else {
            return Err(mismatch());
        };
        let entries = ledger
            .verified_snapshot_locked()
            .map_err(|_| CepAuthorityError::Receipt(ReceiptRefusal::IntegrityFailed))?;
        let key = format!("{SETTLE_SUFFIX_FINAL}{operation_id}");
        let mut finals = entries
            .with_key(&key)
            .filter(|e| e.record_kind == "settlement_packet");
        let (Some(settlement), None) = (finals.next(), finals.next()) else {
            return Err(mismatch());
        };
        let declared_by = settlement
            .payload
            .pointer("/extensions/godspeed.settlement_packet/declared_by")
            .and_then(Value::as_str);
        if declared_by != Some(caller.actor_id.as_str()) {
            return Err(mismatch());
        }
        self.receipt_of(
            operation_id,
            &SettlementOutcome {
                status: settlement_status_of(&settlement.payload),
                final_status: true,
                envelope: settlement.payload.clone(),
                committed: committed_ref(settlement),
                replayed: false,
            },
        )
    }

    /// Non-recording settlement-authority check for read-only proof inspection. Preserves policy
    /// evaluation and refusal classes without appending any denial decision to the ledger.
    pub fn check_settlement_authority_readonly(
        &self,
        operation_id: &str,
        caller: &Actor,
    ) -> Result<(), CepAuthorityError> {
        if operation_id.is_empty()
            || operation_id.len() > MAX_OPERATION_ID_BYTES
            || operation_id.chars().any(char::is_control)
        {
            return Err(CepAuthorityError::Malformed("operation_id"));
        }
        let ingress = VerifiedSettlementIngress::verified(
            SettlementIngress::CepSettlement,
            SettlementTransport::None,
            None,
            caller,
            vec![format!("operation:{operation_id}")],
        )?;
        let class = derive_settlement_authority_class(&ingress);
        let decision = evaluate_gate(
            self.engine,
            self.bundle,
            self.root,
            "settlement_declaration",
            settlement_parameters(operation_id, class),
            operation_id,
            caller,
        )?;
        match decision.verdict {
            Verdict::Allow => Ok(()),
            Verdict::Escalate => Err(CepAuthorityError::Approval(
                "settlement authority requires approval".into(),
            )),
            Verdict::Deny => Err(CepAuthorityError::Evidence(
                "caller is not authorized to declare settlement for this operation".into(),
            )),
        }
    }

    /// Refuse a caller without settlement authority (recording the denial) before anything about the
    /// operation is read. Callers that look at an operation before settling it call this first.
    pub fn require_settlement_authority(
        &self,
        operation_id: &str,
        caller: &Actor,
    ) -> Result<(), CepAuthorityError> {
        let ledger = self.ledger()?;
        self.precheck_settlement_declaration(&ledger, operation_id, caller)
    }

    /// The settlement gate, run first so a caller without settlement authority is refused (and the refusal
    /// recorded) before anything else about the operation is looked at: whether it was decided, has evidence,
    /// is still pending or is already final. An ALLOW is not recorded here (the existing gate records it where
    /// the work is done), so polling an operation that is not yet settleable appends nothing.
    fn precheck_settlement_declaration(
        &self,
        ledger: &LedgerStream,
        operation_id: &str,
        caller: &Actor,
    ) -> Result<(), CepAuthorityError> {
        // A denial is recorded as audit, but only for an operation id that could name an operation: an
        // empty, over-long or control-character id is malformed input, refused before anything is written.
        if operation_id.is_empty()
            || operation_id.len() > MAX_OPERATION_ID_BYTES
            || operation_id.chars().any(char::is_control)
        {
            return Err(CepAuthorityError::Malformed("operation_id"));
        }
        let ingress = VerifiedSettlementIngress::verified(
            SettlementIngress::CepSettlement,
            SettlementTransport::None,
            None,
            caller,
            vec![format!("operation:{operation_id}")],
        )?;
        let class = derive_settlement_authority_class(&ingress);
        let decision = evaluate_gate(
            self.engine,
            self.bundle,
            self.root,
            "settlement_declaration",
            settlement_parameters(operation_id, class),
            operation_id,
            caller,
        )?;
        if decision.verdict == Verdict::Allow {
            return Ok(());
        }
        // Not allowed: record and refuse exactly as the full gate does.
        self.gate_settlement_declaration(ledger, operation_id, &ingress)
    }

    /// Accept a RealityTrace-derived `evidence_packet` for an operation SEA-Forge allowed. Evidence is recorded;
    /// it settles nothing.
    pub fn submit_evidence(
        &self,
        packet: &Value,
        caller: &Actor,
    ) -> Result<EvidenceAck, CepAuthorityError> {
        self.submit_evidence_with(packet, caller, &Corroboration::None)
    }

    /// `submit_evidence`, checking each item against its evidence source first. A mismatch or an item that
    /// cannot be found commits nothing.
    pub fn submit_evidence_with(
        &self,
        packet: &Value,
        caller: &Actor,
        corroboration: &Corroboration<'_>,
    ) -> Result<EvidenceAck, CepAuthorityError> {
        let size = serde_json::to_vec(packet)
            .map(|v| v.len())
            .unwrap_or(usize::MAX);
        if size > MAX_PACKET_BYTES {
            return Err(CepAuthorityError::Oversize(size));
        }
        let kind = id_text(packet, "/envelope_kind", "envelope_kind")?;
        if kind != "evidence_packet" {
            return Err(CepAuthorityError::WrongKind(kind));
        }
        let profile = format!(
            "{}@{}",
            id_text(
                packet,
                "/extensions/cep.profile/profile_id",
                "extensions.cep.profile.profile_id"
            )?,
            id_text(
                packet,
                "/extensions/cep.profile/profile_version",
                "extensions.cep.profile.profile_version"
            )?
        );
        if profile != format!("godspeed.evidence_packet@{PROFILE_VERSION}") {
            return Err(CepAuthorityError::WrongProfile(profile));
        }
        let world_ref = id_text(packet, "/scope/world_ref", "scope.world_ref")?;
        let (world, _) = self
            .worlds
            .require(&world_ref)
            .map_err(|e| CepAuthorityError::World(e.to_string()))?;
        let envelope_id = id_text(packet, "/envelope_id", "envelope_id")?;
        let ns = "/extensions/godspeed.evidence_packet";
        let operation_id = id_text(packet, &format!("{ns}/operation_id"), "operation_id")?;
        let decision_ref = id_text(
            packet,
            &format!("{ns}/authority_decision_ref"),
            "authority_decision_ref",
        )?;
        let trace_ref = id_text(
            packet,
            &format!("{ns}/execution_trace_ref"),
            "execution_trace_ref",
        )?;
        let lineage: Vec<&str> = packet
            .get("lineage_refs")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if !lineage.contains(&trace_ref.as_str()) {
            return Err(CepAuthorityError::Evidence(
                "lineage does not include the execution trace".into(),
            ));
        }
        if packet
            .get("questions")
            .and_then(Value::as_array)
            .is_none_or(|q| q.is_empty())
        {
            return Err(CepAuthorityError::Malformed(
                "questions must be a non-empty array",
            ));
        }
        let items = parse_items(packet)?;

        let ledger = self.ledger()?;
        let entries = ledger.read_entries()?;
        let allowed = allowed_operation(&entries, &operation_id).ok_or_else(|| {
            CepAuthorityError::Evidence(format!("{operation_id} has no committed allow decision"))
        })?;
        if allowed.decision_envelope_id != decision_ref {
            return Err(CepAuthorityError::Evidence(
                "authority_decision_ref does not name this operation's decision".into(),
            ));
        }
        if allowed.world_ref != world.to_string() {
            return Err(CepAuthorityError::Evidence(
                "evidence is for a different world than the decision".into(),
            ));
        }
        drop(entries);
        self.gate(&ledger, "evidence_mutation", &operation_id, caller)?;
        let corroborated_by = corroborate(&items, corroboration)?;
        let mut subjects = vec!["cognate".to_string(), operation_id.clone()];
        if let Some(by) = corroborated_by {
            subjects.push(format!("corroborated:{by}"));
        }
        let committed = ledger.commit_typed_once(
            "evidence_packet",
            format!("cep-evidence:{envelope_id}"),
            subjects,
            packet,
            vec![],
        )?;
        Ok(EvidenceAck {
            operation_id,
            envelope_id,
            items: items.len(),
            committed,
            corroborated_by,
        })
    }

    /// Settle an operation from the evidence committed for it, against the criteria bound into its allow
    /// decision. `settled` and `rejected` are final; `unsettled` can be re-evaluated when evidence changes.
    pub fn settle(
        &self,
        operation_id: &str,
        caller: &Actor,
    ) -> Result<SettlementOutcome, CepAuthorityError> {
        self.settle_with(operation_id, caller, None)
    }

    /// `settle`, counting only evidence packets corroborated against `required_source` when it is set, so a
    /// packet committed before corroboration was required never decides a settlement.
    pub fn settle_with(
        &self,
        operation_id: &str,
        caller: &Actor,
        required_source: Option<&str>,
    ) -> Result<SettlementOutcome, CepAuthorityError> {
        self.settle_inner(operation_id, caller, required_source, false, None)
    }

    /// The first-call settlement a receipt may be projected from. A nonfinal evaluation is refused AFTER the
    /// settlement gate (so a caller without settlement authority is refused before anything about the operation is read) and BEFORE
    /// any settlement packet is committed. A replay is refused once the gate has passed. The verified
    /// projection is returned only if the governing history verifies.
    pub fn settle_for_receipt(
        &self,
        operation_id: &str,
        caller: &Actor,
        required_source: Option<&str>,
    ) -> Result<SettlementReceipt, CepAuthorityError> {
        let outcome = self.settle_inner(operation_id, caller, required_source, true, None)?;
        self.receipt_of(operation_id, &outcome)
    }

    /// `settle_obligation`, projected as a receipt under the same rules as [`Self::settle_for_receipt`].
    pub fn settle_obligation_for_receipt(
        &self,
        operation_id: &str,
        caller: &Actor,
        source: &dyn obligation::ObligationSource,
    ) -> Result<SettlementReceipt, CepAuthorityError> {
        let outcome = self.settle_obligation_inner(operation_id, caller, source, true)?;
        self.receipt_of(operation_id, &outcome)
    }

    /// Settle an improvement operation: its claims are the bound contract's claims, judged from the
    /// evidence the runner report was mapped to, and the residue rides on the settlement packet. A final
    /// settlement is also projected as a receipt carrying the residue's digest (none on a replay).
    pub fn settle_improvement(
        &self,
        operation_id: &str,
        caller: &Actor,
        improvement: &crate::improvement::ImprovementSettle,
    ) -> Result<(SettlementOutcome, Option<SettlementReceipt>), CepAuthorityError> {
        let outcome = self.settle_inner(operation_id, caller, None, false, Some(improvement))?;
        let receipt = if outcome.final_status && !outcome.replayed {
            Some(self.receipt_of(operation_id, &outcome)?)
        } else {
            None
        };
        Ok((outcome, receipt))
    }

    fn settle_inner(
        &self,
        operation_id: &str,
        caller: &Actor,
        required_source: Option<&str>,
        require_final: bool,
        improvement: Option<&crate::improvement::ImprovementSettle>,
    ) -> Result<SettlementOutcome, CepAuthorityError> {
        let corroborated = required_source.map(|s| format!("corroborated:{s}"));
        let ledger = self.ledger()?;
        self.precheck_settlement_declaration(&ledger, operation_id, caller)?;
        let entries = ledger.read_entries()?;
        let allowed = allowed_operation(&entries, operation_id).ok_or_else(|| {
            CepAuthorityError::Evidence(format!("{operation_id} has no committed allow decision"))
        })?;
        let bound = allowed.criteria_sha256.clone().ok_or_else(|| {
            CepAuthorityError::Evidence("the allow decision carries no settlement criteria".into())
        })?;
        if bound != self.criteria.sha256() {
            return Err(CepAuthorityError::Evidence(
                "settlement criteria changed since this operation was allowed; refusing to judge it against different criteria".into(),
            ));
        }
        // A contract bound at allow must still be exactly that contract.
        let mut bound_claims: Option<Vec<sea_forge_core::contract::ContractClaim>> = None;
        if let Some(bound_contract) = &allowed.contract_sha256 {
            let mut claim = allowed.contract_ref.clone().unwrap_or(Value::Null);
            claim["sha256"] = Value::String(bound_contract.clone());
            let resolved = contract_binding::resolve_bound_contract_full(&claim).map_err(|e| {
                CepAuthorityError::Evidence(format!(
                    "{}: {e}",
                    contract_binding::CONTRACT_DIGEST_MISMATCH
                ))
            })?;
            bound_claims = Some(resolved.contract.criteria);
        }
        if improvement.is_none()
            && crate::improvement::is_improvement_operation(allowed.claims.as_ref())
        {
            return Err(CepAuthorityError::Evidence(format!(
                "{}: {operation_id} was opened by improve open; settle it with settle_improvement",
                crate::improvement::REQUIRES_IMPROVE_SETTLE
            )));
        }
        if let Some(improvement) = improvement {
            crate::improvement::check_improvement_settle(
                improvement,
                caller,
                allowed.claims.as_ref(),
                bound_claims.is_some(),
                allowed.contract_ref.as_ref(),
            )?;
        }
        // Only an improvement settlement is judged claim by claim against the contract; any other
        // operation bound to a contract keeps the evidence-driven questions.
        let claims_decide = if improvement.is_some() {
            bound_claims.clone()
        } else {
            None
        };
        // A final settlement is not made twice.
        let final_key = format!("{SETTLE_SUFFIX_FINAL}{operation_id}");
        let final_replay = entries.with_key(&final_key).next().map(|done| {
            (
                settlement_status_of(&done.payload),
                done.payload.clone(),
                committed_ref(done),
            )
        });
        if let Some((status, payload, committed)) = final_replay {
            drop(entries);
            let ingress = VerifiedSettlementIngress::verified(
                SettlementIngress::CepSettlement,
                SettlementTransport::None,
                None,
                caller,
                vec![format!("operation:{operation_id}")],
            )?;
            self.gate_settlement_declaration(&ledger, operation_id, &ingress)?;
            // Idempotent, so a settle that failed after committing the packet is repaired by the next one.
            if allowed.rollback.is_some() {
                let entries = ledger.read_entries()?;
                self.record_rollback(&entries, operation_id, &allowed)?;
            }
            return Ok(SettlementOutcome {
                status,
                final_status: true,
                envelope: payload,
                committed,
                replayed: true,
            });
        }
        let packets: Vec<&LedgerEntry> = entries
            .with_subject(operation_id)
            .filter(|e| {
                e.record_kind == "evidence_packet"
                    && operation_subject(e) == Some(operation_id)
                    && corroborated
                        .as_ref()
                        .is_none_or(|c| e.subject_refs.iter().any(|s| s == c))
            })
            .collect();
        // The criterion digest bound at allow must be the one this attempt's evidence presents: a digest
        // that changed after the allow is refused, never judged against a different criterion.
        if let Some(bound_criterion) = &allowed.criterion_digest {
            for entry in &packets {
                if let Some(claimed) = entry
                    .payload
                    .pointer("/extensions/godspeed.evidence_packet/criterion_digest")
                    .and_then(Value::as_str)
                {
                    if claimed != bound_criterion {
                        return Err(CepAuthorityError::Evidence(format!(
                            "{CRITERION_DIGEST_MISMATCH}: evidence for {operation_id} carries criterion digest {claimed}, but the allow bound {bound_criterion}"
                        )));
                    }
                }
            }
        }
        // A contract's claims are the questions, so a report with no evidence at all is still judged
        // (every claim unevidenced) instead of refused.
        if packets.is_empty() && claims_decide.is_none() {
            let what = if corroborated.is_some() {
                "corroborated evidence"
            } else {
                "evidence"
            };
            return Err(CepAuthorityError::Evidence(format!(
                "no {what} has been submitted for {operation_id}; an execution alone cannot be settled"
            )));
        }
        // Local: CEP settlement is SEA-Forge's own judgement over the evidence (no SettlementAuthority or
        // SWE_SEED transport is invoked on this path; the record is attributed to `caller`).
        let ingress = VerifiedSettlementIngress::verified(
            SettlementIngress::CepSettlement,
            SettlementTransport::None,
            None,
            caller,
            vec![format!("operation:{operation_id}")],
        )?;
        if require_final || improvement.is_some() {
            self.receipt_preflight(operation_id)?;
        }

        let mut items: Vec<EvidenceItem> = Vec::new();
        let mut questions: Vec<Value> = Vec::new();
        let mut lineage: Vec<String> = Vec::new();
        for entry in &packets {
            for item in parse_items(&entry.payload)? {
                if !items.iter().any(|i| i.id == item.id) {
                    items.push(item);
                }
            }
            for q in entry
                .payload
                .get("questions")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let id = q
                    .get("question_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                if !questions
                    .iter()
                    .any(|e| e.get("question_id").and_then(Value::as_str) == Some(id))
                {
                    questions.push(q.clone());
                }
            }
            lineage.push(text_at(&entry.payload, "/envelope_id"));
        }

        let min_rank = reliability_rank(&self.criteria.min_reliability).unwrap_or(2);
        let mut settlements = Vec::new();
        let mut any_rejected = false;
        let mut all_settled = true;
        let mut any_inconsistent = false;
        let mut any_contradicted = false;
        let mut asked: Vec<String> = match &claims_decide {
            Some(claims) => claims.iter().map(|c| c.claim_id.clone()).collect(),
            None => items.iter().map(|i| i.question.clone()).collect(),
        };
        // A mandatory question (the default) with no evidence is still judged: it is unresolved, so the
        // case cannot be accepted on the strength of its other questions. With a contract, its claims are
        // the questions (see `claims_decide`) and only its mandatory claims decide.
        if claims_decide.is_none() {
            for q in &questions {
                let mandatory = q.get("mandatory").and_then(Value::as_bool).unwrap_or(true);
                if let (true, Some(id)) = (mandatory, q.get("question_id").and_then(Value::as_str))
                {
                    asked.push(id.to_string());
                }
            }
        }
        asked.sort();
        asked.dedup();
        // With a contract only its mandatory claims decide; at least one must exist.
        let decisive = |question: &str| {
            claims_decide
                .as_ref()
                .is_none_or(|claims| claims.iter().any(|c| c.claim_id == question && c.mandatory))
        };
        if claims_decide
            .as_ref()
            .is_some_and(|claims| !claims.iter().any(|c| c.mandatory))
        {
            all_settled = false;
        }
        let residue_digest = improvement
            .map(|i| i.residue.digest())
            .transpose()
            .map_err(CepAuthorityError::from)?;
        let mut set_hash = sha_short(&format!(
            "{}{}",
            items
                .iter()
                .map(|i| i.id.as_str())
                .collect::<Vec<_>>()
                .join("|"),
            residue_digest
                .as_deref()
                .map(|d| format!("#{d}"))
                .unwrap_or_default()
        ));
        let mut question_epistemic = serde_json::Map::new();
        for question in &asked {
            let of: Vec<&EvidenceItem> = items.iter().filter(|i| &i.question == question).collect();
            let contradicting: Vec<&&EvidenceItem> =
                of.iter().filter(|i| i.direction == "contradicts").collect();
            let supporting = of
                .iter()
                .filter(|i| {
                    i.direction == "supports"
                        && reliability_rank(&i.reliability).is_some_and(|r| r >= min_rank)
                })
                .count() as u32;
            let epistemic = match (!contradicting.is_empty(), supporting > 0) {
                (true, true) => {
                    any_inconsistent |= decisive(question);
                    "inconsistent"
                }
                (true, false) => {
                    any_contradicted |= decisive(question);
                    "contradicted"
                }
                _ if supporting >= self.criteria.min_supporting => "supported",
                _ => "unresolved",
            };
            let (status, missing): (&str, Vec<String>) = if !contradicting.is_empty() {
                if decisive(question) {
                    any_rejected = true;
                    all_settled = false;
                }
                ("rejected", vec![])
            } else if supporting >= self.criteria.min_supporting {
                ("settled", vec![])
            } else {
                if decisive(question) {
                    all_settled = false;
                }
                (
                    "unsettled",
                    vec![format!(
                        "{} supporting evidence item(s) at reliability {} or better; {} required",
                        supporting, self.criteria.min_reliability, self.criteria.min_supporting
                    )],
                )
            };
            let mut settlement = json!({
                "settlement_id": format!("set-{operation_id}-{set_hash}-{}", sha_short(question)),
                "settlement_status": status,
                "transformation_ref": format!("tr-{operation_id}"),
                "question_ref": question,
                "evidence_refs": of.iter().map(|i| i.id.clone()).collect::<Vec<_>>(),
                "threshold_basis": format!(
                    "min_supporting={}; min_reliability={}; criteria={}",
                    self.criteria.min_supporting, self.criteria.min_reliability, bound
                ),
            });
            if !missing.is_empty() {
                settlement["missing_evidence"] = json!(missing);
            }
            if !contradicting.is_empty() {
                settlement["unresolved_contradictions"] = json!(contradicting
                    .iter()
                    .map(|i| i.id.clone())
                    .collect::<Vec<_>>());
            }
            // The CEP settlement record is closed: the per-question epistemic status rides in the
            // profile extension (`question_epistemic`), never as a record field.
            question_epistemic.insert(question.clone(), json!(epistemic));
            settlements.push(settlement);
        }
        let status: &'static str = if any_rejected {
            "rejected"
        } else if all_settled {
            "settled"
        } else {
            "unsettled"
        };
        let overall_epistemic = if any_inconsistent {
            "inconsistent"
        } else if any_contradicted {
            "contradicted"
        } else if all_settled {
            "supported"
        } else {
            "unresolved"
        };
        let final_status = status != "unsettled";
        if require_final && !final_status {
            return Err(CepAuthorityError::Receipt(ReceiptRefusal::NonFinal));
        }
        let mut settlement_ext = json!({
            "operation_id": operation_id,
            "authority_decision_ref": allowed.decision_envelope_id,
            "criteria_sha256": bound,
            "epistemic_status": overall_epistemic,
            "question_epistemic": question_epistemic,
            "overall_status": status,
            "final": final_status,
            "declared_by": caller.actor_id,
        });
        if let Some(contract_sha256) = &allowed.contract_sha256 {
            settlement_ext["contract_sha256"] = json!(contract_sha256);
        }
        if !packets.is_empty() {
            let evidence_entries: Vec<&str> =
                packets.iter().map(|p| p.entry_ulid.as_str()).collect();
            settlement_ext["evidence_ledger_entries"] = json!(evidence_entries);
        }
        if let (Some(improvement), Some(digest)) = (improvement, &residue_digest) {
            settlement_ext["residue"] = improvement.residue.to_value()?;
            settlement_ext["residue_sha256"] = json!(digest);
        }
        let now = sea_forge_core::timefmt::to_rfc3339_secs_z(sea_forge_core::timefmt::now());
        let world_ref = packets.first().map_or_else(
            || allowed.world_ref.clone(),
            |p| text_at(&p.payload, "/scope/world_ref"),
        );
        set_hash.truncate(12);
        let settle_key = format!("cep-settle:{operation_id}:{set_hash}");
        let non_final_replay = (!final_status)
            .then(|| {
                entries
                    .with_key(&settle_key)
                    .next()
                    .map(|done| (done.payload.clone(), committed_ref(done)))
            })
            .flatten();
        drop(packets);
        drop(entries);
        let envelope = json!({
            "envelope_id": format!("env-settlement_packet-{operation_id}-{set_hash}"),
            "cep_version": "1.0.0",
            "envelope_version": "1.0",
            "envelope_kind": "settlement_packet",
            "created_at": now,
            "created_by": "sea-forge-authority",
            "scope": {"evaluation_context": "godspeed-settlement_packet", "world_ref": world_ref},
            "boundary_record": {
                "scope": "settlement of one Cognate operation from submitted evidence",
                "included_sections": ["evidence", "questions", "settlements"],
                "excluded_sections": [],
                "known_omissions": ["evidence not submitted to SEA-Forge is not considered"],
                "unknowns": [],
                "redactions": [],
                "compression_notes": [],
                "out_of_scope_entities": [],
                "classification": "internal",
                "limitations": [],
            },
            "completeness_status": "partial",
            "omission_status": "marked",
            "provenance_refs": [format!("prov-settle-{operation_id}-{set_hash}")],
            "validation_status": "valid",
            "lineage_refs": lineage,
            "provenance": [{
                "provenance_id": format!("prov-settle-{operation_id}-{set_hash}"),
                "source_system_refs": ["sea-forge"],
                "producer_refs": ["sea-forge-authority"],
                "production_method": "settlement_evaluation",
                "created_at": now,
            }],
            "questions": questions,
            "evidence": items.iter().map(|i| i.raw.clone()).collect::<Vec<_>>(),
            "settlements": settlements,
            "extensions": {
                "cep.profile": {"profile_id": "godspeed.settlement_packet", "profile_version": PROFILE_VERSION},
                "godspeed.settlement_packet": settlement_ext,
            },
        });
        if require_final || (improvement.is_some() && final_status) {
            packet_receipt_fields(&envelope, operation_id, &allowed)
                .map_err(CepAuthorityError::Receipt)?;
        }
        // The allow is recorded here, immediately before the settlement it authorizes, so a request
        // refused earlier (not settleable yet, unprojectable receipt) appends nothing. A denial was
        // already recorded by the first gate evaluation.
        self.gate_settlement_declaration(&ledger, operation_id, &ingress)?;
        let subjects = vec!["cognate".to_string(), operation_id.to_string()];
        let committed = if final_status {
            match ledger.commit_typed_new(
                "settlement_packet",
                final_key.clone(),
                subjects,
                &envelope,
                vec![],
            ) {
                Ok(c) => c,
                Err(_) => {
                    // Another settlement became final first: return that one.
                    let entries = ledger.read_entries()?;
                    let done = entries.with_key(&final_key).next().ok_or_else(|| {
                        CepAuthorityError::Internal("final settlement vanished".into())
                    })?;
                    return Ok(SettlementOutcome {
                        status: settlement_status_of(&done.payload),
                        final_status: true,
                        envelope: done.payload.clone(),
                        committed: committed_ref(done),
                        replayed: true,
                    });
                }
            }
        } else {
            // The same evidence set gives the same unsettled answer: return the recorded one.
            if let Some((payload, committed)) = non_final_replay {
                return Ok(SettlementOutcome {
                    status,
                    final_status: false,
                    envelope: payload,
                    committed,
                    replayed: true,
                });
            }
            match ledger.commit_typed_new(
                "settlement_packet",
                settle_key.clone(),
                subjects,
                &envelope,
                vec![],
            ) {
                Ok(c) => c,
                Err(err)
                    if matches!(
                        &err,
                        ForgeError::Internal(msg) if msg.contains("idempotency key already committed")
                    ) =>
                {
                    let entries = ledger.read_entries()?;
                    let done = entries.with_key(&settle_key).next().ok_or_else(|| {
                        CepAuthorityError::Internal("non-final settlement vanished".into())
                    })?;
                    return Ok(SettlementOutcome {
                        status: settlement_status_of(&done.payload),
                        final_status: false,
                        envelope: done.payload.clone(),
                        committed: committed_ref(done),
                        replayed: true,
                    });
                }
                Err(err) => return Err(err.into()),
            }
        };
        if final_status && allowed.rollback.is_some() {
            let entries = ledger.read_entries()?;
            self.record_rollback(&entries, operation_id, &allowed)?;
        }
        Ok(SettlementOutcome {
            status,
            final_status,
            envelope,
            committed,
            replayed: false,
        })
    }

    /// Circuit breaker (#170): a settled rollback of an automatic decision, for cause, holds that
    /// decision's operation type. A rollback of an owner-approved decision holds nothing.
    fn record_rollback(
        &self,
        entries: &Entries,
        operation_id: &str,
        allowed: &AllowedOperation,
    ) -> Result<(), CepAuthorityError> {
        if let Some((reverts, cause)) = &allowed.rollback {
            crate::decision_holds::on_rollback_settled(
                self.root,
                entries,
                operation_id,
                reverts,
                cause,
            )?;
        }
        Ok(())
    }
}

fn sha_short(text: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(text.as_bytes()))[..16].to_string()
}

fn settlement_status_of(envelope: &Value) -> &'static str {
    match envelope
        .pointer("/extensions/godspeed.settlement_packet/overall_status")
        .and_then(Value::as_str)
    {
        Some("settled") => "settled",
        Some("rejected") => "rejected",
        _ => "unsettled",
    }
}

fn committed_ref(entry: &LedgerEntry) -> CommittedRecordRef {
    entry.committed_ref()
}

/// What the decision envelope must say about an approval.
#[derive(Default, Clone)]
struct ApprovalNote {
    approval_id: Option<String>,
    /// Escalation: when the approval window closes.
    issued_expires_at: Option<String>,
    approved_by: Option<String>,
    consumed: bool,
    lineage: Vec<String>,
}

/// Who is attesting a settlement declaration. Each caller passes this from its own code path; it is never
/// derived from the declaration record. Parsed strictly: only the two exact spellings are accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettlementAuthorityClass {
    /// Declared by an authority outside this process (the SWE_SEED transport). Escalates under a gated rule.
    External,
    /// Settled by SEA-Forge's own in-process judgement, with no external declarer.
    Local,
}

impl SettlementAuthorityClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::External => "external",
            Self::Local => "local",
        }
    }

    pub fn parse(value: &str) -> Result<Self, CepAuthorityError> {
        match value {
            "external" => Ok(Self::External),
            "local" => Ok(Self::Local),
            _ => Err(CepAuthorityError::Malformed(
                "settlement authority class must be external or local",
            )),
        }
    }
}

/// The trusted ingress a settlement declaration arrives through. The code that owns each path names its own
/// ingress; no caller passes a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettlementIngress {
    /// The production SWE_SEED declaration sent to the strong settlement authority adapter.
    SweSeedDeclaration,
    /// Resume of a pending artifact transition, which declares through the SWE_SEED adapter.
    ArtifactTransitionResume,
    /// CEP `settle` / `settle_with` over evidence SEA-Forge committed itself.
    CepSettlement,
    /// Obligation closure over RealityTrace's ledger.
    ObligationClosure,
}

/// The settlement authority transport a verified ingress reaches, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettlementTransport {
    None,
    SweSeedAdapter,
}

/// What a trusted ingress verified about one settlement declaration: the ingress, the transport it reaches, any
/// adapter attestation it carries, the verified identity it acts as, and the evidence refs it rests on. Built only
/// through [`VerifiedSettlementIngress::verified`], which refuses any ingress/transport/attestation combination
/// that does not match the operation.
#[derive(Debug, Clone)]
pub struct VerifiedSettlementIngress<'a> {
    ingress: SettlementIngress,
    transport: SettlementTransport,
    adapter_attestation_ref: Option<&'a str>,
    caller: &'a Actor,
    evidence_refs: Vec<String>,
}

impl<'a> VerifiedSettlementIngress<'a> {
    pub fn verified(
        ingress: SettlementIngress,
        transport: SettlementTransport,
        adapter_attestation_ref: Option<&'a str>,
        caller: &'a Actor,
        evidence_refs: Vec<String>,
    ) -> Result<Self, CepAuthorityError> {
        let transport_matches = match ingress {
            SettlementIngress::SweSeedDeclaration | SettlementIngress::ArtifactTransitionResume => {
                transport == SettlementTransport::SweSeedAdapter
            }
            SettlementIngress::CepSettlement | SettlementIngress::ObligationClosure => {
                transport == SettlementTransport::None
            }
        };
        if !transport_matches {
            return Err(CepAuthorityError::Malformed(
                "settlement transport does not match its ingress",
            ));
        }
        if adapter_attestation_ref.is_some_and(str::is_empty) {
            return Err(CepAuthorityError::Malformed(
                "settlement adapter attestation is empty",
            ));
        }
        if adapter_attestation_ref.is_some() && transport != SettlementTransport::SweSeedAdapter {
            return Err(CepAuthorityError::Malformed(
                "settlement adapter attestation requires an adapter transport",
            ));
        }
        Ok(Self {
            ingress,
            transport,
            adapter_attestation_ref,
            caller,
            evidence_refs,
        })
    }

    pub fn ingress(&self) -> SettlementIngress {
        self.ingress
    }

    pub fn caller(&self) -> &Actor {
        self.caller
    }

    pub fn evidence_refs(&self) -> &[String] {
        &self.evidence_refs
    }
}

/// The one place a settlement authority class is decided. External when the operation reaches an adapter
/// transport, carries an adapter attestation, or enters through an external ingress. Local only for CEP
/// settlement and obligation closure with no transport. A caller cannot choose the result: it follows from the
/// verified ingress.
pub fn derive_settlement_authority_class(
    ingress: &VerifiedSettlementIngress<'_>,
) -> SettlementAuthorityClass {
    let external = ingress.transport == SettlementTransport::SweSeedAdapter
        || ingress.adapter_attestation_ref.is_some()
        || matches!(
            ingress.ingress,
            SettlementIngress::SweSeedDeclaration | SettlementIngress::ArtifactTransitionResume
        );
    if external {
        SettlementAuthorityClass::External
    } else {
        SettlementAuthorityClass::Local
    }
}

fn settlement_parameters(operation_id: &str, class: SettlementAuthorityClass) -> Value {
    json!({
        "operation_id": operation_id,
        "surface": "settlement_declaration",
        "settlement_authority_class": class.as_str(),
    })
}

/// Evaluate a gate without recording anything.
fn evaluate_gate(
    engine: &PolicyAuthorityEngine,
    bundle: &AuthorityPolicyBundle,
    root: &Path,
    surface: &str,
    parameters: Value,
    operation_id: &str,
    caller: &Actor,
) -> Result<AuthorityDecision, CepAuthorityError> {
    let action = AuthorityAction::Reserved {
        resource_type: surface.to_string(),
        resource_id: operation_id.to_string(),
        parameters,
    };
    let binding = bundle.resolve_identity(&caller.actor_id, caller.role.clone());
    Ok(engine.evaluate(AuthorityEvaluation {
        actor: caller,
        binding,
        run_id: operation_id,
        case_id: "cognate",
        plan_item_id: operation_id,
        sequence: 1,
        action: &action,
        workspace_root: root,
        evidence_refs: vec![format!("operation:{operation_id}")],
        artifacts_root: None,
        timeout_secs: None,
        env_keys: Default::default(),
        opa_candidate: None,
        environment: None,
    })?)
}

/// Evaluate a governed surface against the policy and commit the decision. A refusal is an error and the
/// caller must not proceed. Shared by the CEP settlement callers and every SWE_SEED declaration path, so
/// no path reaches `declare()` without this decision.
#[allow(clippy::too_many_arguments)]
fn commit_gate_evaluation(
    engine: &PolicyAuthorityEngine,
    bundle: &AuthorityPolicyBundle,
    root: &Path,
    ledger: &LedgerStream,
    surface: &str,
    parameters: Value,
    operation_id: &str,
    caller: &Actor,
) -> Result<(AuthorityDecision, CommittedRecordRef), CepAuthorityError> {
    let decision = evaluate_gate(
        engine,
        bundle,
        root,
        surface,
        parameters,
        operation_id,
        caller,
    )?;
    // Every attempt is its own governance event: a re-evaluated decision is never byte-identical, so it
    // is committed plainly rather than under an idempotency key.
    let committed = ledger.commit_typed(
        "authority_decision",
        vec!["cognate".into(), operation_id.to_string()],
        &decision,
        vec![],
    )?;
    Ok((decision, committed))
}

/// Evaluate and commit a gate that must allow outright. Any other verdict is a refusal the caller must honor.
#[allow(clippy::too_many_arguments)]
fn commit_gate_decision(
    engine: &PolicyAuthorityEngine,
    bundle: &AuthorityPolicyBundle,
    root: &Path,
    ledger: &LedgerStream,
    surface: &str,
    parameters: Value,
    operation_id: &str,
    caller: &Actor,
) -> Result<(), CepAuthorityError> {
    let (decision, _) = commit_gate_evaluation(
        engine,
        bundle,
        root,
        ledger,
        surface,
        parameters,
        operation_id,
        caller,
    )?;
    if decision.verdict != Verdict::Allow {
        return Err(CepAuthorityError::Evidence(format!(
            "{} may not use {surface} for {operation_id}: {}",
            caller.actor_id, decision.reason
        )));
    }
    Ok(())
}

/// The outcome of gating one settlement declaration from a verified ingress.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettlementGate {
    /// Policy allows this declaration and no settlement state holds it. The caller may call `declare()`.
    Allowed(SettlementAuthorityClass),
    /// One approved (or policy-allowed, previously pending) settlement was claimed for this attempt. The caller
    /// may call `declare()` once and must then record the outcome: `complete_settlement_resume` on success,
    /// `release_settlement_resume` when the authority was unavailable, `fail_settlement_resume` otherwise.
    /// The declaration must carry `pending_id` and `request_sha256` as its authorisation.
    Resumed {
        class: SettlementAuthorityClass,
        pending_id: String,
        request_sha256: String,
        attempt: u32,
    },
    /// The declaration for this request already completed. Nothing may be declared again.
    Completed {
        pending_id: String,
        declaration_ref: String,
    },
    /// Policy requires approval first. The pending record is durable and was written before this was returned.
    /// The caller must not call `declare()`. `replayed` is true when an identical request already held this record.
    Pending {
        record: Box<SettlementPendingRecord>,
        replayed: bool,
    },
}

/// A settlement declaration held for approval. Written to the authority ledger before a pending outcome is
/// returned. It is never an authoritative declaration.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SettlementPendingRecord {
    pub pending_id: String,
    /// SHA-256 over the canonical request, which includes `case_id`. The same request identity in the same case
    /// always maps to the same record; the same operation in another case is a different record.
    pub request_sha256: String,
    /// The ingress identity hash that `request_sha256` binds to the declared content:
    /// `request_sha256 == bind(ingress_sha256, declared content)`. An authorised declaration must carry the declared
    /// content hash that reproduces `request_sha256` from this value. Empty only on a legacy record, which is refused.
    #[serde(default)]
    pub ingress_sha256: String,
    /// The case the request belongs to. Empty only on a legacy record written before the case was bound into
    /// the request hash. Such a record is never matched by any lookup and is never reused.
    #[serde(default)]
    pub case_id: String,
    pub operation_id: String,
    pub operation_kind: String,
    pub settlement_authority_class: String,
    pub ingress: String,
    pub actor_id: String,
    pub actor_role: String,
    pub identity_binding_hash: Option<String>,
    pub evidence_refs: Vec<String>,
    pub approval_requirement: String,
    /// The committed `authority_decision` that escalated this request.
    pub decision_ref: String,
    pub created_at: String,
    pub expires_at: String,
}

/// Where one settlement pending record stands. Derived from the append-only ledger and nothing else.
///
/// Transitions: `Pending -> Approved -> Resuming -> Completed`, or `Pending|Approved -> Rejected|Expired`,
/// or `Resuming -> Failed`. A released attempt returns to `Approved`. Terminal states are never left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettlementStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
    Resuming { attempt: u32 },
    Completed { declaration_ref: String },
    Failed { reason: String },
}

const SETTLEMENT_PENDING_KIND: &str = "settlement_pending";
const SETTLEMENT_PENDING_KEY: &str = "settlement-pending:";
const SETTLEMENT_PENDING_PREFIX: &str = "settlement-pending-";
const SETTLEMENT_STATE_KIND: &str = "settlement_state";
const SETTLEMENT_APPROVAL_REFUSED_KIND: &str = "settlement_approval_refused";
const SETTLEMENT_APPROVAL_REQUIREMENT: &str = "policy_escalate";
const SETTLEMENT_SURFACE: &str = "settlement_declaration";

/// The approval id a settlement pending record is approved under. It binds to exactly one pending record.
pub fn settlement_approval_id(pending_id: &str) -> String {
    format!("apr-{pending_id}")
}

/// How long an open claim is presumed live, from its `claimed_at`. Longer than the authority timeout any descriptor
/// may carry (enforced on load), so a lapsed lease means the claiming attempt is no longer calling the authority.
pub const SETTLEMENT_CLAIM_LEASE_SECS: i64 = 900;

/// Time reserved inside the lease for the work after the authority returns: reading its output, checking the echo,
/// and appending the declaration. A descriptor timeout must leave this headroom below the lease.
pub const SETTLEMENT_CLAIM_HEADROOM_SECS: i64 = 300;

fn state_key(pending_id: &str, suffix: &str) -> String {
    format!("settlement-state:{pending_id}:{suffix}")
}

/// Record, on the open attempt of `pending_id`, the process group of the SWE_SEED command that was just spawned.
/// Create-only per attempt. Called by the transport right after the spawn; a failure must stop the command.
pub fn record_command_launch(
    root: &Path,
    pending_id: &str,
    launch: &CommandLaunch,
) -> Result<(), CepAuthorityError> {
    let ledger = settlement_ledger(root)?;
    let entries = ledger.read_entries()?;
    let record = require_pending(&entries, pending_id)?;
    let attempt = match status_in(&entries, &record, sea_forge_core::timefmt::now()) {
        SettlementStatus::Resuming { attempt } => attempt,
        other => {
            return Err(CepAuthorityError::Internal(format!(
            "settlement {pending_id} is {other:?}; there is no open attempt to record a launch on"
        )))
        }
    };
    drop(entries);
    ledger.commit_typed_once(
        SETTLEMENT_STATE_KIND,
        state_key(pending_id, &format!("launched:{attempt}")),
        vec![record.operation_id.clone(), record.pending_id.clone()],
        &state_payload(
            &record,
            "launched",
            json!({
                "attempt": attempt,
                "pgid": launch.pgid,
                "leader_starttime": launch.leader_starttime,
                "boot_id": launch.boot_id,
            }),
        ),
        vec![record.decision_ref.clone()],
    )?;
    Ok(())
}

/// The launch evidence recorded for one attempt. `None`: no entry (a claim from before this evidence existed).
/// `Some(Err)`: an entry exists but cannot be read, which must never be treated as "no entry".
fn recorded_launch(
    entries: &Entries,
    record: &SettlementPendingRecord,
    attempt: u32,
) -> Option<Result<CommandLaunch, String>> {
    let key = state_key(&record.pending_id, &format!("launched:{attempt}"));
    let payload = &find_entry(entries, &key)?.payload;
    let optional_text = |pointer: &str| match payload.pointer(pointer) {
        Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        _ => Err(format!("launch record has no valid {pointer}")),
    };
    Some((|| {
        let pgid = payload
            .pointer("/pgid")
            .and_then(Value::as_u64)
            .and_then(|pgid| u32::try_from(pgid).ok())
            .filter(|pgid| *pgid > 0)
            .ok_or_else(|| "launch record has no valid /pgid".to_string())?;
        Ok(CommandLaunch {
            pgid,
            leader_starttime: optional_text("/leader_starttime")?,
            boot_id: optional_text("/boot_id")?,
        })
    })())
}

impl SettlementIngress {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SweSeedDeclaration => "swe_seed_declaration",
            Self::ArtifactTransitionResume => "artifact_transition_resume",
            Self::CepSettlement => "cep_settlement",
            Self::ObligationClosure => "obligation_closure",
        }
    }
}

/// The canonical identity of one settlement declaration request. Field order is fixed by this struct and
/// evidence refs are sorted, so the hash is stable. Timestamps are excluded on purpose.
#[derive(serde::Serialize)]
struct CanonicalSettlementRequest<'a> {
    case_id: &'a str,
    ingress: &'a str,
    operation_id: &'a str,
    operation_kind: &'a str,
    settlement_authority_class: &'a str,
    actor_id: &'a str,
    actor_role: &'a str,
    identity_binding_hash: Option<&'a str>,
    evidence_refs: Vec<&'a str>,
    approval_requirement: &'a str,
}

/// The identity of one request, computed before anything is written. `request_sha256` is the ingress identity only;
/// the pending id derives from it, so a claim finds its record whatever content it presents. The approved request
/// hash binds this to the declared content.
struct SettlementIdentity {
    case_id: String,
    operation_id: String,
    request_sha256: String,
    pending_id: String,
    actor_role: String,
    identity_binding_hash: Option<String>,
}

fn settlement_identity(
    bundle: &AuthorityPolicyBundle,
    case_id: &str,
    operation_id: &str,
    class: SettlementAuthorityClass,
    ingress: &VerifiedSettlementIngress<'_>,
) -> Result<SettlementIdentity, CepAuthorityError> {
    use sha2::{Digest, Sha256};
    let caller = ingress.caller();
    let identity_binding_hash = bundle
        .resolve_identity(&caller.actor_id, caller.role.clone())
        .identity_binding_hash;
    let role = serde_json::to_value(&caller.role)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .ok_or(CepAuthorityError::Internal(
            "settlement caller role is not serializable".into(),
        ))?;
    let mut evidence_refs: Vec<&str> = ingress.evidence_refs().iter().map(String::as_str).collect();
    evidence_refs.sort_unstable();
    evidence_refs.dedup();
    let canonical = CanonicalSettlementRequest {
        case_id,
        ingress: ingress.ingress().as_str(),
        operation_id,
        operation_kind: SETTLEMENT_SURFACE,
        settlement_authority_class: class.as_str(),
        actor_id: &caller.actor_id,
        actor_role: &role,
        identity_binding_hash: identity_binding_hash.as_deref(),
        evidence_refs,
        approval_requirement: SETTLEMENT_APPROVAL_REQUIREMENT,
    };
    let bytes = serde_json::to_vec(&canonical).map_err(|_| {
        CepAuthorityError::Internal("settlement request is not serializable".into())
    })?;
    let request_sha256 = hex::encode(Sha256::digest(bytes));
    let pending_id = pending_id_for(&request_sha256);
    Ok(SettlementIdentity {
        case_id: case_id.to_string(),
        operation_id: operation_id.to_string(),
        request_sha256,
        pending_id,
        actor_role: role,
        identity_binding_hash,
    })
}

/// The pending id a canonical request hash maps to. A declaration's authorisation must derive from its own hash.
fn pending_id_for(request_sha256: &str) -> String {
    format!("{SETTLEMENT_PENDING_PREFIX}{}", &request_sha256[..32])
}

fn settlement_ledger(root: &Path) -> Result<LedgerStream, CepAuthorityError> {
    Ok(LedgerStream::open(
        root,
        LEDGER_ID,
        "sea-forge-cep-authority",
    )?)
}

/// The admission binding a committed ALLOW recorded for `operation_id`, when the operation is on the
/// evidence-eligible path (#210). Settlement-side criterion evaluation (#212) is judged against exactly
/// this binding — never against one a caller presents after the allow — so the server reads it here and
/// passes it to the settlement crate. A read-only lookup over the recorded decision: `None` when the
/// operation was never allowed, or was allowed without a binding.
pub fn admitted_binding(
    root: &Path,
    operation_id: &str,
) -> Result<Option<crate::evidence_chain::AdmissionBinding>, CepAuthorityError> {
    let entries = settlement_ledger(root)?.read_entries()?;
    let found = entries.with_subject(operation_id).find_map(|entry| {
        let key = entry.idempotency_key.as_deref()?;
        if entry.record_kind != "authority_decision"
            || !(key.starts_with("cep:") || key.starts_with("cep-approval-use:"))
            || operation_subject(entry) != Some(operation_id)
        {
            return None;
        }
        let decision: AuthorityDecision = serde_json::from_value(entry.payload.clone()).ok()?;
        if decision.verdict != Verdict::Allow {
            return None;
        }
        let action = serde_json::to_value(&decision.action_request.action).ok()?;
        let raw = action.pointer("/parameters/admission_binding")?.clone();
        serde_json::from_value(raw).ok()
    });
    Ok(found)
}

fn malformed_pending() -> CepAuthorityError {
    CepAuthorityError::Internal(
        "ledger_integrity_error: malformed settlement_pending record".into(),
    )
}

fn pending_record_in(
    entries: &Entries,
    pending_id: &str,
) -> Result<Option<SettlementPendingRecord>, CepAuthorityError> {
    entries
        .iter()
        .filter(|entry| {
            entry.record_kind == SETTLEMENT_PENDING_KIND
                && entry.payload.get("pending_id").and_then(Value::as_str) == Some(pending_id)
        })
        .map(|entry| serde_json::from_value(entry.payload.clone()).map_err(|_| malformed_pending()))
        .collect::<Result<Vec<SettlementPendingRecord>, _>>()?
        .into_iter()
        // A legacy record (no case bound) is quarantined: no lookup may match it.
        .find(|record| !record.case_id.is_empty())
        .map(Ok)
        .transpose()
}

fn require_pending(
    entries: &Entries,
    pending_id: &str,
) -> Result<SettlementPendingRecord, CepAuthorityError> {
    pending_record_in(entries, pending_id)?.ok_or_else(|| {
        CepAuthorityError::Approval(format!("{pending_id} is not a settlement pending record"))
    })
}

/// Derive where one pending record stands from the ledger. Terminal records win; then an open claim; then the
/// approval resolution; then the window. Nothing here is cached.
fn status_in(
    entries: &Entries,
    record: &SettlementPendingRecord,
    now: time::OffsetDateTime,
) -> SettlementStatus {
    let prefix = format!("settlement-state:{}:", record.pending_id);
    let states: Vec<(&str, &LedgerEntry)> = entries
        .iter()
        .filter_map(|entry| {
            let suffix = entry.idempotency_key.as_deref()?.strip_prefix(&prefix)?;
            Some((suffix, entry))
        })
        .collect();
    let find = |suffix: &str| {
        states
            .iter()
            .find(|(s, _)| *s == suffix)
            .map(|(_, entry)| *entry)
    };
    // An attempt is closed by one create-only marker, so its latest closing outcome decides the status.
    let closing = states
        .iter()
        .filter_map(|(s, entry)| {
            let attempt = s.strip_prefix("closed:")?.parse::<u32>().ok()?;
            Some((attempt, *entry))
        })
        .max_by_key(|(attempt, _)| *attempt);
    if let Some((_, entry)) = closing {
        match text_at(&entry.payload, "/state").as_str() {
            "completed" => {
                return SettlementStatus::Completed {
                    declaration_ref: text_at(&entry.payload, "/declaration_ref"),
                }
            }
            "failed" => {
                return SettlementStatus::Failed {
                    reason: text_at(&entry.payload, "/reason"),
                }
            }
            _ => {}
        }
    }
    if let Some(entry) = find("completed") {
        return SettlementStatus::Completed {
            declaration_ref: text_at(&entry.payload, "/declaration_ref"),
        };
    }
    if let Some(entry) = find("failed") {
        return SettlementStatus::Failed {
            reason: text_at(&entry.payload, "/reason"),
        };
    }
    if find("rejected").is_some() {
        return SettlementStatus::Rejected;
    }
    if find("expired").is_some() {
        return SettlementStatus::Expired;
    }
    let latest = states
        .iter()
        .filter_map(|(s, _)| s.strip_prefix("resuming:")?.parse::<u32>().ok())
        .max();
    if let Some(attempt) = latest {
        if find(&format!("released:{attempt}")).is_none()
            && find(&format!("closed:{attempt}")).is_none()
        {
            return SettlementStatus::Resuming { attempt };
        }
    }
    let approval_id = settlement_approval_id(&record.pending_id);
    let resolution = find_entry(entries, &resolve_key(&approval_id)).map(|entry| {
        text_at(
            &entry.payload,
            "/action_request/action/parameters/resolution",
        )
    });
    let open = sea_forge_core::timefmt::parse_rfc3339(&record.expires_at)
        .map(|expires| now < expires.to_offset(time::UtcOffset::UTC))
        .unwrap_or(false);
    match resolution.as_deref() {
        Some("rejected") => SettlementStatus::Rejected,
        Some("approved") if open => SettlementStatus::Approved,
        Some("approved") => SettlementStatus::Expired,
        _ if open => SettlementStatus::Pending,
        _ => SettlementStatus::Expired,
    }
}

/// Where a settlement pending record stands now, read back from the ledger.
pub fn settlement_status(
    root: &Path,
    pending_id: &str,
) -> Result<SettlementStatus, CepAuthorityError> {
    let entries = settlement_ledger(root)?.read_entries()?;
    let record = require_pending(&entries, pending_id)?;
    Ok(status_in(&entries, &record, sea_forge_core::timefmt::now()))
}

/// The operation a settlement gate call is for. `declared_request_sha256` is the content hash of the declaration
/// the caller is about to make (see [`settlement_declaration_content_sha256`]). It is bound to the ingress identity
/// to form the approved request hash. A claim is refused, and its approval spent as `failed(content_mismatch)`,
/// when the declared content does not match the content that was approved.
pub struct SettlementOperation<'a> {
    pub case_id: &'a str,
    pub operation_id: &'a str,
    pub declared_request_sha256: &'a str,
}

/// The content hash of one settlement declaration request: the canonical hash (`hash_canonical`) of the request
/// the declaration will be made from, with the claim's own authorisation fields cleared. Every other field of the
/// request is covered, so changing any one of them changes this hash. Pass it as
/// `SettlementOperation::declared_request_sha256`.
pub fn settlement_declaration_content_sha256(
    request: &SettlementDeclarationRequest,
) -> Result<String, CepAuthorityError> {
    let mut content = request.clone();
    content.authorization_ref = None;
    content.authorization_request_sha256 = None;
    content.authorization_content_sha256 = None;
    crate::hash_canonical(&content).map_err(|error| CepAuthorityError::Internal(error.to_string()))
}

/// Bind the ingress identity of a settlement request to the declared content hash. The result is the approved
/// request hash: a pending record and its approval are bound to exactly this value.
pub(crate) fn bind_request_sha256(
    ingress_sha256: &str,
    declared_content_sha256: &str,
) -> Result<String, CepAuthorityError> {
    use sha2::{Digest, Sha256};
    #[derive(serde::Serialize)]
    struct Bound<'a> {
        ingress_sha256: &'a str,
        declared_content_sha256: &'a str,
    }
    let bytes = serde_json::to_vec(&Bound {
        ingress_sha256,
        declared_content_sha256,
    })
    .map_err(|_| CepAuthorityError::Internal("settlement request is not serializable".into()))?;
    Ok(hex::encode(Sha256::digest(bytes)))
}

/// The approved request hash for one settlement declaration: the ingress identity (case, operation, actor, evidence)
/// bound to the declared content hash from [`settlement_declaration_content_sha256`].
pub fn settlement_request_sha256(
    bundle: &AuthorityPolicyBundle,
    case_id: &str,
    operation_id: &str,
    ingress: &VerifiedSettlementIngress<'_>,
    declared_content_sha256: &str,
) -> Result<String, CepAuthorityError> {
    let class = derive_settlement_authority_class(ingress);
    let identity = settlement_identity(bundle, case_id, operation_id, class, ingress)?;
    bind_request_sha256(&identity.request_sha256, declared_content_sha256)
}

/// Refuse an appended declaration that does not echo the request it was made from. The authority may add its own
/// fields (identifier, issue time, verdict, attestation). Every field the request carries must come back unchanged.
/// Returns an error naming the first field that differs.
pub fn verify_declaration_echoes_request(
    request: &SettlementDeclarationRequest,
    declaration: &SettlementDeclaration,
) -> Result<(), CepAuthorityError> {
    let echoed = [
        (
            "settlement_ref",
            request.settlement_ref == declaration.settlement_ref,
        ),
        ("run_id", request.run_id == declaration.run_id),
        ("case_id", request.case_id == declaration.case_id),
        (
            "plan_item_id",
            request.plan_item_id == declaration.plan_item_id,
        ),
        (
            "claim_manifest_sha256",
            request.claim_manifest_sha256 == declaration.claim_manifest_sha256,
        ),
        (
            "criteria_ref",
            request.criteria_ref == declaration.criteria_ref,
        ),
        (
            "criteria_sha256",
            request.criteria_sha256 == declaration.criteria_sha256,
        ),
        (
            "criteria_record_hash",
            request.criteria_record_hash == declaration.criteria_record_hash,
        ),
        (
            "criteria_declared_at",
            request.criteria_declared_at == declaration.criteria_declared_at,
        ),
        (
            "job_contract_ref",
            request.job_contract_ref == declaration.job_contract_ref,
        ),
        (
            "origin_refs",
            request.origin_refs == declaration.origin_refs,
        ),
        (
            "verifier_ref",
            request.verifier_ref == declaration.verifier_ref,
        ),
        (
            "verifier_sha256",
            request.verifier_sha256 == declaration.verifier_sha256,
        ),
        ("declarer", request.declarer == declaration.declarer),
        (
            "strength",
            request.requested_strength == declaration.strength,
        ),
        (
            "variation_tags",
            request.variation_tags == declaration.variation_tags,
        ),
        (
            "disruption_tags",
            request.disruption_tags == declaration.disruption_tags,
        ),
        (
            "orchestration_burden",
            request.orchestration_burden == declaration.orchestration_burden,
        ),
        (
            "source_evidence_refs",
            request.source_evidence_refs == declaration.source_evidence_refs,
        ),
        (
            "authored_by",
            request.authored_by == declaration.authored_by,
        ),
        (
            "authorization_ref",
            request.authorization_ref == declaration.authorization_ref,
        ),
        (
            "authorization_request_sha256",
            request.authorization_request_sha256 == declaration.authorization_request_sha256,
        ),
        (
            "authorization_content_sha256",
            request.authorization_content_sha256 == declaration.authorization_content_sha256,
        ),
        (
            "acting_entity_id",
            request.acting_entity_id == declaration.independence.acting_entity_id,
        ),
    ];
    match echoed.iter().find(|(_, same)| !same) {
        None => Ok(()),
        Some((field, _)) => Err(CepAuthorityError::Approval(format!(
            "settlement_content_mismatch: declaration {} does not echo the approved request in {field}; nothing was appended",
            declaration.declaration_id
        ))),
    }
}

/// Gate a settlement declaration from a verified ingress, before any code path calls `declare()`.
///
/// Policy is evaluated and committed on every call. An allow yields `Allowed` unless a settlement pending record
/// already holds this request, in which case the record's state decides. An approvable escalation writes (or
/// replays) a durable `settlement_pending` record and yields `Pending`, or, once the record is approved, `Resumed`.
/// Any other verdict is a refusal, which is committed and returned as an error.
pub fn authorize_settlement_declaration(
    engine: &PolicyAuthorityEngine,
    bundle: &AuthorityPolicyBundle,
    root: &Path,
    operation: SettlementOperation<'_>,
    ingress: &VerifiedSettlementIngress<'_>,
    approval_ttl: Duration,
) -> Result<SettlementGate, CepAuthorityError> {
    let SettlementOperation {
        case_id,
        operation_id,
        declared_request_sha256,
    } = operation;
    let ledger = settlement_ledger(root)?;
    let class = derive_settlement_authority_class(ingress);
    let mut identity = settlement_identity(bundle, case_id, operation_id, class, ingress)?;
    let request_sha256 = bind_request_sha256(&identity.request_sha256, declared_request_sha256)?;
    // The pending id must follow the bound request hash, the same value the commit key uses. Two calls with
    // different declared content then get different pending records, never two records under one id.
    identity.pending_id = pending_id_for(&request_sha256);
    let (decision, committed) = commit_gate_evaluation(
        engine,
        bundle,
        root,
        &ledger,
        SETTLEMENT_SURFACE,
        settlement_parameters(operation_id, class),
        operation_id,
        ingress.caller(),
    )?;
    if decision.verdict == Verdict::Allow {
        let entries = ledger.read_entries()?;
        let Some(record) = pending_record_in(&entries, &identity.pending_id)? else {
            // An external declaration is never authorised outright: it must pass an approval-gated rule.
            if class == SettlementAuthorityClass::External {
                return Err(CepAuthorityError::Approval(format!(
                    "{} may not declare externally for {operation_id} without an approval-gated rule",
                    ingress.caller().actor_id
                )));
            }
            return Ok(SettlementGate::Allowed(class));
        };
        return gate_on_status(&ledger, &record, class, &request_sha256, true, true);
    }
    if !approvable(&decision) {
        return Err(CepAuthorityError::Evidence(format!(
            "{} may not use settlement_declaration for {operation_id}: {}",
            ingress.caller().actor_id,
            decision.reason
        )));
    }
    let (record, replayed) = record_settlement_pending(
        &ledger,
        class,
        ingress,
        &identity,
        &request_sha256,
        committed.entry_ulid(),
        approval_ttl,
    )?;
    gate_on_status(&ledger, &record, class, &request_sha256, replayed, false)
}

/// Act on the current state of one pending record for a gate call. `outright` is true when policy allows the
/// request now: a pending record is then claimed without an approval, since policy no longer requires one.
fn gate_on_status(
    ledger: &LedgerStream,
    record: &SettlementPendingRecord,
    class: SettlementAuthorityClass,
    request_sha256: &str,
    replayed: bool,
    outright: bool,
) -> Result<SettlementGate, CepAuthorityError> {
    let entries = ledger.read_entries()?;
    match status_in(&entries, record, sea_forge_core::timefmt::now()) {
        SettlementStatus::Completed { declaration_ref } => Ok(SettlementGate::Completed {
            pending_id: record.pending_id.clone(),
            declaration_ref,
        }),
        SettlementStatus::Resuming { attempt } => {
            drop(entries);
            refuse_approval(ledger, record, "already_claimed")?;
            Err(CepAuthorityError::Approval(format!(
                "settlement_resume_in_progress: {} attempt {attempt} is claimed and has no recorded outcome; reconcile it before resuming",
                record.pending_id
            )))
        }
        SettlementStatus::Failed { reason } => Err(CepAuthorityError::Approval(format!(
            "settlement {} failed: {reason}",
            record.pending_id
        ))),
        SettlementStatus::Rejected => {
            drop(entries);
            commit_terminal(ledger, record, "rejected", json!({}))?;
            Err(CepAuthorityError::Approval(format!(
                "settlement {} was rejected; no declaration was made",
                record.pending_id
            )))
        }
        SettlementStatus::Expired => {
            drop(entries);
            commit_terminal(ledger, record, "expired", json!({}))?;
            refuse_approval(ledger, record, "expired")?;
            Err(CepAuthorityError::Approval(format!(
                "settlement {} expired before it was approved; no declaration was made",
                record.pending_id
            )))
        }
        // An external record is claimed only once approved, even when policy now allows the request outright.
        SettlementStatus::Pending if !outright || class == SettlementAuthorityClass::External => {
            Ok(SettlementGate::Pending {
                record: Box::new(record.clone()),
                replayed,
            })
        }
        SettlementStatus::Pending | SettlementStatus::Approved => {
            // The content about to be declared must be the content that was approved. A mismatch spends the
            // approval as failed, and nothing is declared.
            if request_sha256 != record.request_sha256 {
                commit_terminal(
                    ledger,
                    record,
                    "failed",
                    json!({"reason": "content_mismatch"}),
                )?;
                return Err(CepAuthorityError::Approval(format!(
                    "settlement_content_mismatch: {} was approved for a different request; no declaration was made",
                    record.pending_id
                )));
            }
            claim_resume(ledger, &entries, record, class)
        }
    }
}

/// Claim one resume attempt. The claim is a create-only ledger record, so at most one attempt can exist per
/// attempt number, and an approval is spent by exactly one claim.
fn claim_resume(
    ledger: &LedgerStream,
    entries: &Entries,
    record: &SettlementPendingRecord,
    class: SettlementAuthorityClass,
) -> Result<SettlementGate, CepAuthorityError> {
    let attempt = entries
        .iter()
        .filter_map(|entry| {
            let key = entry.idempotency_key.as_deref()?;
            let suffix = key.strip_prefix(&format!("settlement-state:{}:", record.pending_id))?;
            suffix.strip_prefix("resuming:")?.parse::<u32>().ok()
        })
        .max()
        .unwrap_or(0)
        + 1;
    let payload = state_payload(
        record,
        "resuming",
        json!({"attempt": attempt, "claimed_at": sea_forge_core::timefmt::now_rfc3339()}),
    );
    match ledger.commit_typed_new(
        SETTLEMENT_STATE_KIND,
        state_key(&record.pending_id, &format!("resuming:{attempt}")),
        vec![record.operation_id.clone(), record.pending_id.clone()],
        &payload,
        vec![record.decision_ref.clone()],
    ) {
        Ok(_) => Ok(SettlementGate::Resumed {
            class,
            pending_id: record.pending_id.clone(),
            request_sha256: record.request_sha256.clone(),
            attempt,
        }),
        Err(_) => {
            refuse_approval(ledger, record, "already_used")?;
            Err(CepAuthorityError::Approval(format!(
                "settlement_approval_already_used: {} was already claimed by another resume",
                settlement_approval_id(&record.pending_id)
            )))
        }
    }
}

/// The payload of every settlement state record. It carries no timestamp, so an identical terminal transition
/// replays as the same record rather than conflicting.
fn state_payload(record: &SettlementPendingRecord, state: &str, extra: Value) -> Value {
    let mut payload = json!({
        "pending_id": record.pending_id,
        "request_sha256": record.request_sha256,
        "operation_id": record.operation_id,
        "settlement_authority_class": record.settlement_authority_class,
        "state": state,
    });
    if let (Value::Object(base), Value::Object(extra)) = (&mut payload, extra) {
        base.extend(extra);
    }
    payload
}

fn commit_terminal(
    ledger: &LedgerStream,
    record: &SettlementPendingRecord,
    suffix: &str,
    extra: Value,
) -> Result<(), CepAuthorityError> {
    ledger.commit_typed_once(
        SETTLEMENT_STATE_KIND,
        state_key(&record.pending_id, suffix),
        vec![record.operation_id.clone(), record.pending_id.clone()],
        &state_payload(record, suffix, extra),
        vec![record.decision_ref.clone()],
    )?;
    Ok(())
}

/// Close one claimed attempt with its outcome. The close is a single create-only marker per attempt, so an attempt
/// has at most one outcome: a reconciler and a worker cannot both settle it.
fn close_attempt(
    ledger: &LedgerStream,
    record: &SettlementPendingRecord,
    attempt: u32,
    outcome: &str,
    extra: Value,
) -> Result<(), CepAuthorityError> {
    ledger.commit_typed_new(
        SETTLEMENT_STATE_KIND,
        state_key(&record.pending_id, &format!("closed:{attempt}")),
        vec![record.operation_id.clone(), record.pending_id.clone()],
        &state_payload(record, outcome, extra),
        vec![record.decision_ref.clone()],
    )?;
    Ok(())
}

/// Audit a refused use of an approval. Every refusal is its own governance event.
fn refuse_approval(
    ledger: &LedgerStream,
    record: &SettlementPendingRecord,
    reason: &str,
) -> Result<(), CepAuthorityError> {
    #[derive(serde::Serialize)]
    struct Refusal<'a> {
        pending_id: &'a str,
        approval_id: String,
        request_sha256: &'a str,
        operation_id: &'a str,
        reason: &'a str,
    }
    ledger.commit_typed(
        SETTLEMENT_APPROVAL_REFUSED_KIND,
        vec![record.operation_id.clone(), record.pending_id.clone()],
        &Refusal {
            pending_id: &record.pending_id,
            approval_id: settlement_approval_id(&record.pending_id),
            request_sha256: &record.request_sha256,
            operation_id: &record.operation_id,
            reason,
        },
        vec![record.decision_ref.clone()],
    )?;
    Ok(())
}

/// Record the outcome of a claimed attempt that declared. Fenced to that attempt: once a newer attempt owns the
/// claim, or the attempt was failed or released, a stale worker's completion is refused. Idempotent for the same
/// declaration.
pub fn complete_settlement_resume(
    root: &Path,
    pending_id: &str,
    attempt: u32,
    declaration_ref: &str,
) -> Result<(), CepAuthorityError> {
    let ledger = settlement_ledger(root)?;
    let entries = ledger.read_entries()?;
    let record = require_pending(&entries, pending_id)?;
    match status_in(&entries, &record, sea_forge_core::timefmt::now()) {
        SettlementStatus::Completed {
            declaration_ref: existing,
        } if existing == declaration_ref => Ok(()),
        SettlementStatus::Resuming { attempt: open } if open == attempt => match close_attempt(
            &ledger,
            &record,
            attempt,
            "completed",
            json!({"declaration_ref": declaration_ref}),
        ) {
            Ok(()) => Ok(()),
            // A concurrent settle of this attempt may have closed it with the same declaration.
            Err(error) => match settlement_status(root, pending_id)? {
                SettlementStatus::Completed {
                    declaration_ref: existing,
                } if existing == declaration_ref => Ok(()),
                _ => Err(error),
            },
        },
        other => Err(CepAuthorityError::Internal(format!(
            "settlement {pending_id} attempt {attempt} is {other:?}; it cannot complete"
        ))),
    }
}

/// Record that a claimed attempt failed for a reason that will not succeed on retry. Fenced to that attempt.
pub fn fail_settlement_resume(
    root: &Path,
    pending_id: &str,
    attempt: u32,
    reason: &str,
) -> Result<(), CepAuthorityError> {
    let ledger = settlement_ledger(root)?;
    let entries = ledger.read_entries()?;
    let record = require_pending(&entries, pending_id)?;
    match status_in(&entries, &record, sea_forge_core::timefmt::now()) {
        SettlementStatus::Resuming { attempt: open } if open == attempt => {
            match close_attempt(
                &ledger,
                &record,
                attempt,
                "failed",
                json!({"reason": reason}),
            ) {
                Ok(()) => Ok(()),
                // A concurrent settle of this attempt may have failed it already: that outcome stands.
                Err(error) => match settlement_status(root, pending_id)? {
                    SettlementStatus::Failed { .. } => Ok(()),
                    _ => Err(error),
                },
            }
        }
        other => Err(CepAuthorityError::Internal(format!(
            "settlement {pending_id} attempt {attempt} is {other:?}; it cannot fail"
        ))),
    }
}

/// Release a claimed attempt that never reached the authority (the authority was unavailable). The approval
/// returns to `Approved` and a later attempt may claim it. Only the open attempt can be released.
pub fn release_settlement_resume(
    root: &Path,
    pending_id: &str,
    attempt: u32,
) -> Result<(), CepAuthorityError> {
    let ledger = settlement_ledger(root)?;
    let entries = ledger.read_entries()?;
    let record = require_pending(&entries, pending_id)?;
    match status_in(&entries, &record, sea_forge_core::timefmt::now()) {
        SettlementStatus::Resuming { attempt: open } if open == attempt => close_attempt(
            &ledger,
            &record,
            attempt,
            "released",
            json!({"attempt": attempt}),
        ),
        other => Err(CepAuthorityError::Internal(format!(
            "settlement {pending_id} attempt {attempt} is {other:?}; only the open attempt can be released"
        ))),
    }
}

/// Crash recovery. A claimed attempt with no recorded outcome is settled from what the ledger holds: if the
/// caller found the declaration that attempt made, the attempt completes on it. Otherwise it stays open. A claim
/// is never failed automatically, because a timed-out authority call does not prove that no declaration was
/// appended. An open claim blocks every resume until `resolve_uncertain_settlement` records an operator's
/// resolution. Never a second declaration. Returns the status after reconciliation.
pub fn reconcile_settlement_resume(
    root: &Path,
    pending_id: &str,
    declaration_ref: Option<&str>,
) -> Result<SettlementStatus, CepAuthorityError> {
    reconcile_settlement_resume_at(
        root,
        pending_id,
        declaration_ref,
        sea_forge_core::timefmt::now(),
    )
}

/// [`reconcile_settlement_resume`] judged at an explicit instant. Production recovery uses
/// [`reconcile_settlement_resume`]; this exists so lease boundaries can be tested without waiting.
pub fn reconcile_settlement_resume_at(
    root: &Path,
    pending_id: &str,
    declaration_ref: Option<&str>,
    now: time::OffsetDateTime,
) -> Result<SettlementStatus, CepAuthorityError> {
    let ledger = settlement_ledger(root)?;
    let entries = ledger.read_entries()?;
    let record = require_pending(&entries, pending_id)?;
    // Without a declaration found in the ledger, the open claim is left as it is. The authority call may still have
    // appended one, or may have appended one and crashed before the ledger recorded it, so an open claim is never
    // failed here, even after its lease lapses. It blocks every resume until an operator resolves it with
    // `resolve_uncertain_settlement`.
    if let (SettlementStatus::Resuming { attempt }, Some(found)) =
        (status_in(&entries, &record, now), declaration_ref)
    {
        complete_settlement_resume(root, pending_id, attempt, found)?;
    }
    settlement_status(root, pending_id)
}

const SETTLEMENT_UNCERTAIN_RESOLUTION_KIND: &str = "settlement_uncertain_resolution";

/// How an operator resolves an open claim whose outcome is uncertain: the lease lapsed and the ledger holds no
/// declaration for the attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UncertainResolution {
    /// The operator found the declaration the attempt made in the external authority's record. The attempt
    /// completes on it, and the record is kept as the operator's evidence.
    Declared { declaration_ref: String },
    /// The operator attests that the external authority holds no declaration for this attempt. The claim is
    /// released, so a fenced retry can claim it again. A stale worker from this attempt cannot complete later.
    NotDeclared { evidence: String },
    /// As `NotDeclared`, and the operator also attests that they verified by hand that the SWE_SEED command's
    /// process group is gone. It overrides only an unknown liveness result (the check could not run, or the
    /// launch record is unreadable); it never overrides a group that is positively alive. The attestation, the
    /// operator and the pgid are kept in the resolution audit record.
    NotDeclaredCommandGone { evidence: String },
}

/// Resolve an uncertain open claim. Only an operator may resolve it, and only after the lease has lapsed. The lease
/// lapse is the earliest point at which an operator may attest: the lease is a time bound only, so a detached
/// grandchild or a command orphaned by a server crash can outlive it (see issue #86). `NotDeclared` is therefore also refused while the recorded SWE_SEED process group is alive
/// (`settlement_command_alive`) or cannot be checked (`settlement_command_liveness_unknown`); only
/// `NotDeclaredCommandGone` overrides the latter, never the former. The requester cannot resolve
/// their own claim. The attempt is closed first, fenced to the attempt, so a retried resolution cannot settle a newer attempt; the resolution is
/// audited only after the close took effect.
pub fn resolve_uncertain_settlement(
    engine: &PolicyAuthorityEngine,
    bundle: &AuthorityPolicyBundle,
    root: &Path,
    pending_id: &str,
    attempt: u32,
    resolution: UncertainResolution,
    resolver: &Actor,
) -> Result<SettlementStatus, CepAuthorityError> {
    resolve_uncertain_settlement_at(
        engine,
        bundle,
        root,
        pending_id,
        attempt,
        resolution,
        resolver,
        sea_forge_core::timefmt::now(),
    )
}

/// [`resolve_uncertain_settlement`] judged at an explicit instant, so lease boundaries can be tested.
#[allow(clippy::too_many_arguments)]
pub fn resolve_uncertain_settlement_at(
    engine: &PolicyAuthorityEngine,
    bundle: &AuthorityPolicyBundle,
    root: &Path,
    pending_id: &str,
    attempt: u32,
    resolution: UncertainResolution,
    resolver: &Actor,
    now: time::OffsetDateTime,
) -> Result<SettlementStatus, CepAuthorityError> {
    resolve_uncertain_settlement_with_hook(
        engine,
        bundle,
        root,
        pending_id,
        attempt,
        resolution,
        resolver,
        now,
        || {},
    )
}

/// Test seam: [`resolve_uncertain_settlement_at`] with `before_close` run after every check has passed and before
/// the attempt is closed, so a test can interleave another actor (the worker) at exactly that point.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn resolve_uncertain_settlement_with_hook(
    engine: &PolicyAuthorityEngine,
    bundle: &AuthorityPolicyBundle,
    root: &Path,
    pending_id: &str,
    attempt: u32,
    resolution: UncertainResolution,
    resolver: &Actor,
    now: time::OffsetDateTime,
    before_close: impl FnOnce(),
) -> Result<SettlementStatus, CepAuthorityError> {
    let (resolution, command_gone_attested) = match resolution {
        UncertainResolution::NotDeclaredCommandGone { evidence } => {
            (UncertainResolution::NotDeclared { evidence }, true)
        }
        other => (other, false),
    };
    if resolver.role != sea_forge_core::types::ActorRole::Operator {
        return Err(CepAuthorityError::Approval(format!(
            "{} may not resolve an uncertain settlement; only an operator may",
            resolver.actor_id
        )));
    }
    match &resolution {
        UncertainResolution::Declared { declaration_ref } if declaration_ref.trim().is_empty() => {
            return Err(CepAuthorityError::Approval(format!(
                "an uncertain settlement resolution needs a non-empty {}",
                "declaration reference"
            )));
        }
        UncertainResolution::NotDeclared { evidence } if evidence.trim().is_empty() => {
            return Err(CepAuthorityError::Approval(format!(
                "an uncertain settlement resolution needs a non-empty {}",
                "evidence"
            )));
        }
        _ => {}
    }
    let ledger = settlement_ledger(root)?;
    let entries = ledger.read_entries()?;
    let record = require_pending(&entries, pending_id)?;
    // Separation of duties, as in `resolve_approval`: the requester can never resolve their own request. Checked
    // here, before policy and before any status read or close, and audited as a refusal.
    if resolver.actor_id == record.actor_id {
        #[derive(serde::Serialize)]
        struct SelfResolutionRefusal<'a> {
            approval_id: &'a str,
            requester_id: &'a str,
            resolver_id: &'a str,
            reason: &'static str,
        }
        let approval_id = settlement_approval_id(&record.pending_id);
        ledger.commit_typed(
            "approval_self_resolution_refused",
            vec!["cognate".into(), approval_id.clone()],
            &SelfResolutionRefusal {
                approval_id: &approval_id,
                requester_id: &record.actor_id,
                resolver_id: &resolver.actor_id,
                reason: "self_approval_refused",
            },
            vec![record.decision_ref.clone()],
        )?;
        return Err(CepAuthorityError::Approval(format!(
            "self_approval_refused: {} requested {approval_id} and may not resolve it",
            record.actor_id
        )));
    }
    // The same `approval_resolution` decision that governs resolving an approval governs resolving its uncertain
    // claim, evaluated before anything is read or written about the attempt. A refusal is audited, and fails closed.
    let approval_id = settlement_approval_id(&record.pending_id);
    let action = AuthorityAction::Reserved {
        resource_type: "approval_resolution".into(),
        resource_id: approval_id.clone(),
        parameters: json!({
            "approval_id": approval_id,
            "original_decision_id": record.decision_ref,
            "requester_id": record.actor_id,
            // The rule matches on the approval's own resolution vocabulary. The claim belongs to an approved
            // request, so the resolver exercises the same authority; `uncertain_resolution` says what for.
            "resolution": "approved",
            "uncertain_resolution": match &resolution {
                UncertainResolution::Declared { .. } => "declared",
                UncertainResolution::NotDeclared { .. } | UncertainResolution::NotDeclaredCommandGone { .. } => {
                    "not_declared"
                }
            },
            "required_approver_roles": [],
        }),
    };
    let binding = bundle.resolve_identity(&resolver.actor_id, resolver.role.clone());
    let decision = engine.evaluate(AuthorityEvaluation {
        actor: resolver,
        binding,
        run_id: &approval_id,
        case_id: "cognate",
        plan_item_id: &approval_id,
        sequence: 1,
        action: &action,
        workspace_root: root,
        evidence_refs: vec![format!("approval:{approval_id}")],
        artifacts_root: None,
        timeout_secs: None,
        env_keys: Default::default(),
        opa_candidate: None,
        environment: None,
    })?;
    if decision.verdict != Verdict::Allow {
        ledger.commit_typed(
            "authority_decision",
            vec![record.operation_id.clone(), record.pending_id.clone()],
            &decision,
            vec![record.decision_ref.clone()],
        )?;
        return Err(CepAuthorityError::Approval(format!(
            "{} may not resolve the uncertain settlement {approval_id}: {}",
            resolver.actor_id, decision.reason
        )));
    }
    match status_in(&entries, &record, now) {
        SettlementStatus::Resuming { attempt: open } if open == attempt => {}
        other => {
            return Err(CepAuthorityError::Internal(format!(
                "settlement {pending_id} attempt {attempt} is {other:?}; only the open attempt can be resolved"
            )))
        }
    }
    if !claim_lease_lapsed(&entries, &record, attempt, now)? {
        return Err(CepAuthorityError::Approval(format!(
            "settlement {pending_id} attempt {attempt} lease has not lapsed; the attempt may still be calling the authority"
        )));
    }
    // Issue #86: the lease is a time bound only. A command orphaned by a server crash is not bound by its
    // deadline and may still append its declaration, so "not declared" cannot be attested while its process
    // group exists. A claim with no launch record (made before this evidence existed) keeps the lease-only rule.
    let mut attested_pgid: Option<Option<u32>> = None;
    if matches!(resolution, UncertainResolution::NotDeclared { .. }) {
        let unknown = |pgid: Option<u32>, reason: String| {
            let check = pgid.map_or_else(
                || "check the launched process group by hand".to_string(),
                |pgid| format!("check by hand, for example `ps -g {pgid}`"),
            );
            CepAuthorityError::Approval(format!(
                "settlement_command_liveness_unknown: settlement {pending_id} attempt {attempt}: cannot tell whether the SWE_SEED command is still running ({reason}); {check}, then resolve with --attest-command-gone"
            ))
        };
        match recorded_launch(&entries, &record, attempt) {
            None => {}
            Some(Ok(launch)) => match launch.liveness() {
                GroupLiveness::Gone => {}
                GroupLiveness::Alive => {
                    return Err(CepAuthorityError::Approval(format!(
                        "settlement_command_alive: settlement {pending_id} attempt {attempt}: the SWE_SEED command (process group {}) is still running and may append its declaration; wait for it to exit, then resolve",
                        launch.pgid
                    )))
                }
                GroupLiveness::Unknown(reason) => {
                    if !command_gone_attested {
                        return Err(unknown(Some(launch.pgid), reason));
                    }
                    attested_pgid = Some(Some(launch.pgid));
                }
            },
            Some(Err(reason)) => {
                if !command_gone_attested {
                    return Err(unknown(None, reason));
                }
                attested_pgid = Some(None);
            }
        }
    }
    let (kind, detail) = match &resolution {
        UncertainResolution::Declared { declaration_ref } => ("declared", declaration_ref.as_str()),
        UncertainResolution::NotDeclared { evidence }
        | UncertainResolution::NotDeclaredCommandGone { evidence } => {
            ("not_declared", evidence.as_str())
        }
    };
    before_close();
    // Close first. The close is fenced to the attempt and happens once per attempt, so racing resolvers and the
    // worker are serialised by it: a resolution that loses is refused here and writes no audit record.
    match &resolution {
        UncertainResolution::Declared { declaration_ref } => {
            complete_settlement_resume(root, pending_id, attempt, declaration_ref)?
        }
        UncertainResolution::NotDeclared { .. }
        | UncertainResolution::NotDeclaredCommandGone { .. } => {
            release_settlement_resume(root, pending_id, attempt)?
        }
    }
    // The audit record is written only after the close took effect, so the audit log never holds a resolution that
    // did not take effect. It is create-once per attempt, so an identical retry replays it. If this write fails,
    // the close has already happened: say so rather than hide it.
    ledger
        .commit_typed_once(
            SETTLEMENT_UNCERTAIN_RESOLUTION_KIND,
            format!("settlement-uncertain:{}:{attempt}", record.pending_id),
            vec![record.operation_id.clone(), record.pending_id.clone()],
            &{
                let mut audit = json!({
                    "pending_id": record.pending_id,
                    "attempt": attempt,
                    "resolution": kind,
                    "detail": detail,
                    "resolver_actor_id": resolver.actor_id,
                });
                if command_gone_attested {
                    // Only present when the operator gave the attestation, so older records keep their shape.
                    audit["command_gone_attested"] = json!(true);
                    audit["command_liveness_overridden"] = json!(attested_pgid.is_some());
                    audit["command_pgid"] = json!(attested_pgid.flatten());
                }
                audit
            },
            vec![record.decision_ref.clone()],
        )
        .map_err(|error| {
            CepAuthorityError::Internal(format!(
                "settlement {pending_id} attempt {attempt} was closed as {kind}, but its resolution audit record was not written: {error}"
            ))
        })?;
    settlement_status(root, pending_id)
}

/// Whether an open attempt's lease has lapsed. The lease starts when the claim is written, which is before the
/// attempt calls the authority. `SETTLEMENT_CLAIM_LEASE_SECS` is longer than the longest authority timeout a
/// descriptor may carry (validated on load), so a lapsed lease means that call has ended.
fn claim_lease_lapsed(
    entries: &Entries,
    record: &SettlementPendingRecord,
    attempt: u32,
    now: time::OffsetDateTime,
) -> Result<bool, CepAuthorityError> {
    let key = state_key(&record.pending_id, &format!("resuming:{attempt}"));
    let entry = find_entry(entries, &key).ok_or_else(|| {
        CepAuthorityError::Internal(format!(
            "settlement {} attempt {attempt} has no claim record",
            record.pending_id
        ))
    })?;
    let claimed_at =
        sea_forge_core::timefmt::parse_rfc3339(&text_at(&entry.payload, "/claimed_at"))
            .map_err(|error| {
                CepAuthorityError::Internal(format!(
                    "settlement {} attempt {attempt} claim has no valid claimed_at: {error}",
                    record.pending_id
                ))
            })?
            .to_offset(time::UtcOffset::UTC);
    Ok(now >= claimed_at + time::Duration::seconds(SETTLEMENT_CLAIM_LEASE_SECS))
}

/// Reads a conflicting racer makes for the record the winner wrote before it gives up.
const RACE_READ_ATTEMPTS: u32 = 50;

/// After a conflicting commit, look for the record the winner wrote. The winner's record can land a moment after
/// the loser's conflict, so re-read for a bounded interval rather than decide the record is absent.
fn existing_pending_after_conflict(
    mut read: impl FnMut() -> Result<Option<SettlementPendingRecord>, CepAuthorityError>,
    attempts: u32,
) -> Result<Option<SettlementPendingRecord>, CepAuthorityError> {
    for attempt in 0..attempts {
        if let Some(existing) = read()? {
            return Ok(Some(existing));
        }
        if attempt + 1 < attempts {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    Ok(None)
}

/// Write the pending record once per canonical request. An identical request that races this one loses the
/// typed-once commit on the payload (timestamps differ); it then returns the record the winner wrote.
fn record_settlement_pending(
    ledger: &LedgerStream,
    class: SettlementAuthorityClass,
    ingress: &VerifiedSettlementIngress<'_>,
    identity: &SettlementIdentity,
    request_sha256: &str,
    decision_ref: &str,
    approval_ttl: Duration,
) -> Result<(SettlementPendingRecord, bool), CepAuthorityError> {
    if let Some(existing) = pending_record_in(&*ledger.read_entries()?, &identity.pending_id)? {
        return Ok((existing, true));
    }
    let caller = ingress.caller();
    let now = sea_forge_core::timefmt::now();
    let record = SettlementPendingRecord {
        pending_id: identity.pending_id.clone(),
        request_sha256: request_sha256.to_string(),
        ingress_sha256: identity.request_sha256.clone(),
        case_id: identity.case_id.clone(),
        operation_id: identity.operation_id.clone(),
        operation_kind: SETTLEMENT_SURFACE.into(),
        settlement_authority_class: class.as_str().into(),
        ingress: ingress.ingress().as_str().into(),
        actor_id: caller.actor_id.clone(),
        actor_role: identity.actor_role.clone(),
        identity_binding_hash: identity.identity_binding_hash.clone(),
        evidence_refs: ingress.evidence_refs().to_vec(),
        approval_requirement: SETTLEMENT_APPROVAL_REQUIREMENT.into(),
        decision_ref: decision_ref.to_string(),
        created_at: sea_forge_core::timefmt::to_rfc3339(now),
        expires_at: sea_forge_core::timefmt::to_rfc3339(now + approval_ttl),
    };
    match ledger.commit_typed_once(
        SETTLEMENT_PENDING_KIND,
        format!("{SETTLEMENT_PENDING_KEY}{request_sha256}"),
        vec![identity.operation_id.clone(), identity.pending_id.clone()],
        &record,
        vec![decision_ref.to_string()],
    ) {
        Ok(_) => Ok((record, false)),
        Err(error) => match existing_pending_after_conflict(
            || pending_record_in(&*ledger.read_entries()?, &identity.pending_id),
            RACE_READ_ATTEMPTS,
        )? {
            Some(existing) => Ok((existing, true)),
            None => Err(error.into()),
        },
    }
}

/// Every settlement pending record in the authority ledger, oldest first, read back from disk.
pub fn settlement_pending_records(
    root: &Path,
) -> Result<Vec<SettlementPendingRecord>, CepAuthorityError> {
    let ledger = LedgerStream::open(root, LEDGER_ID, "sea-forge-cep-authority")?;
    ledger
        .read_entries()?
        .iter()
        .filter(|entry| entry.record_kind == SETTLEMENT_PENDING_KIND)
        .map(|entry| serde_json::from_value(entry.payload.clone()).map_err(|_| malformed_pending()))
        .collect()
}

/// Standing of a settlement approval, derived from its pending record and the ledger.
fn settlement_standing_in(
    entries: &Entries,
    approval_id: &str,
    now: time::OffsetDateTime,
) -> Option<ApprovalStanding> {
    let pending_id = approval_id.strip_prefix("apr-")?;
    if !pending_id.starts_with(SETTLEMENT_PENDING_PREFIX) {
        return None;
    }
    let record = pending_record_in(entries, pending_id).ok()??;
    let state = match status_in(entries, &record, now) {
        SettlementStatus::Pending => ApprovalState::Pending,
        SettlementStatus::Approved => ApprovalState::Approved,
        SettlementStatus::Rejected => ApprovalState::Rejected,
        SettlementStatus::Expired => ApprovalState::Expired,
        SettlementStatus::Resuming { .. }
        | SettlementStatus::Completed { .. }
        | SettlementStatus::Failed { .. } => ApprovalState::Used,
    };
    let resolution = find_entry(entries, &resolve_key(approval_id));
    Some(ApprovalStanding {
        approval_id: approval_id.to_string(),
        state,
        requester: record.actor_id.clone(),
        world_ref: String::new(),
        kind: SETTLEMENT_SURFACE.into(),
        operation_name: String::new(),
        resource_id: record.operation_id.clone(),
        subject_actor_ref: String::new(),
        execution_profile_digest: None,
        original_request_envelope_id: String::new(),
        escalation_entry: record.decision_ref.clone(),
        expires_at: sea_forge_core::timefmt::parse_rfc3339_exact(&record.expires_at)
            .ok()?
            .to_offset(time::UtcOffset::UTC),
        resolved_by: resolution.map(|r| text_at(&r.payload, "/action_request/actor/actor_id")),
    })
}

/// The CEP disposition a committed decision expresses.
pub fn cep_disposition(decision: &AuthorityDecision) -> &'static str {
    match (&decision.verdict, &decision.normalized_disposition) {
        (Verdict::Deny, _) => "deny",
        (Verdict::Escalate, _) => "escalate",
        (Verdict::Allow, NormalizedDisposition::Boundary) => "boundary",
        (Verdict::Allow, NormalizedDisposition::Degraded) => "degraded",
        (Verdict::Allow, NormalizedDisposition::Allow) => "allow",
        // An Allow verdict carrying Deny/Escalate normalization is incoherent: refuse.
        (Verdict::Allow, _) => "unknown",
    }
}

fn decision_envelope(
    request_envelope: &Value,
    request: &ParsedRequest,
    decision: &AuthorityDecision,
    ledger_entry: &str,
    note: &ApprovalNote,
) -> Result<Value, CepAuthorityError> {
    // The binding the engine resolved at evaluation, as the committed decision records it: a replay seals the
    // original hash even if the bundle's identities have changed since. JSON null, never omitted, when the
    // bundle carried no binding for the actor.
    let identity_binding_hash = decision.identity_binding.identity_binding_hash.as_deref();
    let now = sea_forge_core::timefmt::to_rfc3339_secs_z(sea_forge_core::timefmt::now());
    let disposition = cep_disposition(decision);
    let mut ext = serde_json::Map::new();
    ext.insert("decision".into(), json!(disposition));
    ext.insert("operation_id".into(), json!(request.operation_id));
    ext.insert("request_ref".into(), json!(request.envelope_id));
    // Additive echo (#142 S6): only when the request carried a valid trace_id.
    if let Some(trace_id) = &request.trace_id {
        ext.insert("trace_id".into(), json!(trace_id));
    }
    ext.insert("decision_id".into(), json!(decision.decision_id));
    ext.insert("ledger_entry".into(), json!(ledger_entry));
    ext.insert(
        "policy_bundle_hash".into(),
        json!(decision.determinism.policy_bundle_hash),
    );
    // Hash of the canonical request envelope this decision answers (the ledger's `hash_canonical`), so a
    // verifier can bind the decision to the request it sent.
    ext.insert(
        "action_request_hash".into(),
        json!(sea_forge_ledger::types::hash_canonical(request_envelope)
            .map_err(|e| CepAuthorityError::Internal(format!("request envelope hash: {e}")))?),
    );
    ext.insert("identity_binding_hash".into(), json!(identity_binding_hash));
    // An allow on the evidence-eligible path exposes the approved criterion binding it recorded, exactly
    // as the request carried it. A denied or unrelated decision exposes none.
    if decision.verdict == Verdict::Allow {
        if let Some(binding) = decision
            .action_request
            .action
            .pointer("/parameters/admission_binding")
        {
            ext.insert("criterion_binding".into(), binding.clone());
        }
    }
    if let Some(approval_id) = &note.approval_id {
        ext.insert("approval_id".into(), json!(approval_id));
        if let Some(expires) = &note.issued_expires_at {
            ext.insert("approval_expires_at".into(), json!(expires));
        }
        if note.consumed {
            ext.insert("approval_used".into(), json!(true));
            ext.insert("approved_by".into(), json!(note.approved_by));
        }
    }
    let basis: Vec<&String> = decision.policy_refs.iter().collect();
    let mut constraints: Vec<Value> = Vec::new();
    if matches!(disposition, "boundary" | "degraded") {
        for (n, (key, values)) in decision.boundary_constraints.iter().enumerate() {
            constraints.push(json!({
                "constraint_id": format!("con-{}-{}", decision.decision_id, n + 1),
                "constraint_type": key,
                "description": values.join(","),
            }));
        }
        if basis.is_empty() || constraints.is_empty() {
            // A constrained disposition without its constraints or basis is not expressible: refuse.
            ext.insert("decision".into(), json!("unknown"));
            constraints.clear();
        } else {
            ext.insert("policy_basis".into(), json!(basis));
        }
        if disposition == "degraded" && ext["decision"] == json!("degraded") {
            if decision.compensating_controls.is_empty() {
                ext.insert("decision".into(), json!("unknown"));
                ext.remove("policy_basis");
                constraints.clear();
            } else {
                ext.insert(
                    "compensating_controls".into(),
                    json!(decision.compensating_controls),
                );
            }
        }
    }
    let mut scope = request_envelope
        .get("scope")
        .cloned()
        .unwrap_or_else(|| json!({}));
    if let Some(o) = scope.as_object_mut() {
        o.insert(
            "evaluation_context".into(),
            json!("godspeed-authority_decision"),
        );
    }
    let mut out = json!({
        "envelope_id": format!("env-authority_decision-{}", request.operation_id),
        "cep_version": "1.0.0",
        "envelope_version": "1.0",
        "envelope_kind": "authority_decision",
        "created_at": now,
        "created_by": "sea-forge-authority",
        "scope": scope,
        "boundary_record": {
            "scope": "authority decision for one Cognate operation",
            "included_sections": ["authority", "transformations"],
            "excluded_sections": [],
            "known_omissions": ["policy evaluation detail is in the committed ledger record"],
            "unknowns": [],
            "redactions": [],
            "compression_notes": [],
            "out_of_scope_entities": [],
            "classification": "internal",
            "limitations": [],
        },
        "completeness_status": "partial",
        "omission_status": "marked",
        "provenance_refs": [format!("prov-{}", request.operation_id)],
        "validation_status": "valid",
        "lineage_refs": std::iter::once(request.envelope_id.clone()).chain(note.lineage.iter().cloned()).collect::<Vec<_>>(),
        "provenance": [{
            "provenance_id": format!("prov-{}", request.operation_id),
            "source_system_refs": ["sea-forge"],
            "producer_refs": ["sea-forge-authority"],
            "production_method": "authority_evaluation",
            "created_at": now,
        }],
        "transformations": request_envelope.get("transformations").cloned().unwrap_or_else(|| json!([])),
        "authority": [{
            "authority_id": decision.decision_id,
            "subject_actor_ref": request.subject_actor_ref,
        }],
        "extensions": {
            "cep.profile": {"profile_id": DECISION_PROFILE, "profile_version": PROFILE_VERSION},
            "godspeed.authority_decision": Value::Object(ext),
        },
    });
    if !constraints.is_empty() {
        out["constraints"] = Value::Array(constraints);
    }
    Ok(out)
}

fn mismatch_error(why: &str) -> CepAuthorityError {
    CepAuthorityError::Internal(format!("ledger_integrity_error: {why}"))
}

#[cfg(test)]
mod race_read_tests {
    use super::*;
    use std::cell::Cell;

    fn record(pending_id: &str) -> SettlementPendingRecord {
        SettlementPendingRecord {
            pending_id: pending_id.into(),
            request_sha256: "a".repeat(64),
            ingress_sha256: "b".repeat(64),
            case_id: "case_a".into(),
            operation_id: "run_a".into(),
            operation_kind: SETTLEMENT_SURFACE.into(),
            settlement_authority_class: "external".into(),
            ingress: "swe_seed_declaration".into(),
            actor_id: "cognate-service".into(),
            actor_role: "service".into(),
            identity_binding_hash: None,
            evidence_refs: vec![],
            approval_requirement: SETTLEMENT_APPROVAL_REQUIREMENT.into(),
            decision_ref: "dec_a".into(),
            created_at: "2026-11-03T00:00:00Z".into(),
            expires_at: "2026-11-04T00:00:00Z".into(),
        }
    }

    /// A conflicting racer can look before the winner's record is visible. Its re-read must find the record once
    /// it lands, rather than deciding the record is absent.
    #[test]
    fn conflict_reread_finds_the_winners_record_once_it_is_visible() {
        let reads = Cell::new(0);
        let found = existing_pending_after_conflict(
            || {
                reads.set(reads.get() + 1);
                Ok((reads.get() >= 3).then(|| record("settlement-pending-x")))
            },
            RACE_READ_ATTEMPTS,
        )
        .unwrap();
        assert_eq!(
            found.map(|r| r.pending_id),
            Some("settlement-pending-x".into())
        );
        assert_eq!(reads.get(), 3);
    }

    #[test]
    fn conflict_reread_gives_up_after_a_bounded_number_of_reads() {
        let reads = Cell::new(0);
        let found = existing_pending_after_conflict(
            || {
                reads.set(reads.get() + 1);
                Ok(None)
            },
            RACE_READ_ATTEMPTS,
        )
        .unwrap();
        assert!(found.is_none());
        assert_eq!(reads.get(), RACE_READ_ATTEMPTS);
    }
}
