//! Loss of qualification for evidence a governed decision later relies on (#223, Q44/Q48).
//!
//! When evidence that supported a decision later loses its qualification, **nothing is rewritten**:
//! a *loss of qualification* is appended as an immutable fact in the existing authority ledger,
//! naming the affected evidence and the reason. At the next consequential admission that relies on
//! that evidence (the `relies_on` links of its admission binding), SEA-Forge resolves the **current**
//! qualification from these facts and refuses reliance when it is stale, missing or invalid, naming
//! the loss. History is append-only: prior decisions and artifacts stay readable, and a new decision
//! relies only on currently qualified evidence.
//!
//! The fact is keyed by the canonical bytes of its own content, so an update delivered twice has the
//! same effect as once (the ledger returns the first committed record).

use sea_forge_core::errors::ForgeError;
use sea_forge_ledger::{CommittedRecordRef, LedgerEntry, LedgerStream};
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::cep::LEDGER_ID;
use crate::evidence_chain::{canonical_sha256, RecordRef};

/// Version of the loss-of-qualification record shape.
pub const QUALIFICATION_LOSS_VERSION: &str = "cge.qualification-loss.v1";
/// Record kind of a loss-of-qualification fact in the authority ledger.
pub const QUALIFICATION_LOSS_KIND: &str = "qualification_loss";
/// The longest reason a loss may carry.
pub const MAX_LOSS_REASON: usize = 512;

/// Why a linked evidence reference no longer qualifies for a new decision. The three states are the
/// refusal vocabulary at reliance: `stale`, `missing` and `invalid`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LossState {
    /// The evidence was superseded by a later revision.
    Stale,
    /// The evidence can no longer be resolved.
    Missing,
    /// The evidence is present but no longer valid.
    Invalid,
}

impl LossState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stale => "stale",
            Self::Missing => "missing",
            Self::Invalid => "invalid",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "stale" => Some(Self::Stale),
            "missing" => Some(Self::Missing),
            "invalid" => Some(Self::Invalid),
            _ => None,
        }
    }
}

/// One append-only fact: a reference to another owner's material lost its qualification, with the
/// reason. The reference is the *affected evidence*, so the loss is linked to it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct QualificationLoss {
    pub version: String,
    pub evidence: RecordRef,
    pub state: LossState,
    pub reason: String,
}

impl QualificationLoss {
    pub fn new(evidence: RecordRef, state: LossState, reason: impl Into<String>) -> Self {
        Self {
            version: QUALIFICATION_LOSS_VERSION.into(),
            evidence,
            state,
            reason: reason.into(),
        }
    }

    /// A valid loss names a bounded, non-empty evidence reference and carries a bounded, non-empty
    /// reason. The record refuses to exist otherwise.
    pub fn validate(&self) -> Result<(), String> {
        if self.version != QUALIFICATION_LOSS_VERSION {
            return Err(format!("unsupported version {}", self.version));
        }
        for (name, value) in [
            ("owner", &self.evidence.owner),
            ("kind", &self.evidence.kind),
            ("identity", &self.evidence.identity),
            ("revision", &self.evidence.revision),
        ] {
            if value.is_empty() {
                return Err(format!("evidence {name} must not be empty"));
            }
        }
        if self.reason.trim().is_empty() {
            return Err("reason must not be empty".into());
        }
        if self.reason.chars().count() > MAX_LOSS_REASON {
            return Err(format!("reason exceeds {MAX_LOSS_REASON} characters"));
        }
        if self.reason.chars().any(char::is_control) {
            return Err("reason must not carry control characters".into());
        }
        Ok(())
    }
}

/// A committed loss fact with the ledger entry that carries it, so a refusal can name the loss.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualificationFact {
    pub loss: QualificationLoss,
    /// The authority ledger entry (its `entry_ulid`) that carries the loss.
    pub loss_ref: String,
}

/// The current qualification of one evidence reference, resolved from the committed loss facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Qualification {
    /// No loss names it: it may support a new decision.
    Qualified,
    /// A loss names it: reliance is refused, naming the fact.
    Disqualified(QualificationFact),
}

/// Whether two references name the same immutable material: owner, kind, identity and revision.
pub fn same_evidence(left: &RecordRef, right: &RecordRef) -> bool {
    left.owner == right.owner
        && left.kind == right.kind
        && left.identity == right.identity
        && left.revision == right.revision
}

/// A readable label for one evidence reference, for a refusal that names what it relied on.
pub fn evidence_label(reference: &RecordRef) -> String {
    format!(
        "{}:{}:{}@{}",
        reference.owner, reference.kind, reference.identity, reference.revision
    )
}

/// The idempotency key of a loss: the digest of its own canonical content. A duplicate delivery
/// resolves to the same key and the same payload, so the ledger returns the first committed record.
fn loss_key(loss: &QualificationLoss) -> Result<String, ForgeError> {
    Ok(format!(
        "cge-qualification-loss:{}",
        canonical_sha256(loss)?
    ))
}

/// Append one loss of qualification to the existing authority ledger, linked to the affected
/// evidence. Idempotent: delivering the same loss twice commits one record.
pub fn record_qualification_loss(
    root: &Path,
    actor: &str,
    loss: &QualificationLoss,
) -> Result<CommittedRecordRef, ForgeError> {
    loss.validate()
        .map_err(|e| ForgeError::Input(format!("qualification loss invalid: {e}")))?;
    let ledger = LedgerStream::open(root, LEDGER_ID, actor)?;
    ledger.commit_typed_once(
        QUALIFICATION_LOSS_KIND,
        loss_key(loss)?,
        vec![loss.evidence.identity.clone()],
        loss,
        vec![],
    )
}

/// Every committed loss fact in a set of authority-ledger entries, oldest first.
pub fn qualification_losses_in(entries: &[LedgerEntry]) -> Vec<QualificationFact> {
    entries
        .iter()
        .filter(|entry| entry.record_kind == QUALIFICATION_LOSS_KIND)
        .filter_map(|entry| {
            let loss: QualificationLoss = serde_json::from_value(entry.payload.clone()).ok()?;
            Some(QualificationFact {
                loss,
                loss_ref: entry.entry_ulid.clone(),
            })
        })
        .collect()
}

/// Read every committed loss fact from the authority ledger. A fresh cell with no loss records reads
/// as an empty list, not an error.
pub fn read_qualification_losses(root: &Path) -> Result<Vec<QualificationFact>, ForgeError> {
    let ledger = LedgerStream::open(root, LEDGER_ID, "sea-forge-qualification-observer")?;
    Ok(qualification_losses_in(&ledger.read_entries()?))
}

/// Resolve the current qualification of one evidence reference from the committed loss facts. The
/// first loss that names it decides: a later loss for the same evidence is a distinct fact but the
/// reference is disqualified either way.
pub fn resolve_qualification(facts: &[QualificationFact], evidence: &RecordRef) -> Qualification {
    match facts
        .iter()
        .find(|fact| same_evidence(&fact.loss.evidence, evidence))
    {
        Some(fact) => Qualification::Disqualified(fact.clone()),
        None => Qualification::Qualified,
    }
}
