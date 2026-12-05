use crate::LedgerAction;
use sea_forge_core::errors::ForgeError;
use sea_forge_core::types::{SettlementEvent, SettlementStatus, TraceEvent, TraceKind};
use sea_forge_ledger::types::{CrashResidue, LedgerStream};
use std::fs;
use std::path::Path;

pub fn execute(action: LedgerAction, root: &Path) -> Result<u8, ForgeError> {
    match action {
        LedgerAction::Verify { ledger_id } => {
            let stream = LedgerStream::open(root, &ledger_id, "cli_verify")?;
            match stream.verify() {
                Ok(()) => {
                    println!("ledger {ledger_id}: verified");
                    Ok(0)
                }
                Err(e) => {
                    println!("ledger {ledger_id}: VERIFICATION FAILED: {e}");
                    match stream.crash_residue() {
                        Ok(residue) if residue.is_repairable() => {
                            println!("ledger {ledger_id}: {}", describe_residue(&residue));
                            println!(
                                "hint: run `sea-forge ledger --root {} repair {ledger_id}` (with the server stopped) to recover",
                                root.display()
                            );
                        }
                        _ => {}
                    }
                    Ok(1)
                }
            }
        }
        LedgerAction::Repair { ledger_id } => {
            let stream = LedgerStream::open(root, &ledger_id, "cli_repair")?;
            let repair = stream.repair_tail()?;
            println!(
                "ledger {ledger_id}: kept {} records; quarantined {} bytes ({} record(s)){}",
                repair.kept_records,
                repair.quarantined_bytes,
                repair.quarantined_records,
                repair
                    .quarantine_path
                    .as_ref()
                    .map(|path| format!(" to {}", path.display()))
                    .unwrap_or_default()
            );
            if repair.mmr_rebuilt {
                println!("ledger {ledger_id}: rebuilt the MMR cache from the verified entries");
            }
            match stream.verify() {
                Ok(()) => {
                    println!("ledger {ledger_id}: verified");
                    Ok(0)
                }
                Err(e) => {
                    println!("ledger {ledger_id}: VERIFICATION FAILED after repair: {e}");
                    Ok(1)
                }
            }
        }
        LedgerAction::Prove {
            ledger_id,
            entry_ulid,
        } => {
            let stream = LedgerStream::open(root, &ledger_id, "cli_prove")?;
            let proof = stream.prove_entry(&entry_ulid)?;
            let mmr = stream.load_mmr()?;
            let entries = stream.read_entries()?;
            let entry = entries
                .iter()
                .find(|e| e.entry_ulid == entry_ulid)
                .ok_or_else(|| ForgeError::Input(format!("entry {entry_ulid} not found")))?;
            let proof_json = serde_json::json!({
                "entry_ulid": entry_ulid,
                "entry_hash": entry.entry_hash,
                "leaf_index": proof.leaf_index,
                "proof_hashes": proof.proof_hashes,
                "mmr_peaks": mmr.peaks,
            });
            println!("{}", serde_json::to_string_pretty(&proof_json)?);
            Ok(0)
        }
        LedgerAction::Replay { case } => replay_case(root, &case),
        LedgerAction::AuditNoCriterion { json } => audit_no_criterion(root, json),
    }
}

/// Basis tokens that, alone, mean an acceptance rested on no criterion.
const NO_CRITERION_BASIS: [&str; 3] = [
    "authority_allow",
    "write_only",
    "legacy_unattributed_criteria",
];

/// True for an `Accepted` settlement whose basis holds nothing but
/// `authority_allow`, `write_only` or `legacy_unattributed_criteria`: no
/// criterion was actually evaluated (#160).
fn relied_on_no_criterion(event: &SettlementEvent) -> bool {
    event.status == SettlementStatus::Accepted
        && event
            .basis
            .iter()
            .all(|token| NO_CRITERION_BASIS.contains(&token.as_str()))
}

/// Every `settlement.json` under `<root>/runs/*` and `<root>/cases/*/runs/*`.
fn settlement_files(root: &Path) -> Vec<std::path::PathBuf> {
    let mut run_roots = vec![root.join("runs")];
    if let Ok(cases) = fs::read_dir(root.join("cases")) {
        run_roots.extend(cases.flatten().map(|case| case.path().join("runs")));
    }
    let mut files = Vec::new();
    for runs in run_roots {
        let Ok(entries) = fs::read_dir(&runs) else {
            continue;
        };
        files.extend(
            entries
                .flatten()
                .map(|run| run.path().join("settlement.json"))
                .filter(|path| path.is_file()),
        );
    }
    files.sort();
    files
}

/// Read-only report of past acceptances that relied on no criterion. Never
/// rewrites a record: history is flagged, not changed.
fn audit_no_criterion(root: &Path, json: bool) -> Result<u8, ForgeError> {
    let mut flagged = Vec::new();
    for path in settlement_files(root) {
        let text = fs::read_to_string(&path)
            .map_err(|error| ForgeError::io("read settlement record", error))?;
        // A record that does not parse as a settlement is not this audit's
        // business; skip it rather than fail the whole report.
        let Ok(event) = serde_json::from_str::<SettlementEvent>(&text) else {
            continue;
        };
        if relied_on_no_criterion(&event) {
            flagged.push(event);
        }
    }
    if json {
        let rows: Vec<_> = flagged
            .iter()
            .map(|e| {
                serde_json::json!({
                    "settlement_id": e.settlement_id,
                    "run_id": e.run_id,
                    "status": e.status,
                    "basis": e.basis,
                    "settled_at": e.settled_at,
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&rows)?);
    } else {
        for e in &flagged {
            println!(
                "{} run={} settled_at={} basis={}",
                e.settlement_id,
                e.run_id,
                e.settled_at,
                e.basis.join(",")
            );
        }
        println!("{} acceptance(s) relied on no criterion", flagged.len());
    }
    Ok(0)
}

fn describe_residue(residue: &CrashResidue) -> String {
    let mut parts = Vec::new();
    if residue.torn_bytes > 0 {
        parts.push(format!(
            "crash residue: an interrupted append left {} torn byte(s) after the last complete record",
            residue.torn_bytes
        ));
    }
    if residue.mmr_stale {
        parts.push("the MMR cache is behind the complete entries".to_string());
    }
    parts.join("; ")
}

/// Print the persisted dispatch/settlement order for a case (spec §17.2 T13.2).
///
/// Reads the selected case event log and prints
/// one row per persisted `ItemActivated` / `SettlementRecorded` event in file
/// order. Each row carries the additive ordinal persisted on the event
/// payload. Never re-executes any episode; rejects missing, duplicate, or
/// non-monotonic ordinals.
fn replay_case(root: &Path, case_id: &str) -> Result<u8, ForgeError> {
    if !sea_forge_core::path::valid_id_segment(case_id, 128) {
        return Err(ForgeError::Input(format!("unsafe case id: {case_id}")));
    }
    let case_dir = sea_forge_case_runner::case_ops::case_snapshot_dir(root, case_id)?;
    let events_path = case_dir.join("case-events.jsonl");
    if !events_path.is_file() {
        return Err(ForgeError::Input(format!(
            "case events not found at {}",
            events_path.display()
        )));
    }
    let events_text = fs::read_to_string(&events_path)
        .map_err(|error| ForgeError::io("read case events", error))?;
    let mut events: Vec<TraceEvent> = Vec::new();
    for (index, line) in events_text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let event: TraceEvent = serde_json::from_str(line).map_err(|error| {
            ForgeError::Serialization(format!("case-events.jsonl line {}: {error}", index + 1))
        })?;
        events.push(event);
    }

    validate_ordinals(&events)?;

    for event in &events {
        let item_id = event.plan_item_id.as_deref().unwrap_or("");
        match event.kind {
            TraceKind::ItemActivated => {
                let ordinal = ordinal_of(event, "dispatch_ordinal")?;
                let run_id = event
                    .payload
                    .get("run_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("case");
                println!("ordinal={ordinal} phase=dispatch item_id={item_id} run_id={run_id}");
            }
            TraceKind::SettlementRecorded => {
                let ordinal = ordinal_of(event, "settlement_ordinal")?;
                let run_id = event
                    .payload
                    .get("run_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("case");
                println!("ordinal={ordinal} phase=settle item_id={item_id} run_id={run_id}");
            }
            _ => {}
        }
    }
    Ok(0)
}

fn ordinal_of(event: &TraceEvent, key: &str) -> Result<u64, ForgeError> {
    event
        .payload
        .get(key)
        .and_then(|value| value.as_u64())
        .ok_or_else(|| {
            ForgeError::Input(format!(
                "{key} missing on {:?} event for item {}",
                event.kind,
                event.plan_item_id.as_deref().unwrap_or("")
            ))
        })
}

fn validate_ordinals(events: &[TraceEvent]) -> Result<(), ForgeError> {
    let mut last_dispatch: Option<u64> = None;
    let mut last_settlement: Option<u64> = None;
    for event in events {
        match event.kind {
            TraceKind::ItemActivated => {
                let ordinal = ordinal_of(event, "dispatch_ordinal")?;
                if last_dispatch.is_some_and(|prev| ordinal <= prev) {
                    return Err(ForgeError::Input(format!(
                        "non-monotonic or duplicate dispatch_ordinal: {ordinal} after {}",
                        last_dispatch.unwrap()
                    )));
                }
                last_dispatch = Some(ordinal);
            }
            TraceKind::SettlementRecorded => {
                let ordinal = ordinal_of(event, "settlement_ordinal")?;
                if last_settlement.is_some_and(|prev| ordinal <= prev) {
                    return Err(ForgeError::Input(format!(
                        "non-monotonic or duplicate settlement_ordinal: {ordinal} after {}",
                        last_settlement.unwrap()
                    )));
                }
                last_settlement = Some(ordinal);
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_forge_core::types::TraceEvent;

    fn event(kind: TraceKind, item_id: &str, payload: serde_json::Value) -> TraceEvent {
        TraceEvent {
            version: "0.2".into(),
            event_id: format!("cev_{item_id}"),
            run_id: "case".into(),
            plan_item_id: Some(item_id.into()),
            kind,
            actor_id: "test".into(),
            timestamp: "2026-07-21T00:00:00Z".into(),
            payload,
            cell_id: None,
        }
    }

    fn settlement(status: SettlementStatus, basis: &[&str]) -> SettlementEvent {
        SettlementEvent {
            version: "0.2".into(),
            settlement_id: "set_x".into(),
            run_id: "run_x".into(),
            status,
            basis: basis.iter().map(|b| b.to_string()).collect(),
            review_required: false,
            settled_at: "2026-12-04T00:00:00Z".into(),
            criteria_ref: None,
        }
    }

    #[test]
    fn no_criterion_audit_flags_only_acceptances_resting_on_nothing() {
        use SettlementStatus::*;
        assert!(relied_on_no_criterion(&settlement(
            Accepted,
            &["authority_allow"]
        )));
        assert!(relied_on_no_criterion(&settlement(
            Accepted,
            &[
                "authority_allow",
                "write_only",
                "legacy_unattributed_criteria"
            ]
        )));
        assert!(!relied_on_no_criterion(&settlement(
            Accepted,
            &["authority_allow", "exit_zero"]
        )));
        assert!(!relied_on_no_criterion(&settlement(
            Escalated,
            &["authority_allow", "no_criterion"]
        )));
        assert!(!relied_on_no_criterion(&settlement(
            Rejected,
            &["authority_allow"]
        )));
    }

    fn tree_size(dir: &Path) -> usize {
        fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| {
                1 + if e.path().is_dir() {
                    tree_size(&e.path())
                } else {
                    0
                }
            })
            .sum()
    }

    #[test]
    fn no_criterion_audit_reads_both_layouts_and_writes_nothing() {
        let root = tempfile::tempdir().unwrap();
        let flat = root.path().join("runs/run_a");
        let owned = root.path().join("cases/case_1/runs/run_b");
        let judged = root.path().join("runs/run_c");
        for (dir, event) in [
            (
                &flat,
                settlement(SettlementStatus::Accepted, &["authority_allow"]),
            ),
            (
                &owned,
                settlement(
                    SettlementStatus::Accepted,
                    &["authority_allow", "write_only"],
                ),
            ),
            (
                &judged,
                settlement(
                    SettlementStatus::Accepted,
                    &["authority_allow", "exit_zero"],
                ),
            ),
        ] {
            fs::create_dir_all(dir).unwrap();
            fs::write(
                dir.join("settlement.json"),
                serde_json::to_vec(&event).unwrap(),
            )
            .unwrap();
        }
        let snapshot = |root: &Path| -> Vec<(std::path::PathBuf, Vec<u8>)> {
            let mut all = settlement_files(root);
            all.sort();
            all.into_iter()
                .map(|p| {
                    let b = fs::read(&p).unwrap();
                    (p, b)
                })
                .collect()
        };
        let before = snapshot(root.path());
        let tree_before = tree_size(root.path());
        assert_eq!(before.len(), 3);
        let flagged: Vec<_> = settlement_files(root.path())
            .into_iter()
            .map(|p| serde_json::from_slice::<SettlementEvent>(&fs::read(p).unwrap()).unwrap())
            .filter(relied_on_no_criterion)
            .collect();
        assert_eq!(flagged.len(), 2);
        assert_eq!(audit_no_criterion(root.path(), true).unwrap(), 0);
        assert_eq!(audit_no_criterion(root.path(), false).unwrap(), 0);
        assert_eq!(snapshot(root.path()), before);
        assert_eq!(tree_size(root.path()), tree_before);
    }

    fn assert_input_error<T: std::fmt::Debug>(result: Result<T, ForgeError>) {
        match result {
            Err(ForgeError::Input(_)) => {}
            other => panic!("expected ForgeError::Input, got {other:?}"),
        }
    }

    #[test]
    fn validate_ordinals_rejects_missing_dispatch_ordinal() {
        // ItemActivated event with no dispatch_ordinal in its payload.
        let events = vec![event(
            TraceKind::ItemActivated,
            "item_1",
            serde_json::json!({ "run_id": "case" }),
        )];
        assert_input_error(validate_ordinals(&events));
    }

    #[test]
    fn validate_ordinals_rejects_duplicate_dispatch_ordinal() {
        // Two dispatches carrying the same ordinal.
        let events = vec![
            event(
                TraceKind::ItemActivated,
                "item_1",
                serde_json::json!({ "dispatch_ordinal": 1 }),
            ),
            event(
                TraceKind::ItemActivated,
                "item_2",
                serde_json::json!({ "dispatch_ordinal": 1 }),
            ),
        ];
        assert_input_error(validate_ordinals(&events));
    }

    #[test]
    fn validate_ordinals_rejects_non_monotonic_settlement_ordinal() {
        // Settlements going backwards: 2 then 1.
        let events = vec![
            event(
                TraceKind::SettlementRecorded,
                "item_1",
                serde_json::json!({ "settlement_ordinal": 2 }),
            ),
            event(
                TraceKind::SettlementRecorded,
                "item_2",
                serde_json::json!({ "settlement_ordinal": 1 }),
            ),
        ];
        assert_input_error(validate_ordinals(&events));
    }

    #[test]
    fn validate_ordinals_accepts_monotonic_sequence() {
        let events = vec![
            event(
                TraceKind::ItemActivated,
                "item_1",
                serde_json::json!({ "dispatch_ordinal": 1 }),
            ),
            event(
                TraceKind::ItemActivated,
                "item_2",
                serde_json::json!({ "dispatch_ordinal": 2 }),
            ),
            event(
                TraceKind::SettlementRecorded,
                "item_1",
                serde_json::json!({ "settlement_ordinal": 1 }),
            ),
            event(
                TraceKind::SettlementRecorded,
                "item_2",
                serde_json::json!({ "settlement_ordinal": 2 }),
            ),
        ];
        assert!(validate_ordinals(&events).is_ok());
    }
}
