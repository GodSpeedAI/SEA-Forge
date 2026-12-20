//! SFWP request-correlation store (Task 3).
//!
//! Durable enough to answer `request.get_status` across a client reconnect:
//! one small JSON file per `request_id` under `<root>/requests/`, written
//! atomically (tmp + rename — the repo has no shared atomic-write helper, so
//! this is the minimal local one). A protected handler records `pending`
//! before doing the work and `completed`/`failed` (with the outcome value)
//! after, so a client that disconnects mid-request can reconnect and recover
//! the terminal outcome without re-issuing the command (retry != replay).

use schemars::JsonSchema;
use sea_forge_core::errors::ForgeError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Lifecycle status of a correlated request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RequestStatus {
    Pending,
    Completed,
    Failed,
}

/// The persisted correlation record for one `request_id`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RequestRecord {
    pub request_id: String,
    pub method: String,
    pub status: RequestStatus,
    pub submitted_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// The original response value once the request reached a terminal state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<serde_json::Value>,
    /// Hash of the request payload this id was first used for (SF-006).
    /// Additive and optional: records written before SF-006 have none, and a
    /// record without one is not dedupeable (see [`RequestCorrelationStore::check`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload_hash: Option<String>,
    /// The durable artifact this admitted request was bound to, written BEFORE
    /// the effect's first ledger write. For `case.commit` this is the minted
    /// case id; the startup settlement uses it to reconcile a crash that landed
    /// after the commit's durable append (whose honest outcome is "completed",
    /// not "interrupted"). Additive and optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locator: Option<String>,
}

/// What dispatch should do with a request that carries a `request_id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DedupeVerdict {
    /// Unknown id — execute.
    Proceed,
    /// The same id is already lawfully admitted but has no terminal outcome.
    /// Return its locator rather than running a concurrent duplicate.
    Pending,
    /// The same id and payload already reached a terminal state; return this
    /// stored response instead of running the work a second time.
    Replay(serde_json::Value),
    /// The id is already bound to a different payload. Refuse.
    Reused,
}

/// A deterministic hash of a request payload, stable across serializations.
///
/// Keys are sorted before writing, so this does not depend on serde_json's
/// `preserve_order` feature being off — a transitive dependency turning it on
/// would otherwise silently make every dedupe key unstable.
pub fn payload_hash(payload: &serde_json::Value) -> String {
    use sha2::{Digest, Sha256};
    let mut canonical = String::new();
    canonicalize(payload, &mut canonical);
    hex::encode(Sha256::digest(canonical.as_bytes()))
}

/// The actor-scoped key a request is admitted, recorded and looked up under:
/// `sha256(actor_id || 0x00 || request_id)`, lowercase hex (#117 D4). Two actors
/// that pick the same `request_id` get unrelated keys, so neither can observe,
/// replay or spend the other's request. The key is also a safe file name.
pub fn request_scope_key(actor_id: &str, request_id: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(actor_id.as_bytes());
    hasher.update([0u8]);
    hasher.update(request_id.as_bytes());
    hex::encode(hasher.finalize())
}

/// Whether `stem` has the shape of a [`request_scope_key`].
pub fn is_scope_key(stem: &str) -> bool {
    stem.len() == 64
        && stem
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// Write `value` in canonical (sorted-key) JSON form.
///
/// ponytail: recursion matches the payload's nesting depth, which serde_json
/// has already bounded at parse time; an explicit stack would only matter if
/// requests arrived pre-parsed from somewhere without that limit.
fn canonicalize(value: &serde_json::Value, out: &mut String) {
    match value {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&str> = map.keys().map(String::as_str).collect();
            keys.sort_unstable();
            out.push('{');
            for (index, key) in keys.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                // Through serde_json so quotes and escapes match the wire form.
                out.push_str(&serde_json::Value::String((*key).to_owned()).to_string());
                out.push(':');
                canonicalize(&map[*key], out);
            }
            out.push('}');
        }
        serde_json::Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                canonicalize(item, out);
            }
            out.push(']');
        }
        scalar => out.push_str(&scalar.to_string()),
    }
}

/// File-backed correlation store rooted at `<root>/requests/`.
#[derive(Clone)]
pub struct RequestCorrelationStore {
    dir: PathBuf,
}

impl RequestCorrelationStore {
    /// Open (creating the directory if needed) the store under `root`.
    pub fn open(root: &Path) -> Result<Self, ForgeError> {
        let dir = root.join("requests");
        std::fs::create_dir_all(&dir)
            .map_err(|error| ForgeError::io("create requests dir", error))?;
        Ok(Self { dir })
    }

    fn path_for(&self, request_id: &str) -> PathBuf {
        // Filesystem-safe: request ids are server/CLI generated tokens; guard
        // against separators just in case a client supplies its own.
        let safe: String = request_id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.dir.join(format!("{safe}.json"))
    }

    fn write_atomic(&self, record: &RequestRecord) -> Result<(), ForgeError> {
        let path = self.path_for(&record.request_id);
        let tmp = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(record)?;
        std::fs::write(&tmp, &bytes)
            .map_err(|error| ForgeError::io("write request correlation tmp", error))?;
        std::fs::rename(&tmp, &path)
            .map_err(|error| ForgeError::io("rename request correlation", error))?;
        Ok(())
    }

    /// Decide whether a request bearing `request_id` may execute (SF-006).
    ///
    /// Compares the payload hash only. The verb is *inside* the hashed payload,
    /// so a changed operation is already a changed payload — comparing `method`
    /// as well would only add a second, weaker copy of the same check that
    /// disagrees with it whenever a handler records a different spelling.
    pub fn check(&self, request_id: &str, payload_hash: &str) -> Result<DedupeVerdict, ForgeError> {
        let Some(record) = self.get(request_id)? else {
            return Ok(DedupeVerdict::Proceed);
        };
        let Some(stored) = record.payload_hash.as_deref() else {
            return Err(ForgeError::Internal(
                "request correlation payload binding unavailable".into(),
            ));
        };
        if stored != payload_hash {
            return Ok(DedupeVerdict::Reused);
        }
        match record.status {
            // A pending record proves a request crossed the durable boundary,
            // but not whether its process is still live. Retrying it as new
            // work would make a timed-out or restarted request execute twice;
            // preserve the safe answer instead and let request.get_status
            // expose the unresolved lifecycle.
            RequestStatus::Pending => Ok(DedupeVerdict::Pending),
            RequestStatus::Completed | RequestStatus::Failed => Ok(record
                .outcome
                .map_or(DedupeVerdict::Pending, DedupeVerdict::Replay)),
        }
    }

    /// Whether `request_id` already holds a terminal record with a response.
    ///
    /// Guards both writes below. The packet mandates that a `Pending` record
    /// lets a retry proceed, so two executions of one id are possible by
    /// design; what must not follow is the second one demoting the first back
    /// to `Pending` and blanking its stored response, which would make an
    /// outcome already reported to a client unreachable by its own id.
    ///
    /// No payload comparison is needed: a terminal record reached this far only
    /// because dispatch matched its hash, since a mismatch is refused upstream.
    pub(crate) fn is_settled(&self, request_id: &str) -> bool {
        self.get(request_id).ok().flatten().is_some_and(|record| {
            record.status != RequestStatus::Pending && record.outcome.is_some()
        })
    }

    /// Record that a request has started (`pending`). Overwrites any prior
    /// record for the id (a fresh episode), except a settled one for the same
    /// payload — see [`Self::is_settled`].
    ///
    /// `payload_hash` is `None` from handlers, which run downstream of the
    /// dispatch guard that already bound the id; the existing hash is carried
    /// forward so that second write cannot erase the dedupe key.
    pub fn record_pending(
        &self,
        request_id: &str,
        method: &str,
        payload_hash: Option<&str>,
    ) -> Result<(), ForgeError> {
        if self.is_settled(request_id) {
            return Ok(());
        }
        let record = RequestRecord {
            request_id: request_id.to_string(),
            method: method.to_string(),
            status: RequestStatus::Pending,
            submitted_at: sea_forge_core::timefmt::now_rfc3339(),
            completed_at: None,
            outcome: None,
            payload_hash: self.carry_hash(request_id, payload_hash)?,
            locator: self.carry_locator(request_id)?,
        };
        self.write_atomic(&record)
    }

    /// Bind a pending request to the durable artifact its effect will land in
    /// (`case.commit` → the minted case id). First write wins and a settled
    /// record is never touched: the locator is written inside the effect's
    /// mint step, before any ledger write, so the startup settlement can tell
    /// "crashed before the effect" from "crashed after the durable append".
    pub fn record_locator(&self, request_id: &str, locator: &str) -> Result<(), ForgeError> {
        if self.is_settled(request_id) {
            return Ok(());
        }
        let Some(mut record) = self.get(request_id)? else {
            // No pending record (caller without a request id): nothing to bind.
            return Ok(());
        };
        if record.status != RequestStatus::Pending {
            return Ok(());
        }
        if record.locator.is_some() {
            // First write wins: the mint is the only writer and runs once.
            return Ok(());
        }
        record.locator = Some(locator.to_string());
        self.write_atomic(&record)
    }

    /// The existing locator for a request, if its record carries one.
    fn carry_locator(&self, request_id: &str) -> Result<Option<String>, ForgeError> {
        Ok(self.get(request_id)?.and_then(|record| record.locator))
    }

    /// The hash to persist: the supplied one, else whatever the id already has.
    fn carry_hash(
        &self,
        request_id: &str,
        supplied: Option<&str>,
    ) -> Result<Option<String>, ForgeError> {
        if let Some(hash) = supplied {
            return Ok(Some(hash.to_owned()));
        }
        Ok(self.get(request_id)?.and_then(|record| record.payload_hash))
    }

    /// Record a terminal outcome. `failed` is chosen when the outcome value
    /// carries an `error` field, otherwise `completed`.
    ///
    /// First outcome wins. A later execution of the same id — which the
    /// `Pending => Proceed` rule permits — must not replace the response an
    /// earlier one already published, or a client holding that id would be
    /// told about a mutation it never saw and lose the one it did.
    pub fn record_outcome(
        &self,
        request_id: &str,
        method: &str,
        outcome: &serde_json::Value,
    ) -> Result<(), ForgeError> {
        if self.is_settled(request_id) {
            return Ok(());
        }
        let status = if outcome.get("error").is_some() {
            RequestStatus::Failed
        } else {
            RequestStatus::Completed
        };
        // Preserve the original submitted_at — and the payload hash, without
        // which the terminal record could not be recognised as a duplicate of
        // the request that produced it.
        let prior = self.get(request_id)?;
        let submitted_at = prior
            .as_ref()
            .map(|record| record.submitted_at.clone())
            .unwrap_or_else(sea_forge_core::timefmt::now_rfc3339);
        let (payload_hash, locator) = match &prior {
            Some(record) => (record.payload_hash.clone(), record.locator.clone()),
            None => (None, None),
        };
        let record = RequestRecord {
            request_id: request_id.to_string(),
            method: method.to_string(),
            status,
            submitted_at,
            completed_at: Some(sea_forge_core::timefmt::now_rfc3339()),
            outcome: Some(outcome.clone()),
            payload_hash,
            locator,
        };
        self.write_atomic(&record)
    }

    /// Settle requests that were durable-pending when a prior server process
    /// died. A restarted server has no live task that can safely resume them;
    /// reporting an explicit interrupted failure preserves discoverability and
    /// prevents a retry from duplicating an effect whose final state is unknown.
    ///
    /// Startup calls this before accepting sockets. Any unreadable record or
    /// failed terminal write aborts startup rather than reopening a cell that
    /// cannot truthfully account for its admitted work.
    pub fn settle_interrupted_requests(&self) -> Result<usize, ForgeError> {
        let mut settled = 0;
        for entry in std::fs::read_dir(&self.dir)
            .map_err(|error| ForgeError::io("read request correlations", error))?
        {
            let entry =
                entry.map_err(|error| ForgeError::io("read request correlation entry", error))?;
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
                continue;
            }
            let bytes = std::fs::read(&path)
                .map_err(|error| ForgeError::io("read request correlation", error))?;
            let record: RequestRecord = serde_json::from_slice(&bytes)?;
            if record.status != RequestStatus::Pending {
                continue;
            }
            // A located commit whose case ledger already carries its durable
            // first write landed BEFORE the crash: the honest outcome is the
            // committed one, not an interruption. Anything else (no locator,
            // locator's ledger absent or without its first event) stays
            // interrupted — the effect never became durable.
            if record.method == "case.commit" {
                if let Some(locator) = &record.locator {
                    if self.case_ledger_landed(locator)? {
                        let outcome = serde_json::json!({
                            "case_id": locator,
                            "recovered": true,
                        });
                        self.record_outcome(&record.request_id, &record.method, &outcome)?;
                        settled += 1;
                        continue;
                    }
                }
            }
            let outcome = serde_json::json!({
                "error": "server restarted before this admitted request settled",
                "error_class": "request_interrupted",
                "request_id": record.request_id,
                "recover_with": "request.get_status",
            });
            self.record_outcome(&record.request_id, &record.method, &outcome)?;
            settled += 1;
        }
        Ok(settled)
    }

    /// True when the located case's ledger exists and already carries its
    /// `case_created` first write. The case id comes from this store's own
    /// records, and the path segments are kernel-minted ids — but the id is
    /// still validated as an id segment before it joins a path.
    fn case_ledger_landed(&self, locator: &str) -> Result<bool, ForgeError> {
        if !sea_forge_core::path::valid_id_segment(locator, 128) {
            return Ok(false);
        }
        let Some(root) = self.dir.parent() else {
            return Ok(false);
        };
        let ledger = root.join("cases").join(locator).join("case-events.jsonl");
        match std::fs::read(&ledger) {
            Ok(bytes) => Ok(bytes.windows(b"\"kind\":".len()).any(|w| w == b"\"kind\":")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(ForgeError::io("read located case ledger", error)),
        }
    }

    /// File stems of every record in the store, for the one-shot migration.
    pub fn record_stems(&self) -> Result<Vec<String>, ForgeError> {
        let mut stems = Vec::new();
        for entry in std::fs::read_dir(&self.dir)
            .map_err(|error| ForgeError::io("read request correlations", error))?
        {
            let path = entry
                .map_err(|error| ForgeError::io("read request correlations", error))?
                .path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    stems.push(stem.to_owned());
                }
            }
        }
        Ok(stems)
    }

    /// Where a retired legacy record is archived: `<root>/migrated/request-correlation/`.
    fn retired_dir(&self) -> Option<PathBuf> {
        self.dir
            .parent()
            .map(|root| root.join("migrated").join("request-correlation"))
    }

    /// Retire a terminal correlation record that predates admission claims (migration only, #117 D4).
    /// Such a record names no actor, so it cannot be re-keyed to one; it is moved, byte for byte, into
    /// `<root>/migrated/request-correlation/` and its request id is refused for every actor from then on
    /// (see [`Self::is_retired_legacy`]), so the work it recorded can never run again. A pending record is
    /// never retired: `Ok(false)` leaves it in place for the caller to refuse. Safe to run again after a crash:
    /// an identical archived copy completes the move, a different one is refused.
    ///
    /// `stem` is the record's file stem as [`Self::record_stems`] lists it: the file-safe form of the request
    /// id, which differs from the stored id when the id held other characters (`horizon:apr-…`). A stem that is
    /// not itself file-safe is refused.
    pub fn retire_legacy(&self, stem: &str) -> Result<bool, ForgeError> {
        let file_safe = !stem.is_empty()
            && stem
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !file_safe {
            return Err(ForgeError::Internal(
                "legacy request correlation file name is not file-safe".into(),
            ));
        }
        let from = self.dir.join(format!("{stem}.json"));
        let bytes = match std::fs::read(&from) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(ForgeError::io("read legacy request correlation", error)),
        };
        let record: RequestRecord = serde_json::from_slice(&bytes)?;
        if self.path_for(&record.request_id) != from {
            return Err(ForgeError::Internal(
                "legacy request correlation is stored under another id's name".into(),
            ));
        }
        if record.status == RequestStatus::Pending {
            return Ok(false);
        }
        let dir = self
            .retired_dir()
            .ok_or_else(|| ForgeError::Internal("request correlation store has no root".into()))?;
        std::fs::create_dir_all(&dir)
            .map_err(|error| ForgeError::io("create legacy correlation archive", error))?;
        let to = dir.join(format!("{stem}.json"));
        match std::fs::read(&to) {
            Ok(existing) if existing == bytes => {}
            Ok(_) => {
                return Err(ForgeError::Internal(
                    "legacy request correlation archive holds a different record".into(),
                ))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let tmp = to.with_extension("json.tmp");
                std::fs::write(&tmp, &bytes)
                    .map_err(|error| ForgeError::io("write legacy correlation archive", error))?;
                std::fs::rename(&tmp, &to)
                    .map_err(|error| ForgeError::io("rename legacy correlation archive", error))?;
            }
            Err(error) => return Err(ForgeError::io("read legacy correlation archive", error)),
        }
        std::fs::remove_file(&from)
            .map_err(|error| ForgeError::io("remove retired request correlation", error))?;
        Ok(true)
    }

    /// Whether `request_id` belonged to a legacy record retired by [`Self::retire_legacy`]. Admission refuses
    /// such an id for every actor. The archive is matched by the same file-safe name the store uses, so two
    /// ids that differ only in unsafe characters are both refused: over-refusal, never a second run.
    pub fn is_retired_legacy(&self, request_id: &str) -> Result<bool, ForgeError> {
        let Some(dir) = self.retired_dir() else {
            return Ok(false);
        };
        let Some(name) = self.path_for(request_id).file_name().map(ToOwned::to_owned) else {
            return Ok(false);
        };
        // Every archived name was the name of a real file, so a name longer than any file name can be was
        // never retired. Answer that directly: probing it would fail with ENAMETOOLONG and refuse a fresh,
        // admissible long id as unverifiable.
        if name.len() > 255 {
            return Ok(false);
        }
        match std::fs::symlink_metadata(dir.join(name)) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(ForgeError::io("read legacy correlation archive", error)),
        }
    }

    /// Move the record stored under `old_key` to `new_key` (migration only). `Ok(false)` when there is no
    /// record under `old_key`. A record already at `new_key` is refused unless it is byte-identical in content
    /// to the one being moved, which makes a crashed migration safe to run again.
    pub fn rekey(&self, old_key: &str, new_key: &str) -> Result<bool, ForgeError> {
        let Some(mut record) = self.get(old_key)? else {
            return Ok(false);
        };
        record.request_id = new_key.to_owned();
        if let Some(existing) = self.get(new_key)? {
            if serde_json::to_value(&existing)? != serde_json::to_value(&record)? {
                return Err(ForgeError::Internal(
                    "request correlation re-key would overwrite a different record".into(),
                ));
            }
        } else {
            self.write_atomic(&record)?;
        }
        std::fs::remove_file(self.path_for(old_key))
            .map_err(|error| ForgeError::io("remove re-keyed request correlation", error))?;
        Ok(true)
    }

    /// Look up a correlation record; `Ok(None)` if the id is unknown.
    pub fn get(&self, request_id: &str) -> Result<Option<RequestRecord>, ForgeError> {
        let path = self.path_for(request_id);
        match std::fs::read(&path) {
            Ok(bytes) => {
                let record: RequestRecord = serde_json::from_slice(&bytes)?;
                if record.request_id != request_id {
                    return Err(ForgeError::Internal(
                        "request correlation identity mismatch".into(),
                    ));
                }
                Ok(Some(record))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(ForgeError::io("read request correlation", error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn store() -> (tempfile::TempDir, RequestCorrelationStore) {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        (root, store)
    }

    #[test]
    fn colliding_request_ids_cannot_read_another_request_record() {
        let (_root, store) = store();
        store
            .record_pending("owner:a", "authority.settle", Some("hash"))
            .unwrap();
        assert!(store.get("owner/a").is_err());
    }

    #[test]
    fn legacy_hashless_request_cannot_execute_again() {
        let (_root, store) = store();
        store.record_pending("legacy-red", "submit", None).unwrap();
        assert!(store.check("legacy-red", "new-hash").is_err());
    }

    #[test]
    fn payload_hash_is_stable_under_key_reordering() {
        // The two maps below are built by inserting the same keys in opposite
        // orders. `serde_json::Map` is a `BTreeMap` today and normalizes that
        // on its own; the sort in `canonicalize` is what keeps the answer the
        // same if a transitive dependency ever turns `preserve_order` on, and
        // this assertion is what would catch it if the sort went away.
        let mut forward = serde_json::Map::new();
        forward.insert("verb".into(), json!("submit"));
        forward.insert("entity".into(), json!("operator_local"));
        forward.insert("plan".into(), json!({"steps": 2, "id": "plan_a"}));

        let mut reverse = serde_json::Map::new();
        reverse.insert("plan".into(), json!({"id": "plan_a", "steps": 2}));
        reverse.insert("entity".into(), json!("operator_local"));
        reverse.insert("verb".into(), json!("submit"));

        let forward = serde_json::Value::Object(forward);
        let reverse = serde_json::Value::Object(reverse);
        assert_eq!(payload_hash(&forward), payload_hash(&reverse));

        // And it hashes the content, not just the key set — otherwise the
        // assertion above would hold for a constant.
        let changed = json!({
            "verb": "submit",
            "entity": "operator_local",
            "plan": {"id": "plan_b", "steps": 2},
        });
        assert_ne!(payload_hash(&forward), payload_hash(&changed));
    }

    #[test]
    fn a_record_written_before_sf_006_is_not_reexecuted() {
        // Written as raw JSON with no `payload_hash` key at all, because that
        // is the shape already sitting under `<root>/requests` in every cell
        // that ran an earlier build: the point is that such a file still parses
        // but its id cannot be safely used again.
        let (root, store) = store();
        std::fs::write(
            root.path().join("requests").join("legacy-1.json"),
            r#"{"request_id":"legacy-1","method":"submit","status":"completed",
                "submitted_at":"2026-01-01T00:00:00Z",
                "completed_at":"2026-01-01T00:00:01Z",
                "outcome":{"state":"completed"}}"#,
        )
        .unwrap();

        let record = store
            .get("legacy-1")
            .unwrap()
            .expect("legacy record parses");
        assert_eq!(record.payload_hash, None);
        assert!(store.check("legacy-1", "any-hash-at-all").is_err());
    }

    #[test]
    fn restart_settles_a_pending_record_as_interrupted_without_reexecuting_it() {
        let (_root, store) = store();
        let payload = json!({"verb": "submit", "plan": "plan.json"});
        let hash = payload_hash(&payload);
        store
            .record_pending("req-interrupted", "case.submit", Some(&hash))
            .unwrap();

        assert_eq!(store.settle_interrupted_requests().unwrap(), 1);
        let record = store.get("req-interrupted").unwrap().unwrap();
        assert_eq!(record.status, RequestStatus::Failed);
        assert_eq!(
            record
                .outcome
                .as_ref()
                .and_then(|outcome| outcome["error_class"].as_str()),
            Some("request_interrupted")
        );
        assert_eq!(
            store.check("req-interrupted", &hash).unwrap(),
            DedupeVerdict::Replay(record.outcome.unwrap())
        );
    }

    #[test]
    fn restart_reconciles_a_located_commit_whose_ledger_landed() {
        let (root, store) = store();
        let payload = json!({"verb": "case_commit", "template_ref": "e2e@1"});
        let hash = payload_hash(&payload);
        store
            .record_pending("req-located", "case.commit", Some(&hash))
            .unwrap();
        store
            .record_locator("req-located", "case_20260926T000000Z_test1")
            .unwrap();

        // The crash landed AFTER the durable append: the case ledger exists and
        // carries its first event. The honest outcome is the committed one.
        let case_dir = root
            .path()
            .join("cases")
            .join("case_20260926T000000Z_test1");
        std::fs::create_dir_all(&case_dir).unwrap();
        std::fs::write(
            case_dir.join("case-events.jsonl"),
            r#"{"kind":"case_created","payload":{"case_id":"case_20260926T000000Z_test1"}}\n"#,
        )
        .unwrap();

        assert_eq!(store.settle_interrupted_requests().unwrap(), 1);
        let record = store.get("req-located").unwrap().unwrap();
        assert_eq!(record.status, RequestStatus::Completed);
        assert_eq!(
            record
                .outcome
                .as_ref()
                .and_then(|outcome| outcome["case_id"].as_str()),
            Some("case_20260926T000000Z_test1")
        );
        // Same-id retry replays the committed outcome instead of re-executing.
        assert!(matches!(
            store.check("req-located", &hash).unwrap(),
            DedupeVerdict::Replay(_),
        ));
    }

    #[test]
    fn restart_still_interrupts_a_located_commit_whose_ledger_never_landed() {
        let (_root, store) = store();
        store
            .record_pending(
                "req-unlanded",
                "case.commit",
                Some(&payload_hash(&json!({}))),
            )
            .unwrap();
        store
            .record_locator("req-unlanded", "case_20260926T000000Z_test2")
            .unwrap();
        // No case dir at all: the crash landed before any durable effect.

        assert_eq!(store.settle_interrupted_requests().unwrap(), 1);
        let record = store.get("req-unlanded").unwrap().unwrap();
        assert_eq!(record.status, RequestStatus::Failed);
        assert_eq!(
            record
                .outcome
                .as_ref()
                .and_then(|outcome| outcome["error_class"].as_str()),
            Some("request_interrupted")
        );
    }

    #[test]
    fn the_locator_is_never_rewritten_and_survives_the_restart_settlement() {
        let (root, store) = store();
        store
            .record_pending(
                "req-locator",
                "case.commit",
                Some(&payload_hash(&json!({}))),
            )
            .unwrap();
        store.record_locator("req-locator", "case_first").unwrap();
        store.record_locator("req-locator", "case_second").unwrap();
        let record = store.get("req-locator").unwrap().unwrap();
        assert_eq!(record.locator.as_deref(), Some("case_first"));

        // A ledger that landed keeps the locator through the terminal write.
        let case_dir = root.path().join("cases").join("case_first");
        std::fs::create_dir_all(&case_dir).unwrap();
        std::fs::write(
            case_dir.join("case-events.jsonl"),
            "{\"kind\":\"case_created\"}\n",
        )
        .unwrap();
        store.settle_interrupted_requests().unwrap();
        let record = store.get("req-locator").unwrap().unwrap();
        assert_eq!(record.locator.as_deref(), Some("case_first"));
    }

    #[test]
    fn restart_settlement_prevents_a_hashless_pending_record_from_reexecuting() {
        let (_root, store) = store();
        store
            .record_pending("req-legacy-pending", "case.submit", None)
            .unwrap();

        assert_eq!(store.settle_interrupted_requests().unwrap(), 1);
        assert!(store
            .check("req-legacy-pending", "new-payload-hash")
            .is_err());
    }

    #[test]
    fn a_pending_record_refuses_concurrent_retry_without_erasing_its_locator() {
        let (_root, store) = store();
        let payload = json!({"verb": "submit", "plan": "plan.json"});
        let hash = payload_hash(&payload);
        store
            .record_pending("req-pending", "case.submit", Some(&hash))
            .unwrap();

        assert_eq!(
            store.check("req-pending", &hash).unwrap(),
            DedupeVerdict::Pending,
            "a retry while the admitted request is pending must not execute again",
        );
        let record = store.get("req-pending").unwrap().unwrap();
        assert_eq!(record.status, RequestStatus::Pending);
        assert_eq!(record.payload_hash.as_deref(), Some(hash.as_str()));
    }

    #[test]
    fn a_terminal_record_replays_its_own_payload_and_refuses_a_different_one() {
        let (_root, store) = store();
        let payload = json!({"verb": "submit", "plan": "plan.json", "entity": "operator_local"});
        let hash = payload_hash(&payload);

        store
            .record_pending("req-1", "submit", Some(&hash))
            .unwrap();
        assert_eq!(
            store.check("req-1", &hash).unwrap(),
            DedupeVerdict::Pending,
            "a request still in flight must not execute a concurrent duplicate",
        );

        let outcome = json!({"state": "completed", "case_id": "case_1"});
        store.record_outcome("req-1", "submit", &outcome).unwrap();
        assert_eq!(
            store.check("req-1", &hash).unwrap(),
            DedupeVerdict::Replay(outcome),
        );

        let edited = json!({"verb": "submit", "plan": "other.json", "entity": "operator_local"});
        assert_eq!(
            store.check("req-1", &payload_hash(&edited)).unwrap(),
            DedupeVerdict::Reused,
        );
    }

    #[test]
    fn a_pending_request_still_dedupes_after_the_store_is_reopened() {
        // What a restart looks like from here: the process is gone and with it
        // any in-memory verdict, but `<root>/requests` is still on disk. A
        // retry arriving afterwards must still be measured against the hash the
        // first attempt bound the id to — including through the terminal write,
        // which is the only writer that could drop it.
        let root = tempfile::tempdir().unwrap();
        let payload = json!({"verb": "case_commit", "template_ref": "sequential_agents@0.1.0"});
        let hash = payload_hash(&payload);

        let before = RequestCorrelationStore::open(root.path()).unwrap();
        before
            .record_pending("req-restart", "case_commit", Some(&hash))
            .unwrap();
        drop(before);

        let after = RequestCorrelationStore::open(root.path()).unwrap();
        let pending = after
            .get("req-restart")
            .unwrap()
            .expect("the pending record survives the restart");
        assert_eq!(pending.status, RequestStatus::Pending);
        assert_eq!(pending.payload_hash.as_deref(), Some(hash.as_str()));

        let outcome = json!({"state": "completed", "case_id": "case_restart"});
        after
            .record_outcome("req-restart", "case.commit", &outcome)
            .unwrap();
        assert_eq!(
            after.check("req-restart", &hash).unwrap(),
            DedupeVerdict::Replay(outcome),
            "the terminal write must carry the hash forward or the id stops deduping",
        );
    }

    #[test]
    fn a_second_pending_write_cannot_reopen_a_settled_record() {
        // `Pending => Proceed` is mandated, so two executions of one id are
        // possible by design. This is what must not follow from that: the
        // second one arrives, calls `record_pending`, and puts the id back to
        // `Pending` with no outcome — after which `check` says `Proceed` and
        // the mutation the client was already told about runs a second time.
        let (_root, store) = store();
        let payload = json!({"verb": "case_commit", "template_ref": "demo@0.1.0"});
        let hash = payload_hash(&payload);
        store
            .record_pending("req-settled", "case_commit", Some(&hash))
            .unwrap();
        let outcome = json!({"state": "completed", "case_id": "case_first"});
        store
            .record_outcome("req-settled", "case_commit", &outcome)
            .unwrap();

        store
            .record_pending("req-settled", "case_commit", Some(&hash))
            .unwrap();

        let record = store
            .get("req-settled")
            .unwrap()
            .expect("the record survives the second pending write");
        assert_eq!(record.status, RequestStatus::Completed);
        assert_eq!(record.outcome, Some(outcome.clone()));
        assert_eq!(
            store.check("req-settled", &hash).unwrap(),
            DedupeVerdict::Replay(outcome),
            "a reopened record stops replaying, which is how one id becomes two cases",
        );
    }

    #[test]
    fn a_later_outcome_cannot_replace_the_one_already_published() {
        // Same second execution, one step further along: it finishes and
        // reports its own result. Overwriting here would leave the id pointing
        // at a case the client never saw and no longer pointing at the one it
        // did, so recovery by that id would hand back the wrong mutation.
        let (_root, store) = store();
        let payload = json!({"verb": "case_commit", "template_ref": "demo@0.1.0"});
        let hash = payload_hash(&payload);
        store
            .record_pending("req-twice", "case_commit", Some(&hash))
            .unwrap();
        let first = json!({"state": "completed", "case_id": "case_first"});
        store
            .record_outcome("req-twice", "case_commit", &first)
            .unwrap();

        let second = json!({"state": "completed", "case_id": "case_second"});
        store
            .record_outcome("req-twice", "case_commit", &second)
            .unwrap();

        let record = store.get("req-twice").unwrap().expect("record exists");
        assert_eq!(record.outcome, Some(first.clone()));
        assert_eq!(
            store.check("req-twice", &hash).unwrap(),
            DedupeVerdict::Replay(first),
        );
    }

    /// The dispatch guard in `lib.rs` refuses a request with
    /// `idempotency_unverifiable` when this write fails, on the grounds that
    /// an unrecorded id cannot be recognised as a duplicate next time. That
    /// branch is only reachable if the failure is reported at all, which is
    /// what this covers: a `write_atomic` that ever swallowed its error would
    /// leave the guard permanently unreachable and every test above still
    /// green. Unix-only because a read-only *directory* is what withholds
    /// create permission; the Windows readonly bit does not.
    #[cfg(unix)]
    #[test]
    fn an_unwritable_store_reports_the_failure_rather_than_swallowing_it() {
        use std::os::unix::fs::PermissionsExt;

        let (root, store) = store();
        let dir = root.path().join("requests");
        let original = std::fs::metadata(&dir).unwrap().permissions();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();

        // Running as root ignores the mode bits entirely, and CI may. Probe
        // before asserting so that case skips rather than passing on a store
        // that was never actually unwritable.
        let probe = dir.join("probe.tmp");
        let enforced = std::fs::write(&probe, b"x").is_err();
        let result = if enforced {
            Some(store.record_pending("req-readonly", "case_commit", Some("hash")))
        } else {
            None
        };

        // Before any assertion: a 0o555 directory would otherwise defeat the
        // tempdir's own cleanup and leak it for the rest of the machine's life.
        std::fs::set_permissions(&dir, original).unwrap();
        let _ = std::fs::remove_file(&probe);

        match result {
            Some(result) => assert!(result.is_err()),
            None => eprintln!("skipped: the directory mode is not enforced for this user"),
        }
    }
}
