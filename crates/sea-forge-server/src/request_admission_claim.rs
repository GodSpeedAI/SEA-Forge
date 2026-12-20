//! Source-owned, durable request admission claims.
//!
//! The ledger claim precedes the correlation projection. A crash between the
//! two writes leaves an orphan, which callers must treat as ambiguous.
use sea_forge_core::errors::ForgeError;
use sea_forge_ledger::REQUEST_ADMISSION_STREAM_PREFIX;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AdmissionOwner {
    actor_id: String,
    principal: String,
    gateway_actor_id: Option<String>,
}

impl AdmissionOwner {
    pub(crate) fn from_actor(actor: &crate::identity::ResolvedActor) -> Self {
        Self {
            actor_id: actor.actor_id().to_owned(),
            principal: actor.principal_label(),
            gateway_actor_id: actor.delegation().map(|d| d.gateway_actor_id().to_owned()),
        }
    }

    pub(crate) fn actor_id(&self) -> &str {
        &self.actor_id
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AdmissionClaim {
    pub request_id: String,
    pub payload_hash: String,
    pub owner: AdmissionOwner,
    /// The `operation_id` the request named, when it named one (#117 D6): what lets status find a settlement
    /// the server committed for this request but crashed before recording.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    /// The cell's authority profile when the request was admitted. A receipt rebuilt after a crash must
    /// carry the profile the settlement committed under, so recovery is withheld when the cell now runs a
    /// different one (or the claim predates this field).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authority_profile: Option<String>,
}

/// The `operation_id` string a raw request line names, if any.
pub(crate) fn operation_id_of(raw_line: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(raw_line)
        .ok()?
        .get("operation_id")?
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 256 && !s.chars().any(char::is_control))
        .map(str::to_owned)
}

/// The admission ledger of one `(actor, request)` pair (#117 D4). Two actors may use the same request id
/// independently: the ledger is named by `sha256(actor_id || 0x00 || request_id)`.
pub(crate) fn ledger_id(actor_id: &str, request_id: &str) -> String {
    format!(
        "{REQUEST_ADMISSION_STREAM_PREFIX}actor-{}",
        crate::sfwp::correlation::request_scope_key(actor_id, request_id)
    )
}

/// The `(actor, request)` key an admission ledger is named by; none for any other ledger.
pub(crate) fn scope_key_of(ledger_id: &str) -> Option<&str> {
    ledger_id
        .strip_prefix(REQUEST_ADMISSION_STREAM_PREFIX)?
        .strip_prefix("actor-")
        .filter(|key| crate::sfwp::correlation::is_scope_key(key))
}

/// The pre-#117 ledger name, keyed by request id alone. Only the migration reads it.
fn legacy_ledger_id(request_id: &str) -> String {
    format!(
        "{REQUEST_ADMISSION_STREAM_PREFIX}{}",
        hex::encode(Sha256::digest(request_id.as_bytes()))
    )
}

/// Read one admission ledger. No directory means no claim. An existing but incomplete or invalid ledger is
/// ambiguous, never evidence that a request can execute again.
fn read_claim(root: &Path, id: String) -> Result<Option<AdmissionClaim>, ForgeError> {
    let dir = root.join("ledgers").join(&id);
    match std::fs::symlink_metadata(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(ForgeError::io("inspect request admission", e)),
        Ok(meta) if !meta.file_type().is_dir() => {
            return Err(ForgeError::Internal(
                "invalid request admission ledger".into(),
            ))
        }
        Ok(_) => {}
    }
    // The same locked, chain-verified, symlink-refusing single read a receipt uses.
    let ledger = sea_forge_ledger::LedgerStream::open(root, id, "sea-forge-server")?;
    let entries = ledger.verified_snapshot_locked()?;
    if entries.len() != 1 || entries[0].record_kind != "request_admitted" {
        return Err(ForgeError::Internal(
            "ambiguous request admission ledger".into(),
        ));
    }
    let claim: AdmissionClaim = serde_json::from_value(entries[0].payload.clone())?;
    if claim.payload_hash.is_empty()
        || claim.request_id.is_empty()
        || claim.owner.actor_id.is_empty()
    {
        return Err(ForgeError::Internal(
            "invalid request admission claim".into(),
        ));
    }
    Ok(Some(claim))
}

/// The claim `actor_id` holds on `request_id`, if any.
pub(crate) fn lookup(
    root: &Path,
    actor_id: &str,
    request_id: &str,
) -> Result<Option<AdmissionClaim>, ForgeError> {
    let Some(claim) = read_claim(root, ledger_id(actor_id, request_id))? else {
        return Ok(None);
    };
    if claim.request_id != request_id || claim.owner.actor_id != actor_id {
        return Err(ForgeError::Internal(
            "invalid request admission claim".into(),
        ));
    }
    Ok(Some(claim))
}

/// One-shot startup migration (#117 D4, no dual read): re-key every pre-actor-scoping admission ledger and its
/// correlation record from the actor the claim recorded. The legacy ledger is moved to
/// `<root>/migrated/request-admission/` as evidence, never deleted. A terminal correlation record that predates
/// admission claims (no claim, not scope-key shaped) is retired instead: archived to
/// `<root>/migrated/request-correlation/` and its id refused for every actor, so it never runs again. Fails
/// closed, so the server does not start, on a legacy claim that cannot be read or names no actor, and on a
/// pending correlation record that no claim accounts for: the next request with that id would otherwise run
/// again. Returns the number of ledgers re-keyed plus records retired.
pub(crate) fn migrate(
    root: &Path,
    store: &crate::sfwp::correlation::RequestCorrelationStore,
) -> Result<usize, ForgeError> {
    use crate::sfwp::correlation::{is_scope_key, request_scope_key};
    let ledgers = root.join("ledgers");
    let mut legacy = Vec::new();
    let mut claims = std::collections::HashSet::new();
    match std::fs::read_dir(&ledgers) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry.map_err(|e| ForgeError::io("read ledgers", e))?;
                let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if let Some(key) = scope_key_of(&name) {
                    claims.insert(key.to_owned());
                } else if let Some(rest) = name.strip_prefix(REQUEST_ADMISSION_STREAM_PREFIX) {
                    if is_scope_key(rest) {
                        legacy.push(name);
                    }
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(ForgeError::io("read ledgers", e)),
    }
    legacy.sort();
    let unattributable = |name: &str| {
        ForgeError::Internal(format!(
            "request admission migration: `{name}` cannot be attributed to an actor; \
             the server refuses to start until it is resolved"
        ))
    };
    for name in &legacy {
        let claim = read_claim(root, name.clone())
            .map_err(|_| unattributable(name))?
            .ok_or_else(|| unattributable(name))?;
        if legacy_ledger_id(&claim.request_id) != *name {
            return Err(unattributable(name));
        }
        let actor_id = claim.owner.actor_id.clone();
        match lookup(root, &actor_id, &claim.request_id)? {
            None => record(root, &claim)?,
            Some(existing) if existing == claim => {}
            Some(_) => return Err(unattributable(name)),
        }
        let key = request_scope_key(&actor_id, &claim.request_id);
        store.rekey(&claim.request_id, &key)?;
        claims.insert(key);
        let archive = root.join("migrated").join("request-admission");
        std::fs::create_dir_all(&archive)
            .map_err(|e| ForgeError::io("create migration archive", e))?;
        std::fs::rename(ledgers.join(name), archive.join(name))
            .map_err(|e| ForgeError::io("archive legacy request admission ledger", e))?;
    }
    let mut retired = 0;
    for stem in store.record_stems()? {
        // A retained record is attributable only through its own claim: a legacy request id can itself
        // look like a scope key (64 hex digits), so the filename shape proves nothing. That the claim is there
        // is enough: `lookup` checks it, and refuses the request when it is damaged.
        if claims.contains(&stem) {
            continue;
        }
        // A record written before admission claims existed names no actor. When it is terminal, its work is
        // over: retire it (archived, and its id refused for every actor) so it can never run again. A
        // scope-key-shaped stem is ambiguous (a legacy client id of 64 hex digits, or a post-migration record
        // whose claim is missing); admission refuses an archived name whether it matches the raw id or the
        // actor-scoped key, so both readings stay refused. A pending record is not retired, because its work
        // may still be in flight: it keeps the server from starting.
        if !store
            .retire_legacy(&stem)
            .map_err(|_| unattributable(&format!("requests/{stem}.json")))?
        {
            return Err(unattributable(&format!("requests/{stem}.json")));
        }
        retired += 1;
    }
    if retired > 0 {
        tracing::warn!(
            retired,
            "request admission migration: retired terminal correlation records that predate admission claims; \
             their request ids are refused for every actor (archive: migrated/request-correlation/)"
        );
    }
    Ok(legacy.len() + retired)
}

/// What a non-owner holding the audit grant may learn about a request (#117 D3): that it exists, who admitted
/// it, what it was bound to and how it ended. Never the stored outcome body, packets, criteria or evidence:
/// every value below is either a server-assigned label, a hash, or a ledger reference validated as a short
/// printable token.
pub(crate) fn audit_disclosure(
    request_id: &str,
    claim: &AdmissionClaim,
    record: &crate::sfwp::correlation::RequestRecord,
) -> serde_json::Value {
    use crate::sfwp::correlation::RequestStatus;
    use serde_json::Value;
    let token = |value: Option<&Value>| {
        value
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty() && s.len() <= 256 && !s.chars().any(char::is_control))
            .map(str::to_owned)
    };
    fn code(value: Option<&Value>) -> Option<&str> {
        value.and_then(Value::as_str).filter(|s| {
            !s.is_empty()
                && s.len() <= 64
                && s.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        })
    }
    let outcome = record.outcome.as_ref();
    let disposition = match (&record.status, outcome) {
        (RequestStatus::Pending, _) | (_, None) => "pending".to_owned(),
        (_, Some(outcome)) => match (outcome.get("error"), outcome.get("error_class")) {
            (None, None) => "completed".to_owned(),
            (_, class) => code(class).unwrap_or("failed").to_owned(),
        },
    };
    // A ledger reference sits at the top of an outcome, or inside a receipt projection.
    let reference = |key: &str| {
        outcome.and_then(|o| {
            token(o.get(key)).or_else(|| token(o.get("receipt").and_then(|r| r.get(key))))
        })
    };
    serde_json::json!({
        "request_id": request_id,
        "verb": record.method,
        "actor_id": claim.owner.actor_id(),
        "payload_hash": claim.payload_hash,
        "disposition": disposition,
        "final": !matches!(record.status, RequestStatus::Pending),
        "committed_at": record.completed_at.as_ref().unwrap_or(&record.submitted_at),
        "ledger_id": reference("ledger_id"),
        "ledger_entry": reference("ledger_entry"),
        "integrity": {
            "admission_ledger_id": ledger_id(claim.owner.actor_id(), &claim.request_id),
        },
    })
}

/// Called only under the correlation admission lock after confirming there is
/// neither a correlation record nor an existing claim.
pub(crate) fn record(root: &Path, claim: &AdmissionClaim) -> Result<(), ForgeError> {
    let ledger = sea_forge_ledger::LedgerStream::open(
        root,
        ledger_id(claim.owner.actor_id(), &claim.request_id),
        "sea-forge-server",
    )?;
    ledger.commit_typed(
        "request_admitted",
        vec![claim.request_id.clone()],
        claim,
        vec![],
    )?;
    Ok(())
}

/// (cell root, actor, request) triples already recorded as denied by this
/// process. The ledger remains the source of truth; this only stops repeated
/// identical polls from appending without bound. Cleared at the cap, and empty
/// after a restart (one more record then is acceptable).
fn denied_audit_polls(
) -> &'static std::sync::Mutex<std::collections::HashSet<(String, String, String)>> {
    static SET: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashSet<(String, String, String)>>,
    > = std::sync::OnceLock::new();
    SET.get_or_init(Default::default)
}

const DENIED_AUDIT_POLL_CAP: usize = 4096;

/// The policy resource an audit grant must name.
pub(crate) fn audit_resource(owner_actor_id: &str, request_id: &str) -> String {
    format!("{owner_actor_id}:{request_id}")
}

/// Blocking: loads policy and may append to the audit ledger. Call from a
/// blocking thread.
pub(crate) fn authorize_audit(
    config: &crate::ServerConfig,
    actor: &crate::identity::ResolvedActor,
    owner_actor_id: &str,
    request_id: &str,
) -> Result<bool, ForgeError> {
    use sea_forge_authority::{AuthorityEvaluation, AuthorityPolicyBundle, PolicyAuthorityEngine};
    use sea_forge_core::types::{Actor, AuthorityAction, Verdict};

    let policy =
        crate::agent_probe::resolve_policy_path(&config.root, &config.cep_authority.policy)?;
    let bundle = AuthorityPolicyBundle::load(&policy)?;
    let engine = PolicyAuthorityEngine::new(bundle.clone())?;
    let actor = Actor {
        actor_id: actor.actor_id().into(),
        role: actor.role().clone(),
    };
    // `:` separates the owner from the request id in the grant resource; an owner id containing one is
    // ambiguous and never audited.
    if owner_actor_id.contains(':') {
        return Ok(false);
    }
    // #117 D4: the grant names the admitting actor AND the request: `<owner actor id>:<request id>`.
    // A grant for one actor's request id says nothing about another actor's request with the same id.
    let resource = audit_resource(owner_actor_id, request_id);
    let action = AuthorityAction::Reserved {
        resource_type: "request_status_audit".into(),
        resource_id: resource.clone(),
        parameters: serde_json::json!({"owner_actor_id": owner_actor_id, "request_id": request_id}),
    };
    let run_id = "request-status-audit";
    let item_id = "request_status_audit";
    let decision = engine.evaluate(AuthorityEvaluation {
        actor: &actor,
        binding: bundle.resolve_identity(&actor.actor_id, actor.role.clone()),
        run_id,
        case_id: "request-status-audit",
        plan_item_id: item_id,
        sequence: 1,
        action: &action,
        workspace_root: &config.root,
        evidence_refs: vec![],
        artifacts_root: None,
        timeout_secs: None,
        env_keys: Default::default(),
        opa_candidate: None,
        environment: None,
    })?;
    let poll_key = (
        config.root.to_string_lossy().into_owned(),
        actor.actor_id.clone(),
        resource.clone(),
    );
    if decision.verdict != Verdict::Allow
        && denied_audit_polls()
            .lock()
            .is_ok_and(|seen| seen.contains(&poll_key))
    {
        return Ok(false);
    }
    let ledger = sea_forge_ledger::LedgerStream::open(
        &config.root,
        "request-status-audit",
        "sea-forge-server",
    )?;
    let committed = ledger.commit_typed("authority_decision", vec![resource], &decision, vec![])?;
    if decision.verdict != Verdict::Allow {
        if let Ok(mut seen) = denied_audit_polls().lock() {
            if seen.len() >= DENIED_AUDIT_POLL_CAP {
                seen.clear();
            }
            seen.insert(poll_key);
        }
        return Ok(false);
    }
    engine
        .grant(&decision, &committed, &action, None)?
        .authorize(&action, run_id, item_id, &config.root)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sfwp::correlation::{request_scope_key, RequestCorrelationStore};

    fn claim_for(actor: &str, request_id: &str, payload_hash: &str) -> AdmissionClaim {
        AdmissionClaim {
            request_id: request_id.into(),
            payload_hash: payload_hash.into(),
            owner: AdmissionOwner {
                actor_id: actor.into(),
                principal: "uid 1".into(),
                gateway_actor_id: None,
            },
            operation_id: None,
            authority_profile: None,
        }
    }

    fn claim() -> AdmissionClaim {
        claim_for("alice", "req-one", "payload-hash")
    }

    /// Write a claim the way the pre-#117 server did: one ledger named by the request id alone.
    fn record_legacy(root: &Path, claim: &AdmissionClaim) {
        let ledger = sea_forge_ledger::LedgerStream::open(
            root,
            legacy_ledger_id(&claim.request_id),
            "sea-forge-server",
        )
        .unwrap();
        ledger
            .commit_typed(
                "request_admitted",
                vec![claim.request_id.clone()],
                claim,
                vec![],
            )
            .unwrap();
    }

    #[test]
    fn claim_is_durable_and_exactly_bound() {
        let root = tempfile::tempdir().unwrap();
        let claim = claim();
        assert_eq!(
            lookup(root.path(), "alice", &claim.request_id).unwrap(),
            None
        );
        record(root.path(), &claim).unwrap();
        assert_eq!(
            lookup(root.path(), "alice", &claim.request_id).unwrap(),
            Some(claim)
        );
    }

    #[test]
    fn a_claim_records_the_operation_its_request_named() {
        assert_eq!(
            operation_id_of(
                r#"{"verb":"authority_settle_receipt","operation_id":"op-1","request_id":"r"}"#
            ),
            Some("op-1".into())
        );
        assert_eq!(operation_id_of(r#"{"verb":"submit"}"#), None);
        assert_eq!(operation_id_of(r#"{"operation_id":7}"#), None);
        let root = tempfile::tempdir().unwrap();
        let mut claim = claim();
        claim.operation_id = Some("op-1".into());
        record(root.path(), &claim).unwrap();
        assert_eq!(
            lookup(root.path(), "alice", "req-one")
                .unwrap()
                .unwrap()
                .operation_id,
            Some("op-1".into())
        );
    }

    #[test]
    fn two_actors_use_the_same_request_id_independently() {
        let root = tempfile::tempdir().unwrap();
        let alice = claim_for("alice", "shared-id", "alice-payload");
        let bob = claim_for("bob", "shared-id", "bob-payload");
        record(root.path(), &alice).unwrap();
        assert_eq!(lookup(root.path(), "bob", "shared-id").unwrap(), None);
        record(root.path(), &bob).unwrap();
        assert_eq!(
            lookup(root.path(), "alice", "shared-id").unwrap(),
            Some(alice)
        );
        assert_eq!(lookup(root.path(), "bob", "shared-id").unwrap(), Some(bob));
        assert_ne!(
            ledger_id("alice", "shared-id"),
            ledger_id("bob", "shared-id")
        );
    }

    #[test]
    fn the_scope_key_separates_actor_from_request_id() {
        // The 0x00 separator keeps ("ab", "c") and ("a", "bc") apart.
        assert_ne!(request_scope_key("ab", "c"), request_scope_key("a", "bc"));
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_claim_ledger_file_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let claim = claim();
        record(root.path(), &claim).unwrap();
        let dir = root
            .path()
            .join("ledgers")
            .join(ledger_id("alice", &claim.request_id));
        let entries = dir.join("entries.jsonl");
        let copy = root.path().join("elsewhere.jsonl");
        std::fs::copy(&entries, &copy).unwrap();
        std::fs::remove_file(&entries).unwrap();
        std::os::unix::fs::symlink(&copy, &entries).unwrap();
        assert!(lookup(root.path(), "alice", &claim.request_id).is_err());
    }

    #[test]
    fn a_claim_ledger_without_its_lock_file_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let claim = claim();
        record(root.path(), &claim).unwrap();
        let dir = root
            .path()
            .join("ledgers")
            .join(ledger_id("alice", &claim.request_id));
        std::fs::remove_file(dir.join("stream.lock")).unwrap();
        assert!(lookup(root.path(), "alice", &claim.request_id).is_err());
    }

    #[test]
    fn incomplete_claim_ledger_is_ambiguous() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(
            root.path()
                .join("ledgers")
                .join(ledger_id("alice", "req-one")),
        )
        .unwrap();
        assert!(lookup(root.path(), "alice", "req-one").is_err());
    }

    /// A cell keeps one admission ledger for each request it ever took, so a start must not read them all.
    #[test]
    fn a_start_repairs_open_requests_and_leaves_finished_ones_to_the_read_that_checks_them() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        let mut files = Vec::new();
        for (id, finished) in [("req-open", false), ("req-done", true)] {
            record(root.path(), &claim_for("alice", id, "h")).unwrap();
            let key = request_scope_key("alice", id);
            store
                .record_pending(&key, "case.submit", Some("h"))
                .unwrap();
            if finished {
                store
                    .record_outcome(&key, "case.submit", &serde_json::json!({"ok": true}))
                    .unwrap();
            }
            let entries = root
                .path()
                .join("ledgers")
                .join(ledger_id("alice", id))
                .join("entries.jsonl");
            // A torn record at the end, as a crash inside an append leaves it.
            let mut bytes = std::fs::read(&entries).unwrap();
            bytes.extend_from_slice(b"{\"torn\":");
            std::fs::write(&entries, &bytes).unwrap();
            files.push((entries, bytes));
        }
        crate::recover_interrupted_appends(root.path(), &store).unwrap();
        assert_eq!(migrate(root.path(), &store).unwrap(), 0);
        assert!(lookup(root.path(), "alice", "req-open").unwrap().is_some());
        // The finished one was not touched, and its id still cannot run again.
        assert_eq!(std::fs::read(&files[1].0).unwrap(), files[1].1);
        assert!(lookup(root.path(), "alice", "req-done").is_err());
        // Without its derived state on disk (a power cut) it is repaired like an open one.
        for lost in [&b""[..], b"\0\0\0\0"] {
            std::fs::write(files[1].0.with_file_name("mmr.json"), lost).unwrap();
            crate::recover_interrupted_appends(root.path(), &store).unwrap();
            assert!(lookup(root.path(), "alice", "req-done").unwrap().is_some());
        }
    }

    #[test]
    fn migration_rekeys_a_legacy_claim_and_its_correlation_record_from_the_recorded_actor() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        let claim = claim();
        record_legacy(root.path(), &claim);
        store
            .record_pending("req-one", "case.submit", Some("payload-hash"))
            .unwrap();
        assert_eq!(migrate(root.path(), &store).unwrap(), 1);
        assert_eq!(
            lookup(root.path(), "alice", "req-one").unwrap(),
            Some(claim.clone())
        );
        // Another actor does not inherit the id.
        assert_eq!(lookup(root.path(), "bob", "req-one").unwrap(), None);
        let key = request_scope_key("alice", "req-one");
        assert!(store.get("req-one").unwrap().is_none());
        let moved = store.get(&key).unwrap().expect("re-keyed record");
        assert_eq!(moved.payload_hash.as_deref(), Some("payload-hash"));
        assert!(!root
            .path()
            .join("ledgers")
            .join(legacy_ledger_id("req-one"))
            .exists());
        assert!(root
            .path()
            .join("migrated/request-admission")
            .join(legacy_ledger_id("req-one"))
            .is_dir());
        // Running it again is a no-op.
        assert_eq!(migrate(root.path(), &store).unwrap(), 0);
    }

    #[test]
    fn a_folder_only_named_like_a_claim_does_not_account_for_a_record() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        store
            .record_pending("op-done", "authority.settle", Some("h"))
            .unwrap();
        store
            .record_outcome(
                "op-done",
                "authority.settle",
                &serde_json::json!({"ok": true}),
            )
            .unwrap();
        std::fs::create_dir_all(root.path().join("ledgers/request-admission-actor-op-done"))
            .unwrap();
        assert_eq!(migrate(root.path(), &store).unwrap(), 1);
        assert!(store.get("op-done").unwrap().is_none());
    }

    #[test]
    fn migration_refuses_a_legacy_claim_it_cannot_attribute() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        // Ledger directory exists but holds no readable claim.
        std::fs::create_dir_all(
            root.path()
                .join("ledgers")
                .join(legacy_ledger_id("req-one")),
        )
        .unwrap();
        assert!(migrate(root.path(), &store).is_err());
        // A claim with no actor is unattributable too.
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        record_legacy(root.path(), &claim_for("", "req-two", "h"));
        assert!(migrate(root.path(), &store).is_err());
    }

    #[test]
    fn migration_refuses_a_correlation_record_no_claim_accounts_for() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        store
            .record_pending("orphan-record", "case.submit", Some("h"))
            .unwrap();
        assert!(migrate(root.path(), &store).is_err());
    }

    #[test]
    fn migration_retires_terminal_records_that_predate_claims_and_refuses_their_ids_for_every_actor(
    ) {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        // The shape a pre-#117 gateway left behind: records keyed by the raw request id, with no claim.
        for (id, outcome) in [
            ("op-done", serde_json::json!({"ok": true})),
            ("op-failed", serde_json::json!({"error": "boom"})),
        ] {
            store
                .record_pending(id, "authority.settle", Some("h"))
                .unwrap();
            store
                .record_outcome(id, "authority.settle", &outcome)
                .unwrap();
        }
        let before = std::fs::read(root.path().join("requests/op-done.json")).unwrap();
        assert_eq!(migrate(root.path(), &store).unwrap(), 2);
        for id in ["op-done", "op-failed"] {
            assert!(store.get(id).unwrap().is_none(), "{id} left in the store");
            assert!(store.is_retired_legacy(id).unwrap(), "{id} not refused");
        }
        // Archived byte for byte, never deleted.
        assert_eq!(
            std::fs::read(
                root.path()
                    .join("migrated/request-correlation/op-done.json")
            )
            .unwrap(),
            before
        );
        assert!(!store.is_retired_legacy("op-never-seen").unwrap());
        // Running it again is a no-op.
        assert_eq!(migrate(root.path(), &store).unwrap(), 0);
    }

    #[test]
    fn a_retirement_interrupted_after_archiving_completes_on_the_next_start() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        store
            .record_pending("op-done", "authority.settle", Some("h"))
            .unwrap();
        store
            .record_outcome(
                "op-done",
                "authority.settle",
                &serde_json::json!({"ok": true}),
            )
            .unwrap();
        let archive = root.path().join("migrated/request-correlation");
        std::fs::create_dir_all(&archive).unwrap();
        std::fs::copy(
            root.path().join("requests/op-done.json"),
            archive.join("op-done.json"),
        )
        .unwrap();
        assert_eq!(migrate(root.path(), &store).unwrap(), 1);
        assert!(store.get("op-done").unwrap().is_none());
        // A different record already archived under the same name is refused, never overwritten.
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        store
            .record_pending("op-done", "authority.settle", Some("h"))
            .unwrap();
        store
            .record_outcome(
                "op-done",
                "authority.settle",
                &serde_json::json!({"ok": true}),
            )
            .unwrap();
        let archive = root.path().join("migrated/request-correlation");
        std::fs::create_dir_all(&archive).unwrap();
        std::fs::write(archive.join("op-done.json"), b"{}").unwrap();
        assert!(migrate(root.path(), &store).is_err());
        assert!(store.get("op-done").unwrap().is_some());
    }

    #[test]
    fn a_terminal_unclaimed_record_shaped_like_a_scope_key_is_retired_and_refused_under_both_readings(
    ) {
        // Real pre-#117 gateways hold client request ids of 64 hex digits (the 2026-12-12 records).
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        let id = "b".repeat(64);
        store
            .record_pending(&id, "authority.request", Some("h"))
            .unwrap();
        store
            .record_outcome(
                &id,
                "authority.request",
                &serde_json::json!({"error": "denied"}),
            )
            .unwrap();
        assert_eq!(migrate(root.path(), &store).unwrap(), 1);
        assert!(store.get(&id).unwrap().is_none());
        // Read as a raw legacy id, it is refused directly; read as a scope key, admission checks the
        // actor-scoped key against the same archive, which also matches.
        assert!(store.is_retired_legacy(&id).unwrap());
    }

    #[test]
    fn a_legacy_id_with_characters_outside_the_file_safe_set_is_retired_by_its_file_name() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        let id = "horizon:apr-op-b37231b9:approved";
        store
            .record_pending(id, "authority.approval", Some("h"))
            .unwrap();
        store
            .record_outcome(id, "authority.approval", &serde_json::json!({"ok": true}))
            .unwrap();
        assert_eq!(migrate(root.path(), &store).unwrap(), 1);
        assert!(store.get(id).unwrap().is_none());
        assert!(root
            .path()
            .join("migrated/request-correlation/horizon_apr-op-b37231b9_approved.json")
            .is_file());
        assert!(store.is_retired_legacy(id).unwrap());
    }

    #[test]
    fn a_fresh_request_id_too_long_to_be_a_file_name_is_not_retired() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        std::fs::create_dir_all(root.path().join("migrated/request-correlation")).unwrap();
        assert!(!store.is_retired_legacy(&"r".repeat(251)).unwrap());
        assert!(!store.is_retired_legacy(&"r".repeat(4096)).unwrap());
    }

    #[test]
    fn a_pending_unclaimed_legacy_record_still_keeps_the_server_from_starting() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        store
            .record_pending("op-in-flight", "authority.request", Some("h"))
            .unwrap();
        assert!(migrate(root.path(), &store).is_err());
        assert!(store.get("op-in-flight").unwrap().is_some());
        assert!(!store.is_retired_legacy("op-in-flight").unwrap());
    }

    #[test]
    fn migration_refuses_an_unclaimed_record_whose_request_id_looks_like_a_scope_key() {
        let root = tempfile::tempdir().unwrap();
        let store = RequestCorrelationStore::open(root.path()).unwrap();
        // A legacy request id of 64 lowercase hex digits has the shape of a scope key but no claim.
        store
            .record_pending(&"a".repeat(64), "case.submit", Some("h"))
            .unwrap();
        assert!(migrate(root.path(), &store).is_err());
    }
}
