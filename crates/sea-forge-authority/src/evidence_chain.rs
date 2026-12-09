//! Frozen cross-language contracts for the convergent governed-execution evidence chain
//! (SPEC #201, ADR-018).
//!
//! SEA-Forge owns two of the six identity-table records: the **admission binding**, written when a
//! governed invocation is admitted, and the **criterion decision**, written into the settlement
//! ledger. This module freezes their versioned shapes and applies the one canonical encoding
//! ([`sea_forge_core::canonical`], profile `jcs-nfc-v1`) so the Rust and TypeScript implementations
//! compute identical bytes.
//!
//! Nothing here changes a product path: the shapes are additive under ADR-018 and every record the
//! existing code writes is untouched. A digest never stands in for an identity, and a digest without
//! its authenticated source proves nothing and is refused.

use sea_forge_core::errors::ForgeError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Versioned canonical encoding profile, reused from `sea-forge-core::canonical`.
pub const CANONICAL_ENCODING: &str = "jcs-nfc-v1";
/// The only digest algorithm the frozen vectors use.
pub const DIGEST_ALGORITHM: &str = "sha256";
/// Version of the admission-binding record shape.
pub const ADMISSION_BINDING_VERSION: &str = "cge.admission-binding.v1";
/// Version of the criterion-decision record shape.
pub const CRITERION_DECISION_VERSION: &str = "cge.criterion-decision.v1";
/// Length of a lowercase-hex SHA-256 digest.
pub const SHA256_HEX_LEN: usize = 64;
/// Most prior evidence references one admission may declare it relies on (#223).
pub const MAX_RELIES_ON: usize = 32;

/// Qualification of a link to another record. A qualified link resolves and may support a new
/// decision; a stale or unqualified link is retained for history but cannot.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LinkQualification {
    #[default]
    Qualified,
    Unqualified,
    Stale,
}

impl LinkQualification {
    fn is_qualified(&self) -> bool {
        matches!(self, Self::Qualified)
    }
}

/// A reference to one immutable revision of one owner's material: owner namespace, material kind,
/// stable identity and immutable revision.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct RecordRef {
    pub owner: String,
    pub kind: String,
    pub identity: String,
    pub revision: String,
    #[serde(default, skip_serializing_if = "LinkQualification::is_qualified")]
    pub qualification: LinkQualification,
}

/// The authenticated record source a digest was computed from. A digest is meaningless without it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct DigestSource {
    pub owner: String,
    pub kind: String,
    pub identity: String,
    pub revision: String,
}

/// A digest as *claimed* by a producer. `algorithm` and `encoding` name the versioned computation;
/// `source` names the authenticated record the bytes came from. Validation refuses a claim with no
/// source, because a claimed digest proves nothing on its own.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ClaimedDigest {
    pub algorithm: String,
    pub encoding: String,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<DigestSource>,
}

/// The measured material under test: a named identity and immutable revision, with the digest of
/// exactly those bytes. The revision names the snapshot; the digest verifies it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct MeasuredMaterial {
    pub identity: String,
    pub revision: String,
    pub digest: ClaimedDigest,
}

/// The SEA-Forge admission binding, version `cge.admission-binding.v1`.
///
/// Required links are plain fields; optional links are `Option` and are omitted from canonical
/// bytes when absent.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct AdmissionBinding {
    pub version: String,
    pub workspace: RecordRef,
    pub task: RecordRef,
    pub criterion: RecordRef,
    pub approval_ref: String,
    pub criterion_digest: ClaimedDigest,
    pub instrument_digest: ClaimedDigest,
    pub invocation_id: String,
    pub attempt_id: String,
    pub principal: String,
    pub governing_context: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified_assignment: Option<RecordRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_or_plan_item: Option<String>,
    /// The prior evidence this admission depends on (#223, Q44/Q48). At admission SEA-Forge
    /// resolves each reference's **current** qualification from the loss-of-qualification facts
    /// recorded through the authority path, and refuses reliance when the evidence is stale,
    /// missing or invalid, naming the loss. Empty for an admission that relies on nothing already
    /// recorded. Additive under ADR-018: a producer that omits it serializes identically.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relies_on: Vec<RecordRef>,
}

/// Outcome of a criterion decision.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DecisionOutcome {
    Accepted,
    Contradicted,
    Inconclusive,
    Failed,
    Refused,
}

/// The SEA-Forge criterion decision, version `cge.criterion-decision.v1`.
///
/// `matching_showing` is required only when `outcome` is [`DecisionOutcome::Accepted`]; `exclusions`
/// is optional and omitted from canonical bytes when empty.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CriterionDecision {
    pub version: String,
    pub task: RecordRef,
    pub contract: RecordRef,
    pub criterion: RecordRef,
    pub instrument_digest: ClaimedDigest,
    pub attempt_id: String,
    pub measured_material: MeasuredMaterial,
    pub decision_id: String,
    pub outcome: DecisionOutcome,
    pub operation_receipts: Vec<String>,
    pub observation: RecordRef,
    pub reasons: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matching_showing: Option<RecordRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclusions: Vec<String>,
}

/// Why a frozen record was refused. Every variant is a fail-closed refusal, not a warning.
#[derive(Debug, PartialEq, Eq)]
pub enum ContractRejection {
    /// The record names a version this implementation cannot read.
    UnsupportedVersion {
        found: String,
        expected: &'static str,
    },
    /// A required link is absent or empty.
    MissingRequiredLink(&'static str),
    /// A referenced record is stale and cannot support a new decision.
    StaleLink(&'static str),
    /// A referenced record is present but unqualified.
    UnqualifiedLink(&'static str),
    /// Two links that must agree do not.
    MismatchedLink(&'static str),
    /// A claimed digest was presented without the authenticated source it came from.
    DigestSourceMissing(&'static str),
    /// A digest is not the frozen algorithm/encoding/shape.
    MalformedDigest(&'static str),
    /// The input could not be read as the record at all.
    Malformed(String),
}

impl std::fmt::Display for ContractRejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedVersion { found, expected } => {
                write!(f, "unsupported version {found}, expected {expected}")
            }
            Self::MissingRequiredLink(name) => write!(f, "missing required link {name}"),
            Self::StaleLink(name) => write!(f, "stale link {name}"),
            Self::UnqualifiedLink(name) => write!(f, "unqualified link {name}"),
            Self::MismatchedLink(name) => write!(f, "mismatched link {name}"),
            Self::DigestSourceMissing(name) => {
                write!(f, "digest {name} has no authenticated source")
            }
            Self::MalformedDigest(name) => write!(f, "malformed digest {name}"),
            Self::Malformed(message) => write!(f, "malformed record: {message}"),
        }
    }
}

impl std::error::Error for ContractRejection {}

/// Canonical JSON bytes for a record (profile `jcs-nfc-v1`).
pub fn canonical_record_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, ForgeError> {
    sea_forge_core::canonical::canonical_bytes(value)
}

/// SHA-256 of the canonical bytes of a record, as 64 lowercase hex characters.
pub fn canonical_sha256<T: Serialize>(value: &T) -> Result<String, ForgeError> {
    Ok(sha256_hex(&canonical_record_bytes(value)?))
}

/// SHA-256 of raw bytes (used for measured material), as 64 lowercase hex characters.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn check_version(found: &str, expected: &'static str) -> Result<(), ContractRejection> {
    if found == expected {
        Ok(())
    } else {
        Err(ContractRejection::UnsupportedVersion {
            found: found.to_string(),
            expected,
        })
    }
}

fn check_nonempty(name: &'static str, value: &str) -> Result<(), ContractRejection> {
    if value.is_empty() {
        Err(ContractRejection::MissingRequiredLink(name))
    } else {
        Ok(())
    }
}

fn check_ref(name: &'static str, reference: &RecordRef) -> Result<(), ContractRejection> {
    check_ref_present(name, reference)?;
    match reference.qualification {
        LinkQualification::Qualified => Ok(()),
        LinkQualification::Stale => Err(ContractRejection::StaleLink(name)),
        LinkQualification::Unqualified => Err(ContractRejection::UnqualifiedLink(name)),
    }
}

/// Completeness of a reference, independent of its qualification: owner, kind, identity and revision
/// are all present. Used where an unsettled record must preserve the reference it was judged on even
/// when that reference is not qualified.
fn check_ref_present(name: &'static str, reference: &RecordRef) -> Result<(), ContractRejection> {
    if reference.owner.is_empty()
        || reference.kind.is_empty()
        || reference.identity.is_empty()
        || reference.revision.is_empty()
    {
        Err(ContractRejection::MissingRequiredLink(name))
    } else {
        Ok(())
    }
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == SHA256_HEX_LEN
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn check_digest(
    name: &'static str,
    digest: &ClaimedDigest,
    require_source_kind: Option<&str>,
) -> Result<(), ContractRejection> {
    if digest.algorithm != DIGEST_ALGORITHM
        || digest.encoding != CANONICAL_ENCODING
        || !is_sha256_hex(&digest.sha256)
    {
        return Err(ContractRejection::MalformedDigest(name));
    }
    let Some(source) = &digest.source else {
        return Err(ContractRejection::DigestSourceMissing(name));
    };
    if source.owner.is_empty()
        || source.kind.is_empty()
        || source.identity.is_empty()
        || source.revision.is_empty()
    {
        return Err(ContractRejection::DigestSourceMissing(name));
    }
    if let Some(kind) = require_source_kind {
        if source.kind != kind {
            return Err(ContractRejection::MismatchedLink(name));
        }
    }
    Ok(())
}

/// Validate an admission binding against the frozen contract. Fails closed on any missing, stale,
/// unqualified or mismatched link, an unsupported version, or a digest with no authenticated source.
pub fn validate_admission_binding(binding: &AdmissionBinding) -> Result<(), ContractRejection> {
    check_version(&binding.version, ADMISSION_BINDING_VERSION)?;
    check_ref("workspace", &binding.workspace)?;
    check_ref("task", &binding.task)?;
    check_ref("criterion", &binding.criterion)?;
    check_nonempty("approval_ref", &binding.approval_ref)?;
    check_digest(
        "criterion_digest",
        &binding.criterion_digest,
        Some("approved_criterion_snapshot"),
    )?;
    check_digest(
        "instrument_digest",
        &binding.instrument_digest,
        Some("instrument"),
    )?;
    check_nonempty("invocation_id", &binding.invocation_id)?;
    check_nonempty("attempt_id", &binding.attempt_id)?;
    check_nonempty("principal", &binding.principal)?;
    check_nonempty("governing_context", &binding.governing_context)?;
    match &binding.criterion_digest.source {
        Some(source)
            if source.owner == binding.criterion.owner
                && source.identity == binding.criterion.identity
                && source.revision == binding.criterion.revision => {}
        Some(_) => return Err(ContractRejection::MismatchedLink("criterion_digest")),
        None => return Err(ContractRejection::DigestSourceMissing("criterion_digest")),
    }
    if let Some(assignment) = &binding.verified_assignment {
        check_ref("verified_assignment", assignment)?;
    }
    if binding.relies_on.len() > MAX_RELIES_ON {
        return Err(ContractRejection::Malformed(format!(
            "relies_on holds {} references; at most {MAX_RELIES_ON} are allowed",
            binding.relies_on.len()
        )));
    }
    for reference in &binding.relies_on {
        check_ref("relies_on", reference)?;
    }
    Ok(())
}

/// Validate a criterion decision against the frozen contract. Fails closed on any missing, stale,
/// unqualified or mismatched link, an unsupported version, a digest with no authenticated source, or
/// an `accepted` decision with no matching showing.
pub fn validate_criterion_decision(decision: &CriterionDecision) -> Result<(), ContractRejection> {
    check_version(&decision.version, CRITERION_DECISION_VERSION)?;
    check_ref("task", &decision.task)?;
    check_ref("contract", &decision.contract)?;
    check_ref("criterion", &decision.criterion)?;
    check_digest(
        "instrument_digest",
        &decision.instrument_digest,
        Some("instrument"),
    )?;
    check_nonempty("attempt_id", &decision.attempt_id)?;
    check_nonempty(
        "measured_material.identity",
        &decision.measured_material.identity,
    )?;
    check_nonempty(
        "measured_material.revision",
        &decision.measured_material.revision,
    )?;
    check_digest(
        "measured_material.digest",
        &decision.measured_material.digest,
        Some("measured_material"),
    )?;
    match &decision.measured_material.digest.source {
        Some(source)
            if source.identity == decision.measured_material.identity
                && source.revision == decision.measured_material.revision => {}
        Some(_) => {
            return Err(ContractRejection::MismatchedLink(
                "measured_material.digest",
            ))
        }
        None => {
            return Err(ContractRejection::DigestSourceMissing(
                "measured_material.digest",
            ))
        }
    }
    check_nonempty("decision_id", &decision.decision_id)?;
    if decision.operation_receipts.is_empty() {
        return Err(ContractRejection::MissingRequiredLink("operation_receipts"));
    }
    // The observation must be complete on every decision. Its qualification is enforced only for an
    // accepted decision: an unsettled diagnostic preserves the reference it was judged on even when
    // that evidence is unqualified or stale — that is exactly why the decision is unsettled.
    check_ref_present("observation", &decision.observation)?;
    if decision.outcome == DecisionOutcome::Accepted {
        match decision.observation.qualification {
            LinkQualification::Qualified => {}
            LinkQualification::Stale => return Err(ContractRejection::StaleLink("observation")),
            LinkQualification::Unqualified => {
                return Err(ContractRejection::UnqualifiedLink("observation"))
            }
        }
    }
    if decision.reasons.is_empty() {
        return Err(ContractRejection::MissingRequiredLink("reasons"));
    }
    match &decision.matching_showing {
        Some(showing) => check_ref("matching_showing", showing)?,
        None if decision.outcome == DecisionOutcome::Accepted => {
            return Err(ContractRejection::MissingRequiredLink("matching_showing"));
        }
        None => {}
    }
    Ok(())
}

/// Whether a measured material's pinned digest and named revision match exactly these bytes. A later
/// edit changes the bytes, so it does not match an earlier revision's acceptance.
pub fn measured_material_matches(material: &MeasuredMaterial, bytes: &[u8]) -> bool {
    material.digest.sha256 == sha256_hex(bytes)
        && material.digest.source.as_ref().is_some_and(|source| {
            source.identity == material.identity && source.revision == material.revision
        })
}
