//! The circuit breaker (#170): the append-only `decision-class-holds` stream under the Cell root.
//!
//! A rollback operation names the operation it reverts and a cause. When it settles and the reverted
//! decision was automatic (`class:auto`), a hold is appended for that decision's operation type. While
//! a hold stands the type is owner class. Clearing is the owner-class operation
//! `decision_class_hold_clear`, appended when its owner approval is spent. A hold only raises a class.

use crate::cep::operation_subject;
use crate::decision_class::CLASS_AUTO_REF;
use sea_forge_ledger::{LedgerEntry, LedgerStream};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

/// The ledger id of the holds stream.
pub const STREAM: &str = "decision-class-holds";
pub const HOLD_KIND: &str = "decision_class_hold";
pub const CLEAR_KIND: &str = "decision_class_hold_clear";

/// Why a rollback returns its class to the owner.
pub const CAUSES: [&str; 3] = ["regression", "rollback_check_failed", "owner_objection"];

fn stream(root: &Path) -> Result<LedgerStream, sea_forge_core::errors::ForgeError> {
    LedgerStream::open(root, STREAM, "sea-forge-cep-authority")
}

/// [`active`] without creating the stream: a missing stream holds nothing. For read-only previews.
/// The read is verified (chain and MMR) under the stream lock; a stream that exists but cannot be
/// inspected or verified is an error, never "no holds" (holds only raise, so the caller fails closed).
pub fn active_read_only(
    root: &Path,
) -> Result<BTreeSet<String>, sea_forge_core::errors::ForgeError> {
    Ok(held_in(&verified_entries_or_empty(root, STREAM)?))
}

/// Entries of the stream `ledger_id` under `root`, read without creating anything. Only a stream that is
/// genuinely absent (no directory), or whose directory holds nothing but its lock file, is empty history.
/// Anything else that cannot be inspected, locked or verified is an error: surviving MMR or checkpoint
/// files beside missing entries are a damaged stream, not a pristine one.
pub fn verified_entries_or_empty(
    root: &Path,
    ledger_id: &str,
) -> Result<std::sync::Arc<sea_forge_ledger::Entries>, sea_forge_core::errors::ForgeError> {
    use sea_forge_core::errors::ForgeError;
    let stream = LedgerStream::open_existing(root, ledger_id, "sea-forge-cep-authority")?;
    let dir = root.join("ledgers").join(ledger_id);
    match std::fs::symlink_metadata(stream.entries_path()) {
        Ok(_) => {
            let entries = stream.verified_snapshot_locked()?;
            // A self-consistent chain that belongs to another stream is not this stream's history.
            if entries.iter().any(|e| e.ledger_id != ledger_id) {
                return Err(ForgeError::Internal(
                    "ledger_integrity_error: entry belongs to another ledger".into(),
                ));
            }
            return Ok(entries);
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(ForgeError::io("inspect ledger entries", e)),
    }
    match std::fs::read_dir(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(ForgeError::io("inspect ledger stream", e)),
        Ok(listing) => {
            for item in listing {
                let item = item.map_err(|e| ForgeError::io("inspect ledger stream", e))?;
                if item.file_name() != "stream.lock" {
                    return Err(ForgeError::Internal(
                        "ledger_integrity_error: stream has artifacts but no entries".into(),
                    ));
                }
            }
            Ok(Default::default())
        }
    }
}

fn held_in(entries: &[LedgerEntry]) -> BTreeSet<String> {
    let mut held = BTreeSet::new();
    for entry in entries {
        let Some(ty) = entry.payload.get("operation_type").and_then(Value::as_str) else {
            continue;
        };
        match entry.record_kind.as_str() {
            HOLD_KIND => {
                held.insert(ty.to_string());
            }
            CLEAR_KIND => {
                held.remove(ty);
            }
            _ => {}
        }
    }
    held
}

/// Operation types under a standing hold: every hold not cleared by a later clear, in stream order.
pub fn active(root: &Path) -> Result<BTreeSet<String>, sea_forge_core::errors::ForgeError> {
    Ok(held_in(&stream(root)?.read_entries()?))
}

/// The operation type of `reverted`'s allow decision when that decision was automatic.
fn automatic_type(entries: &[LedgerEntry], reverted: &str) -> Option<String> {
    entries.iter().find_map(|entry| {
        let key = entry.idempotency_key.as_deref()?;
        if entry.record_kind != "authority_decision"
            || !(key.starts_with("cep:") || key.starts_with("cep-approval-use:"))
            || operation_subject(entry) != Some(reverted)
            || entry.payload.get("verdict").and_then(Value::as_str) != Some("allow")
        {
            return None;
        }
        let auto = entry
            .payload
            .get("policy_refs")
            .and_then(Value::as_array)
            .is_some_and(|r| r.iter().any(|v| v.as_str() == Some(CLASS_AUTO_REF)));
        if !auto {
            return None;
        }
        entry
            .payload
            .pointer("/action_request/action/parameters/operation_type")
            .and_then(Value::as_str)
            .map(str::to_string)
    })
}

/// A rollback `rollback_op` that names `reverts` and a for-cause `cause` has settled: hold the reverted
/// decision's type when that decision was automatic. `entries` is the authority ledger. Idempotent per
/// rollback operation. Returns the held type, or `None` (owner-approved or unknown reverted decision).
pub fn on_rollback_settled(
    root: &Path,
    entries: &[LedgerEntry],
    rollback_op: &str,
    reverts: &str,
    cause: &str,
) -> Result<Option<String>, sea_forge_core::errors::ForgeError> {
    if !CAUSES.contains(&cause) {
        return Ok(None);
    }
    let Some(ty) = automatic_type(entries, reverts) else {
        return Ok(None);
    };
    stream(root)?.commit_typed_once(
        HOLD_KIND,
        format!("hold:{rollback_op}"),
        vec![STREAM.into(), ty.clone()],
        &json!({
            "operation_type": ty, "reverted_operation": reverts,
            "rollback_operation": rollback_op, "cause": cause,
        }),
        vec![],
    )?;
    Ok(Some(ty))
}

/// The owner approved clearing the hold on `operation_type` (approval `approval_id`, operation `operation_id`).
pub fn append_clear(
    root: &Path,
    operation_type: &str,
    operation_id: &str,
    approval_id: &str,
) -> Result<(), sea_forge_core::errors::ForgeError> {
    stream(root)?.commit_typed_once(
        CLEAR_KIND,
        format!("clear:{operation_id}"),
        vec![STREAM.into(), operation_type.into()],
        &json!({
            "operation_type": operation_type, "clear_operation": operation_id,
            "approval_id": approval_id,
        }),
        vec![],
    )?;
    Ok(())
}
