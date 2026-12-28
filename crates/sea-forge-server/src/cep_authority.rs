//! `authority_request` verb body (migration Stage 6): load the cell's policy and
//! registered worlds, evaluate the CEP request as the verified caller, and
//! return the CEP `authority_decision` envelope. Fail-closed at every step.

use crate::config::ServerConfig;
use sea_forge_authority::cep::CepAuthorityService;
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::types::Actor;
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry, MAX_AGGREGATE_BYTES};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

fn refusal(class: &str, message: impl std::fmt::Display) -> Value {
    json!({"error": message.to_string(), "error_class": class, "no_side_effect": true})
}

/// Wire identifier for the active Cell's security profile (`hardened` or `rootless_dev`).
pub(crate) fn profile_tag(config: &ServerConfig) -> &'static str {
    config.effective_authority_profile().as_str()
}

/// Refuse operations requiring hardened/team standing when running under `rootless_dev`.
pub(crate) fn require_hardened_profile(config: &ServerConfig) -> Option<Value> {
    let profile = config.effective_authority_profile();
    if profile.is_hardened() {
        None
    } else {
        Some(json!({
            "error": "operation requires hardened authority_profile standing; current cell profile is rootless_dev",
            "error_class": "authority_profile_refused",
            "reason_code": "authority_profile_refused",
            "authority_profile": profile.as_str(),
            "no_side_effect": true,
        }))
    }
}

fn tag_profile(mut value: Value, config: &ServerConfig) -> Value {
    if let Some(obj) = value.as_object_mut() {
        obj.insert("authority_profile".into(), json!(profile_tag(config)));
    }
    value
}

/// Most distinct world sets kept; a world is immutable by digest, so entries never go stale.
const CACHE_LIMIT: usize = 8;

/// The registry and every configured `(name, world_ref)`, in configuration order.
type Loaded = (Arc<WorldRegistry>, Vec<(String, String)>);
/// Keyed by configuration and content, which decide the outcome, so a world that does not compile is remembered too.
type RegistryCache = Mutex<HashMap<String, Result<Loaded, String>>>;

/// Largest prior-identity document read. A `DomainModelIdentity` is a few hundred bytes.
const MAX_PRIOR_IDENTITY_BYTES: u64 = 64 * 1024;

fn cache() -> &'static RegistryCache {
    static CACHE: OnceLock<RegistryCache> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

fn cached(key: &str) -> Option<Result<Loaded, String>> {
    match cache().lock() {
        Ok(cache) => cache.get(key).cloned(),
        Err(_) => Some(Err("world cache poisoned".to_string())),
    }
}

/// Compile the configured worlds before the socket opens, so the first governed request is answered as fast as any
/// other. Clients time out in seconds; without this the first action after every start could be reported as lost.
/// A world that does not load does not stop the server: each request is refused with the reason, as it always was.
pub(crate) fn preload_worlds(config: &ServerConfig, root: &Path) {
    if !config.cep_authority.enabled {
        return;
    }
    if let Err(reason) = load_worlds(config, root) {
        tracing::warn!(%reason, "cep_authority worlds did not load; governed requests will be refused");
    }
}

/// Build (or reuse) the registry for the configured worlds. The cache key covers the
/// configuration *and* every file's bytes, so an edited file can never reuse a stale
/// registry: changed content is a different key and mints a different `world_ref`.
///
/// Prior identities are registered after every current world, so a prior that
/// equals a current identity is refused rather than silently changing its role.
/// Their bytes are part of the key like source bytes are.
fn load_worlds(config: &ServerConfig, root: &Path) -> Result<Loaded, String> {
    let mut key = Sha256::new();
    key.update(serde_json::to_vec(&config.cep_authority.worlds).map_err(|e| e.to_string())?);
    let mut sets = Vec::new();
    let mut priors: Vec<(String, String, String)> = Vec::new();
    for world in &config.cep_authority.worlds {
        sea_forge_core::path::validate_relative_path(&world.base).map_err(|e| e.to_string())?;
        sea_forge_core::path::validate_relative_path(&world.entry).map_err(|e| e.to_string())?;
        let base = root.join(&world.base);
        let mut files = Vec::new();
        let mut total = 0usize;
        for relative in &world.files {
            sea_forge_core::path::validate_relative_path(relative).map_err(|e| e.to_string())?;
            let content = std::fs::read_to_string(base.join(relative))
                .map_err(|e| format!("world {} file {relative}: {e}", world.name))?;
            total += content.len();
            if total > MAX_AGGREGATE_BYTES {
                return Err(format!(
                    "world {} exceeds {MAX_AGGREGATE_BYTES} bytes",
                    world.name
                ));
            }
            key.update(Sha256::digest(content.as_bytes()));
            files.push(SourceFile {
                uri: relative.clone(),
                sha256: hex::encode(Sha256::digest(content.as_bytes())),
                content,
            });
        }
        for relative in &world.prior_identities {
            let content = read_prior_identity(root, relative)?;
            key.update(Sha256::digest(content.as_bytes()));
            priors.push((world.name.clone(), relative.clone(), content));
        }
        sets.push((world.name.clone(), world.entry.clone(), files));
    }
    let key = hex::encode(key.finalize());
    if let Some(outcome) = cached(&key) {
        return outcome;
    }
    // Compiling the worlds takes seconds. One caller does it and the rest wait for its result, so a burst of first
    // requests does not compile the same worlds once each. The lock guards no data, so a poisoned one is still usable.
    static COMPILING: Mutex<()> = Mutex::new(());
    let _one_at_a_time = COMPILING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(outcome) = cached(&key) {
        return outcome;
    }
    let outcome = compile_worlds(sets, priors);
    let mut guard = cache()
        .lock()
        .map_err(|_| "world cache poisoned".to_string())?;
    if guard.len() >= CACHE_LIMIT {
        guard.clear();
    }
    guard.insert(key, outcome.clone());
    outcome
}

/// Register every `(name, entry, files)` world, then every `(name, path, document)` prior identity.
fn compile_worlds(
    sets: Vec<(String, String, Vec<SourceFile>)>,
    priors: Vec<(String, String, String)>,
) -> Result<Loaded, String> {
    let mut registry = WorldRegistry::new();
    let mut loaded = Vec::new();
    for (name, entry, files) in sets {
        let world_ref = registry
            .register_source_set(
                &name,
                &SeaSourceSet {
                    entry_uri: entry,
                    files,
                },
            )
            .map_err(|e| format!("world {name}: {e}"))?;
        loaded.push((name, world_ref));
    }
    for (name, relative, content) in priors {
        registry
            .register_prior_identity_json(&name, &content)
            .map_err(|e| format!("world {name} prior identity {relative}: {e}"))?;
    }
    // Logged only once every world and prior identity has registered, since any failure discards the registry. The
    // configured name and the ref a caller must present differ; logging both lets an "unknown world" refusal be
    // matched to what was actually loaded.
    for (name, world_ref) in &loaded {
        tracing::info!(world = %name, world_ref = %world_ref, "cep_authority world loaded");
    }
    let baseline = loaded
        .into_iter()
        .map(|(name, world_ref)| (name, world_ref.to_string()))
        .collect();
    Ok((Arc::new(registry), baseline))
}

/// Read one prior-identity document under the cell root, size-bounded. Fails closed on a bad path or an
/// unreadable or oversized file; the document is parsed and digest-checked by the registry.
fn read_prior_identity(root: &Path, relative: &str) -> Result<String, String> {
    sea_forge_core::path::validate_relative_path(relative).map_err(|e| e.to_string())?;
    let path = root.join(relative);
    let len = std::fs::metadata(&path)
        .map_err(|e| format!("prior identity {relative}: {e}"))?
        .len();
    if len > MAX_PRIOR_IDENTITY_BYTES {
        return Err(format!(
            "prior identity {relative} exceeds {MAX_PRIOR_IDENTITY_BYTES} bytes"
        ));
    }
    std::fs::read_to_string(&path).map_err(|e| format!("prior identity {relative}: {e}"))
}

fn criteria(config: &ServerConfig) -> sea_forge_authority::cep::SettlementCriteria {
    sea_forge_authority::cep::SettlementCriteria {
        min_supporting: config.cep_authority.settlement.min_supporting,
        min_reliability: config.cep_authority.settlement.min_reliability.clone(),
    }
}

fn ttl(config: &ServerConfig) -> time::Duration {
    time::Duration::hours(config.cep_authority.approval_ttl_hours.clamp(1, 720) as i64)
}

/// Load policy and worlds and run `f` against a fresh service (a fresh engine per request, so an
/// escalation's in-memory opaque constraint never leaks between requests).
fn with_service(
    config: &ServerConfig,
    root: &Path,
    f: impl FnOnce(&CepAuthorityService<'_>) -> Value,
) -> Value {
    with_service_baseline(config, root, false, |service, _| f(service))
}

/// The baseline world: the pinned world until the first promotion. Explicit
/// configuration only (`cep_authority.pinned_baseline`), or the single
/// configured world. With several worlds and no named baseline there is none
/// (`Ok(None)`): the first configured world is never assumed.
fn baseline_of(
    config: &ServerConfig,
    loaded: &[(String, String)],
) -> Result<Option<String>, String> {
    match &config.cep_authority.pinned_baseline {
        Some(name) => loaded
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, r)| Some(r.clone()))
            .ok_or_else(|| format!("pinned_baseline {name:?} names no configured world")),
        None if loaded.len() == 1 => Ok(Some(loaded[0].1.clone())),
        None => Ok(None),
    }
}

/// [`with_service`], also giving the baseline world (see [`baseline_of`]).
/// `need_baseline`: the verb moves the pin, so an ambiguous baseline is refused.
fn with_service_baseline(
    config: &ServerConfig,
    root: &Path,
    need_baseline: bool,
    f: impl FnOnce(&CepAuthorityService<'_>, Option<&str>) -> Value,
) -> Value {
    if !config.cep_authority.enabled {
        return refusal(
            "cep_authority_disabled",
            "the CEP authority loop is not enabled for this cell",
        );
    }
    let policy_path =
        match crate::agent_probe::resolve_policy_path(root, &config.cep_authority.policy) {
            Ok(p) => p,
            Err(e) => return refusal("cep_authority_config", e),
        };
    let bundle = match AuthorityPolicyBundle::load(&policy_path) {
        Ok(b) => b,
        Err(e) => return refusal("cep_authority_config", e),
    };
    let engine = match PolicyAuthorityEngine::new(bundle.clone()) {
        Ok(e) => e,
        Err(e) => return refusal("cep_authority_config", e),
    };
    let (worlds, loaded) = match load_worlds(config, root) {
        Ok(w) => w,
        Err(e) => return refusal("cep_world_config", e),
    };
    let baseline = match baseline_of(config, &loaded) {
        Ok(b) => b,
        Err(e) => return refusal("cep_world_config", e),
    };
    if need_baseline && baseline.is_none() {
        return refusal(
            "cep_pin_baseline_ambiguous",
            "several worlds are configured and cep_authority.pinned_baseline names none: \
             the pinned world is not guessed, so the pin cannot be moved",
        );
    }
    let service = CepAuthorityService {
        engine: &engine,
        bundle: &bundle,
        worlds: worlds.as_ref(),
        root,
        approval_ttl: ttl(config),
        criteria: criteria(config),
    };
    f(&service, baseline.as_deref())
}

/// RealityTrace's `regression-matrix.v1`, vendored by digest in
/// `contracts/rt/DIGESTS` (a gate test fails when the copy differs).
pub const REGRESSION_MATRIX_SCHEMA: &str =
    include_str!("../contracts/rt/regression-matrix.v1.json");

fn validate_matrix(matrix: &Value) -> Result<(), String> {
    static VALIDATOR: OnceLock<jsonschema::Validator> = OnceLock::new();
    let validator = VALIDATOR.get_or_init(|| {
        let schema: Value =
            serde_json::from_str(REGRESSION_MATRIX_SCHEMA).expect("vendored schema is JSON");
        jsonschema::validator_for(&schema).expect("vendored schema compiles")
    });
    let errors: Vec<String> = validator
        .iter_errors(matrix)
        .take(5)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the matrix is not a regression-matrix.v1 document: {}",
            errors.join("; ")
        ))
    }
}

fn pin_refusal(r: &sea_forge_authority::cep::PinRefusal) -> Value {
    json!({"error": r.to_string(), "error_class": "cep_promotion_refused", "code": r.code})
}

/// Promote the proposal's candidate world through the existing gated transition (`authority_promote`
/// verb). `proposal` and `matrix` are RealityTrace's `revision-proposal.v1` and `regression-matrix.v1`;
/// `envelope` is the CEP `authority_request` that names the approval.
pub fn promote(
    config: &ServerConfig,
    root: &Path,
    proposal: &Value,
    matrix: &Value,
    envelope: &Value,
    caller: &Actor,
) -> Value {
    // Schema first: RealityTrace's own contract, vendored by digest.
    if let Err(message) = validate_matrix(matrix) {
        return json!({"error": message, "error_class": "cep_promotion_refused", "code": "MATRIX_INVALID"});
    }
    with_service_baseline(config, root, true, |service, baseline| {
        let request = sea_forge_authority::cep::PromoteRequest {
            proposal: proposal.clone(),
            matrix: matrix.clone(),
            envelope: envelope.clone(),
        };
        match service.promote(&request, caller, baseline) {
            Ok(pin) => json!({"ok": true, "authority_profile": profile_tag(config), "pin": pin}),
            Err(r) => pin_refusal(&r),
        }
    })
}

/// Re-pin to a world the cell was pinned to before, through the same gated transition (`authority_repin`).
pub fn repin(
    config: &ServerConfig,
    root: &Path,
    to_world_ref: &str,
    reason: &str,
    envelope: &Value,
    caller: &Actor,
) -> Value {
    with_service_baseline(config, root, true, |service, baseline| {
        let request = sea_forge_authority::cep::RepinRequest {
            to_world_ref: to_world_ref.to_string(),
            reason: reason.to_string(),
            envelope: envelope.clone(),
        };
        match service.repin(&request, caller, baseline) {
            Ok(pin) => json!({"ok": true, "authority_profile": profile_tag(config), "pin": pin}),
            Err(r) => pin_refusal(&r),
        }
    })
}

/// The current pin, the history and the retained refused attempts (`authority_pin` verb; read-only).
pub fn pin(config: &ServerConfig, root: &Path) -> Value {
    with_service_baseline(config, root, false, |service, baseline| {
        match (service.pin_state(baseline), service.pin_attempts()) {
            (Ok(state), Ok(attempts)) => {
                let mut v = state.to_json();
                v["ok"] = json!(true);
                v["authority_profile"] = json!(profile_tag(config));
                v["attempts"] = json!(attempts);
                v
            }
            (Err(e), _) | (_, Err(e)) => refusal(e.class(), e),
        }
    })
}

/// The world currently pinned to the cell, for the freeze check (WP-21,
/// `WORLD_NOT_PINNED`). `None`: the CEP authority loop is not enabled, so no pin
/// source exists and the check is not made. When it is enabled and the pin
/// cannot be read the answer is a value no world reference equals, so a freeze
/// fails closed rather than passing unchecked.
pub fn pinned_world(config: &ServerConfig, root: &Path) -> Option<String> {
    if !config.cep_authority.enabled {
        return None;
    }
    let state = pin(config, root);
    Some(
        state["current"]
            .as_str()
            .map_or_else(|| "pin-unavailable".to_string(), String::from),
    )
}

/// Resolve an escalation as the verified `resolver` (`authority_approval` verb).
pub fn resolve(
    config: &ServerConfig,
    root: &Path,
    approval_id: &str,
    approve: bool,
    resolver: &Actor,
) -> Value {
    with_service(config, root, |service| {
        match service.resolve_approval(approval_id, approve, resolver) {
            Ok(done) => tag_profile(done, config),
            Err(e) => refusal(e.class(), e),
        }
    })
}

/// Every approvable escalation and where it stands (`authority_approvals` verb; read-only).
pub fn list(config: &ServerConfig, root: &Path) -> Value {
    with_service(config, root, |service| match service.list_approvals() {
        Ok(all) => {
            json!({"ok": true, "approvals": all.iter().map(|a| a.to_json()).collect::<Vec<_>>()})
        }
        Err(e) => refusal(e.class(), e),
    })
}

/// Every allowed world transition (`authority_transitions` verb; read-only). Derived from the ledger.
pub fn transitions(config: &ServerConfig, root: &Path) -> Value {
    with_service(config, root, |service| match service.transitions() {
        Ok(all) => {
            json!({"ok": true, "transitions": all.iter().map(|t| t.to_json()).collect::<Vec<_>>()})
        }
        Err(e) => refusal(e.class(), e),
    })
}

/// `authority_preview`: what [`respond`] would decide for `envelope` as `caller`, with nothing recorded.
///
/// # What this is not
///
/// It is **not** an authority decision and no authority claim: the answer has no ledger entry behind it, so
/// there is nothing to verify it against, and no verb (`authority_request`, `authority_settle`, ...) reads
/// it. `would_allow` means only "policy evaluated now would allow"; the real decision is still made, and
/// recorded, by `authority_request`. Any failure is `indeterminate`, never `would_allow`.
pub fn preview(config: &ServerConfig, root: &Path, envelope: &Value, caller: &Actor) -> Value {
    with_service(config, root, |service| {
        let result = service.preview(envelope, caller);
        preview_body(result.outcome.as_str(), &result.reasons)
    })
}

/// A fail-closed preview body for a failure outside the service.
pub fn preview_indeterminate(reason: &str) -> Value {
    preview_body("indeterminate", &[reason.to_string()])
}

fn preview_body(outcome: &str, reasons: &[String]) -> Value {
    json!({
        "authority_preview": {
            "outcome": outcome,
            "reasons": reasons,
            "authority_claim": false,
            "committed": false,
        }
    })
}

pub fn respond(config: &ServerConfig, root: &Path, envelope: &Value, caller: &Actor) -> Value {
    with_service(config, root, |service| {
        match service.decide(envelope, caller) {
            Ok(out) => {
                let mut response = json!({
                    "ok": true,
                    "authority_profile": profile_tag(config),
                    "envelope": out.envelope,
                    "decision_id": out.decision.decision_id,
                    "ledger_entry": out.committed.entry_ulid(),
                });
                attach_proof(&mut response, config, service, &out);
                response
            }
            Err(e) => refusal(e.class(), e),
        }
    })
}

/// Add `proof` (#190 D4), or say why there is none. The decision is already committed either way; a caller
/// that needs the proof refuses a response without it.
fn attach_proof(
    response: &mut Value,
    config: &ServerConfig,
    service: &CepAuthorityService<'_>,
    decision: &sea_forge_authority::cep::CepDecision,
) {
    attach_proof_with(response, config, |key, key_id| {
        service.prove_decision(decision, key, key_id)
    });
}

/// Add `proof` for a committed settlement receipt (#117 D1'), or say why there is none: same shape, same
/// ledger key, over the settlement's receipt attestation entry (whose payload is the receipt projection
/// itself, so the proof carries no settlement content). The receipt is valid either way; a verifier that
/// requires standing refuses a response without the proof.
fn attach_settlement_proof(
    response: &mut Value,
    config: &ServerConfig,
    service: &CepAuthorityService<'_>,
    receipt: &sea_forge_authority::cep::SettlementReceipt,
    projection: &Value,
) {
    attach_proof_with(response, config, |key, key_id| {
        service.prove_settlement(receipt, projection, key, key_id)
    });
}

/// Recovery entry point (#117 D6): the proof for a stored receipt projection, creating the missing
/// attestation entry after a crash. Never re-executes the settlement or appends an authority decision.
pub(crate) fn attach_recovered_settlement_proof(
    response: &mut Value,
    config: &ServerConfig,
    root: &Path,
    projection: &Value,
) {
    with_service(config, root, |service| {
        attach_proof_with(response, config, |key, key_id| {
            service.prove_settlement_projection(projection, key, key_id)
        });
        Value::Null
    });
    // The authority service could not be opened: say so rather than leave the answer ambiguous.
    if response.get("proof").is_none() && response.get("proof_unavailable").is_none() {
        response["proof_unavailable"] = json!("ledger_proof_failed");
    }
}

fn attach_proof_with(
    response: &mut Value,
    config: &ServerConfig,
    prove: impl FnOnce(
        &sea_forge_ledger::signing::SigningKey,
        &str,
    ) -> Result<
        sea_forge_authority::cep::DecisionProof,
        sea_forge_authority::cep::CepAuthorityError,
    >,
) {
    let Some(signing) = &config.ledger_signing else {
        response["proof_unavailable"] = json!("ledger_signing_not_configured");
        return;
    };
    let proof =
        sea_forge_ledger::signing::load_or_create_signing_key(&signing.key_dir, &signing.key_id)
            .map_err(|e| e.to_string())
            .and_then(|key| prove(&key, &signing.key_id).map_err(|e| e.to_string()));
    match proof {
        Ok(proof) => response["proof"] = json!(proof),
        Err(error) => {
            tracing::error!(%error, "authority proof failed");
            response["proof_unavailable"] = json!("ledger_proof_failed");
        }
    }
}

/// File-name suffix of the trust file the gateway publishes beside each socket.
pub const LEDGER_TRUST_SUFFIX: &str = ".ledger-trust.json";

/// The public half of the ledger signing key is published per socket, so two gateways sharing a directory never
/// overwrite each other's trust: `<socket file name>.ledger-trust.json` beside the socket
/// (`sea-forge.sock` -> `sea-forge.sock.ledger-trust.json`). The whole file name is used, so sockets that share a
/// stem (`gateway.sock`, `gateway.ipc`) never collide.
pub fn ledger_trust_path(
    socket_path: &Path,
) -> Result<PathBuf, sea_forge_core::errors::ForgeError> {
    use sea_forge_core::errors::ForgeError;
    let dir = socket_path
        .parent()
        .ok_or_else(|| ForgeError::Input("socket path has no directory".into()))?;
    let name = socket_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| ForgeError::Input("socket path has no file name".into()))?;
    Ok(dir.join(format!("{name}{LEDGER_TRUST_SUFFIX}")))
}

/// Load or create the configured ledger signing key and publish the socket's trust file atomically beside it
/// (mode 0640, socket group when one is set). Fail closed: any error refuses startup.
pub(crate) fn publish_ledger_trust(
    signing: &crate::config::LedgerSigningConfig,
    socket_path: &Path,
    socket_gid: Option<u32>,
) -> Result<(), sea_forge_core::errors::ForgeError> {
    use sea_forge_core::errors::ForgeError;
    use std::io::Write;
    let key =
        sea_forge_ledger::signing::load_or_create_signing_key(&signing.key_dir, &signing.key_id)?;
    let target = ledger_trust_path(socket_path)?;
    let dir = socket_path
        .parent()
        .ok_or_else(|| ForgeError::Input("socket path has no directory".into()))?;
    std::fs::create_dir_all(dir).map_err(|e| ForgeError::io("create ledger trust directory", e))?;
    let body = serde_json::to_vec_pretty(&json!({
        "key_id": signing.key_id,
        "algorithm": "ed25519",
        // Lowercase hex of the 32-byte Ed25519 public key.
        "public_key": hex::encode(key.verifying_key().to_bytes()),
    }))
    .map_err(|e| ForgeError::Serialization(e.to_string()))?;
    let tmp = dir.join(format!(
        ".{}.tmp",
        target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("ledger-trust")
    ));
    let _ = std::fs::remove_file(&tmp);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o640);
    }
    let mut file = options
        .open(&tmp)
        .map_err(|e| ForgeError::io("create ledger trust file", e))?;
    file.write_all(&body)
        .and_then(|_| file.sync_all())
        .map_err(|e| ForgeError::io("write ledger trust file", e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::{chown, PermissionsExt};
        // The creation mask may have narrowed the mode; the file is meant to be 0640 exactly.
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o640))
            .map_err(|e| ForgeError::io("chmod ledger trust file", e))?;
        if let Some(gid) = socket_gid {
            chown(&tmp, None, Some(gid))
                .map_err(|e| ForgeError::io("chgrp ledger trust file", e))?;
        }
    }
    #[cfg(not(unix))]
    let _ = socket_gid;
    std::fs::rename(&tmp, &target).map_err(|e| ForgeError::io("publish ledger trust file", e))
}

/// Accept a RealityTrace-derived `evidence_packet` for an allowed operation (`authority_evidence` verb).
pub fn submit_evidence(
    config: &ServerConfig,
    root: &Path,
    packet: &Value,
    caller: &Actor,
) -> Value {
    with_service(config, root, |service| {
        let source = config.cep_authority.realitytrace.clone().map(|rt| {
            (
                rt.require_corroboration,
                crate::realitytrace_source::RealityTraceSource::new(rt),
            )
        });
        let corroboration = match &source {
            Some((required, source)) => sea_forge_authority::cep::Corroboration::Source {
                source,
                required: *required,
            },
            None => sea_forge_authority::cep::Corroboration::None,
        };
        match service.submit_evidence_with(packet, caller, &corroboration) {
            Ok(ack) => json!({
                "ok": true,
                "authority_profile": profile_tag(config),
                "operation_id": ack.operation_id,
                "envelope_id": ack.envelope_id,
                "items": ack.items,
                "corroboration": ack.corroborated_by.unwrap_or("none"),
                "ledger_entry": ack.committed.entry_ulid(),
            }),
            Err(e) => refusal(e.class(), e),
        }
    })
}

/// Byte length of the authority ledger's entries file. The ledger is append-only, so a longer file
/// means a durable row was appended, whatever the call then returned.
fn ledger_bytes(root: &Path) -> Option<u64> {
    let stream = sea_forge_ledger::LedgerStream::open(
        root,
        sea_forge_authority::cep::LEDGER_ID,
        "sea-forge-cep-authority",
    )
    .ok()?;
    match std::fs::metadata(stream.entries_path()) {
        Ok(meta) => Some(meta.len()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(0),
        Err(_) => None,
    }
}

/// A receipt refusal: a stable code and a fixed public sentence. Stored payload text, caller-chosen ids
/// and upstream diagnostics never appear in it. `no_side_effect` is true only when no row was appended.
pub(crate) fn receipt_refusal(error_class: &str, message: &str, appended: bool) -> Value {
    json!({
        "error": message,
        "error_class": error_class,
        "reason_code": error_class,
        "no_side_effect": !appended,
    })
}

/// The wire form of a verified receipt: the exact 12-key allowlist for hardened cells,
/// and explicitly tagged with `authority_profile: "rootless_dev"` on rootless dev cells
/// so `rootless_dev` receipts are distinguishable and refused where hardened standing is required.
pub(crate) fn receipt_json_for(
    config: &ServerConfig,
    r: &sea_forge_authority::cep::SettlementReceipt,
) -> Value {
    let mut receipt = json!({
        "representation": "verified_projection",
        "operation_id": r.operation_id,
        "subject_refs": r.subject_refs,
        "world_ref": r.world_ref,
        "authority_decision_ref": r.authority_decision_ref,
        "issuer": r.issuer,
        "status": r.status,
        "final": r.final_status,
        "ledger_id": r.ledger_id,
        "ledger_entry": r.ledger_entry,
        "payload_hash": r.payload_hash,
        "envelope_id": r.envelope_id,
    });
    if !config.effective_authority_profile().is_hardened() {
        if let Some(obj) = receipt.as_object_mut() {
            obj.insert("authority_profile".into(), json!(profile_tag(config)));
        }
    }
    // Present only on an improvement settlement; every other receipt keeps the 12-key shape.
    if let (Some(digest), Some(obj)) = (&r.residue_sha256, receipt.as_object_mut()) {
        obj.insert("residue_sha256".into(), json!(digest));
    }
    receipt
}

/// The first-call minimal settlement receipt (`authority_settle_receipt` verb).
pub fn settle_receipt(
    config: &ServerConfig,
    root: &Path,
    operation_id: &str,
    caller: &Actor,
) -> Value {
    let before = ledger_bytes(root);
    let response = with_service(config, root, |service| {
        let required = config
            .cep_authority
            .realitytrace
            .as_ref()
            .filter(|rt| rt.require_corroboration)
            .map(|_| "realitytrace");
        let source = config
            .cep_authority
            .realitytrace
            .clone()
            .map(crate::realitytrace_source::RealityTraceSource::new);
        if let Err(e) = service.require_settlement_authority(operation_id, caller) {
            let (class, message) = receipt_error(&e);
            return receipt_refusal(class, message, false);
        }
        let outcome = match service.asserts_obligation(operation_id) {
            Ok(true) => match &source {
                Some(source) => service.settle_obligation_for_receipt(operation_id, caller, source),
                None => Err(sea_forge_authority::cep::CepAuthorityError::Evidence(
                    String::new(),
                )),
            },
            Ok(false) => service.settle_for_receipt(operation_id, caller, required),
            Err(e) => Err(e),
        };
        match outcome {
            Ok(receipt) => {
                let projection = receipt_json_for(config, &receipt);
                let mut response = json!({"ok": true, "receipt": projection.clone()});
                attach_settlement_proof(&mut response, config, service, &receipt, &projection);
                response
            }
            Err(e) => {
                let (class, message) = receipt_error(&e);
                receipt_refusal(class, message, false)
            }
        }
    });
    if response.get("error").is_some() {
        // Truthful by construction: the flag follows the ledger, not the call's own bookkeeping.
        let appended = match (before, ledger_bytes(root)) {
            (Some(b), Some(a)) => a != b,
            _ => true,
        };
        let mut response = response;
        response["no_side_effect"] = json!(!appended);
        return response;
    }
    response
}

/// The receipt of the admitting caller's committed settlement when the server died before storing the
/// outcome (#117 D6, owner ruling 5). `None` unless settlement authority still holds and the ledger shows
/// exactly one final settlement for the operation that this caller's own settlement gate preceded.
pub fn recovered_receipt_after_crash(
    config: &ServerConfig,
    root: &Path,
    operation_id: &str,
    caller: &Actor,
    admitted_profile: Option<&str>,
) -> Option<Value> {
    // The receipt carries the cell's profile tag. It is rebuilt from the current configuration, so it is
    // only faithful when the cell still runs the profile the request was admitted under.
    if admitted_profile != Some(profile_tag(config)) {
        return None;
    }
    let out = with_service(config, root, |service| {
        if service
            .require_settlement_authority(operation_id, caller)
            .is_err()
        {
            return receipt_refusal(
                "cep_evidence_refused",
                "the settlement receipt request was refused",
                false,
            );
        }
        match service.recover_settlement_receipt(operation_id, caller) {
            Ok(receipt) => json!({"ok": true, "receipt": receipt_json_for(config, &receipt)}),
            Err(e) => {
                let (class, message) = receipt_error(&e);
                receipt_refusal(class, message, false)
            }
        }
    });
    if out.get("error").is_some() {
        return None;
    }
    let mut out = out;
    let projection = out["receipt"].clone();
    attach_recovered_settlement_proof(&mut out, config, root, &projection);
    Some(out)
}

/// Retrieval, not execution (#117 D6): the stored receipt projection with a FRESH proof over its
/// `settlement_receipt` attestation entry (created idempotently if a crash left it missing). Nothing is
/// settled and no authority decision is appended; the checkpoint may append a checkpoint record. A projection
/// that does not bind the committed settlement gets no proof.
pub fn recovered_receipt(config: &ServerConfig, root: &Path, stored: &Value) -> Value {
    let mut response = json!({"ok": true, "receipt": stored});
    attach_recovered_settlement_proof(&mut response, config, root, stored);
    response
}

/// Read-only retrieval of a committed settlement receipt projection and its cryptographic ledger proof
/// for an already-settled operation (`settlement_proof_get` verb). Never settles an unsettled operation,
/// never repairs rollback holds, never writes denial decisions, and never appends attestations or checkpoints.
pub fn settlement_proof(
    config: &ServerConfig,
    root: &Path,
    operation_id: &str,
    caller: &Actor,
) -> Value {
    with_service(config, root, |service| {
        if let Err(e) = service.check_settlement_authority_readonly(operation_id, caller) {
            return refusal(e.class(), e);
        }
        match service.inspect_settlement_receipt(operation_id, caller) {
            Ok(receipt) => {
                let projection = service
                    .committed_settlement_receipt_projection(&receipt.ledger_entry)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| receipt_json_for(config, &receipt));
                let mut response = json!({
                    "ok": true,
                    "operation_id": operation_id,
                    "receipt": projection.clone(),
                });
                if config.ledger_signing.is_some() {
                    match service.inspect_settlement_proof(&receipt.ledger_entry, &projection) {
                        Ok(Some(proof)) => {
                            if let Ok(value) = serde_json::to_value(proof) {
                                response["proof"] = value;
                            } else {
                                response["proof_unavailable"] = json!("proof_serialization_failed");
                            }
                        }
                        Ok(None) => {
                            response["proof_unavailable"] = json!("settlement_proof_not_committed");
                        }
                        Err(e) => {
                            tracing::warn!(
                                operation_id,
                                error = %e,
                                "settlement_proof_get: read-only proof verification failed"
                            );
                            response["proof_unavailable"] = json!("proof_verification_failed");
                        }
                    }
                } else {
                    response["proof_unavailable"] = json!("ledger_signing_disabled");
                }
                response
            }
            Err(e) => refusal(e.class(), e),
        }
    })
}

/// Stable class and fixed public sentence for a receipt refusal. Never the error's own Display text:
/// that can carry stored payload text, caller-chosen ids or upstream diagnostics.
fn receipt_error(e: &sea_forge_authority::cep::CepAuthorityError) -> (&'static str, &'static str) {
    use sea_forge_authority::cep::{CepAuthorityError as E, ReceiptRefusal};
    match e {
        E::Receipt(r) => (r.code(), r.message()),
        // The ledger itself refused to append to, or read from, a damaged history.
        E::Internal(m) if m.contains("ledger_integrity_error") => (
            ReceiptRefusal::IntegrityFailed.code(),
            ReceiptRefusal::IntegrityFailed.message(),
        ),
        E::SettlementPending(_) => (e.class(), "settlement is not yet decidable"),
        E::Evidence(_) | E::Approval(_) => {
            (e.class(), "the settlement receipt request was refused")
        }
        _ => (e.class(), "the settlement receipt could not be issued"),
    }
}

/// Settle an operation from its committed evidence (`authority_settle` verb).
pub fn settle(
    config: &ServerConfig,
    root: &Path,
    operation_id: &str,
    caller: &Actor,
    criterion_evidence: Option<&Value>,
    comparison_evidence: Option<&Value>,
    artifact_registration: Option<&Value>,
) -> Value {
    with_service(config, root, |service| {
        let required = config
            .cep_authority
            .realitytrace
            .as_ref()
            .filter(|rt| rt.require_corroboration)
            .map(|_| "realitytrace");
        let source = config
            .cep_authority
            .realitytrace
            .clone()
            .map(crate::realitytrace_source::RealityTraceSource::new);
        // Settlement authority first, so an unauthorized caller gets the uniform refusal whatever the
        // operation or the RealityTrace configuration looks like.
        if let Err(e) = service.require_settlement_authority(operation_id, caller) {
            return refusal(e.class(), e);
        }
        // An operation whose allow decision asserted a modality is settled from RealityTrace's ledger.
        let outcome = match service.asserts_obligation(operation_id) {
            Ok(true) => match &source {
                Some(source) => service.settle_obligation(operation_id, caller, source),
                None => Err(sea_forge_authority::cep::CepAuthorityError::Evidence(
                    "obligation settlement needs RealityTrace configured (cep_authority.realitytrace)".into(),
                )),
            },
            Ok(false) => service.settle_with(operation_id, caller, required),
            Err(e) => Err(e),
        };
        match outcome {
            Ok(done) => {
                let mut response = json!({
                    "ok": true,
                    "authority_profile": profile_tag(config),
                    "operation_id": operation_id,
                    "status": done.status,
                    "final": done.final_status,
                    "replayed": done.replayed,
                    "envelope": done.envelope,
                    "ledger_entry": done.committed.entry_ulid(),
                });
                if done.final_status && config.ledger_signing.is_some() {
                    if let Ok(receipt) = service.recover_settlement_receipt(operation_id, caller) {
                        let projection = service
                            .committed_settlement_receipt_projection(&receipt.ledger_entry)
                            .ok()
                            .flatten()
                            .unwrap_or_else(|| receipt_json_for(config, &receipt));
                        response["receipt"] = projection.clone();
                        attach_settlement_proof(
                            &mut response,
                            config,
                            service,
                            &receipt,
                            &projection,
                        );
                    }
                }
                // The digest of the file bytes an accepted criterion decision measured.
                let mut accepted_content: Option<String> = None;
                // The criterion decision is a SEPARATE record in the settlement ledger (#212): the
                // minimal settlement receipt above is unchanged. When the caller supplies the qualified
                // observation's evidence chain, SEA-Forge evaluates it against the criterion admitted at
                // allow and persists one logical decision per attempt.
                if let Some(evidence) = criterion_evidence {
                    match record_criterion_decision(
                        root,
                        operation_id,
                        evidence,
                        config.cep_authority.realitytrace.as_ref(),
                    ) {
                        Ok(decision) => {
                            if decision.get("outcome").and_then(Value::as_str) == Some("accepted") {
                                accepted_content = decision
                                    .get("recorded_content_sha256")
                                    .and_then(Value::as_str)
                                    .map(str::to_owned);
                            }
                            response["criterion_decision"] = decision;
                        }
                        Err(refusal) => {
                            response["criterion_decision_refused"] = refusal;
                        }
                    }
                }
                // The comparison settlement is a SEPARATE record (#228): when the caller presents the
                // frozen experiment declaration and its linked, settled rounds, SEA-Forge evaluates the
                // frozen rule ONCE over them and emits the authoritative settlement with its lineage.
                if let Some(evidence) = comparison_evidence {
                    match record_comparison_settlement(root, operation_id, evidence) {
                        Ok(settlement) => {
                            response["comparison_settlement"] = settlement;
                        }
                        Err(refusal) => {
                            response["comparison_settlement_refused"] = refusal;
                        }
                    }
                }
                // IP-1 / AN-C1: automatic registration occurs ONLY for material that
                // RealityTrace recorded under an accepted criterion decision, never on a plain
                // receipt or on a digest only the caller names. A comparison names no one
                // measured artifact, so an operator registers its result explicitly.
                if let Some(registration) = artifact_registration {
                    let Some(accepted_sha256) = accepted_content else {
                        response["artifact_registration_refused"] = refusal(
                            "artifact_registration_requires_accepted_disposition",
                            "artifact registration requires an accepted criterion decision for which RealityTrace recorded the measured content digest (IP-1)",
                        );
                        return response;
                    };
                    match crate::artifact_ip::register_accepted(
                        config,
                        root,
                        caller,
                        registration,
                        &accepted_sha256,
                    ) {
                        Ok(registered) => {
                            response["artifact_registration"] = registered["registration"].clone();
                        }
                        Err(error) => {
                            response["artifact_registration_refused"] =
                                refusal(error.class(), error);
                        }
                    }
                }
                response
            }
            Err(e) => refusal(e.class(), e),
        }
    })
}

/// Evaluate and persist the criterion decision for one settled, evidence-eligible operation. Reads the
/// admission binding the allow recorded (#210), not anything the caller presents, so a criterion that
/// changed after the allow cannot be judged against a different one.
fn record_criterion_decision(
    root: &Path,
    operation_id: &str,
    evidence: &Value,
    realitytrace: Option<&crate::config::CepRealityTraceConfig>,
) -> Result<Value, Value> {
    let admitted = match sea_forge_authority::cep::admitted_binding(root, operation_id) {
        Ok(Some(binding)) => binding,
        Ok(None) => {
            return Err(refusal(
                "criterion_settlement_refused",
                "the operation carries no admitted criterion; a criterion decision requires an evidence-eligible allow",
            ))
        }
        Err(e) => return Err(refusal("cep_authority_internal", e)),
    };
    let chain: sea_forge_settlement::CriterionEvidenceChain =
        match serde_json::from_value(evidence.clone()) {
            Ok(chain) => chain,
            Err(e) => {
                return Err(refusal(
                    "criterion_settlement_refused",
                    format!("criterion evidence chain is malformed: {e}"),
                ))
            }
        };
    // #213: with a RealityTrace source configured, verify the observation's exact recorded row, its
    // recorded producer standing and its correlation to the admitted invocation, attempt, criterion
    // and instrument BEFORE any decision is written. The caller's claims are moved out of the trust
    // path: a merely-claimed, unqualified or non-correlating observation refuses the decision.
    let recorded_content = match realitytrace {
        Some(rt) => verify_recorded_observation(
            &crate::realitytrace_source::RealityTraceSource::new(rt.clone()),
            &admitted,
            &chain,
        )
        .map_err(|why| refusal("criterion_settlement_refused", why))?,
        None => None,
    };
    match sea_forge_settlement::settle_criterion(
        root,
        "sea-forge-criterion-settler",
        operation_id,
        &admitted,
        &chain,
    ) {
        Ok(decision) => Ok(json!({
            "decision_id": decision.decision_id,
            "outcome": decision.outcome,
            "reasons": decision.reasons,
            "attempt_id": decision.attempt_id,
            "operation_receipts": decision.operation_receipts,
            "observation": decision.observation,
            // Present only when RealityTrace recorded it for the observation this decision rests
            // on: a replay may return an earlier decision made on another observation.
            "recorded_content_sha256": recorded_content
                .filter(|_| decision.observation == chain.observation),
        })),
        Err(e) => Err(refusal("criterion_settlement_refused", e)),
    }
}

/// #213: verify the qualified measurement's observation through the existing RealityTrace bridge.
///
/// Resolves the exact `observation.recorded` row (membership is the verified ledger chain), requires
/// the recorded producer standing to be authenticated, and checks the recorded correlation references
/// against the admitted invocation, attempt, criterion and instrument. The claimed source name is
/// read from the record but never trusted for standing. Any missing row, unqualified observation,
/// unauthenticated producer or correlation mismatch is a refusal — no criterion decision is written.
fn verify_recorded_observation(
    source: &crate::realitytrace_source::RealityTraceSource,
    admitted: &sea_forge_authority::evidence_chain::AdmissionBinding,
    chain: &sea_forge_settlement::CriterionEvidenceChain,
) -> Result<Option<String>, String> {
    if chain.observation.owner != "realitytrace" {
        return Err(format!(
            "the presented observation is not a RealityTrace observation (owner {:?})",
            chain.observation.owner
        ));
    }
    let recorded = source
        .recorded_observation(&chain.observation.identity)
        .map_err(|why| format!("the RealityTrace observation cannot be verified: {why}"))?;
    if !recorded.qualified {
        return Err(format!(
            "the RealityTrace observation {} is unqualified: {}",
            recorded.observation_id,
            recorded.limitations.join(", ")
        ));
    }
    if recorded.producer_standing != "verified" {
        return Err(format!(
            "the RealityTrace observation {} has producer standing {:?}, not an authenticated producer",
            recorded.observation_id, recorded.producer_standing
        ));
    }
    let field = |name: &str| recorded.references.get(name).and_then(Value::as_str);
    // Both the recorded references AND the presented chain must name the admitted
    // invocation/attempt. Row and chain merely agreeing with each other is not
    // enough: observation B could otherwise settle operation A, committing an
    // inconclusive decision under A that blocks a corrected submission.
    if field("invocation") != Some(admitted.invocation_id.as_str())
        || field("attempt") != Some(admitted.attempt_id.as_str())
        || chain.invocation_id != admitted.invocation_id
        || chain.attempt_id != admitted.attempt_id
    {
        return Err(format!(
            "the RealityTrace observation {} does not correlate to the admitted invocation and attempt",
            recorded.observation_id
        ));
    }
    if field("criterion") != Some(admitted.criterion.identity.as_str()) {
        return Err(format!(
            "the RealityTrace observation {} does not correlate to the admitted criterion",
            recorded.observation_id
        ));
    }
    if let Some(instrument) = admitted.instrument_digest.source.as_ref() {
        if field("instrument") != Some(instrument.identity.as_str()) {
            return Err(format!(
                "the RealityTrace observation {} does not correlate to the admitted instrument",
                recorded.observation_id
            ));
        }
    }
    // The digest of the measured file's bytes, when RealityTrace recorded one. It is not the
    // chain's `measured_material` digest, which covers the material's identity and revision.
    Ok(field("measured_content_sha256").map(str::to_owned))
}

/// Record a loss of qualification for evidence a governed decision later relies on (#223, Q44/Q48):
/// the append-only fact, linked to the affected evidence, is written through the existing authority
/// path. Idempotent — a duplicate delivery commits the same record.
pub fn record_qualification_loss(
    config: &ServerConfig,
    root: &Path,
    evidence: &Value,
    state: &str,
    reason: &str,
    caller: &Actor,
) -> Value {
    let evidence: sea_forge_authority::evidence_chain::RecordRef =
        match serde_json::from_value(evidence.clone()) {
            Ok(evidence) => evidence,
            Err(e) => {
                return refusal(
                    "cep_qualification_refused",
                    format!("affected evidence is malformed: {e}"),
                )
            }
        };
    let Some(state) = sea_forge_authority::qualification::LossState::parse(state) else {
        return refusal(
            "cep_qualification_refused",
            "state must be stale, missing or invalid",
        );
    };
    with_service(config, root, |service| {
        match service.record_qualification_loss(caller, evidence.clone(), state, reason) {
            Ok(fact) => json!({
                "ok": true,
                "authority_profile": profile_tag(config),
                "evidence": fact.loss.evidence,
                "state": fact.loss.state.as_str(),
                "reason": fact.loss.reason,
                "loss_ref": fact.loss_ref,
            }),
            Err(e) => refusal(e.class(), e),
        }
    })
}

/// Evaluate and persist the authoritative comparison settlement for one comparison (#228). Reads the
/// admission binding the allow recorded (#210) and uses its criterion digest as the one bound at allow,
/// so a comparison that presents a different criterion digest is refused. The frozen declaration, its
/// linked rounds, the recorded exclusions and the lineage are all presented by the caller; SEA-Forge
/// evaluates the frozen rule once and writes exactly one settlement per comparison.
fn record_comparison_settlement(
    root: &Path,
    operation_id: &str,
    evidence: &Value,
) -> Result<Value, Value> {
    let admitted = match sea_forge_authority::cep::admitted_binding(root, operation_id) {
        Ok(Some(binding)) => binding,
        Ok(None) => {
            return Err(refusal(
                "comparison_settlement_refused",
                "the operation carries no admitted criterion; a comparison settlement requires an evidence-eligible allow",
            ))
        }
        Err(e) => return Err(refusal("cep_authority_internal", e)),
    };
    let request: sea_forge_settlement::ComparisonRequest =
        match serde_json::from_value(evidence.clone()) {
            Ok(request) => request,
            Err(e) => {
                return Err(refusal(
                    "comparison_settlement_refused",
                    format!("comparison evidence is malformed: {e}"),
                ))
            }
        };
    match sea_forge_settlement::settle_comparison(
        root,
        "sea-forge-comparison-settler",
        &admitted.criterion_digest,
        &request,
    ) {
        Ok(settlement) => Ok(json!({
            "version": settlement.version,
            "settlement_id": settlement.settlement_id,
            "comparison": settlement.comparison,
            "rule": settlement.rule,
            "outcome": settlement.outcome,
            "eligible": settlement.eligible,
            "decision": settlement.decision,
            "independent_unit": settlement.independent_unit,
            "lineage": settlement.lineage,
            "exclusions": settlement.exclusions,
            "unresolved": settlement.unresolved,
        })),
        Err(e) => Err(refusal("comparison_settlement_refused", e)),
    }
}

/// Whether `caller` may still be handed a stored outcome of `method`. Only a successful settlement or
/// closure outcome carries a settlement packet; anything else is not gated. Executes nothing: a refusal here
/// leaves the stored outcome and every ledger untouched. `operation_id` comes from the stored outcome (or the
/// replayed request); its absence on a gated outcome is refused, never assumed.
pub fn authorize_stored_outcome(
    config: &ServerConfig,
    root: &Path,
    method: &str,
    outcome: &Value,
    operation_id: Option<&str>,
    caller: &Actor,
) -> Result<(), Value> {
    if !matches!(
        method,
        "authority.settle" | "authority.closure" | "authority.settle_receipt"
    ) || outcome.get("ok") != Some(&Value::Bool(true))
    {
        return Ok(());
    }
    let Some(operation_id) = operation_id
        .or_else(|| outcome["operation_id"].as_str())
        .or_else(|| outcome["receipt"]["operation_id"].as_str())
    else {
        return Err(refusal(
            "cep_evidence_refused",
            "the stored settlement outcome does not name its operation, so settlement authority cannot be re-checked",
        ));
    };
    let verdict = with_service(config, root, |service| {
        // Retrieval of a receipt re-checks authority without recording an ALLOW (#117 D6): polling status must
        // not grow the authority ledger. The replay gate used for stored settle/closure outcomes records one.
        let checked = if method == "authority.settle_receipt" {
            service.require_settlement_authority(operation_id, caller)
        } else {
            service.authorize_settlement_replay(operation_id, caller)
        };
        match checked {
            Ok(()) => json!({"ok": true}),
            Err(e) => refusal(e.class(), e),
        }
    });
    if verdict.get("error").is_some() {
        Err(verdict)
    } else {
        Ok(())
    }
}

/// Record the closure of an obligation's window (`authority_closure` verb). SEA-Forge reads RealityTrace's
/// ledger head itself and stamps the closure with its own clock.
pub fn closure(
    config: &ServerConfig,
    root: &Path,
    operation_id: &str,
    discrimination_observation_id: &str,
    verification_observation_ids: &[String],
    caller: &Actor,
) -> Value {
    with_service(config, root, |service| {
        // Settlement authority before anything about this cell's configuration is revealed.
        if let Err(e) = service.require_settlement_authority(operation_id, caller) {
            return refusal(e.class(), e);
        }
        let Some(rt) = config.cep_authority.realitytrace.clone() else {
            return json!({
                "error": "obligation closure needs RealityTrace configured (cep_authority.realitytrace)",
                "error_class": "cep_evidence_refused",
            });
        };
        let source = crate::realitytrace_source::RealityTraceSource::new(rt);
        match service.record_closure(
            operation_id,
            discrimination_observation_id,
            verification_observation_ids,
            caller,
            &source,
        ) {
            Ok(ack) => json!({
                "ok": true,
                "authority_profile": profile_tag(config),
                "operation_id": operation_id,
                "b": ack.b,
                "c": ack.c,
                "committed_at": ack.committed_at,
                "on_time": ack.on_time,
                "replayed": ack.replayed,
                "ledger_entry": ack.entry_ulid,
            }),
            Err(e) => refusal(e.class(), e),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_forge_authority::cep::CepAuthorityError;

    // Receipt behaviour is tested against the real ledger in `receipt_tests` below.

    /// A cell with one world file. The cache is process-wide and keyed by content, so each test names its own world.
    fn cell_with_world(name: &str, source: &str) -> (tempfile::TempDir, ServerConfig) {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("worlds")).unwrap();
        let file = format!("{name}.sea");
        std::fs::write(root.path().join("worlds").join(&file), source).unwrap();
        let mut config = ServerConfig::default();
        config.cep_authority.worlds = vec![crate::config::CepWorldConfig {
            name: name.into(),
            base: "worlds".into(),
            entry: file.clone(),
            files: vec![file],
            prior_identities: Vec::new(),
        }];
        (root, config)
    }

    #[test]
    fn a_world_that_does_not_compile_is_compiled_once_and_again_after_an_edit() {
        let (root, config) = cell_with_world("broken", "this is not a rulebook\n");
        let reason = load_worlds(&config, root.path()).err().unwrap();
        let remembered = |reason: &str| {
            cache()
                .lock()
                .unwrap()
                .values()
                .any(|outcome| outcome.as_ref().is_err_and(|e| e == reason))
        };
        assert!(remembered(&reason), "{reason}");
        std::fs::write(
            root.path().join("worlds/broken.sea"),
            "@namespace \"com.example.mended\"\n@version \"1.0.0\"\nEntity \"Order\" in demo\n",
        )
        .unwrap();
        assert!(load_worlds(&config, root.path()).is_ok());
    }

    #[test]
    fn a_burst_of_first_requests_compiles_the_worlds_once() {
        let (root, config) = cell_with_world(
            "burst",
            "@namespace \"com.example.burst\"\n@version \"1.0.0\"\nEntity \"Order\" in demo\n",
        );
        let gate = std::sync::Barrier::new(8);
        let registries: Vec<_> = std::thread::scope(|scope| {
            let callers: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        gate.wait();
                        load_worlds(&config, root.path()).unwrap().0
                    })
                })
                .collect();
            callers.into_iter().map(|c| c.join().unwrap()).collect()
        });
        assert!(registries.iter().all(|r| Arc::ptr_eq(r, &registries[0])));
    }

    #[test]
    fn sockets_with_one_stem_get_different_trust_paths() {
        let a = ledger_trust_path(Path::new("/run/x/gateway.sock")).unwrap();
        let b = ledger_trust_path(Path::new("/run/x/gateway.ipc")).unwrap();
        assert_ne!(a, b);
        assert_eq!(
            a,
            Path::new("/run/x/gateway.sock.ledger-trust.json").to_path_buf()
        );
    }

    #[test]
    fn receipt_errors_never_echo_stored_or_upstream_text() {
        use sea_forge_authority::cep::{CepAuthorityError as E, ReceiptRefusal};
        for error in [
            E::Evidence("stored-modality-marker upstream-divergence-marker".into()),
            E::Approval("stored-modality-marker".into()),
            E::Internal("stored-modality-marker".into()),
            E::Malformed("stored-modality-marker"),
            E::World("stored-modality-marker".into()),
        ] {
            let (class, message) = receipt_error(&error);
            let wire = receipt_refusal(class, message, false).to_string();
            assert!(!wire.contains("marker"), "{wire}");
        }
        let (class, _) = receipt_error(&E::Internal("ledger_integrity_error: chain".into()));
        assert_eq!(class, ReceiptRefusal::IntegrityFailed.code());
        for r in [
            ReceiptRefusal::Replay,
            ReceiptRefusal::NonFinal,
            ReceiptRefusal::IntegrityFailed,
            ReceiptRefusal::ReferenceMismatch,
        ] {
            assert!(r.code().starts_with("receipt_"));
            assert!(!r.message().is_empty());
        }
    }

    #[test]
    fn settlement_pending_is_a_no_side_effect_retry_class_not_an_evidence_refusal() {
        let pending = refusal(
            CepAuthorityError::SettlementPending("the window is still open".into()).class(),
            CepAuthorityError::SettlementPending("the window is still open".into()),
        );
        assert_eq!(
            pending["error_class"], "cep_settlement_pending",
            "{pending}"
        );
        assert_eq!(pending["no_side_effect"], true, "{pending}");
        assert!(pending["error"]
            .as_str()
            .unwrap()
            .contains("settlement pending"));

        let refused = refusal(
            CepAuthorityError::Evidence("no evidence".into()).class(),
            CepAuthorityError::Evidence("no evidence".into()),
        );
        assert_eq!(refused["error_class"], "cep_evidence_refused", "{refused}");
    }
}
