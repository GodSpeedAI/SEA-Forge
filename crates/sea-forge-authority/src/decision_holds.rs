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
pub fn active_read_only(
    root: &Path,
) -> Result<BTreeSet<String>, sea_forge_core::errors::ForgeError> {
    let stream = LedgerStream::open_existing(root, STREAM, "sea-forge-cep-authority")?;
    Ok(held_in(&stream.read_entries()?))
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
