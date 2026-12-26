//! Semantic exhaust for `case.record.append` (WP-14, E §5): one CEP
//! `execution_trace` envelope per case ledger record and per authority
//! decision, carrying `extensions["godspeed.interaction_event"]` (schema
//! vendored by digest in `contracts/cep/`).
//!
//! Durability. The event is *derived* from the stored record, never from the
//! request, so it can always be rebuilt. That includes who acted: an event
//! names the actor and role of the stored record, decision or run, never those
//! of whoever retries or recovers. A record that does not say is a gap. [`enqueue_record`] writes the outbox
//! row right after the ledger line in the same critical section; if the
//! process dies between the two, [`reconcile_events`] (run by `recover` and by
//! every delivery pass) adds the missing row. A row is keyed by
//! `ie:<case_id>:<record_id>`: enqueueing twice, delivering twice, or replaying
//! a request never produces a second event. Delivery failure leaves the row
//! `pending`; it never reaches the case write.
//!
//! Stage limits, stated rather than hidden:
//! - Unsigned. E §5 makes `emitter.signature` required from WP-33 and absent
//!   before. The schema has no "unsigned" marker, so the `emitter` object is
//!   omitted; the outbox row records `"signature": "absent_before_WP-33"`.
//! - The default sink ([`SpoolSink`]) appends envelopes to
//!   `<root>/interaction-events/<case_id>.jsonl` for RealityTrace ingest
//!   (WP-16). No network transport exists in this crate.
//! - `semantic_ref` comes from [`super::world_event_map`]: the built-in map of
//!   the `godspeed-fde-sop` world, or an operator-installed map of the exact
//!   `world_ref` the frozen episode pins. When neither answers, nothing is
//!   invented: the outbox records an `unmapped` gap row with the reason and no
//!   event is emitted (the schema has no unknown form for `semantic_ref`).
//!   Each later reconciliation retries the gap, so a binding approved afterwards
//!   yields the event once, on the case's next delivery or recovery pass; a
//!   map that is refused appends the new reason.

use super::case_records::{
    append_line, case_dir, decisions, now_rfc3339, read_lines, records, AppendContext, RUNS,
};
use super::world_event_map;
use sea_forge_case_runner::case_ops::case_guard::{self, Batch, CommitError, Op};
use sea_forge_case_runner::case_ops::field_guard::Refusal;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The extension schema, vendored from the CEP repository by digest.
pub const EXTENSION_SCHEMA: &str =
    include_str!("../../contracts/cep/godspeed.interaction_event.v1.json");

const OUTBOX: &str = "field-interaction-outbox.jsonl";
const SOURCE_LEDGER: &str = "sea-forge.case-ledger";
const SOURCE_AUTHORITY: &str = "sea-forge.authority";

// ---------------------------------------------------------------------------
// declaration_key = concept:<uuidv5(DNS namespace, "namespace::name")>
// (DomainForge `ConceptId::from_concept`; the receiver recomputes it)
// ---------------------------------------------------------------------------

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 80];
        for (i, b) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        for (slot, v) in h.iter_mut().zip([a, b, c, d, e]) {
            *slot = slot.wrapping_add(v);
        }
    }
    let mut out = [0u8; 20];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

/// RFC 4122 UUIDv5 under the DNS namespace, lowercase hyphenated.
pub fn uuid5_dns(name: &str) -> String {
    const DNS: [u8; 16] = [
        0x6b, 0xa7, 0xb8, 0x10, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30,
        0xc8,
    ];
    let mut data = DNS.to_vec();
    data.extend_from_slice(name.as_bytes());
    let digest = sha1(&data);
    let mut b = [0u8; 16];
    b.copy_from_slice(&digest[..16]);
    b[6] = (b[6] & 0x0f) | 0x50;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// `concept:<uuid>` for a `namespace::name` semantic reference.
pub fn declaration_key(semantic_ref: &str) -> String {
    format!("concept:{}", uuid5_dns(semantic_ref))
}

// ---------------------------------------------------------------------------
// Event construction
// ---------------------------------------------------------------------------

/// The facts of an episode that every event about it repeats, read from its
/// freeze record (the owner's untouched copy of the frozen reference).
struct Episode {
    world_ref: String,
    kind: String,
    provenance: String,
    case_id: String,
    plan_item_id: String,
    episode_ref: String,
    expectation_refs: Vec<String>,
}

fn episode_of(all: &[Value], episode_key: &Value) -> Option<Episode> {
    let freeze = all
        .iter()
        .find(|r| r["kind"] == "episode.frozen" && r["episode_key"] == *episode_key)?;
    let body = &freeze["payload"]["reference"]["body"];
    let refs = &freeze["payload"]["realitytrace_refs"];
    let mut expectation_refs: Vec<String> = Vec::new();
    for field in ["question_ids", "threshold_ids"] {
        for id in refs[field].as_array().into_iter().flatten() {
            if let Some(id) = id.as_str() {
                if !expectation_refs.iter().any(|e| e == id) {
                    expectation_refs.push(id.to_string());
                }
            }
        }
    }
    Some(Episode {
        world_ref: body["world_ref"].as_str()?.to_string(),
        kind: freeze["episode_kind"].as_str()?.to_string(),
        provenance: body["executor_provenance"].as_str()?.to_string(),
        case_id: episode_key["case_id"].as_str()?.to_string(),
        plan_item_id: episode_key["plan_item_id"].as_str()?.to_string(),
        episode_ref: freeze["payload"]["episode_ref"].as_str()?.to_string(),
        expectation_refs,
    })
}

/// What is known about the thing being reported.
struct Source<'a> {
    what: &'a str,
    /// Who the stored record says acted, and in what role.
    principal: &'a str,
    role: &'a str,
    system: &'static str,
    record_id: &'a str,
    sequence: u64,
    recorded_at: &'a str,
    decision_id: &'a str,
    causation_id: Option<&'a str>,
    outcome: &'static str,
    effect_refs: Vec<String>,
    settlement_ref: Option<String>,
}

/// The actor a stored line names, or the plain reason it names none.
fn stored_actor<'a>(principal: &'a Value, role: &'a Value) -> Result<(&'a str, &'a str), String> {
    let text = |v: &'a Value| v.as_str().filter(|s| !s.trim().is_empty());
    let principal =
        text(principal).ok_or("the stored record does not say who acted; no actor is invented")?;
    let role = text(role)
        .ok_or("the stored record does not say in what role its actor acted; none is invented")?;
    Ok((principal, role))
}

/// What one pass over a case has read: the ledger, the outbox and each world's
/// binding once. It lives no longer than the call that made it, so the next
/// pass asks for the approval again.
struct Snapshot {
    records: Vec<Value>,
    decisions: Vec<Value>,
    states: BTreeMap<String, (String, Value)>,
    worlds: RefCell<BTreeMap<String, world_event_map::World>>,
}

impl Snapshot {
    fn read(ctx: &AppendContext) -> Self {
        Self {
            records: records(ctx),
            decisions: decisions(ctx),
            states: states(ctx),
            worlds: RefCell::default(),
        }
    }
}

/// Build the envelope, or the reason no schema-valid event can be built.
fn build(
    ctx: &AppendContext,
    seen: &Snapshot,
    ep: &Episode,
    src: &Source,
) -> Result<Value, String> {
    let row = seen
        .worlds
        .borrow_mut()
        .entry(ep.world_ref.clone())
        .or_insert_with(|| world_event_map::World::read(ctx.root, &ep.world_ref))
        .mapping(&ep.world_ref, src.what)?;
    let event_id = event_id(ctx.case_id, src.record_id);
    let context = json!({"case_id": ep.case_id, "plan_item_id": ep.plan_item_id,
                             "episode_ref": ep.episode_ref});
    let correlation = json!({"case_id": ep.case_id, "episode_ref": ep.episode_ref});
    // Structured only, never parsed from a string (E §2); no assignment exists
    // on this path until WP-20.
    let mut ext = json!({
        "world_ref": ep.world_ref,
        "semantic_ref": row.semantic_ref,
        "declaration_key": declaration_key(&row.semantic_ref),
        "actor": {"principal": src.principal, "role": src.role},
        "operation": row.operation,
        "resource": format!("cases/{}/episodes/{}", ep.case_id, ep.plan_item_id),
        "context": context,
        "correlation": correlation,
        "authority": {"decision_id": src.decision_id},
        "outcome": {"status": src.outcome, "effect_refs": src.effect_refs},
        "source": {"system": src.system, "record_id": src.record_id,
                   "sequence": src.sequence, "recorded_at": src.recorded_at},
        "executor_provenance": ep.provenance,
        "kind": ep.kind,
    });
    if let Some(cause) = src.causation_id {
        ext["causation_id"] = json!(cause);
    }
    if let Some(settlement) = &src.settlement_ref {
        ext["settlement_ref"] = json!(settlement);
    }
    if ep.kind == "evaluated" {
        ext["expectation_refs"] = json!(ep.expectation_refs);
    }
    if row.from_file {
        conforms(&ext)?;
    }
    let lineage = if src.decision_id == "not_required" {
        format!("{}:{}/{}", src.system, ctx.case_id, src.record_id)
    } else {
        src.decision_id.to_string()
    };
    Ok(json!({
        "envelope_id": format!("env-{event_id}"),
        "cep_version": "1.0.0",
        "envelope_version": "1.0",
        "envelope_kind": "execution_trace",
        "created_at": src.recorded_at,
        "created_by": "sea-forge-server",
        "scope": {"evaluation_context": "godspeed-execution_trace", "world_ref": ep.world_ref},
        "boundary_record": {
            "scope": "case.record.append interaction event",
            "included_sections": ["observations", "transformations"],
            "excluded_sections": [],
            "known_omissions": ["emitter.signature (absent before WP-33)"],
            "unknowns": [],
            "redactions": [],
            "compression_notes": [],
            "out_of_scope_entities": [],
            "classification": "internal",
            "limitations": [row.limitation]
        },
        "completeness_status": "partial",
        "omission_status": "marked",
        "provenance_refs": [format!("prov-{event_id}")],
        "validation_status": "valid",
        "lineage_refs": [lineage],
        "provenance": [{
            "provenance_id": format!("prov-{event_id}"),
            "source_system_refs": [src.system],
            "producer_refs": ["sea-forge-server"],
            "production_method": "derived_from_source_record",
            "created_at": src.recorded_at
        }],
        "transformations": [{
            "transformation_id": format!("tr-{event_id}"),
            "transformation_type": "capability_invocation"
        }],
        "observations": [{"observation_id": format!("obs-{event_id}"),
                          "method": "source-record-resolution"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.execution_trace", "profile_version": "1.0.0"},
            "godspeed.execution_trace": {
                "operation_id": row.operation,
                "authority_decision_ref": src.decision_id,
                "correlation_id": ep.case_id
            },
            "godspeed.interaction_event": ext
        }
    }))
}

/// An operator-supplied name can make an event the schema rejects; such an
/// event is a gap, not an emission.
fn conforms(ext: &Value) -> Result<(), String> {
    let schema: Value = serde_json::from_str(EXTENSION_SCHEMA).map_err(|e| e.to_string())?;
    let validator = jsonschema::validator_for(&schema).map_err(|e| e.to_string())?;
    validator.validate(ext).map_err(|e| {
        format!("the event map yields an event the schema rejects: {e}; nothing is emitted")
    })
}

fn event_id(case_id: &str, record_id: &str) -> String {
    format!("ie:{case_id}:{record_id}")
}

// ---------------------------------------------------------------------------
// Outbox
// ---------------------------------------------------------------------------

fn outbox_path(ctx: &AppendContext) -> PathBuf {
    case_dir(ctx.root, ctx.case_id).join(OUTBOX)
}

/// The latest `(state, reason)` of every event the outbox knows.
fn states(ctx: &AppendContext) -> BTreeMap<String, (String, Value)> {
    read_lines(&outbox_path(ctx))
        .iter()
        .filter_map(|l| {
            Some((
                l["event_id"].as_str()?.to_string(),
                (l["state"].as_str()?.to_string(), l["reason"].clone()),
            ))
        })
        .collect()
}

fn write_outbox_row(ctx: &AppendContext, row: Value) -> Result<(), CommitError> {
    // This auxiliary store may be unavailable while the ledger remains valid.
    // Classify a failure known before the commit as a retryable refusal.
    let unavailable = |message| Refusal {
        code: "STORE_INTEGRITY",
        message,
    };
    match fs::symlink_metadata(outbox_path(ctx)) {
        Ok(metadata) if !metadata.is_file() => {
            return Err(unavailable("interaction outbox is not a regular file".into()).into());
        }
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            return Err(unavailable(format!("inspect interaction outbox: {error}")).into());
        }
        _ => {}
    }
    let batch = Batch::new().with(Op::Append {
        file: OUTBOX.into(),
        line: row,
    });
    case_guard::commit_with_outcome(&case_dir(ctx.root, ctx.case_id), batch).map(drop)
}

/// A rejected auxiliary write still leaves delivery owed. An uncertain
/// case mutation must reach the caller so recovery can inspect the case.
pub(super) fn keep_uncertainty<T>(
    result: Result<T, CommitError>,
) -> Result<Option<T>, CommitError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(CommitError::Refused(_)) => Ok(None),
        Err(error @ CommitError::PublicationUncertain(_)) => Err(error),
    }
}

fn enqueue(
    ctx: &AppendContext,
    seen: &Snapshot,
    id: String,
    source: Value,
    built: Result<Value, String>,
) -> Result<bool, CommitError> {
    write_owed_row(ctx, outbox_row(seen, id, source, built))
}

fn write_owed_row(ctx: &AppendContext, row: Option<Value>) -> Result<bool, CommitError> {
    let Some(row) = row else {
        return Ok(false);
    };
    write_outbox_row(ctx, row)?;
    Ok(true)
}

/// The outbox row owed for `id`, or `None` when it already exists. A gap row
/// is owed again as the event it could not be before, or when why it cannot be
/// built has changed (a binding was approved and is refused).
fn outbox_row(
    seen: &Snapshot,
    id: String,
    source: Value,
    built: Result<Value, String>,
) -> Option<Value> {
    match seen.states.get(&id) {
        None => {}
        Some((state, reason)) if state == "unmapped" => {
            if built
                .as_ref()
                .err()
                .is_some_and(|why| *reason == json!(why))
            {
                return None;
            }
        }
        Some(_) => return None,
    }
    Some(match built {
        Ok(envelope) => json!({"event_id": id, "state": "pending", "source": source,
                               "signature": "absent_before_WP-33", "envelope": envelope}),
        Err(reason) => json!({"event_id": id, "state": "unmapped", "source": source,
                              "reason": reason}),
    })
}

/// Owe the event for one ledger record. Idempotent.
pub(super) fn enqueue_record(ctx: &AppendContext, record: &Value) -> Result<bool, CommitError> {
    record_event(ctx, &Snapshot::read(ctx), record)
}

fn record_event(ctx: &AppendContext, seen: &Snapshot, record: &Value) -> Result<bool, CommitError> {
    let (Some(record_id), Some(kind)) = (record["record_id"].as_str(), record["kind"].as_str())
    else {
        return Ok(false);
    };
    // Case-scoped kinds (WP-21 part B) have no episode and no translation-map
    // row: no interaction event is owed, and none is invented.
    if !matches!(kind, "episode.frozen" | "episode.settled") {
        return Ok(false);
    }
    let source = json!({"system": SOURCE_LEDGER, "record_id": record_id});
    let id = event_id(ctx.case_id, record_id);
    let Some(ep) = episode_of(&seen.records, &record["episode_key"]) else {
        return enqueue(ctx, seen, id, source, Err("freeze record not found".into()));
    };
    let decision_id = record["decision_id"].as_str().unwrap_or("not_required");
    // A settle record written without its role takes its decision's, when that
    // decision is the same actor's.
    let role = match seen.decisions.iter().find(|d| {
        record["role"].is_null()
            && d["decision_id"] == record["decision_id"]
            && d["principal"] == record["principal"]
    }) {
        Some(decision) => &decision["role"],
        None => &record["role"],
    };
    let built = stored_actor(&record["principal"], role).and_then(|(principal, role)| {
        let src = Source {
            what: kind,
            principal,
            role,
            system: SOURCE_LEDGER,
            record_id,
            sequence: record["seq"].as_u64().unwrap_or(0),
            recorded_at: record["recorded_at"].as_str().unwrap_or(""),
            decision_id,
            causation_id: (kind == "episode.settled").then_some(decision_id),
            outcome: "succeeded",
            effect_refs: vec![format!("case-record:{}/{record_id}", ctx.case_id)],
            settlement_ref: record["payload"]["settlement_ref"]
                .as_str()
                .map(String::from),
        };
        build(ctx, seen, &ep, &src)
    });
    enqueue(ctx, seen, id, source, built)
}

/// Owe the event for one authority decision. Idempotent.
pub(super) fn enqueue_decision(ctx: &AppendContext, decision: &Value) -> Result<bool, CommitError> {
    decision_event(ctx, &Snapshot::read(ctx), decision)
}

fn decision_event(
    ctx: &AppendContext,
    seen: &Snapshot,
    decision: &Value,
) -> Result<bool, CommitError> {
    write_owed_row(ctx, owed_decision_row(ctx, seen, decision).ok().flatten())
}

/// The outbox row owed for a decision (`None` when it already exists), for a
/// caller that commits it in the same batch as the decision.
pub(super) fn decision_row(ctx: &AppendContext, decision: &Value) -> Result<Option<Value>, String> {
    owed_decision_row(ctx, &Snapshot::read(ctx), decision)
}

fn owed_decision_row(
    ctx: &AppendContext,
    seen: &Snapshot,
    decision: &Value,
) -> Result<Option<Value>, String> {
    let Some(decision_id) = decision["decision_id"].as_str() else {
        return Err("decision has no id".into());
    };
    let source = json!({"system": SOURCE_AUTHORITY, "record_id": decision_id});
    let id = event_id(ctx.case_id, decision_id);
    let Some(ep) = episode_of(&seen.records, &decision["episode_key"]) else {
        return Ok(outbox_row(
            seen,
            id,
            source,
            Err("freeze record not found".into()),
        ));
    };
    let built =
        stored_actor(&decision["principal"], &decision["role"]).and_then(|(principal, role)| {
            let src = Source {
                what: "decision.no_self_settlement",
                principal,
                role,
                system: SOURCE_AUTHORITY,
                record_id: decision_id,
                sequence: decision["seq"].as_u64().unwrap_or(0),
                recorded_at: decision["recorded_at"].as_str().unwrap_or(""),
                decision_id,
                causation_id: None,
                outcome: if decision["decision"] == "allow" {
                    "succeeded"
                } else {
                    "denied"
                },
                effect_refs: vec![],
                settlement_ref: None,
            };
            build(ctx, seen, &ep, &src)
        });
    Ok(outbox_row(seen, id, source, built))
}

/// The file name of the interaction outbox.
pub(super) const OUTBOX_FILE: &str = OUTBOX;

/// Add the outbox row of every ledger record, decision and execution run that
/// lacks one (a crash or a refused write between the ledger write and the
/// enqueue), and turn each gap row into its event when the world now has an
/// approved binding. Idempotent.
pub fn reconcile_events(ctx: &AppendContext) -> Result<usize, CommitError> {
    let seen = Snapshot::read(ctx);
    let mut added = 0;
    let owed = |source_id: &Value| {
        let id = event_id(ctx.case_id, source_id.as_str().unwrap_or(""));
        seen.states
            .get(&id)
            .is_none_or(|(state, _)| state == "unmapped")
    };
    for record in &seen.records {
        if owed(&record["record_id"])
            && keep_uncertainty(record_event(ctx, &seen, record))? == Some(true)
        {
            added += 1;
        }
    }
    for decision in &seen.decisions {
        if owed(&decision["decision_id"])
            && keep_uncertainty(decision_event(ctx, &seen, decision))? == Some(true)
        {
            added += 1;
        }
    }
    for run in read_lines(&case_dir(ctx.root, ctx.case_id).join(RUNS)) {
        if owed(&run["run_id"]) && keep_uncertainty(run_event(ctx, &seen, &run))? == Some(true) {
            added += 1;
        }
    }
    Ok(added)
}

// ---------------------------------------------------------------------------
// Delivery
// ---------------------------------------------------------------------------

/// Where envelopes go. Delivery must be idempotent on `event_id`: the outbox
/// retries until it hears success, so a sink can see an event twice.
pub trait InteractionSink {
    fn deliver(&self, event_id: &str, envelope: &Value) -> Result<(), String>;
}

/// Appends envelopes to `<root>/interaction-events/<case_id>.jsonl`, skipping
/// an `envelope_id` already present.
pub struct SpoolSink {
    dir: PathBuf,
}

impl SpoolSink {
    pub fn new(root: &Path) -> Self {
        Self {
            dir: root.join("interaction-events"),
        }
    }
}

impl InteractionSink for SpoolSink {
    fn deliver(&self, _event_id: &str, envelope: &Value) -> Result<(), String> {
        let case = envelope["extensions"]["godspeed.interaction_event"]["correlation"]["case_id"]
            .as_str()
            .ok_or("envelope has no correlation.case_id")?;
        fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let path = self.dir.join(format!("{case}.jsonl"));
        if read_lines(&path)
            .iter()
            .any(|l| l["envelope_id"] == envelope["envelope_id"])
        {
            return Ok(());
        }
        append_line(&path, envelope)
    }
}

/// Deliver pending rows after reconciliation. A failing sink leaves the row
/// pending. A case write with uncertain publication stops delivery for recovery.
pub fn deliver_events(
    ctx: &AppendContext,
    sink: &dyn InteractionSink,
) -> Result<usize, CommitError> {
    reconcile_events(ctx)?;
    let lines = read_lines(&outbox_path(ctx));
    let mut latest: BTreeMap<String, &Value> = BTreeMap::new();
    let mut pending: BTreeMap<String, &Value> = BTreeMap::new();
    for line in &lines {
        let Some(id) = line["event_id"].as_str() else {
            continue;
        };
        if line["state"] == "pending" {
            pending.entry(id.to_string()).or_insert(line);
        }
        latest.insert(id.to_string(), line);
    }
    let mut sent = 0;
    for (id, last) in latest {
        if last["state"] != "pending" {
            continue;
        }
        let Some(row) = pending.get(&id) else {
            continue;
        };
        if sink.deliver(&id, &row["envelope"]).is_err() {
            continue;
        }
        let receipt = json!({"event_id": id, "state": "delivered", "delivered_at": now_rfc3339()});
        if keep_uncertainty(write_outbox_row(ctx, receipt))?.is_some() {
            sent += 1;
        }
    }
    Ok(sent)
}

/// The verbs whose run record is an execution. `assignment_delegate_admit`
/// only reserves a run, and a record that names no verb is not known to be one.
const EXECUTION_VERBS: [&str; 3] = ["item_execute", "case_advance", "delegate"];

/// Owe the event for one run record (an execution of the episode). The event's
/// `authority.decision_id` is the program-execution decision (README §10), or
/// `not_required` when the run needed none. Idempotent.
pub(super) fn enqueue_run(ctx: &AppendContext, run: &Value) -> Result<bool, CommitError> {
    run_event(ctx, &Snapshot::read(ctx), run)
}

fn run_event(ctx: &AppendContext, seen: &Snapshot, run: &Value) -> Result<bool, CommitError> {
    let Some(run_id) = run["run_id"].as_str() else {
        return Ok(false);
    };
    if !run["verb"]
        .as_str()
        .is_some_and(|v| EXECUTION_VERBS.contains(&v))
    {
        return Ok(false);
    }
    let source = json!({"system": SOURCE_LEDGER, "record_id": run_id});
    let id = event_id(ctx.case_id, run_id);
    let key = parse_key(run["episode_ref"].as_str().unwrap_or(""));
    let Some(ep) = key.and_then(|k| episode_of(&seen.records, &k)) else {
        return enqueue(ctx, seen, id, source, Err("freeze record not found".into()));
    };
    let decision_id = run["decision_id"].as_str().unwrap_or("not_required");
    let built = stored_actor(&run["actor"], &run["actor_role"]).and_then(|(principal, role)| {
        let src = Source {
            what: "run.started",
            principal,
            role,
            system: SOURCE_LEDGER,
            record_id: run_id,
            sequence: 0,
            recorded_at: run["started_at"].as_str().unwrap_or(""),
            decision_id,
            causation_id: None,
            outcome: "unknown",
            effect_refs: vec![],
            settlement_ref: None,
        };
        build(ctx, seen, &ep, &src)
    });
    enqueue(ctx, seen, id, source, built)
}

fn parse_key(episode_ref: &str) -> Option<Value> {
    let rest = episode_ref.strip_prefix("episode:")?;
    let (head, _) = rest.split_once("@sha256:")?;
    let p: Vec<&str> = head.split(':').collect();
    if p.len() != 3 {
        return None;
    }
    let n = p[2].parse::<u64>().ok()?;
    Some(json!({"case_id": p[0], "plan_item_id": p[1], "n": n}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid5_matches_the_published_vector() {
        // RFC 4122 Appendix / Python: uuid5(NAMESPACE_DNS, "python.org").
        assert_eq!(
            uuid5_dns("python.org"),
            "886313e1-3b8a-5372-9b90-0c9aee199e5d"
        );
    }

    #[test]
    fn declaration_keys_match_domainforge_concept_ids() {
        // Captured in .sea/interaction/fde-sop/validation/domainforge-output.txt.
        assert_eq!(
            declaration_key("godspeed-fde-sop.evidence::Settlement"),
            "concept:11fc582b-b054-5386-b245-5a358e3c9327"
        );
        assert_eq!(
            declaration_key("godspeed-fde-sop.outcome::Settlement"),
            "concept:01d8c175-5650-5bb9-811a-a44720e16a94"
        );
    }
}
