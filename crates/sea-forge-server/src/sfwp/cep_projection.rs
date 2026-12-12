//! Read-only CEP export projection of qualifying settlements (#231, SPEC #201, Q7/Q42/Q48).
//!
//! This module is the internal projector the design prescribes for the export increment
//! (`design.md:419`): it reads committed records from the existing `cognate-authority` ledger and
//! emits `godspeed.settlement_packet@1.0.0` envelopes. It is exercised through its internal
//! interface only — **no new SFWP verb, CLI command, or public schema** lands with it (R5/Q42: a
//! public invocation interface waits for a named consumer). CEP core is unchanged (AC5), and
//! `benchmark-result` / `reality-gap-answer` are never synthesized (R2: SEA-Forge never produces
//! them; the profile gap is recorded in the standards note).
//!
//! # What qualifies (R1)
//!
//! * **Final settlement packets** (`settled` and `rejected`) are re-emitted **as-is** after
//!   revalidation against [`packet_receipt_fields`] — the one predicate for packet projectability.
//! * **Accepted criterion decisions** (`cge.criterion-decision.v1`) are synthesized as settlement
//!   packet envelopes joined to their governing ALLOW.
//! * **Eligible `Supported` comparison settlements** (`cge.comparison-settlement.v1`) likewise.
//! * Contradicted criterion/comparison outcomes are **excluded**: they remain ledger-resident and
//!   readable through the existing run views. Unsettled/incomplete records are never exported as
//!   settlements. Every examined record yields exactly one envelope or one summary exclusion —
//!   nothing is silently dropped.
//!
//! # Q48 at export time (R3)
//!
//! A stored `Accepted`/`Supported` outcome is never exported on historical standing alone. At
//! export time each item's current qualification is re-resolved from the committed loss facts over
//! the union of: the criterion decision's dependencies (the exact set `run_views` projects:
//! observation, matching showing, measured-material source, instrument source), the governing
//! admission's `relies_on`, and — for comparisons — the lineage references plus every linked
//! round's dependencies; for a settled packet, the governing admission's `relies_on` plus the
//! dependencies of Accepted criterion decisions for the same operation. A rejected packet relies
//! on no qualified support and is re-emitted on `packet_receipt_fields` alone. A disqualified
//! dependency excludes the item with the loss named in the summary.
//!
//! # Determinism and sources (AC2/AC4, R4/R8)
//!
//! The projector is a pure read: no ledger append, no audit entry, no files written. Synthesized
//! envelope ids are derived from the source entry's `payload_hash`; `created_at` is the source
//! entry's `committed_at`, never `now()`. External references (e.g. RealityTrace observations)
//! are carried **as recorded**: this slice performs no RealityTrace bridge resolution, and every
//! synthesized envelope states that limitation in its `boundary_record.limitations`. Missing
//! governing scope/data produces an explicit exclusion reason or limitation, never a fabricated
//! value (AC3).

use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use sea_forge_authority::cep::{
    allowed_operation, is_world_ref, operation_subject, packet_receipt_fields, AllowedOperation,
    ReceiptRefusal, LEDGER_ID, PROFILE_VERSION,
};
use sea_forge_authority::evidence_chain::{CriterionDecision, DecisionOutcome, RecordRef};
use sea_forge_authority::qualification::{
    evidence_label, qualification_losses_in, resolve_qualification, Qualification,
    QualificationFact,
};
use sea_forge_core::errors::ForgeError;
use sea_forge_ledger::{LedgerEntry, LedgerStream};
use sea_forge_settlement::comparison::{
    ComparisonOutcome, ComparisonSettlement, COMPARISON_SETTLEMENT_KIND,
};
use sea_forge_settlement::criterion::CRITERION_DECISION_KIND;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use super::run_views::decision_dependencies;

#[cfg(test)]
mod tests;

/// The one profile every exported envelope declares (R2).
pub const SETTLEMENT_PACKET_PROFILE: &str = "godspeed.settlement_packet";
/// Record kind of a committed settlement packet in the authority ledger.
const SETTLEMENT_PACKET_KIND: &str = "settlement_packet";
/// Limitation carried by every synthesized envelope (R4): external references are carried as
/// recorded; resolving them through a RealityTrace bridge is a separate, configured read path.
const EXTERNAL_REFS_LIMITATION: &str =
    "external references are carried as recorded; this export does not resolve them through a \
     RealityTrace bridge";

/// The result of one export: the profile-valid envelopes in ledger order, plus the summary that
/// accounts for every examined record (exported counts and explicit exclusions).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CepExport {
    pub envelopes: Vec<Value>,
    pub summary: CepExportSummary,
}

/// Counts of exported records by family, and every excluded record with its reason.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CepExportSummary {
    pub exported_settlement_packets: usize,
    pub exported_criterion_decisions: usize,
    pub exported_comparison_settlements: usize,
    /// One entry per examined record that was not exported, in ledger order.
    pub excluded: Vec<CepExportExclusion>,
}

impl CepExportSummary {
    /// How many examined records were excluded in total.
    pub fn excluded_count(&self) -> usize {
        self.excluded.len()
    }
}

/// One examined record that was not exported, with the explicit reason (AC3). Nothing examined is
/// dropped silently: an envelope or an exclusion accounts for every record of the three families.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CepExportExclusion {
    /// `settlement_packet`, `criterion_decision`, or `comparison_settlement`.
    pub record_kind: String,
    /// The record's own identity: envelope id, decision id, or comparison settlement id (the
    /// source entry ulid when the payload cannot be read as its record).
    pub source_ref: String,
    /// Stable machine-readable reason code (e.g. `contradicted_outcome_excluded`,
    /// `disqualified_at_export`, or a [`ReceiptRefusal`] code).
    pub reason: String,
    /// The explicit, human-readable reason, naming the missing data or the disqualifying loss.
    pub detail: String,
}

/// Export every qualifying settlement committed in the authority ledger under `root`, from one
/// verified snapshot read. Pure read: the ledger is byte-unchanged by an export.
///
/// Fails closed when the ledger's verified snapshot cannot be taken (a missing or corrupt ledger
/// is never read unlocked and exported on a partial view).
pub fn export_qualifying_settlements(root: &Path) -> Result<CepExport, ForgeError> {
    // Non-creating open: an export over an empty root fails on the missing snapshot files and
    // creates no ledger/quarantine directories, so even a failed export changes no storage.
    let ledger = LedgerStream::open_existing(root, LEDGER_ID, "sea-forge-cep-export-observer")?;
    let entries = ledger.verified_snapshot_locked()?;
    Ok(project_entries(&entries))
}

/// Project a set of committed authority-ledger entries into qualifying CEP envelopes plus the
/// exclusion summary. Pure and deterministic: the same entries always yield byte-identical
/// envelopes (ids derived from source payload hashes, timestamps from `committed_at`).
pub fn project_entries(entries: &[LedgerEntry]) -> CepExport {
    let facts = qualification_losses_in(entries);
    // Accepted criterion dependencies indexed once per snapshot, by operation and in ledger
    // order, so a settled packet's Q48 check never rescans the whole snapshot per packet.
    let mut accepted_deps_by_operation: std::collections::HashMap<String, Vec<RecordRef>> =
        std::collections::HashMap::new();
    for entry in entries
        .iter()
        .filter(|e| e.record_kind == CRITERION_DECISION_KIND)
    {
        if let Ok(decision) = serde_json::from_value::<CriterionDecision>(entry.payload.clone()) {
            if decision.outcome == DecisionOutcome::Accepted {
                if let Some(op) = criterion_operation(entry, &decision) {
                    accepted_deps_by_operation
                        .entry(op)
                        .or_default()
                        .extend(decision_dependencies(&decision));
                }
            }
        }
    }
    let mut envelopes = Vec::new();
    let mut summary = CepExportSummary {
        exported_settlement_packets: 0,
        exported_criterion_decisions: 0,
        exported_comparison_settlements: 0,
        excluded: Vec::new(),
    };
    for entry in entries {
        match entry.record_kind.as_str() {
            SETTLEMENT_PACKET_KIND => project_packet(
                entry,
                entries,
                &facts,
                &accepted_deps_by_operation,
                &mut envelopes,
                &mut summary,
            ),
            CRITERION_DECISION_KIND => {
                project_criterion(entry, entries, &facts, &mut envelopes, &mut summary)
            }
            COMPARISON_SETTLEMENT_KIND => {
                project_comparison(entry, entries, &facts, &mut envelopes, &mut summary)
            }
            _ => {}
        }
    }
    CepExport { envelopes, summary }
}

/// Structural validation of one exported envelope against the `godspeed.settlement_packet@1.0.0`
/// profile as this projector emits it: the base-envelope required sections, the profile
/// declaration, a pinned `world_ref`, non-empty lineage, and a final settled/rejected extension.
/// This mirrors [`packet_receipt_fields`] (which remains the authoritative revalidation once an
/// ALLOW join exists) and keeps the profile's distinct schema — no merged envelope is produced.
/// Full JSON-schema validation against the CEP repository's own schemas is a gated conformance
/// test (R6), following the `cep_settlement.rs` pattern.
pub fn validate_export_envelope(envelope: &Value) -> Result<(), String> {
    let object = envelope
        .as_object()
        .ok_or_else(|| "envelope is not a JSON object".to_string())?;
    for key in [
        "envelope_id",
        "cep_version",
        "envelope_version",
        "envelope_kind",
        "created_at",
        "created_by",
        "scope",
        "boundary_record",
        "completeness_status",
        "provenance_refs",
        "omission_status",
        "lineage_refs",
        "settlements",
        "provenance",
        "extensions",
    ] {
        if !object.contains_key(key) {
            return Err(format!("missing required envelope section {key}"));
        }
    }
    if envelope.get("envelope_kind").and_then(Value::as_str) != Some("settlement_packet") {
        return Err("envelope_kind is not settlement_packet".into());
    }
    if envelope.get("created_by").and_then(Value::as_str) != Some("sea-forge-authority") {
        return Err("created_by is not sea-forge-authority".into());
    }
    if envelope
        .pointer("/extensions/cep.profile/profile_id")
        .and_then(Value::as_str)
        != Some(SETTLEMENT_PACKET_PROFILE)
    {
        return Err("declared profile is not godspeed.settlement_packet".into());
    }
    if envelope
        .pointer("/extensions/cep.profile/profile_version")
        .and_then(Value::as_str)
        != Some(PROFILE_VERSION)
    {
        return Err("declared profile_version is not 1.0.0".into());
    }
    let world_ref = envelope
        .pointer("/scope/world_ref")
        .and_then(Value::as_str)
        .ok_or_else(|| "scope.world_ref is missing".to_string())?;
    if !is_world_ref(world_ref) {
        return Err(format!(
            "scope.world_ref {world_ref} is not a pinned world_ref"
        ));
    }
    let lineage = envelope
        .get("lineage_refs")
        .and_then(Value::as_array)
        .ok_or_else(|| "lineage_refs is not an array".to_string())?;
    if lineage.is_empty()
        || lineage
            .iter()
            .any(|r| r.as_str().is_none_or(|s| s.is_empty()))
    {
        return Err("lineage_refs must name at least one source".into());
    }
    let settlements = envelope
        .get("settlements")
        .and_then(Value::as_array)
        .ok_or_else(|| "settlements is not an array".to_string())?;
    if settlements.is_empty() {
        return Err("settlements must not be empty".into());
    }
    // Item-level required fields of the pinned profile (base schema): authority ingress does not
    // require every item field and settlement copies submitted items unchanged, so a committed
    // packet can be profile-invalid at item level. Sections a committed packet does not carry
    // (an obligation packet's evidence/questions) stay absent; sections that are present must
    // satisfy the profile's item requirements or the packet is not emitted.
    validate_item_sections(envelope)?;
    let ext = "/extensions/godspeed.settlement_packet";
    let operation_id = envelope
        .pointer(&format!("{ext}/operation_id"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "godspeed.settlement_packet.operation_id is missing".to_string())?;
    let status = envelope
        .pointer(&format!("{ext}/overall_status"))
        .and_then(Value::as_str)
        .ok_or_else(|| "godspeed.settlement_packet.overall_status is missing".to_string())?;
    if !matches!(status, "settled" | "rejected") {
        return Err(format!(
            "overall_status {status} is not a final export status"
        ));
    }
    if envelope
        .pointer(&format!("{ext}/final"))
        .and_then(Value::as_bool)
        != Some(true)
    {
        return Err("godspeed.settlement_packet.final is not true".into());
    }
    let envelope_id = envelope
        .get("envelope_id")
        .and_then(Value::as_str)
        .ok_or_else(|| "envelope_id is missing".to_string())?;
    if !envelope_id.starts_with(&format!("env-settlement_packet-{operation_id}-")) {
        return Err(format!(
            "envelope_id {envelope_id} does not belong to operation {operation_id}"
        ));
    }
    Ok(())
}

fn required_string(item: &Value, key: &str, location: &str) -> Result<(), String> {
    match item.get(key).and_then(Value::as_str) {
        Some(text) if !text.is_empty() => Ok(()),
        _ => Err(format!("{location} missing {key}")),
    }
}

/// The pinned settlement-packet profile's item requirements, applied to every section a packet
/// carries: evidence items name their type, question and target; questions carry their form;
/// settlements carry their threshold basis; provenance records carry their id.
fn validate_item_sections(envelope: &Value) -> Result<(), String> {
    if let Some(evidence) = envelope.get("evidence") {
        let items = evidence
            .as_array()
            .ok_or_else(|| "evidence is not an array".to_string())?;
        if items.is_empty() {
            return Err("evidence must not be empty".into());
        }
        for (index, item) in items.iter().enumerate() {
            let at = format!("evidence[{index}]");
            for key in ["evidence_id", "evidence_type", "question_ref"] {
                required_string(item, key, &at)?;
            }
            let has_target = ["target_entity_ref", "target_claim_ref"].iter().any(|key| {
                item.get(*key)
                    .and_then(Value::as_str)
                    .is_some_and(|text| !text.is_empty())
            });
            if !has_target {
                return Err(format!("{at} missing target_entity_ref/target_claim_ref"));
            }
            if let Some(direction) = item.get("direction") {
                if !matches!(
                    direction.as_str(),
                    Some("supports" | "contradicts" | "unknown")
                ) {
                    return Err(format!(
                        "{at} direction is not supports/contradicts/unknown"
                    ));
                }
            }
        }
    }
    if let Some(questions) = envelope.get("questions") {
        let items = questions
            .as_array()
            .ok_or_else(|| "questions is not an array".to_string())?;
        if items.is_empty() {
            return Err("questions must not be empty".into());
        }
        for (index, item) in items.iter().enumerate() {
            let at = format!("questions[{index}]");
            for key in ["question_id", "question_form"] {
                required_string(item, key, &at)?;
            }
        }
    }
    if let Some(settlements) = envelope.get("settlements").and_then(Value::as_array) {
        for (index, item) in settlements.iter().enumerate() {
            let at = format!("settlements[{index}]");
            for key in [
                "settlement_id",
                "settlement_status",
                "transformation_ref",
                "question_ref",
            ] {
                required_string(item, key, &at)?;
            }
            let has_threshold = ["threshold_basis", "threshold_ref"].iter().any(|key| {
                item.get(*key)
                    .and_then(Value::as_str)
                    .is_some_and(|text| !text.is_empty())
            });
            if !has_threshold {
                return Err(format!("{at} missing threshold_basis/threshold_ref"));
            }
        }
    }
    let provenance = envelope
        .get("provenance")
        .and_then(Value::as_array)
        .ok_or_else(|| "provenance is not an array".to_string())?;
    if provenance.is_empty() {
        return Err("provenance must not be empty".into());
    }
    for (index, item) in provenance.iter().enumerate() {
        required_string(item, "provenance_id", &format!("provenance[{index}]"))?;
    }
    Ok(())
}

fn push_exclusion(summary: &mut CepExportSummary, exclusion: CepExportExclusion) {
    summary.excluded.push(exclusion);
}

fn exclusion(
    record_kind: &str,
    source_ref: &str,
    reason: &str,
    detail: String,
) -> CepExportExclusion {
    CepExportExclusion {
        record_kind: record_kind.to_string(),
        source_ref: source_ref.to_string(),
        reason: reason.to_string(),
        detail,
    }
}

fn outcome_name<T: Serialize>(outcome: &T) -> String {
    serde_json::to_value(outcome)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| "unknown".into())
}

/// De-duplicate references by (owner, kind, identity, revision), preserving first-seen order so
/// the disqualifying dependency named in an exclusion is deterministic.
fn union_refs(groups: Vec<Vec<RecordRef>>) -> Vec<RecordRef> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for group in groups {
        for reference in group {
            let key = (
                reference.owner.clone(),
                reference.kind.clone(),
                reference.identity.clone(),
                reference.revision.clone(),
            );
            if seen.insert(key) {
                out.push(reference);
            }
        }
    }
    out
}

/// The first dependency (in deterministic order) whose current qualification is disqualified,
/// with the loss fact that disqualifies it.
fn first_disqualified<'a>(
    deps: &'a [RecordRef],
    facts: &[QualificationFact],
) -> Option<(&'a RecordRef, QualificationFact)> {
    deps.iter()
        .find_map(|reference| match resolve_qualification(facts, reference) {
            Qualification::Disqualified(fact) => Some((reference, fact)),
            Qualification::Qualified => None,
        })
}

fn disqualified_exclusion(
    record_kind: &str,
    source_ref: &str,
    deps: &[RecordRef],
    facts: &[QualificationFact],
) -> Option<CepExportExclusion> {
    let (reference, fact) = first_disqualified(deps, facts)?;
    Some(exclusion(
        record_kind,
        source_ref,
        "disqualified_at_export",
        format!(
            "dependency {} is disqualified at export (loss {}; state={}; reason={})",
            evidence_label(reference),
            fact.loss_ref,
            fact.loss.state.as_str(),
            fact.loss.reason
        ),
    ))
}

/// The operation a criterion entry belongs to: the ledger subject committed for it, falling back
/// to its recorded operation receipts (`env-authority_decision-<operation>`).
fn criterion_operation(entry: &LedgerEntry, decision: &CriterionDecision) -> Option<String> {
    if let Some(op) = operation_subject(entry) {
        return Some(op.to_string());
    }
    decision.operation_receipts.iter().find_map(|receipt| {
        receipt
            .strip_prefix("env-authority_decision-")
            .filter(|op| !op.is_empty())
            .map(str::to_string)
    })
}

/// Whether the governing ALLOW asserts an obligation modality (its packets settle from
/// RealityTrace's ledger, so their lineage is exactly the ALLOW decision).
fn asserts_obligation(allowed: &AllowedOperation) -> bool {
    allowed
        .claims
        .as_ref()
        .is_some_and(|claims| claims.contains_key("modality"))
}

/// Lineage for a synthesized envelope: the governing decision, preceded by the operation's final
/// packet envelope when one was committed for the same operation (never for an obligation, whose
/// lineage is exactly its decision).
fn synthesized_lineage(
    entries: &[LedgerEntry],
    allowed: &AllowedOperation,
    op: &str,
) -> Vec<String> {
    if asserts_obligation(allowed) {
        return vec![allowed.decision_envelope_id.clone()];
    }
    let mut lineage = Vec::new();
    if let Some(packet) = entries.iter().find(|e| {
        e.record_kind == SETTLEMENT_PACKET_KIND
            && operation_subject(e) == Some(op)
            && e.payload
                .pointer("/extensions/godspeed.settlement_packet/final")
                .and_then(Value::as_bool)
                == Some(true)
    }) {
        if let Some(id) = packet.payload.get("envelope_id").and_then(Value::as_str) {
            lineage.push(id.to_string());
        }
    }
    lineage.push(allowed.decision_envelope_id.clone());
    lineage
}

/// Deterministic 12-hex envelope-id suffix derived from the source entry's `payload_hash` (R8).
/// Satisfies the consumer envelope-id pattern `env-settlement_packet-<operation>-<12 hex>`.
fn deterministic_suffix(entry: &LedgerEntry) -> String {
    let hash = entry
        .payload_hash
        .strip_prefix("sha256:")
        .unwrap_or(&entry.payload_hash);
    let hex_part: String = hash.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex_part.len() >= 12 {
        return hex_part[..12].to_string();
    }
    hex::encode(Sha256::digest(
        format!("{}:{}", entry.entry_ulid, entry.payload_hash).as_bytes(),
    ))[..12]
        .to_string()
}

fn criteria_sha256(allowed: &AllowedOperation) -> String {
    allowed
        .criteria_sha256
        .clone()
        .or_else(|| allowed.criterion_digest.clone())
        .unwrap_or_default()
}

fn digest_source_ref(source: &sea_forge_authority::evidence_chain::DigestSource) -> RecordRef {
    RecordRef {
        owner: source.owner.clone(),
        kind: source.kind.clone(),
        identity: source.identity.clone(),
        revision: source.revision.clone(),
        qualification: Default::default(),
    }
}

/// One evidence item for a synthesized envelope, in the exact shape committed packets carry.
fn evidence_item(
    evidence_id: String,
    evidence_type: &str,
    question_ref: &str,
    reference: &RecordRef,
) -> Value {
    json!({
        "evidence_id": evidence_id,
        "evidence_type": evidence_type,
        "question_ref": question_ref,
        "target_entity_ref": evidence_label(reference),
        "direction": "supports",
    })
}

/// The boundary record every synthesized envelope carries: limitations always state the external
/// reference limit (R4) and every other missing-data fact the source record admits (AC3).
fn boundary_record(scope: &str, limitations: Vec<String>) -> Value {
    json!({
        "scope": scope,
        "included_sections": ["evidence", "questions", "settlements"],
        "excluded_sections": [],
        "known_omissions": ["evidence not submitted to SEA-Forge is not considered"],
        "unknowns": [],
        "redactions": [],
        "compression_notes": [],
        "out_of_scope_entities": [],
        "classification": "internal",
        "limitations": limitations,
    })
}

fn base_envelope(
    envelope_id: String,
    created_at: &str,
    world_ref: &str,
    lineage_refs: Vec<String>,
    provenance_id: String,
) -> Map<String, Value> {
    let mut envelope = Map::new();
    envelope.insert("envelope_id".into(), json!(envelope_id));
    envelope.insert("cep_version".into(), json!("1.0.0"));
    envelope.insert("envelope_version".into(), json!("1.0"));
    envelope.insert("envelope_kind".into(), json!("settlement_packet"));
    envelope.insert("created_at".into(), json!(created_at));
    envelope.insert("created_by".into(), json!("sea-forge-authority"));
    envelope.insert(
        "scope".into(),
        json!({"evaluation_context": "godspeed-settlement_packet", "world_ref": world_ref}),
    );
    envelope.insert("completeness_status".into(), json!("partial"));
    envelope.insert("omission_status".into(), json!("marked"));
    envelope.insert("provenance_refs".into(), json!([provenance_id.clone()]));
    envelope.insert("validation_status".into(), json!("valid"));
    envelope.insert("lineage_refs".into(), json!(lineage_refs));
    envelope.insert(
        "provenance".into(),
        json!([{
            "provenance_id": provenance_id,
            "source_system_refs": ["sea-forge"],
            "producer_refs": ["sea-forge-authority"],
            "production_method": "cep_export_projection",
            "created_at": created_at,
        }]),
    );
    envelope
}

fn finish_envelope(
    mut envelope: Map<String, Value>,
    boundary: Value,
    questions: Value,
    evidence: Value,
    settlements: Value,
    settlement_ext: Map<String, Value>,
) -> Value {
    envelope.insert("boundary_record".into(), boundary);
    envelope.insert("questions".into(), questions);
    envelope.insert("evidence".into(), evidence);
    envelope.insert("settlements".into(), settlements);
    envelope.insert(
        "extensions".into(),
        json!({
            "cep.profile": {"profile_id": SETTLEMENT_PACKET_PROFILE, "profile_version": PROFILE_VERSION},
            "godspeed.settlement_packet": settlement_ext,
        }),
    );
    Value::Object(envelope)
}

fn project_packet(
    entry: &LedgerEntry,
    entries: &[LedgerEntry],
    facts: &[QualificationFact],
    accepted_deps_by_operation: &std::collections::HashMap<String, Vec<RecordRef>>,
    envelopes: &mut Vec<Value>,
    summary: &mut CepExportSummary,
) {
    let source_ref = entry
        .payload
        .get("envelope_id")
        .and_then(Value::as_str)
        .unwrap_or(&entry.entry_ulid)
        .to_string();
    let Some(op) = operation_subject(entry).map(str::to_string) else {
        push_exclusion(
            summary,
            exclusion(
                SETTLEMENT_PACKET_KIND,
                &source_ref,
                "missing_governing_allow_decision",
                format!(
                    "settlement packet {} names no governing operation in its ledger subjects",
                    entry.entry_ulid
                ),
            ),
        );
        return;
    };
    let Some(allowed) = allowed_operation(entries, &op) else {
        push_exclusion(
            summary,
            exclusion(
                SETTLEMENT_PACKET_KIND,
                &source_ref,
                "missing_governing_allow_decision",
                format!(
                    "no committed ALLOW decision governs operation {op} for settlement packet {}",
                    entry.entry_ulid
                ),
            ),
        );
        return;
    };
    let fields = match packet_receipt_fields(&entry.payload, &op, &allowed) {
        Ok(fields) => fields,
        Err(refusal) => {
            push_exclusion(
                summary,
                exclusion(
                    SETTLEMENT_PACKET_KIND,
                    &source_ref,
                    refusal.code(),
                    format!(
                        "settlement packet {} failed export revalidation: {}",
                        entry.entry_ulid,
                        refusal.message()
                    ),
                ),
            );
            return;
        }
    };
    // Q48 for a settled packet: it relies on its governing admission's relies_on and on the
    // dependencies of Accepted criterion decisions for the same operation. A rejected packet
    // relies on no qualified support and is re-emitted on revalidation alone.
    if fields.status == "settled" {
        let mut groups = vec![allowed.relies_on.clone()];
        if let Some(deps) = accepted_deps_by_operation.get(op.as_str()) {
            groups.push(deps.clone());
        }
        let deps = union_refs(groups);
        if let Some(excluded) =
            disqualified_exclusion(SETTLEMENT_PACKET_KIND, &source_ref, &deps, facts)
        {
            push_exclusion(summary, excluded);
            return;
        }
    }
    // Re-emitted as-is (R1): the committed envelope bytes, validated above.
    if let Err(error) = validate_export_envelope(&entry.payload) {
        push_exclusion(
            summary,
            exclusion(
                SETTLEMENT_PACKET_KIND,
                &source_ref,
                "profile_validation_failed",
                format!(
                    "settlement packet {} failed profile validation: {error}",
                    entry.entry_ulid
                ),
            ),
        );
        return;
    }
    envelopes.push(entry.payload.clone());
    summary.exported_settlement_packets += 1;
}

fn project_criterion(
    entry: &LedgerEntry,
    entries: &[LedgerEntry],
    facts: &[QualificationFact],
    envelopes: &mut Vec<Value>,
    summary: &mut CepExportSummary,
) {
    let decision: CriterionDecision = match serde_json::from_value(entry.payload.clone()) {
        Ok(decision) => decision,
        Err(error) => {
            push_exclusion(
                summary,
                exclusion(
                    CRITERION_DECISION_KIND,
                    &entry.entry_ulid,
                    "malformed_criterion_decision",
                    format!("criterion decision at {} cannot be read as cge.criterion-decision.v1: {error}", entry.entry_ulid),
                ),
            );
            return;
        }
    };
    if decision.outcome != DecisionOutcome::Accepted {
        let (reason, note) = if decision.outcome == DecisionOutcome::Contradicted {
            (
                "contradicted_outcome_excluded",
                "contradicted decisions are ledger-resident and remain readable via the run views",
            )
        } else {
            (
                "non_accepted_outcome",
                "only an accepted decision qualifies for export",
            )
        };
        push_exclusion(
            summary,
            exclusion(
                CRITERION_DECISION_KIND,
                &decision.decision_id,
                reason,
                format!(
                    "criterion decision {} outcome {} is excluded from qualifying export ({}); reasons: {}; exclusions: {}",
                    decision.decision_id,
                    outcome_name(&decision.outcome),
                    note,
                    decision.reasons.join(", "),
                    decision.exclusions.join(", ")
                ),
            ),
        );
        return;
    }
    let Some(op) = criterion_operation(entry, &decision) else {
        push_exclusion(
            summary,
            exclusion(
                CRITERION_DECISION_KIND,
                &decision.decision_id,
                "missing_operation_receipt",
                format!(
                    "criterion decision {} names no operation in its ledger subjects or operation receipts",
                    decision.decision_id
                ),
            ),
        );
        return;
    };
    let Some(allowed) = allowed_operation(entries, &op) else {
        push_exclusion(
            summary,
            exclusion(
                CRITERION_DECISION_KIND,
                &decision.decision_id,
                "missing_governing_scope",
                format!(
                    "no committed ALLOW decision governs operation {op}; the governing world for {} cannot be joined",
                    decision.decision_id
                ),
            ),
        );
        return;
    };
    if !is_world_ref(&allowed.world_ref) {
        push_exclusion(
            summary,
            exclusion(
                CRITERION_DECISION_KIND,
                &decision.decision_id,
                "missing_governing_scope",
                format!(
                    "governing ALLOW for operation {op} pins no valid world_ref ({}); no world is fabricated for {}",
                    allowed.world_ref,
                    decision.decision_id
                ),
            ),
        );
        return;
    }
    let deps = union_refs(vec![
        decision_dependencies(&decision),
        allowed.relies_on.clone(),
    ]);
    if let Some(excluded) =
        disqualified_exclusion(CRITERION_DECISION_KIND, &decision.decision_id, &deps, facts)
    {
        push_exclusion(summary, excluded);
        return;
    }
    let envelope = criterion_envelope(entry, &decision, &op, &allowed, entries);
    match validate_and_recheck(envelope, &op, &allowed) {
        Ok(envelope) => {
            envelopes.push(envelope);
            summary.exported_criterion_decisions += 1;
        }
        Err(excluded) => push_exclusion(
            summary,
            exclusion(
                CRITERION_DECISION_KIND,
                &decision.decision_id,
                &excluded.0,
                excluded.1,
            ),
        ),
    }
}

fn criterion_envelope(
    entry: &LedgerEntry,
    decision: &CriterionDecision,
    op: &str,
    allowed: &AllowedOperation,
    entries: &[LedgerEntry],
) -> Value {
    let suffix = deterministic_suffix(entry);
    let question_id = format!("q-criterion-{op}");
    let criteria = criteria_sha256(allowed);

    let mut limitations = vec![EXTERNAL_REFS_LIMITATION.to_string()];
    if criteria.is_empty() {
        limitations.push(
            "criteria_sha256 is not bound in the governing ALLOW decision and no criterion digest \
             was admitted; the recorded criterion reference is carried instead"
                .into(),
        );
    }
    limitations.push(
        "the verifier reference is not carried by cge.criterion-decision.v1 and is not reconstructed \
         by this export"
            .into(),
    );
    if decision.matching_showing.is_none() {
        limitations.push("matching_showing is absent from the criterion decision".into());
    }
    for excluded in &decision.exclusions {
        limitations.push(format!("recorded exclusion: {excluded}"));
    }

    let mut evidence = vec![evidence_item(
        format!("ev-{op}-observation"),
        "criterion_observation",
        &question_id,
        &decision.observation,
    )];
    if let Some(showing) = &decision.matching_showing {
        evidence.push(evidence_item(
            format!("ev-{op}-containment_showing"),
            "containment_showing",
            &question_id,
            showing,
        ));
    }
    if let Some(source) = &decision.measured_material.digest.source {
        evidence.push(evidence_item(
            format!("ev-{op}-measured_material"),
            "measured_material",
            &question_id,
            &digest_source_ref(source),
        ));
    }
    if let Some(source) = &decision.instrument_digest.source {
        evidence.push(evidence_item(
            format!("ev-{op}-instrument"),
            "instrument",
            &question_id,
            &digest_source_ref(source),
        ));
    }
    let evidence_refs: Vec<String> = evidence
        .iter()
        .filter_map(|item| {
            item.get("evidence_id")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect();

    let mut settlement = json!({
        "settlement_id": format!("set-{op}-{suffix}"),
        "settlement_status": "settled",
        "transformation_ref": format!("tr-{op}"),
        "question_ref": question_id.clone(),
        "evidence_refs": evidence_refs,
        "threshold_basis": format!(
            "criterion_decision={} outcome=accepted criterion={} attempt={} measured_material={}@{} sha256={} instrument_sha256={}",
            decision.decision_id,
            evidence_label(&decision.criterion),
            decision.attempt_id,
            decision.measured_material.identity,
            decision.measured_material.revision,
            decision.measured_material.digest.sha256,
            decision.instrument_digest.sha256,
        ),
    });
    if !decision.exclusions.is_empty() {
        settlement["missing_evidence"] = json!(decision.exclusions);
    }

    let mut ext = Map::new();
    let mut insert = |key: &str, value: Value| {
        ext.insert(key.to_string(), value);
    };
    insert("operation_id", json!(op));
    insert(
        "authority_decision_ref",
        json!(allowed.decision_envelope_id),
    );
    insert("criteria_sha256", json!(criteria));
    insert("epistemic_status", json!("supported"));
    insert("overall_status", json!("settled"));
    insert("final", json!(true));
    insert("declared_by", json!("sea-forge-authority"));
    insert("source_record_kind", json!(CRITERION_DECISION_KIND));
    insert("source_entry_ulid", json!(entry.entry_ulid));
    insert("source_payload_hash", json!(entry.payload_hash));
    insert("decision_id", json!(decision.decision_id));
    insert("attempt_id", json!(decision.attempt_id));
    insert("outcome", json!("accepted"));
    insert("task", json!(evidence_label(&decision.task)));
    insert("contract", json!(evidence_label(&decision.contract)));
    insert("criterion", json!(evidence_label(&decision.criterion)));
    insert("observation", json!(evidence_label(&decision.observation)));
    insert(
        "measured_material_identity",
        json!(decision.measured_material.identity),
    );
    insert(
        "measured_material_revision",
        json!(decision.measured_material.revision),
    );
    insert(
        "measured_material_sha256",
        json!(decision.measured_material.digest.sha256),
    );
    insert(
        "instrument_sha256",
        json!(decision.instrument_digest.sha256),
    );
    if let Some(source) = &decision.instrument_digest.source {
        insert(
            "instrument_source",
            json!(evidence_label(&digest_source_ref(source))),
        );
    }

    finish_envelope(
        base_envelope(
            format!("env-settlement_packet-{op}-{suffix}"),
            &entry.committed_at,
            &allowed.world_ref,
            synthesized_lineage(entries, allowed, op),
            format!("prov-settle-{op}-{suffix}"),
        ),
        boundary_record(
            "qualifying criterion settlement exported from the committed authority ledger",
            limitations,
        ),
        json!([{
            "question_id": question_id,
            "question_form": format!(
                "Did attempt {} satisfy criterion {}?",
                decision.attempt_id,
                evidence_label(&decision.criterion)
            ),
        }]),
        json!(evidence),
        json!([settlement]),
        ext,
    )
}

/// The operation and dependency union a comparison's lineage joins to. Every lineage reference
/// must resolve to a committed criterion decision or comparison settlement (recursively); all
/// resolved rounds must join to one governing operation.
fn comparison_join(
    entries: &[LedgerEntry],
    settlement: &ComparisonSettlement,
) -> Result<(String, Vec<RecordRef>), String> {
    let mut ops: BTreeSet<String> = BTreeSet::new();
    let mut dep_groups: Vec<Vec<RecordRef>> = vec![settlement.lineage.clone()];
    if let Some(source) = &settlement.declaration_digest.source {
        dep_groups.push(vec![digest_source_ref(source)]);
    }
    if let Some(source) = &settlement.criterion_digest.source {
        dep_groups.push(vec![digest_source_ref(source)]);
    }
    let mut stack: Vec<RecordRef> = settlement.lineage.clone();
    // Deduplicate by the full immutable reference tuple, and resolve by the tuple the stored
    // record establishes: the declared kind must equal the record kind, the identity must equal
    // the record's own id, and for a comparison settlement the declared revision must equal the
    // stored comparison revision. A criterion decision record establishes no self-revision, so
    // none is fabricated for it. A reference kind settlement accepted by identity alone (e.g. a
    // criterion decision id declared as comparison_settlement) therefore resolves to nothing
    // here and is excluded instead of attaching the wrong record's scope.
    let mut visited: HashSet<(String, String, String, String)> = HashSet::new();
    while let Some(reference) = stack.pop() {
        let tuple = (
            reference.owner.clone(),
            reference.kind.clone(),
            reference.identity.clone(),
            reference.revision.clone(),
        );
        if !visited.insert(tuple) {
            continue;
        }
        let entry = entries
            .iter()
            .find(|e| match reference.kind.as_str() {
                CRITERION_DECISION_KIND => {
                    e.record_kind == CRITERION_DECISION_KIND
                        && e.payload.get("decision_id").and_then(Value::as_str)
                            == Some(reference.identity.as_str())
                }
                COMPARISON_SETTLEMENT_KIND => {
                    e.record_kind == COMPARISON_SETTLEMENT_KIND
                        && e.payload.get("settlement_id").and_then(Value::as_str)
                            == Some(reference.identity.as_str())
                        && e.payload.pointer("/comparison/revision").and_then(Value::as_str)
                            == Some(reference.revision.as_str())
                }
                _ => false,
            })
            .ok_or_else(|| {
                format!(
                    "lineage reference {} has no committed record of its declared kind and revision",
                    evidence_label(&reference)
                )
            })?;
        if entry.record_kind == CRITERION_DECISION_KIND {
            let decision: CriterionDecision = serde_json::from_value(entry.payload.clone())
                .map_err(|e| {
                    format!(
                        "lineage reference {} is unreadable: {e}",
                        reference.identity
                    )
                })?;
            dep_groups.push(decision_dependencies(&decision));
            let op = criterion_operation(entry, &decision).ok_or_else(|| {
                format!(
                    "lineage reference {} names no operation",
                    reference.identity
                )
            })?;
            if let Some(allowed) = allowed_operation(entries, &op) {
                dep_groups.push(allowed.relies_on.clone());
            }
            ops.insert(op);
        } else {
            let linked: ComparisonSettlement = serde_json::from_value(entry.payload.clone())
                .map_err(|e| {
                    format!(
                        "lineage reference {} is unreadable: {e}",
                        reference.identity
                    )
                })?;
            // A nested round's own dependencies count at export too: its lineage references and
            // its frozen declaration/criterion digest sources, exactly as for the root comparison.
            dep_groups.push(linked.lineage.clone());
            if let Some(source) = &linked.declaration_digest.source {
                dep_groups.push(vec![digest_source_ref(source)]);
            }
            if let Some(source) = &linked.criterion_digest.source {
                dep_groups.push(vec![digest_source_ref(source)]);
            }
            stack.extend(linked.lineage.iter().cloned());
        }
    }
    let op = match ops.len() {
        1 => ops.into_iter().next().expect("one operation"),
        0 => {
            return Err(format!(
                "comparison {} lineage joins to no governing operation",
                settlement.settlement_id
            ))
        }
        _ => {
            return Err(format!(
                "comparison {} lineage joins to more than one governing operation: {}",
                settlement.settlement_id,
                ops.into_iter().collect::<Vec<_>>().join(", ")
            ))
        }
    };
    Ok((op, union_refs(dep_groups)))
}

fn render_exclusions(settlement: &ComparisonSettlement) -> Vec<String> {
    settlement
        .exclusions
        .iter()
        .map(|ex| {
            format!(
                "{} {}: {} ({})",
                ex.opportunity,
                ex.unit,
                outcome_name(&ex.reason),
                ex.detail
            )
        })
        .collect()
}

fn project_comparison(
    entry: &LedgerEntry,
    entries: &[LedgerEntry],
    facts: &[QualificationFact],
    envelopes: &mut Vec<Value>,
    summary: &mut CepExportSummary,
) {
    let settlement: ComparisonSettlement = match serde_json::from_value(entry.payload.clone()) {
        Ok(settlement) => settlement,
        Err(error) => {
            push_exclusion(
                summary,
                exclusion(
                    COMPARISON_SETTLEMENT_KIND,
                    &entry.entry_ulid,
                    "malformed_comparison_settlement",
                    format!("comparison settlement at {} cannot be read as cge.comparison-settlement.v1: {error}", entry.entry_ulid),
                ),
            );
            return;
        }
    };
    if !settlement.eligible {
        push_exclusion(
            summary,
            exclusion(
                COMPARISON_SETTLEMENT_KIND,
                &settlement.settlement_id,
                "ineligible_comparison",
                format!(
                    "comparison {} is ineligible (outcome {}); only eligible comparisons qualify for export",
                    settlement.settlement_id,
                    outcome_name(&settlement.outcome)
                ),
            ),
        );
        return;
    }
    if settlement.outcome != ComparisonOutcome::Supported {
        let reason = if settlement.outcome == ComparisonOutcome::Contradicted {
            "contradicted_outcome_excluded"
        } else {
            "unsupported_outcome"
        };
        push_exclusion(
            summary,
            exclusion(
                COMPARISON_SETTLEMENT_KIND,
                &settlement.settlement_id,
                reason,
                format!(
                    "comparison {} outcome {} is excluded from qualifying export; unresolved: {}; exclusions: {}",
                    settlement.settlement_id,
                    outcome_name(&settlement.outcome),
                    settlement.unresolved.join(", "),
                    render_exclusions(&settlement).join("; ")
                ),
            ),
        );
        return;
    }
    let (op, deps) = match comparison_join(entries, &settlement) {
        Ok(joined) => joined,
        Err(detail) => {
            push_exclusion(
                summary,
                exclusion(
                    COMPARISON_SETTLEMENT_KIND,
                    &settlement.settlement_id,
                    "missing_governing_scope",
                    detail,
                ),
            );
            return;
        }
    };
    let Some(allowed) = allowed_operation(entries, &op) else {
        push_exclusion(
            summary,
            exclusion(
                COMPARISON_SETTLEMENT_KIND,
                &settlement.settlement_id,
                "missing_governing_scope",
                format!(
                    "no committed ALLOW decision governs operation {op}; the governing world for {} cannot be joined",
                    settlement.settlement_id
                ),
            ),
        );
        return;
    };
    if !is_world_ref(&allowed.world_ref) {
        push_exclusion(
            summary,
            exclusion(
                COMPARISON_SETTLEMENT_KIND,
                &settlement.settlement_id,
                "missing_governing_scope",
                format!(
                    "governing ALLOW for operation {op} pins no valid world_ref ({}); no world is fabricated for {}",
                    allowed.world_ref,
                    settlement.settlement_id
                ),
            ),
        );
        return;
    }
    if let Some(excluded) = disqualified_exclusion(
        COMPARISON_SETTLEMENT_KIND,
        &settlement.settlement_id,
        &deps,
        facts,
    ) {
        push_exclusion(summary, excluded);
        return;
    }
    let envelope = comparison_envelope(entry, &settlement, &op, &allowed, entries);
    match validate_and_recheck(envelope, &op, &allowed) {
        Ok(envelope) => {
            envelopes.push(envelope);
            summary.exported_comparison_settlements += 1;
        }
        Err(excluded) => push_exclusion(
            summary,
            exclusion(
                COMPARISON_SETTLEMENT_KIND,
                &settlement.settlement_id,
                &excluded.0,
                excluded.1,
            ),
        ),
    }
}

fn comparison_envelope(
    entry: &LedgerEntry,
    settlement: &ComparisonSettlement,
    op: &str,
    allowed: &AllowedOperation,
    entries: &[LedgerEntry],
) -> Value {
    let suffix = deterministic_suffix(entry);
    let question_id = format!("q-comparison-{op}");
    let criteria = criteria_sha256(allowed);
    let criteria = if criteria.is_empty() {
        settlement.criterion_digest.sha256.clone()
    } else {
        criteria
    };

    let rendered_exclusions = render_exclusions(settlement);
    let mut missing_evidence = rendered_exclusions.clone();
    for unresolved in &settlement.unresolved {
        missing_evidence.push(format!("unresolved: {unresolved}"));
    }
    let mut limitations = vec![EXTERNAL_REFS_LIMITATION.to_string()];
    for missing in &missing_evidence {
        limitations.push(format!("missing data: {missing}"));
    }
    if settlement.lineage.is_empty() {
        limitations.push("comparison lineage is empty in the source record".into());
    }

    let mut evidence = Vec::new();
    for (index, reference) in settlement.lineage.iter().enumerate() {
        evidence.push(evidence_item(
            format!("ev-{op}-lineage-{index}"),
            &reference.kind,
            &question_id,
            reference,
        ));
    }
    if let Some(source) = &settlement.declaration_digest.source {
        evidence.push(evidence_item(
            format!("ev-{op}-declaration"),
            "experiment_declaration",
            &question_id,
            &digest_source_ref(source),
        ));
    }
    let evidence_refs: Vec<String> = evidence
        .iter()
        .filter_map(|item| {
            item.get("evidence_id")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect();

    let threshold_basis = if settlement.basis.is_empty() {
        format!(
            "rule={} decision=supported declaration_sha256={}",
            settlement.rule, settlement.declaration_digest.sha256
        )
    } else {
        settlement.basis.join("; ")
    };
    let mut settlement_record = json!({
        "settlement_id": format!("set-{op}-{suffix}"),
        "settlement_status": "settled",
        "transformation_ref": format!("tr-{op}"),
        "question_ref": question_id.clone(),
        "evidence_refs": evidence_refs,
        "threshold_basis": threshold_basis,
    });
    if !missing_evidence.is_empty() {
        settlement_record["missing_evidence"] = json!(missing_evidence);
    }

    let exclusions: Vec<Value> = settlement
        .exclusions
        .iter()
        .map(|ex| {
            json!({
                "opportunity": ex.opportunity,
                "unit": ex.unit,
                "reason": outcome_name(&ex.reason),
                "detail": ex.detail,
            })
        })
        .collect();

    let mut ext = Map::new();
    ext.insert("operation_id".into(), json!(op));
    ext.insert(
        "authority_decision_ref".into(),
        json!(allowed.decision_envelope_id),
    );
    ext.insert("criteria_sha256".into(), json!(criteria));
    ext.insert("epistemic_status".into(), json!("supported"));
    ext.insert("overall_status".into(), json!("settled"));
    ext.insert("final".into(), json!(true));
    ext.insert("declared_by".into(), json!("sea-forge-authority"));
    ext.insert(
        "source_record_kind".into(),
        json!(COMPARISON_SETTLEMENT_KIND),
    );
    ext.insert("source_entry_ulid".into(), json!(entry.entry_ulid));
    ext.insert("source_payload_hash".into(), json!(entry.payload_hash));
    ext.insert("settlement_id".into(), json!(settlement.settlement_id));
    ext.insert(
        "comparison".into(),
        json!(evidence_label(&settlement.comparison)),
    );
    ext.insert("rule".into(), json!(settlement.rule));
    ext.insert("decision".into(), json!("supported"));
    ext.insert(
        "independent_unit".into(),
        json!(settlement.independent_unit),
    );
    ext.insert("eligible".into(), json!(true));
    ext.insert(
        "declaration_sha256".into(),
        json!(settlement.declaration_digest.sha256),
    );
    ext.insert("basis".into(), json!(settlement.basis));
    ext.insert("exclusions".into(), json!(exclusions));
    ext.insert("unresolved".into(), json!(settlement.unresolved));
    ext.insert("task".into(), json!(evidence_label(&settlement.task)));
    ext.insert(
        "contract".into(),
        json!(evidence_label(&settlement.contract)),
    );

    finish_envelope(
        base_envelope(
            format!("env-settlement_packet-{op}-{suffix}"),
            &entry.committed_at,
            &allowed.world_ref,
            synthesized_lineage(entries, allowed, op),
            format!("prov-settle-{op}-{suffix}"),
        ),
        boundary_record(
            "qualifying experiment comparison exported from the committed authority ledger",
            limitations,
        ),
        json!([{
            "question_id": question_id,
            "question_form": format!(
                "Did comparison {} satisfy rule {}?",
                evidence_label(&settlement.comparison),
                settlement.rule
            ),
        }]),
        json!(evidence),
        json!([settlement_record]),
        ext,
    )
}

/// Final gates for a synthesized envelope: our structural profile validation, then the
/// authoritative [`packet_receipt_fields`] revalidation against the joined ALLOW (R6/R7: reuse,
/// never replicate).
fn validate_and_recheck(
    envelope: Value,
    op: &str,
    allowed: &AllowedOperation,
) -> Result<Value, (String, String)> {
    validate_export_envelope(&envelope).map_err(|error| {
        (
            "profile_validation_failed".to_string(),
            format!("synthesized envelope for operation {op} failed profile validation: {error}"),
        )
    })?;
    packet_receipt_fields(&envelope, op, allowed).map_err(|refusal: ReceiptRefusal| {
        (
            refusal.code().to_string(),
            format!(
                "synthesized envelope for operation {op} failed packet revalidation: {}",
                refusal.message()
            ),
        )
    })?;
    Ok(envelope)
}
