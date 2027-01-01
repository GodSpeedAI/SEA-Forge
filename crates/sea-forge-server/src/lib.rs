// `unsafe` is denied at the crate root (the workspace default). The single
// opt-out is `pipe_edge` (Windows), the F33 pipe adapter, which mirrors the
// `sea-forge-os` FFI discipline with a per-block `SAFETY` comment.
#![deny(unsafe_code)]

//! SEA Forge concurrent case server (spec-full §10.3, §11.1, M3).
//!
//! The server listens on a Unix domain socket, accepts NDJSON requests,
//! and dispatches case runs as subprocesses (`sea-forge run --plan ...`)
//! via `spawn_blocking`. Kernel logic stays synchronous; Tokio lives only
//! here.

use sea_forge_authority::{AuthorityEvaluation, AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::{
    errors::ForgeError,
    ids::{case_id, random_id, run_id, valid_run_id},
    types::{
        Actor, ActorRole, AuthorityAction, CasePlan, DelegationTermination, SettlementEvent,
        SettlementStatus, TranscriptEvidence, TranscriptSummary, Verdict,
    },
};
use sea_forge_ledger::LedgerStream;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{
    atomic::{AtomicBool, AtomicU8, Ordering},
    Arc,
};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::io::{AsyncRead, AsyncWrite};
#[cfg(windows)]
use tokio::net::windows::named_pipe::NamedPipeServer;
#[cfg(unix)]
use tokio::net::{UnixListener, UnixStream};

/// The accepted client connection: a Unix stream, or a named-pipe server end.
#[cfg(unix)]
type Transport = UnixStream;
/// The accepted client connection: a Unix stream, or a named-pipe server end.
#[cfg(windows)]
type Transport = NamedPipeServer;

/// Accepts client connections on the control-plane endpoint.
///
/// Unix: a bound `UnixListener`. Windows: a named pipe. Each accept connects
/// the current instance and creates the next one before handing the connected
/// instance off, so there is never a moment without a listening instance.
#[cfg(unix)]
struct Acceptor(UnixListener);

#[cfg(unix)]
impl Acceptor {
    async fn accept(&mut self) -> std::io::Result<Transport> {
        self.0.accept().await.map(|(stream, _)| stream)
    }
}

#[cfg(windows)]
struct Acceptor {
    name: String,
    security: sea_forge_os::PipeSecurity,
    next: NamedPipeServer,
}

#[cfg(windows)]
impl Acceptor {
    async fn accept(&mut self) -> std::io::Result<Transport> {
        self.next.connect().await?;
        let successor = pipe_edge::create_pipe_server(&self.name, &self.security, false)?;
        Ok(std::mem::replace(&mut self.next, successor))
    }
}

/// Waits for the first bytes of a connection, at most `limit`.
///
/// `Err(())` means the peer sent nothing within the limit. `Ok(false)` means
/// end of stream or a read error, which the caller treats as "no bytes".
#[cfg(any(windows, test))]
async fn first_bytes_within<R>(reader: &mut R, limit: std::time::Duration) -> Result<bool, ()>
where
    R: tokio::io::AsyncBufRead + Unpin,
{
    use tokio::io::AsyncBufReadExt;
    match tokio::time::timeout(limit, reader.fill_buf()).await {
        Err(_) => Err(()),
        Ok(Ok(bytes)) => Ok(!bytes.is_empty()),
        Ok(Err(_)) => Ok(false),
    }
}

/// Windows: the peer SID is only available once the client has written, so
/// the first bytes are buffered here and the SID is read from the pipe token.
/// The buffered bytes stay in the returned reader.
///
/// A client that connects and never writes is dropped after the request
/// deadline (`REQUEST_TIMEOUT`), so it cannot hold an admission permit
/// indefinitely. `None` means the connection was closed.
#[cfg(windows)]
async fn identify_pipe_client(
    pipe: NamedPipeServer,
) -> Option<(
    tokio::io::BufReader<NamedPipeServer>,
    Option<crate::identity::PeerIdentity>,
)> {
    let mut buffered = tokio::io::BufReader::new(pipe);
    match first_bytes_within(&mut buffered, REQUEST_TIMEOUT).await {
        Err(()) => {
            tracing::warn!("pipe client sent no request within the 10s server timeout; closing it");
            None
        }
        Ok(false) => Some((buffered, None)),
        Ok(true) => {
            let peer = crate::identity::PeerIdentity::of_pipe(buffered.get_ref());
            Some((buffered, peer))
        }
    }
}

#[cfg(test)]
mod first_bytes_tests {
    use super::first_bytes_within;
    use std::time::Duration;
    use tokio::io::{AsyncWriteExt, BufReader};

    #[tokio::test]
    async fn idle_connection_times_out_instead_of_waiting_forever() {
        let (_client, server) = tokio::io::duplex(64);
        let mut reader = BufReader::new(server);
        let outcome = first_bytes_within(&mut reader, Duration::from_millis(50)).await;
        assert!(outcome.is_err(), "an idle pipe was not bounded");
    }

    #[tokio::test]
    async fn a_client_that_writes_is_admitted() {
        let (mut client, server) = tokio::io::duplex(64);
        client.write_all(b"{}\n").await.expect("write");
        let mut reader = BufReader::new(server);
        let outcome = first_bytes_within(&mut reader, Duration::from_secs(5)).await;
        assert_eq!(outcome, Ok(true));
    }
}
use tokio::sync::{broadcast, mpsc, Mutex, Semaphore};

use sfwp::correlation::RequestCorrelationStore;
use sfwp::events::EventFrame;

/// At most eight protected socket requests may wait behind admitted work.
/// Together with `max_concurrent_runs` active permits, this bounds request work
/// below the 64-connection transport cap without serializing read-only views.
const REQUEST_ADMISSION_WAIT_QUEUE_CAPACITY: usize = 8;

mod acp_observation;
mod active_policy;
pub mod agent_probe;
mod artifact_ip;
pub mod case_dispatch;
mod cep_authority;
pub mod config;
pub mod delegation;
pub mod delegation_audit;
// Exposure state is a fold over a cell ledger stream; it lives with the
// ledger so every component that exports cell data can consult it.
pub use sea_forge_ledger::exposure;
#[cfg(all(test, unix))]
mod admission_crash_tests;
pub mod governed_execution_boundary;
pub mod governed_settlement_return;
pub mod governed_work_ingress;
pub mod identity;
pub mod mcp;
mod mcp_protocol;
#[cfg(windows)]
mod pipe_edge;
pub mod postgres;
mod realitytrace_source;
mod request_admission_claim;
pub mod sfwp;
mod supervisor;
pub mod swe_seed_reconciliation;
mod transcript_seal;
pub mod workload_connection;
mod workload_uid_guard;
mod world_pin;

pub use config::{resolve_cell_root, resolve_socket_override, AuthorityProfile, ServerConfig};

/// A running case submitted to the server.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CaseEntry {
    pub case_id: String,
    pub state: String,
    pub exit_code: Option<i32>,
    pub run_dir: Option<String>,
}

/// Why `ServerState::reload_config` refused a reload. The previous snapshot
/// stays live in every case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReloadError {
    /// The error class, when the refusal has one. `None` for an ordinary invalid file.
    pub error_class: Option<&'static str>,
    /// The operator-facing reason.
    pub message: String,
}

impl ReloadError {
    fn invalid(message: String) -> Self {
        Self {
            error_class: None,
            message,
        }
    }
}

impl std::fmt::Display for ReloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// Shared server state.
pub struct ServerState {
    /// The cell this server owns. Fixed for the process lifetime: `server.yaml`
    /// lives *inside* the cell it configures, so a reload cannot relocate it
    /// (see `docs/CELL_CONTRACT.md`). Keeping it out of the reloadable snapshot
    /// makes that unrepresentable rather than merely documented.
    pub root: PathBuf,
    /// Fresh process-memory key for continuation tokens; reader integration follows later.
    #[allow(dead_code)]
    continuation_signing_key: sea_forge_ledger::signing::SigningKey,
    /// Live configuration snapshot (§8.4). `reload_config` swaps the whole
    /// `Arc`; a dispatch that already took one keeps it to completion, so new
    /// configuration reaches future dispatches only.
    config: std::sync::RwLock<Arc<ServerConfig>>,
    pub cases: Mutex<HashMap<String, CaseEntry>>,
    delegations: Mutex<HashMap<String, DelegationHandle>>,
    /// Per-case advance serialization (T04C): keyed async mutexes, one per
    /// case id, acquired by BOTH the `case.advance`/`item.execute` verb path
    /// and every supervisor pass before any `case-events.jsonl` append, so a
    /// client-driven advance and an unattended pass can never interleave
    /// appends on the same case. Entries are created on demand and pruned on
    /// release (see [`ServerState::acquire_case_lock`]), so the map's size
    /// follows in-flight passes rather than the cell's total case count.
    case_locks: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    pub(crate) permission_broker: delegation::AcpApprovalBroker,
    pub semaphore: Arc<Semaphore>,
    /// Server-wide request-work admission. Its capacity matches
    /// `max_concurrent_runs`; a request must hold one before it can create a
    /// correlation record or reach any governed effect.
    request_admission: Arc<Semaphore>,
    /// Bounded waiting room for request admission. The fixed limit is
    /// deliberately separate from run capacity: at most this many socket
    /// tasks may wait for 10 seconds, and every further protected request is
    /// refused as `server_busy` without creating durable state.
    request_admission_waiters: Arc<Semaphore>,
    /// SFWP request-correlation store (Task 3): answers `request.get_status`
    /// across reconnects.
    pub(crate) correlation: RequestCorrelationStore,
    /// Serializes check-and-bind for one request id. The cell lock guarantees
    /// this server is the only process writer; this mutex closes the remaining
    /// same-process race between concurrent socket connections.
    correlation_admission: Mutex<()>,
    /// The single durable SFWP events ledger; its `entry_ulid` is the event
    /// cursor. F-24: shared behind an `Arc` and accessed from blocking
    /// threads — the ledger's own `flock` serializes concurrent appends, so a
    /// tokio mutex (which used to be held across the blocking append) is not
    /// needed and would stall every publisher/subscriber on one slow fsync.
    events_ledger: Arc<LedgerStream>,
    /// Live SFWP event fan-out. Subscribers ride on top of the durable ledger;
    /// the broadcast is never source truth.
    pub(crate) event_bus: broadcast::Sender<EventFrame>,
}

#[derive(Clone)]
struct DelegationHandle {
    case_id: String,
    cancel: Arc<AtomicBool>,
    requested: Arc<AtomicBool>,
}

#[derive(Serialize)]
struct RecoveredDelegationEvidence<'a> {
    #[serde(flatten)]
    evidence: &'a TranscriptEvidence,
    case_id: &'a str,
    item_id: &'a str,
}

#[derive(Serialize)]
struct RecoveredDelegationSettlement<'a> {
    #[serde(flatten)]
    settlement: &'a SettlementEvent,
    case_id: &'a str,
    item_id: &'a str,
}

#[derive(Serialize)]
struct RecoveredAcpSession<'a> {
    version: &'static str,
    case_id: &'a str,
    run_id: &'a str,
    plan_item_id: &'a str,
    endpoint_ref: &'a str,
    continuation_key: &'a str,
    protocol_version: u32,
}

impl ServerState {
    pub fn new(config: ServerConfig) -> Result<Self, ForgeError> {
        Self::new_with_continuation_entropy(config, |seed| getrandom::fill(seed).map_err(|_| ()))
    }

    fn new_with_continuation_entropy<F>(
        config: ServerConfig,
        fill_entropy: F,
    ) -> Result<Self, ForgeError>
    where
        F: FnOnce(&mut [u8; 32]) -> Result<(), ()>,
    {
        config.validate().map_err(ForgeError::Input)?;
        let mut seed = zeroize::Zeroizing::new([0u8; 32]);
        fill_entropy(&mut seed).map_err(|_| {
            ForgeError::Internal("continuation signing key entropy unavailable".into())
        })?;
        // `seed` is zeroized on drop; the key zeroizes itself likewise.
        let continuation_signing_key = sea_forge_ledger::signing::SigningKey::from_bytes(&seed);
        drop(seed);
        let correlation = RequestCorrelationStore::open(&config.root)?;
        recover_interrupted_appends(&config.root, &correlation)?;
        recover_cancelled_delegations(&config)?;
        // A SWE_SEED declaration may have been appended directly (out of
        // process) while the server was absent; join it against any
        // harvested evidence before this server accepts new work (M16 T18).
        swe_seed_reconciliation::reconcile_all_cases(&config.root)?;
        let max = config.max_concurrent_runs;
        // #117 D4: admission identity is actor-scoped. Re-key any older ledger and correlation
        // record from the actor it recorded, or refuse to start; there is no dual-read path.
        request_admission_claim::migrate(&config.root, &correlation)?;
        // A process crash can leave a correlation record pending after it was
        // lawfully admitted. Settle that request as interrupted before serving
        // retries; otherwise the same id is either a duplicate risk or a
        // permanent pending lie after restart.
        correlation.settle_interrupted_requests()?;
        let events_ledger = sfwp::events::open_events_ledger(&config.root)?;
        let (event_bus, _) = broadcast::channel::<EventFrame>(256);
        // F-21: rebuild the in-memory `cases` map from disk at startup. Without
        // this, a restart answers `"case not found"` on the `status` verb for
        // every pre-restart case even though disk-backed `case.list` shows it.
        // `exit_code`/`run_dir` are re-derived per-dispatch and are not
        // reconstructible from the single `case.json` row, so they start `None`
        // (the map is a liveness cache; `case.list` remains disk authority).
        let mut cases = HashMap::new();
        for row in sfwp::case_views::list(&config.root).cases {
            cases.insert(
                row.case_id.clone(),
                CaseEntry {
                    case_id: row.case_id,
                    state: row.case_state,
                    exit_code: None,
                    run_dir: None,
                },
            );
        }
        Ok(Self {
            root: config.root.clone(),
            continuation_signing_key,
            config: std::sync::RwLock::new(Arc::new(config)),
            cases: Mutex::new(cases),
            delegations: Mutex::new(HashMap::new()),
            case_locks: Mutex::new(HashMap::new()),
            permission_broker: delegation::AcpApprovalBroker::default(),
            semaphore: Arc::new(Semaphore::new(max)),
            request_admission: Arc::new(Semaphore::new(max)),
            request_admission_waiters: Arc::new(Semaphore::new(
                REQUEST_ADMISSION_WAIT_QUEUE_CAPACITY,
            )),
            correlation,
            correlation_admission: Mutex::new(()),
            events_ledger: Arc::new(events_ledger),
            event_bus,
        })
    }

    /// Append an event to the durable events ledger and fan it out on the live
    /// broadcast channel. The `cursor` on the returned frame is the emitting
    /// ledger entry's `entry_ulid`. `SendError` (no active subscribers) is not
    /// an error and is ignored.
    pub(crate) async fn publish_event(
        &self,
        kind: &str,
        case_id: Option<&str>,
        run_id: Option<&str>,
        detail: serde_json::Value,
    ) -> Result<EventFrame, ForgeError> {
        // F-24: the append does flock + fsync + a tail scan — blocking work
        // belongs on a blocking thread, never on a tokio worker.
        let ledger = Arc::clone(&self.events_ledger);
        let kind = kind.to_string();
        let case_id = case_id.map(str::to_owned);
        let run_id = run_id.map(str::to_owned);
        let frame = tokio::task::spawn_blocking(move || {
            sfwp::events::append_event(
                &ledger,
                &kind,
                case_id.as_deref(),
                run_id.as_deref(),
                detail,
            )
        })
        .await
        .map_err(|error| ForgeError::Internal(format!("events append task panic: {error}")))??;
        let _ = self.event_bus.send(frame.clone());
        Ok(frame)
    }

    /// Snapshot the durable events for gap recovery (`events.get_range`).
    pub(crate) async fn events_get_range(
        &self,
        from_cursor: Option<&str>,
        to_cursor: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<EventFrame>, ForgeError> {
        let ledger = Arc::clone(&self.events_ledger);
        let from_cursor = from_cursor.map(str::to_owned);
        let to_cursor = to_cursor.map(str::to_owned);
        tokio::task::spawn_blocking(move || {
            sfwp::events::get_range(&ledger, from_cursor.as_deref(), to_cursor.as_deref(), limit)
        })
        .await
        .map_err(|error| ForgeError::Internal(format!("events read task panic: {error}")))?
    }

    /// Replay durable events after a cursor for a subscribe catch-up burst.
    pub(crate) async fn events_replay_after(
        &self,
        from_cursor: Option<&str>,
    ) -> Result<Vec<EventFrame>, ForgeError> {
        let ledger = Arc::clone(&self.events_ledger);
        let from_cursor = from_cursor.map(str::to_owned);
        tokio::task::spawn_blocking(move || {
            sfwp::events::replay_after(&ledger, from_cursor.as_deref())
        })
        .await
        .map_err(|error| ForgeError::Internal(format!("events replay task panic: {error}")))?
    }

    /// The current configuration snapshot.
    ///
    /// Hold the returned `Arc` for the whole of a dispatch: a reload that lands
    /// mid-dispatch swaps the shared slot, and re-reading it partway through
    /// would let one run straddle two configurations.
    pub fn config(&self) -> Arc<ServerConfig> {
        // A panic while *reading* a config snapshot cannot have left it torn —
        // the `Arc` is swapped whole — so a poisoned lock is recoverable here
        // and failing the request instead would be strictly worse.
        Arc::clone(&self.config.read().unwrap_or_else(|e| e.into_inner()))
    }

    /// Re-read `server.yaml` between dispatches and atomically swap the live
    /// snapshot (§8.4).
    ///
    /// An invalid file leaves the previous snapshot in place untouched — the
    /// swap only happens after the load and validation both succeed, so there
    /// is no window in which the server runs on a half-applied configuration.
    /// The caller is responsible for the operator-visible `invalid_reload_error`
    /// event on `Err`.
    ///
    /// An *absent* file is a no-op, not a reset. `ServerConfig::load` answers
    /// `Ok(default)` for a missing path because that is the correct answer at
    /// startup — a first run has no file and should get defaults. Applying that
    /// same answer to a reload would mean that deleting `server.yaml` on a
    /// running cell silently reverted every setting to its default, which is a
    /// fail-open of exactly the kind §8.4 exists to prevent. Nothing to re-read
    /// means nothing to change.
    pub fn reload_config(&self) -> Result<Arc<ServerConfig>, ReloadError> {
        let config_path = self.root.join("server.yaml");
        if !config_path.exists() {
            tracing::debug!(
                config_path = %config_path.display(),
                "no server.yaml to reload; keeping the current configuration"
            );
            return Ok(self.config());
        }
        let mut next = ServerConfig::load(&config_path).map_err(ReloadError::invalid)?;
        // The cell is fixed at startup. A `root:` or `socket_path:` key that
        // drifted into the file cannot move a running server's records or
        // socket out from under its own connections and in-flight runs.
        next.root = self.root.clone();
        next.socket_path = self.config().socket_path.clone();
        // The published `<socket file name>.ledger-trust.json` names the startup key; a reload cannot swap the signer under it.
        next.ledger_signing = self.config().ledger_signing.clone();
        // F30: the Windows server pipe's DACL admits the SIDs it was built with
        // at startup and cannot be rebuilt live. A reload that changes that set
        // would half-apply the identity bindings, so it is refused instead. The
        // active snapshot keeps the startup set (every change is refused), so
        // comparing against it is the same as comparing against startup.
        #[cfg(windows)]
        if crate::config::reload_changes_pipe_admission(&self.config(), &next) {
            return Err(ReloadError {
                error_class: Some(crate::config::IDENTITY_RELOAD_REQUIRES_RESTART),
                message: "server.yaml changes the identity SIDs admitted by the Windows \
                          server pipe, which is fixed at startup; restart the server to apply \
                          this identity change. The previous configuration stays active."
                    .to_string(),
            });
        }

        // The socket's group is applied when the socket is published. A live
        // change would leave the running socket with the old group (or none),
        // so it is refused rather than half-applied.
        if crate::config::reload_changes_socket_gid(&self.config(), &next) {
            return Err(ReloadError {
                error_class: Some(crate::config::SOCKET_GID_RELOAD_REQUIRES_RESTART),
                message: "server.yaml changes socket_gid, which is applied when the socket is \
                          published; restart the server to apply it. The previous configuration \
                          stays active."
                    .to_string(),
            });
        }

        if crate::config::reload_changes_authority_profile(&self.config(), &next) {
            return Err(ReloadError {
                error_class: Some(crate::config::AUTHORITY_PROFILE_RELOAD_REQUIRES_RESTART),
                message: "server.yaml changes authority_profile, which is fixed for the cell's \
                          lifetime; restart the server to apply it. The previous configuration \
                          stays active."
                    .to_string(),
            });
        }

        let next = Arc::new(next);
        *self.config.write().unwrap_or_else(|e| e.into_inner()) = Arc::clone(&next);
        Ok(next)
    }

    pub(crate) async fn begin_planned_delegation(
        &self,
        case_id: String,
        run_id: String,
    ) -> Result<Arc<AtomicBool>, ForgeError> {
        let cancel = Arc::new(AtomicBool::new(false));
        let handle = DelegationHandle {
            case_id,
            cancel: Arc::clone(&cancel),
            requested: Arc::new(AtomicBool::new(false)),
        };
        if self
            .delegations
            .lock()
            .await
            .insert(run_id, handle)
            .is_some()
        {
            return Err(ForgeError::Input("delegation run_id already active".into()));
        }
        Ok(cancel)
    }

    pub(crate) async fn end_delegation(&self, run_id: &str) {
        self.delegations.lock().await.remove(run_id);
    }

    /// Acquire this case's advance lock (T04C). The guard must be held for
    /// the whole of an advance pass — verb or supervisor — so the two writers
    /// serialize their `case-events.jsonl` appends on one case. Lock order
    /// everywhere is: shared run-pool permit → this lock (the supervisor adds
    /// only its own slot semaphore outermost), so no cycle can form.
    pub(crate) async fn acquire_case_lock(
        &self,
        case_id: &str,
    ) -> tokio::sync::OwnedMutexGuard<()> {
        let mutex = {
            let mut map = self.case_locks.lock().await;
            Arc::clone(
                map.entry(case_id.to_owned())
                    .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(()))),
            )
        };
        mutex.lock_owned().await
    }

    /// Drop a case's key-map entry once no pass holds or awaits its lock.
    /// Called by every advance pass right after releasing its guard: if this
    /// is the last reference (only the map's own `Arc` remains) the entry is
    /// removed; a pass that fetched the mutex concurrently keeps the count at
    /// ≥ 2 and either still serializes on the surviving entry or becomes the
    /// last user that prunes. The map therefore never grows past cases with
    /// in-flight (or imminently starting) passes; if a pass is ever cancelled
    /// between release and prune, the lingering entry is removed by that
    /// case's next pass instead.
    pub(crate) async fn prune_case_lock(&self, case_id: &str) {
        let mut map = self.case_locks.lock().await;
        if map
            .get(case_id)
            .is_some_and(|mutex| Arc::strong_count(mutex) == 1)
        {
            map.remove(case_id);
        }
    }
}

/// Recover a cancellation whose control record committed before server loss.
/// HTTP delegations are never resumed: recovery writes the sole terminal
/// rejected/cancelled outcome from ledger truth.
/// A kill between an entry write and its derived `mmr.json` leaves the cache
/// behind `entries.jsonl` (F-04). Repair every ledger from its entries before
/// anything verifies it, or the cell refuses to start ever again. Only crash
/// residue (one torn final record) is quarantined; a corrupt record followed by
/// more data, or a broken chain, makes startup refuse rather than cut history.
///
/// There is one admission ledger for every request the cell ever took. One whose request has its outcome was
/// written whole before that request ran, so only requests still open are looked at here; a damaged claim is
/// refused when it is read.
fn recover_interrupted_appends(
    root: &Path,
    correlation: &RequestCorrelationStore,
) -> Result<(), ForgeError> {
    let ledgers = root.join("ledgers");
    if !ledgers.exists() {
        return Ok(());
    }
    for dir in std::fs::read_dir(&ledgers).map_err(|e| ForgeError::io("read ledgers", e))? {
        let dir = dir.map_err(|e| ForgeError::io("read ledger entry", e))?;
        let name = dir.file_name().to_string_lossy().into_owned();
        if name == "quarantine"
            || !dir
                .file_type()
                .map_err(|e| ForgeError::io("read ledger entry type", e))?
                .is_dir()
            || !dir.path().join("entries.jsonl").exists()
            || (request_admission_claim::scope_key_of(&name)
                .is_some_and(|key| correlation.is_settled(key))
                && std::fs::read(dir.path().join("mmr.json")).is_ok_and(|mmr| {
                    serde_json::from_slice::<sea_forge_ledger::MmrState>(&mmr).is_ok()
                }))
        {
            continue;
        }
        let quarantined =
            LedgerStream::open(root, &name, "sea-forge-server")?.quarantine_incomplete_tail()?;
        if quarantined > 0 {
            tracing::warn!(ledger = %name, quarantined, "quarantined an interrupted ledger tail");
        }
    }
    Ok(())
}

fn recover_cancelled_delegations(config: &ServerConfig) -> Result<(), ForgeError> {
    let ledgers = config.root.join("ledgers");
    if !ledgers.exists() {
        return Ok(());
    }
    for dir in std::fs::read_dir(&ledgers).map_err(|e| ForgeError::io("read ledgers", e))? {
        let dir = dir.map_err(|e| ForgeError::io("read ledger entry", e))?;
        let name = dir.file_name().to_string_lossy().into_owned();
        if !dir
            .file_type()
            .map_err(|e| ForgeError::io("read ledger entry type", e))?
            .is_dir()
            || !name.starts_with("case-")
        {
            continue;
        }
        let ledger = LedgerStream::open(&config.root, &name, "sea-forge-server")?;
        ledger.verify()?;
        let entries = ledger.read_entries()?;
        let mut terminal_runs: std::collections::HashSet<String> = entries
            .iter()
            .filter(|entry| entry.record_kind == "settlement")
            .filter_map(|entry| entry.payload["run_id"].as_str().map(str::to_owned))
            .collect();
        for control in entries
            .iter()
            .filter(|entry| entry.record_kind == "control_request")
        {
            let run = control
                .payload
                .get("run_id")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| ForgeError::Input("invalid cancellation control run_id".into()))?;
            if terminal_runs.contains(run) {
                continue;
            }
            let item_id = control
                .payload
                .get("plan_item_id")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| {
                    ForgeError::Input("invalid cancellation control plan_item_id".into())
                })?;
            let case_id = control
                .payload
                .get("case_id")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| ForgeError::Input("invalid cancellation control case_id".into()))?;
            let plan_path = config.root.join("runs").join(run).join("plan.json");
            let plan: CasePlan = serde_json::from_slice(
                &std::fs::read(&plan_path)
                    .map_err(|e| ForgeError::io("read cancelled delegation plan", e))?,
            )?;
            if plan.case_id != case_id || plan.run_id != run {
                return Err(ForgeError::Input(
                    "cancelled delegation control does not match plan identity".into(),
                ));
            }
            let endpoint_ref = plan
                .items
                .iter()
                .find(|item| item.plan_item_id == item_id)
                .and_then(|item| item.operations.first())
                .and_then(|operation| match operation {
                    sea_forge_core::types::Operation::AgentTask { endpoint_ref, .. } => {
                        Some(endpoint_ref.as_str())
                    }
                    _ => None,
                })
                .ok_or_else(|| {
                    ForgeError::Input("cancelled delegation plan missing agent_task".into())
                })?;
            let evidence = TranscriptEvidence {
                run_id: run.into(),
                endpoint_ref: endpoint_ref.into(),
                turns_used: 0,
                termination: DelegationTermination::Cancelled,
                transcript_sha256: sea_forge_agent::transcript_sha256(&[]),
                summary: TranscriptSummary {
                    turn_count: 0,
                    tool_calls: 0,
                    final_excerpt: String::new(),
                },
                artifact_ref: None,
                harvested_refs: vec![],
            };
            let evidence_ref = agent_probe::commit_view(
                &ledger,
                "agent_task_evidence",
                vec![case_id.into(), run.into(), item_id.into()],
                &RecoveredDelegationEvidence {
                    evidence: &evidence,
                    case_id,
                    item_id,
                },
                &config
                    .root
                    .join("runs")
                    .join(run)
                    .join("transcript-evidence.json"),
                vec![control.entry_ulid.clone()],
            )?;
            let settlement = SettlementEvent {
                version: "0.2".into(),
                settlement_id: random_id("set")?,
                run_id: run.into(),
                status: SettlementStatus::Rejected,
                basis: vec!["cancelled".into()],
                review_required: false,
                settled_at: sea_forge_core::timefmt::now_rfc3339(),
                criteria_ref: None,
            };
            agent_probe::commit_view(
                &ledger,
                "settlement",
                vec![case_id.into(), run.into(), item_id.into()],
                &RecoveredDelegationSettlement {
                    settlement: &settlement,
                    case_id,
                    item_id,
                },
                &config.root.join("runs").join(run).join("settlement.json"),
                vec![evidence_ref.entry_ulid().into()],
            )?;
            terminal_runs.insert(run.into());
        }

        for permission in entries
            .iter()
            .filter(|entry| entry.record_kind == "permission_request")
        {
            let run = permission.payload["run_id"]
                .as_str()
                .ok_or_else(|| ForgeError::Input("invalid ACP permission run_id".into()))?;
            if terminal_runs.contains(run) {
                continue;
            }
            let case_id = permission.payload["case_id"]
                .as_str()
                .ok_or_else(|| ForgeError::Input("invalid ACP permission case_id".into()))?;
            let item_id = permission.payload["plan_item_id"]
                .as_str()
                .ok_or_else(|| ForgeError::Input("invalid ACP permission item_id".into()))?;
            let continuation_key = permission.payload["session_id"]
                .as_str()
                .ok_or_else(|| ForgeError::Input("invalid ACP permission session_id".into()))?;
            let plan_path = config.root.join("runs").join(run).join("plan.json");
            let plan: CasePlan = serde_json::from_slice(
                &std::fs::read(&plan_path)
                    .map_err(|error| ForgeError::io("read orphaned ACP plan", error))?,
            )?;
            if plan.case_id != case_id || plan.run_id != run {
                return Err(ForgeError::Input(
                    "orphaned ACP permission does not match plan identity".into(),
                ));
            }
            let endpoint_ref = plan
                .items
                .iter()
                .find(|item| item.plan_item_id == item_id)
                .and_then(|item| item.operations.first())
                .and_then(|operation| match operation {
                    sea_forge_core::types::Operation::AgentTask { endpoint_ref, .. } => {
                        Some(endpoint_ref.as_str())
                    }
                    _ => None,
                })
                .ok_or_else(|| ForgeError::Input("orphaned ACP plan missing agent task".into()))?;
            let session_ref = agent_probe::commit_view(
                &ledger,
                "acp_session",
                vec![case_id.into(), run.into(), item_id.into()],
                &RecoveredAcpSession {
                    version: "0.2",
                    case_id,
                    run_id: run,
                    plan_item_id: item_id,
                    endpoint_ref,
                    continuation_key,
                    protocol_version: sea_forge_agent::ACP_PROTOCOL_VERSION,
                },
                &config.root.join("runs").join(run).join("acp-session.json"),
                vec![permission.entry_ulid.clone()],
            )?;
            let evidence = TranscriptEvidence {
                run_id: run.into(),
                endpoint_ref: endpoint_ref.into(),
                turns_used: 0,
                termination: DelegationTermination::AcpDisconnect,
                transcript_sha256: sea_forge_agent::transcript_sha256(&[]),
                summary: TranscriptSummary {
                    turn_count: 0,
                    tool_calls: 0,
                    final_excerpt: String::new(),
                },
                artifact_ref: None,
                harvested_refs: vec![],
            };
            let evidence_ref = agent_probe::commit_view(
                &ledger,
                "agent_task_evidence",
                vec![case_id.into(), run.into(), item_id.into()],
                &RecoveredDelegationEvidence {
                    evidence: &evidence,
                    case_id,
                    item_id,
                },
                &config
                    .root
                    .join("runs")
                    .join(run)
                    .join("transcript-evidence.json"),
                vec![
                    permission.entry_ulid.clone(),
                    session_ref.entry_ulid().into(),
                ],
            )?;
            let settlement = SettlementEvent {
                version: "0.2".into(),
                settlement_id: random_id("set")?,
                run_id: run.into(),
                status: SettlementStatus::Rejected,
                basis: vec!["acp_disconnect".into()],
                review_required: false,
                settled_at: sea_forge_core::timefmt::now_rfc3339(),
                criteria_ref: None,
            };
            agent_probe::commit_view(
                &ledger,
                "settlement",
                vec![case_id.into(), run.into(), item_id.into()],
                &RecoveredDelegationSettlement {
                    settlement: &settlement,
                    case_id,
                    item_id,
                },
                &config.root.join("runs").join(run).join("settlement.json"),
                vec![evidence_ref.entry_ulid().into()],
            )?;
            terminal_runs.insert(run.into());
        }
    }
    Ok(())
}

/// NDJSON request envelope.
///
/// SFWP (Task 3) is layered additively per ADR-003: new methods are new
/// `verb`-tagged variants (`system_hello`, `events_subscribe`, ...), never a
/// nested wrapper frame and never a reshape of the existing verbs. Old clients
/// omitting the new verbs keep working; old servers reject unknown verbs
/// cleanly (serde unknown-variant). The optional `request_id`/`preconditions`
/// fields added to protected verbs are `#[serde(default)]`, so old clients that
/// omit them still parse. See `sfwp::mod` for the full seam rationale.
#[derive(Deserialize)]
#[serde(tag = "verb")]
#[serde(rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum Request {
    Submit {
        #[serde(flatten)]
        payload: SubmitPayload,
        #[serde(default)]
        request_id: Option<String>,
    },
    Status {
        case_id: String,
    },
    Approve {
        case_id: String,
        approval_id: String,
        #[serde(default)]
        note: Option<String>,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        preconditions: Option<sfwp::precondition::Precondition>,
    },
    Reject {
        case_id: String,
        approval_id: String,
        #[serde(default)]
        note: Option<String>,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        preconditions: Option<sfwp::precondition::Precondition>,
    },
    /// CEP `authority_request` envelope from Cognate (migration Stage 6).
    /// The reply carries a CEP `authority_decision` envelope. `request_id`
    /// is the caller's operation id: replays return the recorded decision.
    AuthorityRequest {
        envelope: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Read-only preview of what `authority_request` would decide for the same envelope as the same
    /// verified caller. **Not an authority claim**: nothing is recorded (no ledger entry, no directory,
    /// no approval use), the reply says `authority_claim: false, committed: false`, and no verb accepts
    /// it as authority input. No `request_id`: there is nothing to replay (a stray one binds nothing).
    /// Read-only means no authority-ledger write. Transport authentication is audited for every protected
    /// verb by design, so a delegated preview still appends its delegation audit record; a preview over a
    /// direct verified socket appends nothing. A workload-authenticated connection is refused
    /// (`authority_preview_refused_for_workload`) before its single-use grant is consumed. An older server answers
    /// `unknown verb`; clients treat that as `indeterminate`, never as allow.
    AuthorityPreview {
        envelope: serde_json::Value,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Resolve a Cognate escalation (migration Stage 7). `resolution` is `approved` or `rejected`;
    /// policy decides whether the verified actor may. `request_id` makes the resolution replayable.
    AuthorityApproval {
        approval_id: String,
        resolution: String,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Every Cognate escalation that can be approved and where it stands. Read-only.
    AuthorityApprovals,
    /// Every allowed world transition, read back from the ledger. Read-only (Stage 10).
    AuthorityTransitions,
    /// Promote a candidate world through the approval-gated `semantic_change` transition and record
    /// the pin (WP-18). `proposal` and `matrix` are RealityTrace's revision proposal and regression
    /// matrix; `envelope` is the CEP `authority_request` naming the approval. The approval must be
    /// bound to the proposal digest (`claims.proposal_digest`).
    AuthorityPromote {
        proposal: serde_json::Value,
        matrix: serde_json::Value,
        envelope: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Re-pin the cell to a world it was pinned to before, through the same gated transition (WP-18).
    AuthorityRepin {
        to_world_ref: String,
        reason: String,
        envelope: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// The current pin, its history and the retained refused attempts. Read-only (WP-18).
    AuthorityPin,
    /// Submit a RealityTrace-derived CEP `evidence_packet` for an operation SEA-Forge allowed (Stage 8).
    /// Records evidence; settles nothing.
    AuthorityEvidence {
        envelope: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Settle an operation from the evidence committed for it, against the criteria bound at decision time.
    /// An optional `criterion_evidence` carries the qualified observation's evidence chain (#212) and an
    /// optional `comparison_evidence` the frozen experiment declaration with its linked settled rounds
    /// (#228); when present, SEA-Forge evaluates a criterion decision against the criterion admitted at
    /// allow and/or the frozen comparison rule over the linked inputs.
    AuthoritySettle {
        operation_id: String,
        #[serde(default)]
        criterion_evidence: Option<serde_json::Value>,
        #[serde(default)]
        comparison_evidence: Option<serde_json::Value>,
        #[serde(default)]
        artifact_registration: Option<serde_json::Value>,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Settle through the same authority and return only a committed receipt projection.
    AuthoritySettleReceipt {
        operation_id: String,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Record the closure of an obligation's window: SEA-Forge reads RealityTrace's ledger head (C) itself
    /// and stamps the closure with its own clock (Horizon HORIZON-001 1.1.0, REQ-NAV-012).
    AuthorityClosure {
        operation_id: String,
        discrimination_observation_id: String,
        #[serde(default)]
        verification_observation_ids: Vec<String>,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Record a loss of qualification for evidence a governed decision later relies on (#223,
    /// Q44/Q48). The fact is appended to the existing authority ledger, linked to the affected
    /// evidence, and refuses future reliance on it at admission. `request_id` makes the append
    /// replayable; a duplicate delivery commits the same record.
    AuthorityQualificationLoss {
        /// The affected evidence reference: `{owner, kind, identity, revision}`.
        evidence: serde_json::Value,
        /// `stale`, `missing` or `invalid`.
        state: String,
        reason: String,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    AgentList,
    AgentProbe {
        endpoint: String,
        prompt: String,
        #[serde(default)]
        model: Option<String>,
        #[serde(default = "default_policy")]
        policy: String,
        #[serde(default = "default_entity")]
        entity: String,
        #[serde(default = "default_process")]
        process: String,
        /// Optional caller correlation for a governed probe. A supplied value
        /// makes a post-admission timeout recoverable through request.get_status.
        #[serde(default)]
        request_id: Option<String>,
    },
    Delegate {
        /// The case the delegation belongs to (required since WP-21: the server
        /// resolves the case template from it, never from a tag).
        case_id: String,
        /// Field Case: the episode this delegation executes (README §7).
        #[serde(default)]
        episode_ref: serde_json::Value,
        /// Field Case: `assign:<case_id>:<plan_item_id>:<n>:<k>`.
        #[serde(default)]
        assignment_id: Option<String>,
        /// Field Case: the approved assignment (`assignment-binding.v1`
        /// `AssignmentApproval`: explicit domain_meaning and the five SOP 5.1
        /// currency ceilings; WP-23). Required on a Field Case delegate.
        #[serde(default)]
        assignment: Option<serde_json::Value>,
        endpoint: String,
        instruction: String,
        #[serde(default)]
        run_id: Option<String>,
        #[serde(default)]
        model: Option<String>,
        max_turns: u32,
        #[serde(default)]
        token_budget: Option<u64>,
        #[serde(default)]
        criteria: sea_forge_core::types::SettlementCriteria,
        #[serde(default = "default_policy")]
        policy: String,
        #[serde(default = "default_entity")]
        entity: String,
        #[serde(default = "default_process")]
        process: String,
        #[serde(default)]
        request_id: Option<String>,
    },
    CancelDelegation {
        run_id: String,
        #[serde(default = "default_policy")]
        policy: String,
        #[serde(default = "default_entity")]
        entity: String,
        #[serde(default = "default_process")]
        process: String,
        #[serde(default)]
        request_id: Option<String>,
    },
    /// Thoth self-disclosure ask (M11 T14B). Dispatches to the same
    /// `sea_forge_thoth::service::ask` the CLI adapter calls, via
    /// `spawn_blocking` — one shared governance path, no server-side answer
    /// engine. Added additively per ADR-003; an old server rejects this tag
    /// cleanly (unknown enum variant), never silently misrouting it.
    Ask {
        kind: String,
        subject: String,
        #[serde(default = "default_purpose")]
        purpose: String,
        #[serde(default)]
        case: Option<String>,
        /// Scope the question is asked in: `owner`, `global` or `client:<id>`. Required;
        /// the answer draws only on that scope plus `global`.
        scope: String,
        /// Who is asking. Named `actor_id` rather than `actor` because SF-005
        /// claimed `actor` for the identity block `{actor_id, role}` that every
        /// protected verb carries — and `ask` is protected. Two fields of
        /// different types under one wire name meant the identity gate could
        /// not parse this request's block, so `ask` was refused on every real
        /// socket while the suite stayed green (its tests call `handle_request`
        /// directly, below the gate).
        ///
        /// Ignored when the gate resolved an actor: a caller does not get to
        /// ask questions as someone else.
        #[serde(default = "default_entity", alias = "asker")]
        actor_id: String,
    },

    // --- SFWP additive methods (Task 3, ADR-003) ------------------------
    /// Negotiate protocol version and discover implemented methods.
    SystemHello {
        protocol_version: String,
        #[serde(default)]
        client: Option<String>,
    },
    /// Return the method catalog with each method's interaction class.
    SystemDescribe,
    /// Return generated schema references (optionally scoped to one method).
    SystemGetSchema {
        #[serde(default)]
        method: Option<String>,
    },
    /// Recover the status/outcome of a prior correlated request.
    RequestGetStatus {
        request_id: String,
        /// An audit lookup names the actor that admitted the request (#117 D4). Absent: the caller's own
        /// request. The audit grant is evaluated for the caller; the answer is the disclosure allowlist only.
        #[serde(default)]
        owner_actor_id: Option<String>,
    },
    /// Read-only lookup of the committed settlement receipt projection and signed ledger proof
    /// for an already-settled operation. Never settles an unsettled operation.
    SettlementProofGet {
        operation_id: String,
    },
    /// Subscribe to live events; optionally replay from a durable cursor first.
    EventsSubscribe {
        #[serde(default)]
        from_cursor: Option<String>,
    },
    /// Drop the live event subscription for this connection.
    EventsUnsubscribe,
    /// Deterministic bounded read of durable events (gap recovery).
    EventsGetRange {
        #[serde(default)]
        from_cursor: Option<String>,
        #[serde(default)]
        to_cursor: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    },
    /// Read-only readiness projection (Task 5). Inspect method: shapes proven
    /// self-model/endpoint truth into a view; introduces no new truth, mutates
    /// nothing. `intended_operation` foregrounds the capabilities that operation
    /// depends on (operation-sensitivity).
    ReadinessGet {
        #[serde(default)]
        intended_operation: Option<sfwp::readiness::IntendedOperation>,
    },
    /// Read-only identity projection (SF-005). Reports which actors *this*
    /// connection may claim, so a client can display a resolved identity and
    /// pick an actor instead of inventing one. Answered in `dispatch_bounded`
    /// rather than `handle_request` because it is the only inspect verb whose
    /// answer depends on the connection's peer credential.
    IdentityGet,
    /// Case-authoring inspect methods (Task 6, ADR-003). `entry_options` lists
    /// materialized templates; `preflight` is an audit-only dry run of
    /// `validate_proposal` over an instantiated draft — neither creates a
    /// case, run, or ledger.
    CaseEntryOptions,
    CasePreflight {
        #[serde(flatten)]
        params: sfwp::case::PreflightParams,
    },
    /// Case-authoring protected command (Task 6, ADR-003). Envelopes the
    /// existing `case_dispatch::submit` path: instantiates `template_ref` +
    /// `params` into a `CasePlan` (the same way `case.preflight` did), checks
    /// `preconditions` against the template's *current* bytes, and on match
    /// delegates to the same `commit_plan` helper `Submit` uses — one
    /// governance path, no forked commit logic. On a stale precondition, no
    /// case is created and a structured `rejected_as_stale` body is returned.
    CaseCommit {
        template_ref: String,
        #[serde(default)]
        params: std::collections::BTreeMap<String, String>,
        #[serde(default = "default_policy")]
        policy: String,
        #[serde(default = "default_entity")]
        entity: String,
        #[serde(default = "default_process")]
        process: String,
        #[serde(default = "default_timeout")]
        timeout: u64,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        preconditions: Option<sfwp::precondition::Precondition>,
    },
    /// Case-navigation inspect methods (Task 7, ADR-003). Read-only projections
    /// over committed case records — `case.json`, `plan.json`, per-run
    /// `settlement.json`, and the case's own `case-events.jsonl`. None creates
    /// a case, run, or ledger entry; see `sfwp::case_views`.
    CaseList,
    CaseGetOverview {
        case_id: String,
    },
    CaseGetHorizon {
        case_id: String,
    },
    /// List approvals awaiting a decision (Task 7, ADR-003). Read-only
    /// projection over the approvals journal; see `sfwp::approvals`.
    ApprovalList {
        #[serde(default)]
        case_id: Option<String>,
    },
    /// Resolve one approval. A thin envelope over the *same* `decide` path
    /// `Approve`/`Reject` use — including its precondition check and its
    /// correlated-outcome recording — so there is exactly one place an
    /// approval decision can be made. `decision` selects the arm; an
    /// unrecognized value is refused rather than defaulted, because guessing
    /// between approve and reject is never a safe default.
    ApprovalDecide {
        case_id: String,
        approval_id: String,
        decision: String,
        #[serde(default)]
        note: Option<String>,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        preconditions: Option<sfwp::precondition::Precondition>,
    },
    /// Run-record inspect methods (Task 8, ADR-003). Read-only projections over
    /// `<root>/runs/<run_id>/*` — the resolution target for the run ids the
    /// case, horizon, approval, and event views already emit. Neither creates a
    /// run or ledger entry; see `sfwp::run_views`.
    RunList {
        #[serde(default)]
        case_id: Option<String>,
    },
    RunGet {
        run_id: String,
    },
    /// Asset-catalog inspect method (Task 9, ADR-003). Read-only projection
    /// over materialized templates, configured agent endpoints, and the
    /// extension registry, with each endpoint's standing derived from the probe
    /// records rather than asserted. Creates nothing; see `sfwp::assets`.
    AssetList,
    /// Delegation job-contract inspect method (Task 10, ADR-003). Projects the
    /// contract a `delegate` with these exact inputs would run under — resolved
    /// model, caps, timeout, retention, and the authority action that *will be*
    /// submitted. It commits nothing and decides nothing: see
    /// `sfwp::delegation_preview` for why a preview verdict would be an
    /// authority claim with no record behind it.
    DelegationPreview {
        #[serde(flatten)]
        params: sfwp::delegation_preview::DelegationPreviewParams,
    },
    /// Delegation roster inspect method (Task 11, ADR-003). Joins the server's
    /// live delegation handles with the committed run records so the already-
    /// reachable `cancel_delegation` verb finally has enumerable targets.
    /// Creates nothing; see `sfwp::delegations` for why a run with neither a
    /// handle nor a settlement is reported as unresolved rather than guessed at.
    DelegationList,
    /// Case mutation and execution verbs (T04, ADR-003). Each envelopes the
    /// shared `case_ops` library the CLI calls, in-process on a blocking
    /// thread, attributed to the identity-gate-verified actor. Every append
    /// to the case's trace publishes an EventFrame (see `sfwp::case_mutations`).
    CaseAddItem {
        case_id: String,
        /// The discretionary item to propose. `proposed_by` is overwritten
        /// with the verified actor; the item still passes the library's
        /// `validate_proposal` and cycle checks before any write.
        item: sea_forge_core::types::PlanItem,
        #[serde(default = "default_policy")]
        policy: String,
        #[serde(default)]
        request_id: Option<String>,
        /// Run the same checks and return the item that would be added plus a
        /// `plan:<case_id>` digest of the resulting plan; commit nothing. A
        /// dry run does not consume `request_id`.
        #[serde(default)]
        dry_run: bool,
        /// Refuse with `rejected_as_stale` unless the plan the add would leave
        /// behind still matches the caller's `plan:<case_id>` digest.
        #[serde(default)]
        preconditions: Option<sfwp::precondition::Precondition>,
    },
    /// Field Case record append (WP-14, `contracts/fde/case-record-append.v1.json`).
    /// `kind`, `payload` and `idempotency_key` are the contract request; they
    /// are validated by the schema registry, so malformed values reach it
    /// as JSON instead of failing deserialization here. The case is addressed
    /// by `case_id`, not by the contract body.
    CaseRecordAppend {
        case_id: String,
        #[serde(default)]
        kind: serde_json::Value,
        #[serde(default)]
        payload: serde_json::Value,
        #[serde(default)]
        idempotency_key: serde_json::Value,
        /// The response-dialect marker (`fde.case-record-append@2`); absent
        /// for a v1 writer. It selects the dialect only (README §6).
        #[serde(default)]
        contract: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
    },
    /// `case.field.get` (WP-21 part B, `contracts/fde/continuation.v1.json`): the
    /// Field Case document of a case and its revision. A read; the actor is
    /// required.
    CaseFieldGet {
        case_id: String,
        #[serde(default)]
        request_id: Option<String>,
    },
    /// `case.continuation`: the SOP 10.1 read model, computed on every read.
    CaseContinuation {
        case_id: String,
        #[serde(default)]
        request_id: Option<String>,
    },
    /// `assignment_binding_get` (WP-23, `assignment-binding.v1`): the joined
    /// binding of a recorded assignment, served only to the link's delegate or
    /// delegator (anyone else gets the unknown-assignment answer).
    AssignmentBindingGet {
        case_id: String,
        assignment_id: String,
        #[serde(default)]
        request_id: Option<String>,
    },
    /// `assignment_delegate_admit` (#226 L1, Route A R1): record-only delegate
    /// admission. Validates and freezes exactly like a Field Case `delegate`
    /// (the approved `assignment`, the frozen episode, the adoptable problem)
    /// and writes the link, the admitted run record and the binding — naming
    /// `delegate_principal` (a provisionable Workbench agent actor id) as the
    /// link's delegate — but executes nothing: no broker call, no sandbox
    /// command. Re-admission with the identical approval returns the recorded
    /// binding and writes nothing. A durable mutation: `request_id` is
    /// required and an identical retry returns the recorded outcome.
    AssignmentDelegateAdmit {
        case_id: String,
        /// Field Case: the episode this admission binds (README §7).
        #[serde(default)]
        episode_ref: serde_json::Value,
        /// Field Case: `assign:<case_id>:<plan_item_id>:<n>:<k>`.
        #[serde(default)]
        assignment_id: Option<String>,
        /// The approved assignment (`assignment-binding.v1`
        /// `AssignmentApproval`). Required on a Field Case admission.
        #[serde(default)]
        assignment: Option<serde_json::Value>,
        /// The Brief's instruction (the bound brief's `instruction`).
        instruction: String,
        /// The Workbench agent principal the admitted link names as its
        /// delegate, verbatim (`^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`).
        delegate_principal: String,
        #[serde(default)]
        request_id: Option<String>,
    },
    CaseReopen {
        case_id: String,
        #[serde(default = "default_policy")]
        policy: String,
        /// Why the case is being reopened; recorded on the `CaseReopened` event when present.
        #[serde(default)]
        reason: Option<String>,
        #[serde(default)]
        request_id: Option<String>,
    },
    CaseTerminate {
        case_id: String,
        reason: String,
        #[serde(default = "default_policy")]
        policy: String,
        #[serde(default)]
        request_id: Option<String>,
    },
    /// Advances a case: computes ready actions via the case engine and runs
    /// enabled SandboxedTask items in-process. The explicit operator verb
    /// (D-3) scopes the same engine to one item.
    CaseAdvance {
        case_id: String,
        /// Field Case: the episode this advance executes (README §7).
        #[serde(default)]
        episode_ref: serde_json::Value,
        /// Field Case: items to skip or complete without executing anything.
        #[serde(default)]
        transition_items: serde_json::Value,
        #[serde(default = "default_policy")]
        policy: String,
        #[serde(default = "default_timeout")]
        timeout: u64,
        #[serde(default)]
        request_id: Option<String>,
    },
    ItemExecute {
        case_id: String,
        item_id: String,
        /// Field Case: the episode this execution belongs to (README §7).
        #[serde(default)]
        episode_ref: serde_json::Value,
        #[serde(default = "default_policy")]
        policy: String,
        #[serde(default = "default_timeout")]
        timeout: u64,
        #[serde(default)]
        request_id: Option<String>,
    },
    HumanTaskComplete {
        case_id: String,
        item_id: String,
        /// Mandatory: a judgment with no recorded reason is not a governed
        /// completion.
        justification: String,
        #[serde(default = "default_policy")]
        policy: String,
        #[serde(default)]
        request_id: Option<String>,
        /// Optional optimistic-concurrency precondition bundle (same shape as
        /// `approve`, `reject`, `case_commit`, `case_add_item`). Evaluated
        /// under the case lock before any write; returns `rejected_as_stale`
        /// with no side effect when any digest differs.
        #[serde(default)]
        preconditions: Option<sfwp::precondition::Precondition>,
        /// Optional shorthand for pinning `case:<case_id>`'s digest directly.
        /// Equivalent to including `{ref: "case:<case_id>", expected_digest}`
        /// in `preconditions.records`.
        #[serde(default)]
        expected_digest: Option<String>,
    },
    /// Content-addressed artifact fetch by SHA-256 digest, bounded in size.
    /// Read-only projection over evidence records the kernel already
    /// committed; the returned bytes are re-hashed and must match.
    ArtifactGet {
        digest: String,
    },
    /// Hand over work an operator made, so that it can be registered. Records evidence of
    /// the bytes and their submitter; claims no run, verification or settlement.
    ArtifactSubmit {
        submission: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Read-only list of the work products that can be registered.
    ArtifactCandidates,
    /// Register a verified artifact with a mandatory rights profile (IP-2, IP-6).
    ArtifactRegister {
        registration: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Execute a governed artifact-IP stage transition (`synthesize`, `productize`,
    /// `capitalize`, or `demote`) through a settling case (IP-2).
    ArtifactTransition {
        kind: String,
        proposal: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Verify the `artifact-ip` ledger integrity, lineage, and lifecycle state.
    /// Read-only inspect verb (IP-2).
    ArtifactVerify {
        #[serde(default)]
        artifact_id: Option<String>,
    },
    /// Attest a registered artifact's identity through a governed decision (IP-2).
    ArtifactAttest {
        artifact_id: String,
        #[serde(default = "default_ifl_ledger")]
        ledger: String,
        #[serde(default = "default_degraded_mode")]
        degraded_mode: String,
        #[serde(default = "default_requester_role")]
        requester_role: String,
        #[serde(default = "default_approver_role")]
        approver_role: String,
        #[serde(default)]
        degraded_controls: Vec<String>,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Advance a registered artifact's compare-and-swap activation pin (X11).
    ArtifactPin {
        pin: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
        #[serde(default)]
        require_hardened: bool,
    },
    /// Read-only lookup of an artifact's current compare-and-swap activation pin (X11).
    ArtifactPinGet {
        artifact_id: String,
    },
    /// ADR-019: propose an event map and binding for one world.
    EventBindingPropose {
        event_map: serde_json::Value,
        binding: serde_json::Value,
        #[serde(default)]
        request_id: Option<String>,
    },
    /// ADR-019: approve, refuse or withdraw a proposed event binding.
    EventBindingDecide {
        proposal_digest: String,
        decision: sfwp::event_bindings::Decision,
        /// The world's `last_decision` as the decider saw it, if any.
        #[serde(default)]
        expected_decision: Option<String>,
        reason: String,
        #[serde(default)]
        request_id: Option<String>,
    },
    /// Read-only: proposals and decisions per world, without content.
    EventBindingList,
}

fn default_ifl_ledger() -> String {
    "ifl".into()
}

fn default_degraded_mode() -> String {
    "forbidden".into()
}

fn default_requester_role() -> String {
    "operator".into()
}

fn default_approver_role() -> String {
    "R-SO".into()
}

#[derive(Deserialize)]
pub struct SubmitPayload {
    /// The loaded policy a `case.commit` pinned by digest (never deserialized).
    /// Every episode of that dispatch is authorized by it, not by `policy`.
    #[serde(skip)]
    pinned_policy: Option<Arc<AuthorityPolicyBundle>>,
    /// Server-owned dispatch (case_dispatch::submit) requires `plan` and
    /// ignores `intent`; intent-only submit is no longer supported via this
    /// endpoint. The field is retained for deserialization compatibility with
    /// older clients but has no effect on the dispatch path.
    #[serde(default)]
    intent: Option<String>,
    #[serde(default)]
    plan: Option<String>,
    #[serde(default = "default_policy")]
    policy: String,
    #[serde(default = "default_entity")]
    entity: String,
    #[serde(default = "default_process")]
    process: String,
    #[serde(default = "default_timeout")]
    timeout: u64,
    /// The admitted request's correlation id, when the caller supplied one.
    /// Set by the `CaseCommit` arm before dispatch (never deserialized from
    /// client input); `case_dispatch::submit` writes it into the pending
    /// correlation record as the case locator the moment the case id is
    /// minted, so a crash after the durable append can still be reconciled
    /// to its committed outcome at restart (T05 recovery contract).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    correlation_request_id: Option<String>,
}

fn default_policy() -> String {
    "sea-forge-policy.yaml".into()
}
fn default_entity() -> String {
    "operator_local".into()
}
fn default_process() -> String {
    "server".into()
}
fn default_timeout() -> u64 {
    60
}
fn default_purpose() -> String {
    "planning".into()
}

/// `path` with `suffix` appended to its file name (`forge.sock` → `forge.sock.lock`).
///
/// Deliberately not `with_extension`, which would *replace* `.sock` and could
/// collide with an unrelated sibling.
fn suffixed(path: &Path, suffix: &str) -> Result<PathBuf, ForgeError> {
    let name = path.file_name().ok_or_else(|| {
        ForgeError::Input(format!("socket path has no file name: {}", path.display()))
    })?;
    let mut name = name.to_os_string();
    name.push(suffix);
    Ok(path.with_file_name(name))
}

/// The longest suffix `run` appends to the socket path before binding.
/// `.binding` is longer than `.lock`, so budgeting for it covers both.
const LONGEST_SOCKET_SUFFIX: usize = ".binding".len();

/// Reject a socket path that cannot fit in `sockaddr_un.sun_path` *before* the
/// server creates any directory, lock file, or ledger.
///
/// Without this check the kernel rejects the path at `bind()` — several side
/// effects later — with a bare `InvalidInput: path must be shorter than
/// SUN_LEN`, which names neither the offending path nor the fix. A cell root
/// nested a few directories deep is enough to trigger it, so an operator hits
/// this while their configuration looks perfectly reasonable.
///
/// The budget is the platform's `sun_path` capacity, less one byte for the NUL
/// terminator, less the longest suffix appended before binding.
/// Startup preflight for `notify_command` (§8.5): the configured argv0 must
/// exist and be executable.
///
/// This is the one hook whose failure is *deliberately* swallowed at runtime
/// ("failure is logged and ignored — §10.3"), which is right for a transient
/// hook error but wrong for a hook that can never run at all. Without this
/// check a typo in `notify_command` costs the operator every completion
/// notification for the life of the cell, and the only symptom is a log line
/// nobody reads because they are waiting on the notification.
fn check_notify_command(argv: Option<&[String]>) -> Result<(), ForgeError> {
    let Some([program, ..]) = argv else {
        // Unset, or set to an empty argv, which the notify path already skips.
        return Ok(());
    };

    // A bare name is resolved against PATH at spawn time, so resolve it the
    // same way here instead of stat-ing a relative path that would only
    // resolve against the current directory.
    let resolved = if program.contains(std::path::MAIN_SEPARATOR) {
        std::path::Path::new(program).is_file()
    } else {
        std::env::var_os("PATH")
            .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(program).is_file()))
            .unwrap_or(false)
    };

    if resolved {
        return Ok(());
    }
    Err(ForgeError::Input(format!(
        "notify_command argv0 not found: {program}\n\
         Fix or remove `notify_command` in server.yaml. A relative name is \
         resolved against PATH; use an absolute path to pin it."
    )))
}

fn check_socket_path_length(socket_path: &Path) -> Result<(), ForgeError> {
    // `sun_path` is 108 bytes on Linux and 104 on macOS; use the smaller bound
    // so a cell that starts on Linux is not rejected only after moving.
    const SUN_PATH_CAPACITY: usize = 104;
    let budget = SUN_PATH_CAPACITY - 1 - LONGEST_SOCKET_SUFFIX;

    let length = socket_path.as_os_str().as_encoded_bytes().len();
    if length <= budget {
        return Ok(());
    }
    Err(ForgeError::Input(format!(
        "socket path is {length} bytes but a Unix socket allows at most {budget}: {}\n\
         Choose a shorter cell root (SEA_FORGE_ROOT), or point SEA_FORGE_SOCKET at a \
         short path such as /run/user/$UID/sea-forge.sock while keeping records where they are.",
        socket_path.display()
    )))
}

/// A held advisory lock, released explicitly on drop.
///
/// Closing the file is not enough: the lock belongs to the open file, and a
/// child started by any thread holds a copy of it until it execs, so the lock
/// would outlive its owner for that long (#302). A killed process never runs
/// this; the kernel releases the lock when the last copy closes.
#[derive(Debug)]
struct OwnedLock(std::fs::File);

impl Drop for OwnedLock {
    fn drop(&mut self) {
        if let Err(error) = self.0.unlock() {
            tracing::warn!(%error, "release server lock");
        }
    }
}

/// Take an exclusive lifetime lock for the cell root. A socket override must
/// not let two servers mutate the same ledgers through different socket paths.
fn lock_cell_root(root: &Path) -> Result<OwnedLock, ForgeError> {
    std::fs::create_dir_all(root).map_err(|e| ForgeError::io("create server cell root", e))?;
    let lock_path = root.join(".server.lock");
    let lock_file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path)
        .map_err(|e| ForgeError::io("open server cell lock", e))?;
    match lock_file.try_lock() {
        Ok(()) => Ok(OwnedLock(lock_file)),
        Err(std::fs::TryLockError::WouldBlock) => Err(ForgeError::io(
            format!(
                "another sea-forge server already owns cell {}",
                root.display()
            ),
            std::io::Error::new(std::io::ErrorKind::AddrInUse, "server cell lock held"),
        )),
        Err(std::fs::TryLockError::Error(e)) => Err(ForgeError::io("lock server cell", e)),
    }
}

/// Refuse to publish a socket over a non-socket object. Replacing a stale
/// socket inode is safe; replacing an operator's regular file or symlink is not.
fn validate_socket_destination(socket_path: &Path) -> Result<(), ForgeError> {
    let metadata = match std::fs::symlink_metadata(socket_path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(ForgeError::io("inspect server socket destination", error)),
    };
    if metadata.file_type().is_symlink() {
        return Err(ForgeError::Input(format!(
            "refusing to replace symlink configured as server socket: {}",
            socket_path.display()
        )));
    }
    #[cfg(unix)]
    if std::os::unix::fs::FileTypeExt::is_socket(&metadata.file_type()) {
        return Ok(());
    }
    Err(ForgeError::Input(format!(
        "refusing to replace non-socket configured as server socket: {}",
        socket_path.display()
    )))
}

/// Take the exclusive, process-lifetime lock guarding one socket path.
///
/// This is what makes a second server fail instead of silently unlinking a
/// *live* socket: two servers sharing one socket path would both append to the
/// same JSONL ledger and MMR, and the append-only invariant has no
/// cross-process reconciliation for interleaved writers. Uses the same
/// advisory-lock mechanism as the ledger's append stream, so the check is
/// atomic rather than a connect-then-bind race.
///
/// The returned handle must stay in scope for as long as the server runs;
/// dropping it releases the lock.
fn lock_socket_path(socket_path: &Path) -> Result<OwnedLock, ForgeError> {
    let lock_path = suffixed(socket_path, ".lock")?;
    if let Some(parent) = lock_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| ForgeError::io("create server socket directory", e))?;
    }
    let lock_file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path)
        .map_err(|e| ForgeError::io("open server socket lock", e))?;
    match lock_file.try_lock() {
        Ok(()) => Ok(OwnedLock(lock_file)),
        Err(std::fs::TryLockError::WouldBlock) => Err(ForgeError::io(
            format!(
                "another sea-forge server is already listening on {}",
                socket_path.display()
            ),
            std::io::Error::new(std::io::ErrorKind::AddrInUse, "server socket lock held"),
        )),
        Err(std::fs::TryLockError::Error(e)) => Err(ForgeError::io("lock server socket", e)),
    }
}

/// Start the server.
pub async fn run(config: ServerConfig) -> Result<(), Box<dyn std::error::Error>> {
    run_inner(config, None).await
}

/// Run a workload-facing cell whose protected requests require an
/// authority-issued private connection. The public socket remains inspect-only.
/// The receiver belongs to the trusted launcher, never to a workload.
pub async fn run_authenticated(
    config: ServerConfig,
    connections: mpsc::Receiver<workload_connection::AuthenticatedConnection>,
) -> Result<(), Box<dyn std::error::Error>> {
    run_inner(config, Some(connections)).await
}

/// The directories from the state root down to the socket's parent, in order.
/// Empty when the socket is outside the state root or its path is not plain
/// (`.` or `..` components), so no directory is marked traversable by mistake.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn socket_traverse_dirs(root: &Path, socket_path: &Path) -> Vec<PathBuf> {
    let Some(parent) = socket_path.parent() else {
        return Vec::new();
    };
    let Ok(relative) = parent.strip_prefix(root) else {
        return Vec::new();
    };
    if !relative
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)))
    {
        return Vec::new();
    }
    let mut dirs = vec![root.to_path_buf()];
    let mut current = root.to_path_buf();
    for part in relative.components() {
        current.push(part);
        dirs.push(current.clone());
    }
    dirs
}

/// Refuse a socket directory that other local users can write to, unless the sticky bit
/// protects its entries. The socket is bound at a staging name and then chmod/chowned by
/// that name. In a shared directory without the sticky bit, another user can swap the name
/// between the bind and the chmod, so the refusal happens first. A directory that does not
/// exist yet is created owner-only by the caller, so there is nothing to refuse.
#[cfg(unix)]
fn validate_socket_directory_not_shared(socket_path: &Path) -> Result<(), ForgeError> {
    use std::os::unix::fs::PermissionsExt;
    const GROUP_OR_OTHER_WRITE: u32 = 0o022;
    const STICKY: u32 = 0o1000;
    let parent = match socket_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let metadata = match std::fs::metadata(parent) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(ForgeError::io("inspect server socket directory", error)),
    };
    let mode = metadata.permissions().mode();
    if mode & GROUP_OR_OTHER_WRITE != 0 && mode & STICKY == 0 {
        return Err(ForgeError::Input(format!(
            "refusing to publish the server socket in a directory other users can write \
             (no sticky bit): {}",
            parent.display()
        )));
    }
    Ok(())
}

/// Set the staging socket's group and mode before it is published (see `ServerConfig::socket_gid`).
/// Owner-only unless a group was named. With a group, the group is applied first, so the socket is
/// never reachable by anyone outside it.
#[cfg(unix)]
fn apply_socket_publication_mode(
    path: &std::path::Path,
    socket_gid: Option<u32>,
) -> std::io::Result<()> {
    use std::os::unix::fs::{chown, PermissionsExt};
    let mode = match socket_gid {
        None => 0o600,
        Some(gid) => {
            chown(path, None, Some(gid))?;
            0o660
        }
    };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

#[cfg(all(test, unix))]
mod socket_publication_tests {
    use super::{
        apply_socket_publication_mode, socket_traverse_dirs, validate_socket_directory_not_shared,
    };
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::{Path, PathBuf};

    #[test]
    fn socket_group_reaches_the_socket_through_every_directory_on_its_path() {
        let root = Path::new("/state/cell");
        assert_eq!(
            socket_traverse_dirs(root, Path::new("/state/cell/private/server.sock")),
            vec![root.to_path_buf(), PathBuf::from("/state/cell/private")]
        );
        assert_eq!(
            socket_traverse_dirs(root, Path::new("/state/cell/server.sock")),
            vec![root.to_path_buf()]
        );
    }

    #[test]
    fn no_traversal_is_granted_outside_the_state_root_or_through_dot_dot() {
        let root = Path::new("/state/cell");
        assert!(socket_traverse_dirs(root, Path::new("/run/sea/server.sock")).is_empty());
        assert!(
            socket_traverse_dirs(root, Path::new("/state/cell/../other/server.sock")).is_empty()
        );
    }

    #[test]
    fn socket_in_a_directory_others_can_write_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let shared = dir.path().join("shared");
        std::fs::create_dir(&shared).unwrap();
        std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(validate_socket_directory_not_shared(&shared.join("s.sock")).is_err());
    }

    #[test]
    fn sticky_shared_directory_and_owner_only_directory_are_accepted() {
        let dir = tempfile::tempdir().unwrap();
        let sticky = dir.path().join("sticky");
        std::fs::create_dir(&sticky).unwrap();
        std::fs::set_permissions(&sticky, std::fs::Permissions::from_mode(0o1777)).unwrap();
        assert!(validate_socket_directory_not_shared(&sticky.join("s.sock")).is_ok());

        let private = dir.path().join("private");
        std::fs::create_dir(&private).unwrap();
        std::fs::set_permissions(&private, std::fs::Permissions::from_mode(0o711)).unwrap();
        assert!(validate_socket_directory_not_shared(&private.join("s.sock")).is_ok());

        // A directory that does not exist yet is created owner-only by the caller.
        assert!(validate_socket_directory_not_shared(&dir.path().join("absent/s.sock")).is_ok());
    }

    #[test]
    fn default_is_owner_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.binding");
        std::fs::write(&path, b"").unwrap();
        apply_socket_publication_mode(&path, None).unwrap();
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn named_group_gets_group_access_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.binding");
        std::fs::write(&path, b"").unwrap();
        // The test process is a member of its own primary group, so chown to that gid is allowed.
        let own_gid = std::fs::metadata(dir.path()).unwrap().gid();
        apply_socket_publication_mode(&path, Some(own_gid)).unwrap();
        let meta = std::fs::metadata(&path).unwrap();
        assert_eq!(meta.permissions().mode() & 0o777, 0o660);
        assert_eq!(meta.gid(), own_gid);
    }
}

async fn run_inner(
    config: ServerConfig,
    mut authenticated: Option<mpsc::Receiver<workload_connection::AuthenticatedConnection>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let require_workload_auth = authenticated.is_some();
    let socket_path = config.resolved_socket_path();

    // Fail before the first side effect: `ServerState::new` creates the cell's
    // directories and ledgers, so an unbindable socket path must be rejected
    // ahead of it rather than leaving a half-built cell behind.
    config.validate().map_err(ForgeError::Input)?;
    check_socket_path_length(&socket_path)?;
    check_notify_command(config.notify_command.as_deref())?;
    validate_socket_destination(&socket_path)?;

    // Both locks live for the server lifetime. The root lock makes an explicit
    // socket override unable to create a second concurrent writer for one cell.
    let _cell_lock = lock_cell_root(&config.root)?;
    let socket_gid = config.socket_gid;
    // SEC-06 independent of Landlock: everything the control plane creates
    // is owner-only, and an existing tree is remediated before use. Only the
    // root, `runs/`, and (when a socket group is set) the directories on the
    // socket's path stay traverse-only, so isolated workloads reach their run
    // trees by name and the socket group reaches the socket.
    #[cfg(target_os = "linux")]
    {
        sea_forge_sandbox::workload::restrict_creation_mask();
        let mut traverse = vec![config.root.clone(), config.root.join("runs")];
        if socket_gid.is_some() {
            let dirs = socket_traverse_dirs(&config.root, &socket_path);
            if let Some(parent) = dirs.last() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| ForgeError::io("create server socket directory", e))?;
            }
            traverse.extend(dirs);
        }
        let report = sea_forge_sandbox::workload::harden_state_tree(&config.root, &traverse)
            .map_err(ForgeError::from)?;
        tracing::info!(
            directories = report.directories,
            files = report.files,
            skipped = report.skipped.len(),
            "state tree restricted to owner-only"
        );
        for (path, why) in &report.skipped {
            tracing::warn!(
                "state tree entry left unchanged: {} ({why})",
                path.display()
            );
        }
    }
    // After hardening, so an existing root that was group-writable is already owner-only.
    #[cfg(unix)]
    validate_socket_directory_not_shared(&socket_path)?;
    let _socket_lock = lock_socket_path(&socket_path)?;
    // #190 D5: load or create the ledger signing key and publish its public half beside the socket.
    if let Some(signing) = &config.ledger_signing {
        cep_authority::publish_ledger_trust(signing, &socket_path, socket_gid)?;
    }
    {
        let (config, root) = (config.clone(), config.root.clone());
        tokio::task::spawn_blocking(move || cep_authority::preload_worlds(&config, &root)).await?;
    }
    // The case-advance supervisor is opt-in (D-3): capture the startup
    // snapshot before `config` moves into the state. A config reload does
    // not spawn, stop, resize, or re-attribute a running supervisor — that
    // takes a restart, like the cell root itself.
    let supervisor_settings = config.supervisor.clone();
    // SEC-02/08: database session expiry is enforced by the trusted server
    // for its whole lifetime, independent of episodes and issuance.
    // Windows has no Postgres broker: a configured database must refuse startup,
    // never run without its session supervisor.
    #[cfg(windows)]
    if !config.postgres.is_empty() {
        return Err(ForgeError::Input(
            "postgres resources require the Linux database broker; this host cannot supervise them (workload_isolation_unavailable)".into(),
        )
        .into());
    }
    #[cfg(target_os = "linux")]
    let _database_supervisors = config
        .postgres
        .iter()
        .map(|resource| {
            postgres::PostgresBroker::new(resource.clone())
                .map(|broker| broker.supervise(config.root.clone(), postgres::SUPERVISE_INTERVAL))
                .map_err(|e| ForgeError::Input(e.to_string()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    // Windows: the SIDs the pipe DACL must admit, read before `config` moves.
    #[cfg(windows)]
    let pipe_bound_sids: Vec<String> = crate::config::pipe_admitted_sids(&config);
    let state = Arc::new(ServerState::new(config)?);

    // Bind on a staging path, restrict it to 0600, then rename into place.
    // `bind()` creates the socket with umask-derived permissions, so setting
    // the mode *after* binding the live path leaves a window in which other
    // local users can already connect (§11.1). Renaming publishes a socket
    // that is 0600 from the first instant it is reachable, and atomically
    // replaces any stale socket a crashed server left behind — which is why
    // no unlink of the live path is needed. `deny(unsafe_code)` at the crate
    // root — with `pipe_edge` as the single documented opt-out — rules out
    // setting `umask` around the bind instead.
    #[cfg(unix)]
    let mut acceptor = {
        let staging_path = suffixed(&socket_path, ".binding")?;
        let _ = std::fs::remove_file(&staging_path);
        let listener = UnixListener::bind(&staging_path)?;
        apply_socket_publication_mode(&staging_path, socket_gid)?;
        std::fs::rename(&staging_path, &socket_path).inspect_err(|_| {
            // Leave no orphaned staging socket behind on a failed publish.
            let _ = std::fs::remove_file(&staging_path);
        })?;
        Acceptor(listener)
    };
    // Windows: a named pipe derived from the socket path. The first instance
    // is refused if the name already exists, so a squatter cannot be joined.
    // The DACL admits SYSTEM, this user, and each SID the cell binds.
    #[cfg(windows)]
    let mut acceptor = {
        let name = sea_forge_core::pipe_name_for(&socket_path)
            .map_err(|e| ForgeError::io("derive server pipe name", e))?;
        let mut sids: Vec<String> = pipe_bound_sids.clone();
        sids.sort();
        sids.dedup();
        let security = sea_forge_os::PipeSecurity::new(&sids)
            .map_err(|e| ForgeError::io("build server pipe security", e))?;
        let first = pipe_edge::create_pipe_server(&name, &security, true).map_err(|e| {
            ForgeError::Input(format!(
                "server pipe {name} already exists or cannot be created \
                 (another server may be running): {e}"
            ))
        })?;
        Acceptor {
            name,
            security,
            next: first,
        }
    };

    tracing::info!("server listening on {}", socket_path.display());

    // A connection holds a bounded writer queue and can otherwise wait for a
    // partial line forever. Admission is deliberately separate from governed
    // run permits: slow or idle peers must not create unbounded Tokio tasks.
    const MAX_CONNECTIONS: usize = 64;
    let connection_permits = Arc::new(Semaphore::new(MAX_CONNECTIONS));

    // Fail-closed opt-in: the supervisor task exists only when the operator
    // enabled it (absent section ⇒ `enabled: false` ⇒ never spawned).
    if supervisor_settings.enabled {
        supervisor::spawn(&state, supervisor_settings);
    }

    loop {
        let incoming = if let Some(receiver) = authenticated.as_mut() {
            tokio::select! {
                accepted = acceptor.accept() => accepted.map(|stream| (stream, None)),
                connection = receiver.recv() => match connection {
                    Some(connection) => Ok((connection.stream, Some(connection.identity))),
                    None => return Err("trusted workload issuer disconnected".into()),
                }
            }
        } else {
            acceptor.accept().await.map(|stream| (stream, None))
        };
        let (stream, workload_identity) = match incoming {
            Ok(accepted) => accepted,
            Err(e) => {
                // One failed accept is not a reason to take the governed
                // kernel down: EMFILE/ENFILE clear as descriptors are
                // released, and ECONNABORTED only means that client went away
                // between its connect and this accept. A listener that is
                // genuinely broken fails every iteration and surfaces as a
                // sustained warn stream rather than a silent process exit.
                // ponytail: fixed 100ms backoff so a permanently broken
                // listener cannot spin hot; a healthy accept never takes this
                // branch, so it costs nothing in the normal path.
                tracing::warn!("accept failed: {e}");
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                continue;
            }
        };
        // Read the peer's OS identity from the kernel *here*, while the
        // accepted stream is still whole. It is the one fact about the caller
        // that cannot be asserted (SF-005, U-07), and `into_split` inside
        // `handle_connection` would put it out of reach.
        #[cfg(unix)]
        let peer = crate::identity::PeerIdentity::of(&stream);
        #[cfg(unix)]
        if peer.is_none() {
            // Not fatal: inspect verbs stay available. Every protected verb on
            // this connection will be refused as `identity_unverifiable`.
            tracing::warn!("could not read peer credentials; protected verbs refused");
        }
        let permit = match Arc::clone(&connection_permits).try_acquire_owned() {
            Ok(permit) => permit,
            Err(_) => {
                tracing::warn!("connection refused: server connection limit reached");
                drop(stream);
                continue;
            }
        };
        let state = Arc::clone(&state);
        tokio::spawn(async move {
            let _permit = permit;
            // Windows reads the client SID only after the first bytes arrive.
            #[cfg(windows)]
            let Some((stream, peer)) = identify_pipe_client(stream).await
            else {
                return;
            };
            if let Err(e) = handle_connection(
                stream,
                state,
                peer,
                workload_identity,
                require_workload_auth,
            )
            .await
            {
                tracing::warn!("connection error: {e}");
            }
        });
    }
}

// `PeerIdentity` is Copy on Unix and Clone-only on Windows, so `peer.clone()`
// is needed for the Windows build and is a no-op copy on Unix.
#[allow(clippy::clone_on_copy)]
async fn handle_connection<S>(
    stream: S,
    state: Arc<ServerState>,
    peer: Option<crate::identity::PeerIdentity>,
    mut workload_identity: Option<workload_connection::WorkloadIdentity>,
    require_workload_auth: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let (reader, mut writer) = tokio::io::split(stream);
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    // All writes to the socket funnel through a single-writer task draining a
    // bounded mpsc channel, so unsolicited SFWP event lines can interleave
    // with normal request responses without racing the writer. The bound
    // imposes per-connection backpressure: request-response writes await send
    // completion, while the live event subscription uses nonblocking `try_send`
    // and drops frames when full (a client recovers any gap deterministically
    // via `events.get_range`).
    // ponytail: fixed per-connection cap; raise only if a measured subscriber
    // proves it drops too often under realistic event volume.
    const WRITER_CHANNEL_CAPACITY: usize = 256;

    // `read_line` grows its buffer until it finds a newline, so a client that
    // opens the socket and never sends one would otherwise consume memory
    // without bound. The cap is applied to the read itself, so the oversized
    // bytes are never allocated in the first place.
    // ponytail: fixed 1 MiB per NDJSON request line; raise only if a real plan
    // payload is measured near it.
    const MAX_REQUEST_BYTES: u64 = 1024 * 1024;
    const REQUEST_LINE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
    let (tx, mut rx) = mpsc::channel::<String>(WRITER_CHANNEL_CAPACITY);
    let writer_task = tokio::spawn(async move {
        while let Some(payload) = rx.recv().await {
            if writer.write_all(payload.as_bytes()).await.is_err() {
                break;
            }
        }
    });

    // The live event subscription for this connection, if any (`AbortHandle`
    // is enough — no generalized registry needed).
    let mut subscription: Option<tokio::task::JoinHandle<()>> = None;
    // Bind the transport principal after its first successful resolution.
    // A configured gateway may multiplex end users, but the principal that
    // owns the connection cannot change. This does not authenticate a fresh
    // same-UID connection as a distinct workload.
    let mut connection_principal: Option<String> = None;

    let result: Result<(), Box<dyn std::error::Error + Send + Sync>> = loop {
        line.clear();
        let n = match tokio::time::timeout(
            REQUEST_LINE_TIMEOUT,
            (&mut reader).take(MAX_REQUEST_BYTES).read_line(&mut line),
        )
        .await
        {
            Ok(Ok(n)) => n,
            Ok(Err(error)) => break Err(Box::new(error) as _),
            Err(_) => {
                break Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "request line exceeded the 10s server timeout",
                )) as _)
            }
        };
        if n == 0 {
            break Ok(());
        }
        // Hitting the cap with no terminator means the line was oversized:
        // reject it and close rather than parsing a truncated request.
        if n as u64 == MAX_REQUEST_BYTES && !line.ends_with('\n') {
            // A v2 `case.record.append` is owed the contract's refusal
            // (`PAYLOAD_TOO_LARGE`, README §6); every other oversized line, and a
            // v1 writer, gets the SFWP error frame.
            let v2_append = line.contains("\"case_record_append\"")
                && line.contains(sfwp::case_records::V2_MARKER);
            let resp = if v2_append {
                serde_json::json!({
                    "outcome": "refused", "code": "PAYLOAD_TOO_LARGE",
                    "message": format!("request exceeds {MAX_REQUEST_BYTES} bytes"),
                })
            } else {
                serde_json::json!({
                    "error": format!("request line exceeds {MAX_REQUEST_BYTES} bytes"),
                    "error_class": "input_error",
                })
            };
            let _ = tx.send(format!("{resp}\n")).await;
            break Ok(());
        }
        let request: Request = match serde_json::from_str(line.trim()) {
            Ok(r) => r,
            Err(e) => {
                let resp = serde_json::json!({"error": format!("bad request: {e}")});
                let _ = tx.send(format!("{resp}\n")).await;
                continue;
            }
        };

        // Connection-scoped SFWP verbs handled here (they need the per-conn
        // writer channel / subscription slot); everything else delegates to
        // the shared `handle_request`.
        match request {
            Request::EventsSubscribe { from_cursor } => {
                let response =
                    start_subscription(&state, &tx, &mut subscription, from_cursor).await;
                let _ = tx.send(format!("{response}\n")).await;
            }
            Request::EventsUnsubscribe => {
                if let Some(handle) = subscription.take() {
                    handle.abort();
                }
                let response = serde_json::json!({"ok": true, "subscribed": false});
                let _ = tx.send(format!("{response}\n")).await;
            }
            other => {
                let response = dispatch_bounded(
                    other,
                    &state,
                    line.trim(),
                    peer.clone(),
                    &mut connection_principal,
                    workload_identity.as_mut(),
                    require_workload_auth,
                )
                .await;
                let _ = tx.send(format!("{response}\n")).await;
            }
        }
    };

    if let Some(handle) = subscription.take() {
        handle.abort();
    }
    drop(tx);
    let _ = writer_task.await;
    result
}

/// The per-request bound from §11.1. `events.subscribe` is excluded: it is
/// handled on the connection loop above and is long-lived by design.
const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

// A queued request crosses exactly one of these terminal transitions. The CAS
// is the linearization point that makes a timeout's no-effect claim true:
// either timeout cancels while waiting, or admission wins and the response is
// explicitly post-admission.
const ADMISSION_WAITING: u8 = 0;
const ADMISSION_GRANTED: u8 = 1;
const ADMISSION_CANCELLED: u8 = 2;

/// Run one request under [`REQUEST_TIMEOUT`].
///
/// The handler runs on its own task, so expiry stops *waiting* for the work —
/// it does not cancel it. That distinction is the whole point: a `case.submit`
/// that has already appended to a ledger must finish, or the durable record and
/// the client's view of it would permanently disagree. `record_pending` runs
/// before the work starts, so a timed-out request is already answerable through
/// `request.get_status` and is upgraded to its real outcome when the work lands.
///
/// Awaiting the handle here rather than detaching it preserves per-connection
/// response ordering: NDJSON replies carry no sequence number, so a client
/// pairs them with requests positionally.
/// A reserved path to the bounded request-work admission pool.
///
/// An immediate permit is already lawful admission. A queued permit only
/// reserves one of the finite waiting-room slots; it is not admission and is
/// dropped if the request deadline expires before an active permit is issued.
enum AdmissionReservation {
    Immediate(tokio::sync::OwnedSemaphorePermit),
    Queued(tokio::sync::OwnedSemaphorePermit),
}

/// The trace-correlation fields a dispatch log line carries when the request itself carries
/// them (#142 S6, AC2): `trace_id`, `case_id`, `assignment_id`, `world_ref`. Absent values stay
/// `None` and are omitted from the event (an `Option<&str>` field records nothing) — never
/// fabricated, never an authority input.
#[derive(Clone, Default)]
struct RequestCorrelation {
    trace_id: Option<String>,
    case_id: Option<String>,
    assignment_id: Option<String>,
    world_ref: Option<String>,
}

/// Read [`RequestCorrelation`] off the raw request line: top-level `case_id`/`assignment_id`
/// where the verb carries them, and for authority verbs the envelope's validated `trace_id`
/// and `scope.world_ref`, plus the admission binding's derived case / verified-assignment
/// identity. Malformed or absent JSON yields no fields; a malformed `trace_id` is ignored as
/// absent (the same posture as the authority parse in `sea-forge-authority`).
fn request_correlation(raw_line: &str) -> RequestCorrelation {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw_line) else {
        return RequestCorrelation::default();
    };
    let text = |field: &str| {
        value
            .get(field)
            .and_then(serde_json::Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
    };
    let mut correlation = RequestCorrelation {
        case_id: text("case_id"),
        assignment_id: text("assignment_id"),
        ..RequestCorrelation::default()
    };
    if let Some(envelope) = value.get("envelope") {
        correlation.trace_id = sea_forge_authority::cep::envelope_trace_id(envelope);
        correlation.world_ref = envelope
            .pointer("/scope/world_ref")
            .and_then(serde_json::Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_string);
        if let Some(binding) =
            envelope.pointer("/extensions/godspeed.authority_request/admission_binding")
        {
            if correlation.case_id.is_none() {
                correlation.case_id = sea_forge_authority::cep::binding_case_id(binding);
            }
            if correlation.assignment_id.is_none() {
                correlation.assignment_id =
                    sea_forge_authority::cep::admission_binding_assignment_id(binding);
            }
        }
    }
    correlation
}

/// Return the caller-supplied correlation id for request variants that support
/// one. Keeping this exhaustive beside [`Request`] prevents a new mutating
/// variant from silently escaping the durable-locator rule.
fn request_id(request: &Request) -> Option<&str> {
    match request {
        Request::Submit { request_id, .. }
        | Request::Approve { request_id, .. }
        | Request::Reject { request_id, .. }
        | Request::AgentProbe { request_id, .. }
        | Request::AuthorityRequest { request_id, .. }
        | Request::AuthorityApproval { request_id, .. }
        | Request::AuthorityPromote { request_id, .. }
        | Request::AuthorityRepin { request_id, .. }
        | Request::AuthorityEvidence { request_id, .. }
        | Request::AuthoritySettle { request_id, .. }
        | Request::AuthoritySettleReceipt { request_id, .. }
        | Request::AuthorityClosure { request_id, .. }
        | Request::AuthorityQualificationLoss { request_id, .. }
        | Request::Delegate { request_id, .. }
        | Request::CancelDelegation { request_id, .. }
        | Request::CaseCommit { request_id, .. }
        | Request::ApprovalDecide { request_id, .. }
        | Request::CaseAddItem { request_id, .. }
        | Request::CaseReopen { request_id, .. }
        | Request::CaseRecordAppend { request_id, .. }
        | Request::CaseTerminate { request_id, .. }
        | Request::CaseAdvance { request_id, .. }
        | Request::ItemExecute { request_id, .. }
        | Request::AssignmentDelegateAdmit { request_id, .. }
        | Request::HumanTaskComplete { request_id, .. }
        | Request::ArtifactSubmit { request_id, .. }
        | Request::ArtifactRegister { request_id, .. }
        | Request::ArtifactTransition { request_id, .. }
        | Request::ArtifactAttest { request_id, .. }
        | Request::ArtifactPin { request_id, .. }
        | Request::EventBindingPropose { request_id, .. }
        | Request::EventBindingDecide { request_id, .. } => {
            request_id.as_deref().filter(|id| !id.is_empty())
        }
        _ => None,
    }
}

/// Rewrite the caller-supplied `request_id` of `request` into its actor-scoped correlation key
/// ([`sfwp::correlation::request_scope_key`]). Exhaustive with [`request_id`] on purpose.
fn scope_request_id(request: &mut Request, actor_id: &str) {
    match request {
        Request::Submit { request_id, .. }
        | Request::Approve { request_id, .. }
        | Request::Reject { request_id, .. }
        | Request::AgentProbe { request_id, .. }
        | Request::AuthorityRequest { request_id, .. }
        | Request::AuthorityApproval { request_id, .. }
        | Request::AuthorityPromote { request_id, .. }
        | Request::AuthorityRepin { request_id, .. }
        | Request::AuthorityEvidence { request_id, .. }
        | Request::AuthoritySettle { request_id, .. }
        | Request::AuthoritySettleReceipt { request_id, .. }
        | Request::AuthorityClosure { request_id, .. }
        | Request::AuthorityQualificationLoss { request_id, .. }
        | Request::Delegate { request_id, .. }
        | Request::CancelDelegation { request_id, .. }
        | Request::CaseCommit { request_id, .. }
        | Request::ApprovalDecide { request_id, .. }
        | Request::CaseAddItem { request_id, .. }
        | Request::CaseReopen { request_id, .. }
        | Request::CaseRecordAppend { request_id, .. }
        | Request::CaseTerminate { request_id, .. }
        | Request::CaseAdvance { request_id, .. }
        | Request::ItemExecute { request_id, .. }
        | Request::AssignmentDelegateAdmit { request_id, .. }
        | Request::HumanTaskComplete { request_id, .. }
        | Request::ArtifactSubmit { request_id, .. }
        | Request::ArtifactRegister { request_id, .. }
        | Request::ArtifactTransition { request_id, .. }
        | Request::ArtifactAttest { request_id, .. }
        | Request::ArtifactPin { request_id, .. }
        | Request::EventBindingPropose { request_id, .. }
        | Request::EventBindingDecide { request_id, .. } => {
            if let Some(id) = request_id.as_mut().filter(|id| !id.is_empty()) {
                *id = sfwp::correlation::request_scope_key(actor_id, id);
            }
        }
        _ => {}
    }
}

/// Mutations with a durable governance boundary must be caller-correlated.
///
/// We select the specification's fail-closed option rather than minting an
/// opaque id that a client cannot know before a timeout response. `ask` may
/// still be protected (and therefore admitted) but is not a durable mutation.
/// `agent.probe` is durable: it records a case, run, and authority decision
/// before contacting the configured endpoint.
fn requires_durable_locator(request: &Request) -> bool {
    // A dry run commits nothing, so it has nothing to be idempotent about.
    if matches!(request, Request::CaseAddItem { dry_run: true, .. }) {
        return false;
    }
    matches!(
        request,
        Request::Submit { .. }
            | Request::Approve { .. }
            | Request::Reject { .. }
            | Request::AgentProbe { .. }
            | Request::AuthorityRequest { .. }
            | Request::AuthorityApproval { .. }
            | Request::AuthorityPromote { .. }
            | Request::AuthorityRepin { .. }
            | Request::AuthorityEvidence { .. }
            | Request::AuthoritySettle { .. }
            | Request::AuthoritySettleReceipt { .. }
            | Request::AuthorityClosure { .. }
            | Request::AuthorityQualificationLoss { .. }
            | Request::Delegate { .. }
            | Request::CancelDelegation { .. }
            | Request::CaseCommit { .. }
            | Request::ApprovalDecide { .. }
            | Request::CaseAddItem { .. }
            | Request::CaseReopen { .. }
            | Request::CaseRecordAppend { .. }
            | Request::CaseTerminate { .. }
            | Request::CaseAdvance { .. }
            | Request::ItemExecute { .. }
            | Request::AssignmentDelegateAdmit { .. }
            | Request::HumanTaskComplete { .. }
            | Request::ArtifactSubmit { .. }
            | Request::ArtifactRegister { .. }
            | Request::ArtifactTransition { .. }
            | Request::ArtifactAttest { .. }
            | Request::ArtifactPin { .. }
            | Request::EventBindingPropose { .. }
            | Request::EventBindingDecide { .. }
    )
}

fn durable_locator_refusal() -> serde_json::Value {
    serde_json::json!({
        "error": "this durable mutation requires a non-empty request_id before admission",
        "error_class": "durable_locator_required",
        "no_side_effect": true,
    })
}

/// Re-run current settlement authorization before a STORED settlement outcome
/// is handed back (correlation replay, or the owner arm of status). Blocking
/// ledger and policy work, so it runs off the async executor. A denial carries
/// the gate's own class and nothing is re-executed.
async fn gate_stored_outcome(
    state: &Arc<ServerState>,
    method: &str,
    outcome: &serde_json::Value,
    operation_id: Option<String>,
    actor: &crate::identity::ResolvedActor,
) -> Result<(), serde_json::Value> {
    if !matches!(
        method,
        "authority.settle" | "authority.closure" | "authority.settle_receipt"
    ) {
        return Ok(());
    }
    let config = state.config();
    let root = state.root.clone();
    let method = method.to_owned();
    let outcome = outcome.clone();
    let caller = sea_forge_core::types::Actor {
        actor_id: actor.actor_id().to_owned(),
        role: actor.role().clone(),
    };
    tokio::task::spawn_blocking(move || {
        cep_authority::authorize_stored_outcome(
            &config,
            &root,
            &method,
            &outcome,
            operation_id.as_deref(),
            &caller,
        )
    })
    .await
    .unwrap_or_else(|_| {
        Err(serde_json::json!({
            "error": "settlement authorization check failed",
            "error_class": "cep_authority_internal",
            "no_side_effect": true,
        }))
    })
}

/// `request.get_status`: the admitting actor (still authorized, for settlement outcomes) learns the stored
/// status; an audit-granted actor learns only the disclosure allowlist (#117 D3). Requests are scoped to the
/// admitting actor (#117 D4): a caller asks about its own `request_id`, an auditor names the owner.
async fn request_status(
    state: &Arc<ServerState>,
    verified: Option<&crate::identity::ResolvedActor>,
    request_id: String,
    owner_actor_id: Option<String>,
) -> serde_json::Value {
    let denied = || serde_json::json!({"error":"request status access cannot be verified", "error_class":"request_status_denied"});
    // Byte-for-byte what a never-seen id gets (apart from the id supplied).
    let unknown = |request_id: &str| {
        serde_json::json!({
            "request_id": request_id,
            "status": "unknown",
        })
    };
    let Some(actor) = verified else {
        return denied();
    };
    let target_actor = owner_actor_id.unwrap_or_else(|| actor.actor_id().to_owned());
    let lookup = {
        let root = state.root.clone();
        let id = request_id.clone();
        let target = target_actor.clone();
        tokio::task::spawn_blocking(move || request_admission_claim::lookup(&root, &target, &id))
            .await
            .unwrap_or_else(|_| {
                Err(sea_forge_core::errors::ForgeError::Internal(
                    "request status lookup task failed".into(),
                ))
            })
    };
    let record = state.correlation.get(&sfwp::correlation::request_scope_key(
        &target_actor,
        &request_id,
    ));
    // Without a readable claim nobody can prove ownership: a never-seen id, a record that predates claims,
    // and an unreadable claim ledger all get the never-seen reply, so none of them is an existence oracle.
    let claim = match lookup {
        Ok(Some(claim)) => claim,
        Ok(None) => return unknown(&request_id),
        Err(error) => {
            tracing::warn!("request status: claim unreadable: {error}");
            return unknown(&request_id);
        }
    };
    let is_owner = request_admission_claim::AdmissionOwner::from_actor(actor) == claim.owner;
    if !is_owner {
        let config = state.config();
        let id = request_id.clone();
        let owner = target_actor.clone();
        let granted = {
            let actor = actor.clone();
            tokio::task::spawn_blocking(move || {
                request_admission_claim::authorize_audit(&config, &actor, &owner, &id)
            })
            .await
        };
        if !matches!(granted, Ok(Ok(true))) {
            // No grant: indistinguishable from an id that never existed.
            return unknown(&request_id);
        }
    }
    let Some(record) = record
        .ok()
        .flatten()
        .filter(|record| record.payload_hash.as_deref() == Some(claim.payload_hash.as_str()))
    else {
        return denied();
    };
    if !is_owner {
        // An auditor sees that the request exists and how it ended, never what it said.
        return request_admission_claim::audit_disclosure(&request_id, &claim, &record);
    }
    if let Some(outcome) = &record.outcome {
        if let Err(refused) = gate_stored_outcome(state, &record.method, outcome, None, actor).await
        {
            return refused;
        }
    }
    // A stored settlement receipt is never re-executed. The admitting actor recovers the stored first-call
    // projection, with a FRESH proof over the same committed settlement entry (#117 D6); anything else a
    // settle_receipt call stored (a refusal) stays withheld.
    let mut view = serde_json::json!({
        "request_id": request_id,
        "status": record.status,
        "method": record.method,
    });
    if record.method == "authority.settle_receipt" {
        match record.outcome.as_ref().and_then(stored_receipt_projection) {
            Some(receipt) => {
                let config = state.config();
                let root = state.root.clone();
                let proven = tokio::task::spawn_blocking(move || {
                    cep_authority::recovered_receipt(&config, &root, &receipt)
                })
                .await
                .unwrap_or_else(|_| {
                    serde_json::json!({"error":"the settlement receipt could not be recovered", "error_class":"cep_authority_internal"})
                });
                if proven.get("error").is_some() {
                    return proven;
                }
                view["outcome"] = proven;
            }
            None => {
                // The server may have died after the settlement committed and before the outcome was
                // stored (#117 D6): find the committed settlement through the claim's operation, for the
                // admitting actor only, and fail closed (withheld) if it is not exactly that.
                let unstored = record.outcome.as_ref().is_none_or(|o| {
                    o.get("error_class").and_then(|c| c.as_str()) == Some("request_interrupted")
                });
                let recovered = match (&claim.operation_id, unstored) {
                    (Some(operation_id), true) => {
                        let config = state.config();
                        let root = state.root.clone();
                        let operation_id = operation_id.clone();
                        let admitted_profile = claim.authority_profile.clone();
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_owned(),
                            role: actor.role().clone(),
                        };
                        tokio::task::spawn_blocking(move || {
                            cep_authority::recovered_receipt_after_crash(
                                &config,
                                &root,
                                &operation_id,
                                &caller,
                                admitted_profile.as_deref(),
                            )
                        })
                        .await
                        .ok()
                        .flatten()
                    }
                    _ => None,
                };
                match recovered {
                    Some(envelope) => view["outcome"] = envelope,
                    None => {
                        view["outcome"] = serde_json::Value::Null;
                        view["outcome_withheld"] = serde_json::json!(true);
                    }
                }
            }
        }
        return view;
    }
    view["outcome"] = serde_json::json!(record.outcome);
    view
}

/// The receipt projection of a stored, successful `authority.settle_receipt` outcome.
fn stored_receipt_projection(outcome: &serde_json::Value) -> Option<serde_json::Value> {
    if outcome.get("ok") != Some(&serde_json::Value::Bool(true)) {
        return None;
    }
    outcome.get("receipt").filter(|r| r.is_object()).cloned()
}

/// Run the portions of a protected request that are lawful only after request
/// admission. In particular, the first correlation write is here rather than
/// in the connection loop, because that write is itself durable state.
async fn dispatch_admitted(
    request: Request,
    state: Arc<ServerState>,
    raw_line: String,
    verified_actor: Option<crate::identity::ResolvedActor>,
    authentication_expiry: Option<time::OffsetDateTime>,
) -> serde_json::Value {
    if authentication_expiry.is_some_and(|expiry| sea_forge_core::timefmt::now() >= expiry) {
        return crate::identity::IdentityRefusal::AuthenticationRefused {
            reason: "private connection expired while awaiting admission".into(),
        }
        .response();
    }
    // #142 S6: correlation fields for this request's dispatch logs, read once. Absent fields
    // are omitted from each event, never fabricated.
    let correlation = request_correlation(&raw_line);
    if let Some((request_id, verb, hash)) = dedupe_key(&request, &raw_line) {
        // Check and bind are one admission claim. A second same-id request
        // waits here until the first has durably bound its payload, then sees
        // `Pending` or a terminal replay instead of starting duplicate work.
        let _correlation_admission = state.correlation_admission.lock().await;
        let Some(actor) = verified_actor.as_ref() else {
            return serde_json::json!({"error":"request owner could not be authenticated", "error_class":"idempotency_unverifiable", "no_side_effect":true});
        };
        let owner = request_admission_claim::AdmissionOwner::from_actor(actor);
        // F-24: the claim ledger is opened, verified and fsynced, so it runs on
        // a blocking thread. The correlation lock stays held across the await,
        // so claim-before-effect ordering is unchanged.
        let claim = {
            let root = state.root.clone();
            let id = request_id.clone();
            let actor_id = actor.actor_id().to_owned();
            tokio::task::spawn_blocking(move || {
                request_admission_claim::lookup(&root, &actor_id, &id)
            })
            .await
            .unwrap_or_else(|_| {
                Err(sea_forge_core::errors::ForgeError::Internal(
                    "request admission lookup task failed".into(),
                ))
            })
        };
        // The correlation record is scoped to the admitting actor exactly as the claim is.
        let scope_key = sfwp::correlation::request_scope_key(actor.actor_id(), &request_id);
        let record = state.correlation.get(&scope_key);
        match (claim, record) {
            (Ok(None), Ok(None)) => {
                // A request id retired by the #117 D4 migration recorded work that already ended under no
                // actor; no actor may start it again. The archive is checked under both the raw id and the
                // actor-scoped key, because a retired 64-hex name may have been either.
                let retired = state
                    .correlation
                    .is_retired_legacy(&request_id)
                    .and_then(|raw| Ok(raw || state.correlation.is_retired_legacy(&scope_key)?));
                match retired {
                    Ok(false) => {}
                    Ok(true) => {
                        return serde_json::json!({"error":"request id was used before admission claims and is retired", "error_class":"idempotency_unverifiable", "reason_code":"legacy_retired", "no_side_effect":true});
                    }
                    Err(_) => {
                        return serde_json::json!({"error":"request admission cannot be verified", "error_class":"idempotency_unverifiable", "reason_code":"admission_unverifiable", "no_side_effect":true});
                    }
                }
                let claim = request_admission_claim::AdmissionClaim {
                    request_id: request_id.clone(),
                    payload_hash: hash.clone(),
                    owner,
                    operation_id: request_admission_claim::operation_id_of(&raw_line),
                    authority_profile: Some(cep_authority::profile_tag(&state.config()).to_owned()),
                };
                let root = state.root.clone();
                let recorded = tokio::task::spawn_blocking(move || {
                    request_admission_claim::record(&root, &claim)
                })
                .await
                .unwrap_or_else(|_| {
                    Err(sea_forge_core::errors::ForgeError::Internal(
                        "request admission record task failed".into(),
                    ))
                });
                if recorded.is_err() {
                    return serde_json::json!({"error":"request admission could not be recorded", "error_class":"idempotency_unverifiable"});
                }
                #[cfg(all(test, unix))]
                admission_crash_tests::pause_after_claim();
            }
            (Ok(Some(claim)), Ok(Some(record)))
                if claim.owner == owner
                    && record.payload_hash.as_deref() == Some(claim.payload_hash.as_str()) => {}
            (claim, record) => {
                // Distinct, machine-readable reasons; all fail closed.
                let reason_code = match (&claim, &record) {
                    (Ok(Some(_)), Ok(None)) => "orphan_claim",
                    (Ok(None), Ok(Some(record))) if record.payload_hash.is_some() => {
                        "legacy_unclaimed"
                    }
                    _ => "admission_unverifiable",
                };
                return serde_json::json!({"error":"request admission cannot be verified", "error_class":"idempotency_unverifiable", "reason_code": reason_code, "no_side_effect":true});
            }
        }
        match state.correlation.check(&scope_key, &hash) {
            Ok(crate::sfwp::correlation::DedupeVerdict::Replay(outcome)) => {
                // A settlement receipt is the first-call response only. A same-id
                // replay never returns the stored receipt: nothing is re-executed
                // and nothing is appended.
                if matches!(request, Request::AuthoritySettleReceipt { .. }) {
                    return cep_authority::receipt_refusal(
                        sea_forge_authority::cep::ReceiptRefusal::Replay.code(),
                        sea_forge_authority::cep::ReceiptRefusal::Replay.message(),
                        false,
                    );
                }
                // A stored settlement packet is returned only to a caller who
                // is still authorized to settle. Nothing is re-executed.
                let (method, operation_id) = match &request {
                    Request::AuthoritySettle { operation_id, .. } => {
                        ("authority.settle", Some(operation_id.clone()))
                    }
                    Request::AuthorityClosure { operation_id, .. } => {
                        ("authority.closure", Some(operation_id.clone()))
                    }
                    _ => ("", None),
                };
                if let Err(denied) =
                    gate_stored_outcome(&state, method, &outcome, operation_id, actor).await
                {
                    return denied;
                }
                tracing::info!(
                    request_id,
                    trace_id = correlation.trace_id.as_deref(),
                    case_id = correlation.case_id.as_deref(),
                    assignment_id = correlation.assignment_id.as_deref(),
                    world_ref = correlation.world_ref.as_deref(),
                    "duplicate request replayed from correlation store"
                );
                return outcome;
            }
            Ok(crate::sfwp::correlation::DedupeVerdict::Pending) => {
                tracing::info!(
                    request_id,
                    trace_id = correlation.trace_id.as_deref(),
                    case_id = correlation.case_id.as_deref(),
                    assignment_id = correlation.assignment_id.as_deref(),
                    world_ref = correlation.world_ref.as_deref(),
                    "duplicate request remains pending"
                );
                return serde_json::json!({
                    "request_id": request_id,
                    "status": "pending",
                    "recover_with": "request.get_status",
                });
            }
            Ok(crate::sfwp::correlation::DedupeVerdict::Reused) => {
                tracing::warn!(
                    request_id,
                    trace_id = correlation.trace_id.as_deref(),
                    case_id = correlation.case_id.as_deref(),
                    assignment_id = correlation.assignment_id.as_deref(),
                    world_ref = correlation.world_ref.as_deref(),
                    "request refused: id already bound to another payload"
                );
                return serde_json::json!({
                    "error": format!(
                        "request_id `{request_id}` was already used for a different operation \
                         or payload; issue a new id rather than re-using this one"
                    ),
                    "error_class": "request_id_reused",
                    "no_side_effect": true,
                });
            }
            Ok(crate::sfwp::correlation::DedupeVerdict::Proceed) => {
                // Bind only after lawful admission. A busy refusal or a timeout
                // while waiting therefore cannot leave a correlation artifact.
                if let Err(error) = state
                    .correlation
                    .record_pending(&scope_key, &verb, Some(&hash))
                {
                    tracing::warn!(
                        request_id,
                        trace_id = correlation.trace_id.as_deref(),
                        case_id = correlation.case_id.as_deref(),
                        assignment_id = correlation.assignment_id.as_deref(),
                        world_ref = correlation.world_ref.as_deref(),
                        "request refused: correlation unwritable: {error}"
                    );
                    // The claim row is durable but no handler ran: no effect of the
                    // request happened, yet the id is spent and can never be admitted
                    // again, so the flag below reports the recorded claim.
                    return serde_json::json!({
                        "error": format!(
                            "the correlation record for `{request_id}` could not be written, so \
                             this request cannot be made idempotent: {error}"
                        ),
                        "error_class": "idempotency_unverifiable",
                        // The claim row is durable: it is the one thing that happened.
                        "no_side_effect": false,
                        "reason_code": "request_id_spent",
                        "new_request_id_required": true,
                    });
                }
            }
            Err(error) => {
                tracing::warn!(
                    request_id,
                    trace_id = correlation.trace_id.as_deref(),
                    case_id = correlation.case_id.as_deref(),
                    assignment_id = correlation.assignment_id.as_deref(),
                    world_ref = correlation.world_ref.as_deref(),
                    "request refused: correlation unreadable: {error}"
                );
                return serde_json::json!({
                    "error": format!(
                        "the correlation record for `{request_id}` could not be read, so this \
                         request cannot be shown to be a first attempt: {error}"
                    ),
                    "error_class": "idempotency_unverifiable",
                });
            }
        }
        // This lock protects only check-and-bind. Keeping it across the
        // handler would falsely make an already-admitted request wait without
        // a discoverable locator and would serialize unrelated durable work.
        drop(_correlation_admission);
    }

    // T02/D-2: a delegated request is recorded with BOTH principals before it
    // runs. The kernel's own records name the end user — that is what
    // attribution and separation of duty need — so this is where "which
    // gateway spoke for them" becomes durable, once per admitted request. It
    // sits after the dedupe gate so a replayed or pending duplicate does not
    // write a second record, and before any handler so the record covers
    // exactly the requests that may have an effect. Fail-closed: an
    // unrecordable delegation is refused rather than run unattributed, and
    // nothing has run yet, so that refusal still leaves nothing behind.
    if let Some(actor) = verified_actor.as_ref().filter(|actor| actor.is_delegated()) {
        let record = crate::delegation_audit::DelegatedRequestRecord::of(
            &raw_line,
            request_id(&request),
            actor,
        )
        .expect("a delegated actor always yields a record");
        if let Err(message) =
            crate::delegation_audit::record_delegated_request(&state.root, record).await
        {
            tracing::warn!(
                trace_id = correlation.trace_id.as_deref(),
                case_id = correlation.case_id.as_deref(),
                assignment_id = correlation.assignment_id.as_deref(),
                world_ref = correlation.world_ref.as_deref(),
                "delegated request refused: delegation audit unwritable: {message}"
            );
            return serde_json::json!({
                "error": format!(
                    "the delegation audit record for this request could not be written, so the \
                     gateway's attribution cannot be established: {message}"
                ),
                "error_class": "delegation_audit_unwritable",
                "no_side_effect": true,
            });
        }
    }

    handle_request_as(request, &state, verified_actor.as_ref()).await
}

/// Run one request under [`REQUEST_TIMEOUT`], admitting side-effecting work
/// through a finite active pool and a finite waiting room. Read-only requests
/// retain the normal bounded wrapper and never consume admission capacity.
// See `handle_connection`: `PeerIdentity` is Copy on Unix only.
#[allow(clippy::clone_on_copy)]
async fn dispatch_bounded(
    request: Request,
    state: &Arc<ServerState>,
    raw_line: &str,
    peer: Option<crate::identity::PeerIdentity>,
    connection_principal: &mut Option<String>,
    workload_identity: Option<&mut workload_connection::WorkloadIdentity>,
    require_workload_auth: bool,
) -> serde_json::Value {
    // SF-005 / U-07. The identity gate remains before admission: a refused
    // request never enters the waiting room and cannot have an effect to undo.
    if matches!(request, Request::IdentityGet) {
        // T02/D-2: an inspect that presents both an `actor` and an
        // `on_behalf_of` block reports the actor a delegated request would be
        // attributed to — in the same vocabulary a refused protected verb
        // uses. Without `on_behalf_of` the view is the connection's own.
        let view = state.config().identity.describe_delegated(
            crate::identity::ActorClaim::parse(raw_line).as_ref(),
            crate::identity::ActorClaim::parse_on_behalf_of(raw_line).as_ref(),
            state.config().gateway.as_ref(),
            peer.clone(),
        );
        return serde_json::to_value(view)
            .unwrap_or_else(|_| serde_json::json!({"error": "identity serialization failed"}));
    }

    // #142 S6: this request's dispatch-log correlation fields (absent => omitted, never made up).
    let correlation = request_correlation(raw_line);
    let mut verified_actor: Option<crate::identity::ResolvedActor> = None;
    let authentication_expiry = workload_identity
        .as_ref()
        .map(|identity| identity.expires_at());
    let workload_proof = workload_identity.as_ref().map(|identity| identity.proof());
    // A preview is for direct and delegated actors. A workload-authenticated connection carries a
    // single-use grant that any admitted request would consume, so refuse before the grant is touched:
    // the grant stays unconsumed and nothing is appended to the workload authentication ledger.
    if workload_identity.is_some() && matches!(request, Request::AuthorityPreview { .. }) {
        return serde_json::json!({
            "error": "authority_preview is not available on a workload-authenticated connection",
            "error_class": "authority_preview_refused_for_workload",
            "no_side_effect": true,
        });
    }
    if crate::identity::is_protected(&request) {
        let claim = crate::identity::ActorClaim::parse(raw_line);
        let on_behalf_of = crate::identity::ActorClaim::parse_on_behalf_of(raw_line);
        let resolution = if let Some(identity) = workload_identity {
            identity.resolve(raw_line, &state.config().identity, peer.clone())
        } else if require_workload_auth {
            Err(crate::identity::IdentityRefusal::AuthenticationRefused {
                reason: "protected requests require an authority-issued private connection".into(),
            })
        } else {
            state.config().identity.resolve_delegated(
                claim.as_ref(),
                on_behalf_of.as_ref(),
                state.config().gateway.as_ref(),
                peer.clone(),
            )
        };
        match resolution {
            Ok(actor) => {
                let principal = actor.delegation().map_or_else(
                    || actor.actor_id(),
                    |delegation| delegation.gateway_actor_id(),
                );
                match connection_principal {
                    Some(bound) if bound != principal => {
                        return serde_json::json!({
                            "error": "the transport principal cannot change on an existing connection",
                            "error_class": "identity_connection_mismatch",
                            "no_side_effect": true,
                        });
                    }
                    None => *connection_principal = Some(principal.to_owned()),
                    Some(_) => {}
                }
                tracing::debug!(
                    actor_id = actor.actor_id(),
                    principal = %actor.principal_label(),
                    "protected request attributed"
                );
                // Authentication proves an attempted request, including one
                // later refused by authority or separation of duty. It does
                // not assert admission, execution or successful settlement.
                if let Some(proof) = workload_proof.as_ref() {
                    if let Err(error) = workload_connection::record_authenticated_request(
                        &state.root,
                        request_id(&request),
                        proof,
                    ) {
                        tracing::warn!("workload request refused: authentication evidence unavailable: {error}");
                        return serde_json::json!({"error":"workload authentication evidence could not be committed", "error_class":"identity_evidence_unavailable", "no_side_effect":true});
                    }
                }
                if let Some(provenance) = actor.delegation() {
                    tracing::debug!(
                        gateway_actor_id = provenance.gateway_actor_id(),
                        gateway = %provenance.gateway_label(),
                        effective_actor_id = actor.actor_id(),
                        "delegated request admitted under the gateway principal"
                    );
                }
                if let Some(entity) = request_entity(raw_line) {
                    if entity != actor.actor_id() {
                        let refusal = crate::identity::IdentityRefusal::EntityMismatch {
                            actor_id: actor.actor_id().into(),
                            entity,
                        };
                        tracing::warn!("protected request refused: {}", refusal.message());
                        return refusal.response();
                    }
                }
                if let Some((case_id, approval_id)) = approval_target(&request) {
                    match crate::identity::approval_submitter(&state.root, case_id, approval_id) {
                        Ok(Some(submitter)) if submitter == actor.actor_id() => {
                            let refusal = crate::identity::IdentityRefusal::SelfApproval {
                                actor_id: actor.actor_id().into(),
                                approval_id: approval_id.into(),
                            };
                            tracing::warn!(
                                actor_id = actor.actor_id(),
                                approval_id,
                                "approval refused: {}",
                                refusal.message()
                            );
                            return refusal.response();
                        }
                        Ok(_) => {}
                        Err(error) => {
                            tracing::warn!(
                                approval_id,
                                "approval refused: submitter unreadable: {error}"
                            );
                            return serde_json::json!({
                                "error": format!(
                                    "the submitter behind approval `{approval_id}` could not be \
                                     read, so separation of duty cannot be verified: {error}"
                                ),
                                "error_class": "separation_of_duty_unverifiable",
                                "no_side_effect": true,
                            });
                        }
                    }
                }
                verified_actor = Some(actor);
            }
            Err(refusal) => {
                tracing::warn!(
                    error_class = refusal.error_class(),
                    "protected request refused: {}",
                    refusal.message()
                );
                return refusal.response();
            }
        }

        if requires_durable_locator(&request) && request_id(&request).is_none() {
            tracing::warn!("protected durable mutation refused: request_id absent");
            return durable_locator_refusal();
        }

        let reservation = match Arc::clone(&state.request_admission).try_acquire_owned() {
            Ok(permit) => AdmissionReservation::Immediate(permit),
            Err(_) => match Arc::clone(&state.request_admission_waiters).try_acquire_owned() {
                Ok(ticket) => AdmissionReservation::Queued(ticket),
                Err(_) => {
                    tracing::warn!(
                        request_id = request_id(&request).unwrap_or("<none>"),
                        trace_id = correlation.trace_id.as_deref(),
                        case_id = correlation.case_id.as_deref(),
                        assignment_id = correlation.assignment_id.as_deref(),
                        world_ref = correlation.world_ref.as_deref(),
                        "protected request refused: admission queue full"
                    );
                    return serde_json::json!({
                        "error": "server request-work admission is full; retry after an admitted request settles",
                        "error_class": "server_busy",
                        "no_side_effect": true,
                    });
                }
            },
        };

        let admission = Arc::new(AtomicU8::new(
            if matches!(&reservation, AdmissionReservation::Immediate(_)) {
                ADMISSION_GRANTED
            } else {
                ADMISSION_WAITING
            },
        ));
        let request_id = request_id(&request).map(str::to_owned);
        let request_id_for_work = request_id.clone();
        let correlation_for_work = correlation.clone();
        let state = Arc::clone(state);
        let raw_line = raw_line.to_owned();
        let admission_for_work = Arc::clone(&admission);
        let handle = tokio::spawn(async move {
            let permit = match reservation {
                AdmissionReservation::Immediate(permit) => permit,
                AdmissionReservation::Queued(ticket) => {
                    let permit = Arc::clone(&state.request_admission)
                        .acquire_owned()
                        .await
                        .expect("request admission semaphore is never closed");
                    // The timeout and this task race only on this transition.
                    // If cancellation wins, drop both permits and return before
                    // the correlation write or any governed handler can run.
                    if admission_for_work
                        .compare_exchange(
                            ADMISSION_WAITING,
                            ADMISSION_GRANTED,
                            Ordering::AcqRel,
                            Ordering::Acquire,
                        )
                        .is_err()
                    {
                        drop(ticket);
                        drop(permit);
                        return serde_json::json!({
                            "error": "request cancelled before admission",
                            "error_class": "request_cancelled",
                            "no_side_effect": true,
                        });
                    }
                    drop(ticket);
                    permit
                }
            };
            tracing::debug!(
                request_id = request_id_for_work.as_deref().unwrap_or("<none>"),
                trace_id = correlation_for_work.trace_id.as_deref(),
                case_id = correlation_for_work.case_id.as_deref(),
                assignment_id = correlation_for_work.assignment_id.as_deref(),
                world_ref = correlation_for_work.world_ref.as_deref(),
                "request admitted"
            );
            let response = dispatch_admitted(
                request,
                state,
                raw_line,
                verified_actor,
                authentication_expiry,
            )
            .await;
            drop(permit);
            response
        });
        return bounded_admitted(handle, REQUEST_TIMEOUT, request_id, admission, correlation).await;
    }

    let state = Arc::clone(state);
    bounded(
        async move { handle_request_as(request, &state, verified_actor.as_ref()).await },
        REQUEST_TIMEOUT,
        raw_line,
    )
    .await
}

/// The `(request_id, payload_hash)` a protected request dedupes on, or `None`
/// when this request is not eligible (unprotected, or carries no id).
///
/// Read off the raw line rather than matched per variant, for the reason
/// `request_entity` gives: `request_id` is optional on many protected verbs and
/// a per-variant match would silently skip any verb added later. Eligibility
/// reuses `is_protected` — the one exhaustive match — so the set of deduped
/// verbs cannot drift from the set of governed ones.
fn dedupe_key(request: &Request, raw_line: &str) -> Option<(String, String, String)> {
    // Reads that record no outcome are never deduped: the status poll, and
    // the assignment-binding read (its handler returns the joined binding
    // without recording one, so a deduped retry would answer `pending`
    // forever instead of re-running the membership check).
    if matches!(
        request,
        Request::RequestGetStatus { .. }
            | Request::AssignmentBindingGet { .. }
            | Request::SettlementProofGet { .. }
    ) {
        return None;
    }
    if !crate::identity::is_protected(request) {
        return None;
    }
    // A dry run must not bind (consume) its request_id. Decided on the parsed
    // variant, never on a raw `dry_run` field: other verbs ignore that field,
    // so trusting the raw JSON would let any of them skip replay protection.
    if matches!(request, Request::CaseAddItem { dry_run: true, .. }) {
        return None;
    }
    // A preview records nothing, so it has nothing to replay: a stray `request_id` must not bind a claim
    // (an admission ledger entry that no handler would ever complete). Decided on the parsed variant.
    if matches!(request, Request::AuthorityPreview { .. }) {
        return None;
    }
    let mut value: serde_json::Value = serde_json::from_str(raw_line).ok()?;
    let object = value.as_object_mut()?;
    // Removed before hashing: the id is the key, not part of what it keys.
    // Everything else stays in, `verb` included — so a reused id pointed at a
    // different operation is caught by the payload comparison alone.
    let request_id = object.remove("request_id")?.as_str()?.to_owned();
    if request_id.is_empty() {
        return None;
    }
    let verb = object
        .get("verb")
        .and_then(|verb| verb.as_str())
        .unwrap_or("unknown")
        .to_owned();
    let hash = crate::sfwp::correlation::payload_hash(&value);
    Some((request_id, verb, hash))
}

/// The `entity` a request attributes its work to, read off the raw line.
///
/// Read from the line rather than matched per variant for the same reason
/// `ActorClaim` is: `entity` appears on many protected verbs and is absent from
/// others, and a per-variant match would silently skip any verb added later.
fn request_entity(raw_line: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(raw_line)
        .ok()?
        .get("entity")
        .and_then(|entity| entity.as_str())
        .map(str::to_owned)
}

/// The `(case_id, approval_id)` an approval-resolving verb targets, if this
/// request is one.
///
/// Exhaustive over the three spellings that reach `decide`. A fourth would have
/// to be added here to be covered, which is why this returns a target rather
/// than a bool: the caller needs the ids anyway, so there is no version of this
/// that compiles while silently skipping the check.
fn approval_target(request: &Request) -> Option<(&str, &str)> {
    match request {
        Request::Approve {
            case_id,
            approval_id,
            ..
        }
        | Request::Reject {
            case_id,
            approval_id,
            ..
        }
        | Request::ApprovalDecide {
            case_id,
            approval_id,
            ..
        } => Some((case_id, approval_id)),
        _ => None,
    }
}

/// The bound itself, over any request future. Separated from
/// [`dispatch_bounded`] so the no-cancellation property can be asserted
/// directly: the whole guarantee lives in `spawn`-then-time-out-the-*handle*,
/// and collapsing it to `timeout(d, work)` would still compile and still pass
/// any test that only checked the response shape.
/// Await a protected request after it has either acquired admission or entered
/// the finite waiting room. A timeout before admission aborts the task; a
/// timeout after admission leaves its durable lifecycle running and observable.
async fn bounded_admitted(
    mut handle: tokio::task::JoinHandle<serde_json::Value>,
    limit: std::time::Duration,
    request_id: Option<String>,
    admission: Arc<AtomicU8>,
    correlation: RequestCorrelation,
) -> serde_json::Value {
    match tokio::time::timeout(limit, &mut handle).await {
        Ok(Ok(response)) => response,
        Ok(Err(join_error)) => serde_json::json!({
            "error": format!("request handler failed: {join_error}"),
            "error_class": "internal_error",
        }),
        Err(_) => match admission.compare_exchange(
            ADMISSION_WAITING,
            ADMISSION_CANCELLED,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => {
                // Wait for the aborted task to observe cancellation before
                // making the no-effect claim. If it won the semaphore race it
                // sees ADMISSION_CANCELLED and releases the permit without
                // crossing `dispatch_admitted`.
                handle.abort();
                let _ = handle.await;
                tracing::warn!(
                    request_id = request_id.as_deref().unwrap_or("<none>"),
                    trace_id = correlation.trace_id.as_deref(),
                    case_id = correlation.case_id.as_deref(),
                    assignment_id = correlation.assignment_id.as_deref(),
                    world_ref = correlation.world_ref.as_deref(),
                    "request deadline reached before admission; work cancelled"
                );
                serde_json::json!({
                    "error": format!(
                        "request exceeded the {}s server timeout before admission; the work was cancelled",
                        limit.as_secs()
                    ),
                    "error_class": "request_timeout",
                    "timeout_seconds": limit.as_secs(),
                    "request_id": request_id,
                    "no_side_effect": true,
                })
            }
            Err(ADMISSION_GRANTED) => {
                tracing::warn!(
                    request_id = request_id.as_deref().unwrap_or("<none>"),
                    trace_id = correlation.trace_id.as_deref(),
                    case_id = correlation.case_id.as_deref(),
                    assignment_id = correlation.assignment_id.as_deref(),
                    world_ref = correlation.world_ref.as_deref(),
                    "request deadline reached after admission; durable work continues"
                );
                let mut reply = serde_json::json!({
                    "error": format!(
                        "request exceeded the {}s server timeout after admission; the work continues",
                        limit.as_secs()
                    ),
                    "error_class": "request_timeout",
                    "timeout_seconds": limit.as_secs(),
                    "request_id": request_id,
                });
                if request_id.is_some() {
                    reply["recover_with"] = serde_json::json!("request.get_status");
                } else {
                    reply["retryable"] = serde_json::json!(true);
                }
                reply
            }
            Err(ADMISSION_CANCELLED) => {
                // Only this wrapper writes CANCELLED, so reaching it means a
                // future refactor attempted a second timeout settlement.
                serde_json::json!({
                    "error": "request admission was cancelled twice",
                    "error_class": "internal_error",
                })
            }
            Err(_) => unreachable!("admission state is one of the declared constants"),
        },
    }
}

async fn bounded<F>(work: F, limit: std::time::Duration, raw_line: &str) -> serde_json::Value
where
    F: std::future::Future<Output = serde_json::Value> + Send + 'static,
{
    let handle = tokio::spawn(work);

    match tokio::time::timeout(limit, handle).await {
        Ok(Ok(response)) => response,
        // A panicking handler must not take the connection down with it; the
        // client gets a typed failure and the loop keeps serving.
        Ok(Err(join_error)) => serde_json::json!({
            "error": format!("request handler failed: {join_error}"),
            "error_class": "internal_error",
        }),
        Err(_) => {
            // ponytail: re-parse for the id only on the timeout path — it costs
            // one JSON parse per 10-second stall and saves matching every
            // `request_id`-bearing variant by hand, which would silently miss
            // any variant added later.
            let request_id = serde_json::from_str::<serde_json::Value>(raw_line)
                .ok()
                .and_then(|value| {
                    value
                        .get("request_id")
                        .and_then(|id| id.as_str())
                        .map(str::to_owned)
                });
            let correlation = request_correlation(raw_line);
            tracing::warn!(
                request_id = request_id.as_deref().unwrap_or("<none>"),
                trace_id = correlation.trace_id.as_deref(),
                case_id = correlation.case_id.as_deref(),
                assignment_id = correlation.assignment_id.as_deref(),
                world_ref = correlation.world_ref.as_deref(),
                "request exceeded {}s; work continues",
                limit.as_secs()
            );
            let mut reply = serde_json::json!({
                "error": format!(
                    "request exceeded the {}s server timeout; the work was not cancelled",
                    limit.as_secs()
                ),
                "error_class": "request_timeout",
                "timeout_seconds": limit.as_secs(),
                "request_id": request_id,
            });
            if request_id.is_some() {
                reply["recover_with"] = serde_json::json!("request.get_status");
            } else {
                reply["retryable"] = serde_json::json!(true);
            }
            reply
        }
    }
}

/// Spawn (or replace) the live event-subscription task for a connection.
/// Replays any durable events after `from_cursor` first, then streams live
/// frames from the broadcast channel onto the connection's writer channel.
async fn start_subscription(
    state: &Arc<ServerState>,
    tx: &mpsc::Sender<String>,
    subscription: &mut Option<tokio::task::JoinHandle<()>>,
    from_cursor: Option<String>,
) -> serde_json::Value {
    // Subscribe before replaying so no event committed during replay is lost.
    let mut rx = state.event_bus.subscribe();

    let replayed = match state.events_replay_after(from_cursor.as_deref()).await {
        Ok(frames) => frames,
        Err(error) => {
            return serde_json::json!({
                "error": error.to_string(),
                "error_class": error.class(),
            });
        }
    };
    let last_replayed_cursor = replayed.last().map(|frame| frame.cursor.clone());
    for frame in &replayed {
        let line = serde_json::json!({"type": "event", "event": frame});
        // Nonblocking send: a full queue drops the frame (the client recovers
        // it via `events.get_range`); a closed writer ends the subscription.
        match tx.try_send(format!("{line}\n")) {
            Ok(()) => {}
            Err(mpsc::error::TrySendError::Full(_)) => {}
            Err(mpsc::error::TrySendError::Closed(_)) => {
                return serde_json::json!({"error": "connection closed"});
            }
        }
    }

    // Replace any prior subscription on this connection.
    if let Some(handle) = subscription.take() {
        handle.abort();
    }
    let tx_for_task = tx.clone();
    let handle = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(frame) => {
                    // Skip frames already delivered in the replay burst.
                    if let Some(last) = &last_replayed_cursor {
                        if frame.cursor.as_str() <= last.as_str() {
                            continue;
                        }
                    }
                    let line = serde_json::json!({"type": "event", "event": frame});
                    // Drop on a full queue (gap recovered via
                    // `events.get_range`); only a closed writer ends the
                    // stream.
                    match tx_for_task.try_send(format!("{line}\n")) {
                        Ok(()) => {}
                        Err(mpsc::error::TrySendError::Full(_)) => {
                            // The client can recover the gap deterministically
                            // via events.get_range; keep the live stream going.
                            continue;
                        }
                        Err(mpsc::error::TrySendError::Closed(_)) => break,
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    // The client can recover the gap deterministically via
                    // events.get_range; keep the live stream going.
                    continue;
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });
    *subscription = Some(handle);

    serde_json::json!({
        "ok": true,
        "subscribed": true,
        "replayed": replayed.len(),
    })
}

pub async fn handle_request(request: Request, state: &Arc<ServerState>) -> serde_json::Value {
    handle_request_as(request, state, None).await
}

/// [`handle_request`], carrying the actor the identity gate verified.
///
/// Separate entry point rather than a changed signature because the actor is
/// only knowable at the connection level (`SO_PEERCRED`), and every in-process
/// caller — the CLI-facing paths and the test suites — legitimately has none.
/// Those callers get `None` and the behaviour they always had; a socket request
/// carries the verified actor — id *and* role — through to the records it
/// produces.
/// Push the freeze anchors a case owes (WP-14, F5). The push is an external
/// process bounded by its own timeout and runs OUTSIDE the case lock; only the
/// receipt append takes the lock, and it re-checks that the entry is still
/// unpublished. A failed or timed-out push leaves the entry pending for the
/// next pass; it never changes a case write's response.
async fn deliver_field_anchors(state: &Arc<ServerState>, case_id: &str) {
    if sfwp::case_records::configured_publisher().is_none() {
        return;
    }
    let (root, case) = (state.root.clone(), case_id.to_string());
    let work = {
        let (r, c) = (root.clone(), case.clone());
        tokio::task::spawn_blocking(move || sfwp::case_records::anchor_work_for(&r, &c))
            .await
            .unwrap_or_default()
    };
    for entry in work {
        let (Some(id), Some(digest)) = (
            entry["id"].as_str().map(str::to_string),
            entry["digest"].as_str().map(str::to_string),
        ) else {
            continue;
        };
        let receipt = tokio::task::spawn_blocking(move || {
            sfwp::case_records::configured_publisher()
                .ok_or_else(|| "no anchor publisher configured".to_string())
                .and_then(|p| {
                    sfwp::case_records::AnchorPublisher::publish(&p, "freeze", &id, &digest)
                })
        })
        .await;
        let Ok(Ok(receipt)) = receipt else { continue };
        let lock = state.acquire_case_lock(case_id).await;
        let (r, c) = (root.clone(), case.clone());
        let _ = tokio::task::spawn_blocking(move || {
            sfwp::case_records::record_anchor_receipt_for(&r, &c, &entry, receipt)
        })
        .await;
        drop(lock);
        state.prune_case_lock(case_id).await;
    }
}

/// E §11 "Partial freeze": complete or abandon a case's prepared freezes under
/// the case lock (F9). The kernel's `recover` interleaved with an append would
/// race on `seq` and the outbox files, so the server entry point is this one.
pub async fn recover_field_case(
    state: &Arc<ServerState>,
    case_id: &str,
) -> Result<sfwp::case_records::Recovered, ForgeError> {
    let lock = state.acquire_case_lock(case_id).await;
    let (root, case) = (state.root.clone(), case_id.to_string());
    let out =
        tokio::task::spawn_blocking(move || sfwp::case_records::recover_for(&root, &case)).await;
    drop(lock);
    state.prune_case_lock(case_id).await;
    out.map_err(|error| ForgeError::io("case recovery task failed", std::io::Error::other(error)))?
}

pub async fn handle_request_as(
    mut request: Request,
    state: &Arc<ServerState>,
    verified: Option<&crate::identity::ResolvedActor>,
) -> serde_json::Value {
    // #117 D4: from here on a request's `request_id` is its actor-scoped correlation key. The handlers
    // below use it for nothing but the correlation store and the case locator, so scoping it once at
    // this choke point keeps every record keyed exactly as dispatch admitted it.
    scope_request_id(&mut request, verified.map_or("", |actor| actor.actor_id()));
    // F-08: the gate verified this principal *and* its role on the socket
    // peer, so every authority evaluation below must see both. A request that
    // never crossed the socket (`handle_request`) legitimately has no verified
    // identity and keeps the historical local-operator shape — the fallback is
    // spelled once here rather than re-assumed at each evaluation site.
    let verified_role = verified
        .map(|actor| actor.role().clone())
        .unwrap_or_else(|| {
            tracing::debug!(
                "no verified socket identity for this request; \
             authority evaluations use the local-default operator role"
            );
            ActorRole::Operator
        });
    let actor_id = verified.map(|actor| actor.actor_id());
    match request {
        Request::Submit {
            payload,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "case.submit");
            let response = commit_plan(state, payload, verified_role).await;
            record_outcome(state, request_id.as_deref(), "case.submit", &response);
            response
        }
        Request::Status { case_id } => {
            let cases = state.cases.lock().await;
            match cases.get(&case_id) {
                Some(entry) => serde_json::to_value(entry).unwrap_or_default(),
                None => serde_json::json!({"error": "case not found"}),
            }
        }
        Request::Approve {
            case_id,
            approval_id,
            note,
            request_id,
            preconditions,
        } => {
            decide(
                state,
                true,
                "approval.approve",
                "approval.approved",
                &case_id,
                &approval_id,
                note.as_deref(),
                request_id.as_deref(),
                preconditions.as_ref(),
                actor_id,
            )
            .await
        }
        Request::Reject {
            case_id,
            approval_id,
            note,
            request_id,
            preconditions,
        } => {
            decide(
                state,
                false,
                "approval.reject",
                "approval.rejected",
                &case_id,
                &approval_id,
                note.as_deref(),
                request_id.as_deref(),
                preconditions.as_ref(),
                actor_id,
            )
            .await
        }
        Request::AuthorityRequest {
            envelope,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "authority.request");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        tokio::task::spawn_blocking(move || {
                            cep_authority::respond(&config, &root, &envelope, &caller)
                        })
                        .await
                        .unwrap_or_else(|_| {
                            serde_json::json!({
                                "error": "authority evaluation task failed",
                                "error_class": "cep_authority_internal",
                            })
                        })
                    }
                }
                // Never the local-default operator: an authority decision is only issued to a verified peer.
                None => serde_json::json!({
                    "error": "authority_request requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(state, request_id.as_deref(), "authority.request", &response);
            response
        }
        Request::AuthorityPreview {
            envelope,
            require_hardened,
        } => match verified {
            Some(actor) => {
                let config = state.config();
                if let Some(refusal) = require_hardened
                    .then(|| cep_authority::require_hardened_profile(&config))
                    .flatten()
                {
                    refusal
                } else {
                    let caller = sea_forge_core::types::Actor {
                        actor_id: actor.actor_id().to_string(),
                        role: verified_role.clone(),
                    };
                    let root = state.root.clone();
                    tokio::task::spawn_blocking(move || {
                        cep_authority::preview(&config, &root, &envelope, &caller)
                    })
                    .await
                    .unwrap_or_else(|_| cep_authority::preview_indeterminate("preview_task_failed"))
                }
            }
            // Same as authority_request: the outcome is revealed to a verified actor only.
            None => serde_json::json!({
                "error": "authority_preview requires a verified socket identity",
                "error_class": "identity_required",
            }),
        },
        Request::AuthorityApproval {
            approval_id,
            resolution,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "authority.approval");
            let response = match (verified, resolution.as_str()) {
                (Some(actor), "approved" | "rejected") => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let resolver = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        let approve = resolution == "approved";
                        tokio::task::spawn_blocking(move || {
                            cep_authority::resolve(&config, &root, &approval_id, approve, &resolver)
                        })
                        .await
                        .unwrap_or_else(|_| {
                            serde_json::json!({
                                "error": "approval task failed",
                                "error_class": "cep_authority_internal",
                            })
                        })
                    }
                }
                (None, _) => serde_json::json!({
                    "error": "authority_approval requires a verified socket identity",
                    "error_class": "identity_required",
                }),
                _ => serde_json::json!({
                    "error": "resolution must be approved or rejected",
                    "error_class": "cep_request_invalid",
                    "no_side_effect": true,
                }),
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "authority.approval",
                &response,
            );
            response
        }
        Request::AuthorityEvidence {
            envelope,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "authority.evidence");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        tokio::task::spawn_blocking(move || {
                            cep_authority::submit_evidence(&config, &root, &envelope, &caller)
                        })
                        .await
                        .unwrap_or_else(|_| {
                            serde_json::json!({
                                "error": "evidence task failed",
                                "error_class": "cep_authority_internal",
                            })
                        })
                    }
                }
                None => serde_json::json!({
                    "error": "authority_evidence requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "authority.evidence",
                &response,
            );
            response
        }
        Request::AuthoritySettle {
            operation_id,
            criterion_evidence,
            comparison_evidence,
            artifact_registration,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "authority.settle");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        tokio::task::spawn_blocking(move || {
                            cep_authority::settle(
                                &config,
                                &root,
                                &operation_id,
                                &caller,
                                criterion_evidence.as_ref(),
                                comparison_evidence.as_ref(),
                                artifact_registration.as_ref(),
                            )
                        })
                        .await
                        .unwrap_or_else(|_| {
                            serde_json::json!({
                                "error": "settlement task failed",
                                "error_class": "cep_authority_internal",
                                "no_side_effect": false,
                            })
                        })
                    }
                }
                None => serde_json::json!({
                    "error": "authority_settle requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(state, request_id.as_deref(), "authority.settle", &response);
            response
        }
        Request::AuthoritySettleReceipt {
            operation_id,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "authority.settle_receipt");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        tokio::task::spawn_blocking(move || {
                            cep_authority::settle_receipt(&config, &root, &operation_id, &caller)
                        })
                        .await
                        .unwrap_or_else(|_| {
                            // The task may have committed before it failed: never claim no effect.
                            cep_authority::receipt_refusal(
                                "cep_authority_internal",
                                "the settlement receipt could not be issued",
                                true,
                            )
                        })
                    }
                }
                None => serde_json::json!({
                    "error": "authority_settle_receipt requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "authority.settle_receipt",
                &response,
            );
            response
        }
        Request::AuthorityClosure {
            operation_id,
            discrimination_observation_id,
            verification_observation_ids,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "authority.closure");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        tokio::task::spawn_blocking(move || {
                            cep_authority::closure(
                                &config,
                                &root,
                                &operation_id,
                                &discrimination_observation_id,
                                &verification_observation_ids,
                                &caller,
                            )
                        })
                        .await
                        .unwrap_or_else(|_| {
                            serde_json::json!({
                                "error": "closure task failed",
                                "error_class": "cep_authority_internal",
                            })
                        })
                    }
                }
                None => serde_json::json!({
                    "error": "authority_closure requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(state, request_id.as_deref(), "authority.closure", &response);
            response
        }
        Request::AuthorityQualificationLoss {
            evidence,
            state: loss_state,
            reason,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "authority.qualification_loss");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        tokio::task::spawn_blocking(move || {
                            cep_authority::record_qualification_loss(
                                &config,
                                &root,
                                &evidence,
                                &loss_state,
                                &reason,
                                &caller,
                            )
                        })
                        .await
                        .unwrap_or_else(|_| {
                            serde_json::json!({
                                "error": "qualification loss task failed",
                                "error_class": "cep_authority_internal",
                            })
                        })
                    }
                }
                None => serde_json::json!({
                    "error": "authority_qualification_loss requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "authority.qualification_loss",
                &response,
            );
            response
        }
        Request::AuthorityApprovals => {
            let config = state.config();
            let root = state.root.clone();
            tokio::task::spawn_blocking(move || cep_authority::list(&config, &root))
                .await
                .unwrap_or_else(|_| {
                    serde_json::json!({
                        "error": "approval listing task failed",
                        "error_class": "cep_authority_internal",
                    })
                })
        }
        Request::AuthorityTransitions => {
            let config = state.config();
            let root = state.root.clone();
            tokio::task::spawn_blocking(move || cep_authority::transitions(&config, &root))
                .await
                .unwrap_or_else(|_| {
                    serde_json::json!({
                        "error": "transition listing task failed",
                        "error_class": "cep_authority_internal",
                    })
                })
        }
        Request::AuthorityPromote {
            proposal,
            matrix,
            envelope,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "authority.promote");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        tokio::task::spawn_blocking(move || {
                            cep_authority::promote(
                                &config, &root, &proposal, &matrix, &envelope, &caller,
                            )
                        })
                        .await
                        .unwrap_or_else(|_| {
                            serde_json::json!({
                                "error": "promotion task failed",
                                "error_class": "cep_authority_internal",
                            })
                        })
                    }
                }
                // A promotion is attributed to a verified peer, never the local-default operator.
                None => serde_json::json!({
                    "error": "authority_promote requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(state, request_id.as_deref(), "authority.promote", &response);
            response
        }
        Request::AuthorityRepin {
            to_world_ref,
            reason,
            envelope,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "authority.repin");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        tokio::task::spawn_blocking(move || {
                            cep_authority::repin(
                                &config,
                                &root,
                                &to_world_ref,
                                &reason,
                                &envelope,
                                &caller,
                            )
                        })
                        .await
                        .unwrap_or_else(|_| {
                            serde_json::json!({
                                "error": "re-pin task failed",
                                "error_class": "cep_authority_internal",
                            })
                        })
                    }
                }
                None => serde_json::json!({
                    "error": "authority_repin requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(state, request_id.as_deref(), "authority.repin", &response);
            response
        }
        Request::AuthorityPin => {
            let config = state.config();
            let root = state.root.clone();
            tokio::task::spawn_blocking(move || cep_authority::pin(&config, &root))
                .await
                .unwrap_or_else(|_| {
                    serde_json::json!({
                        "error": "pin listing task failed",
                        "error_class": "cep_authority_internal",
                    })
                })
        }
        Request::AgentList => agent_probe::list(&state.config().agent),
        Request::AgentProbe {
            endpoint,
            prompt,
            model,
            policy,
            entity,
            process,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "agent.probe");
            let response = match state.semaphore.acquire().await {
                Ok(permit) => {
                    let config = state.config();
                    let result = agent_probe::probe(
                        &config,
                        agent_probe::ProbeRequest {
                            endpoint_id: &endpoint,
                            prompt: &prompt,
                            model: model.as_deref(),
                            policy_path: &policy,
                            entity: &entity,
                            process: &process,
                            actor_role: verified_role.clone(),
                        },
                        &agent_probe::EnvironmentCredentialResolver,
                    )
                    .await;
                    drop(permit);
                    match result {
                        Ok(outcome) => serde_json::to_value(outcome).unwrap_or_else(
                            |_| serde_json::json!({"error":"probe response serialization failed"}),
                        ),
                        Err(error) => serde_json::json!({
                            "error": error.to_string(),
                            "error_class": error.class(),
                        }),
                    }
                }
                Err(_) => serde_json::json!({
                    "error": "server semaphore unavailable",
                    "error_class": "server_unavailable",
                }),
            };
            record_outcome(state, request_id.as_deref(), "agent.probe", &response);
            response
        }
        Request::Delegate {
            case_id: field_case_id,
            episode_ref,
            assignment_id,
            assignment,
            endpoint,
            instruction,
            run_id: requested_run_id,
            model,
            max_turns,
            token_budget,
            criteria,
            policy,
            entity,
            process,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "agent_run.delegate");
            let gate = admit_episode(
                state,
                sfwp::episode_gate::Verb::Delegate,
                &field_case_id,
                None,
                &episode_ref,
                &serde_json::Value::Null,
                assignment_id.as_deref(),
                GateActor {
                    actor: actor_id,
                    role: verified.map(|a| a.role()),
                    gateway: verified
                        .and_then(|a| a.delegation())
                        .map(|d| d.gateway_actor_id()),
                    endpoint: Some(&endpoint),
                    timeout_s: u64::from(max_turns),
                    assignment: assignment.filter(|_| assignment_id.is_some()),
                    instruction: Some(instruction.clone()),
                    delegate_principal: None,
                },
            )
            .await;
            // The admission released its lock; the execution starts under a
            // fresh admission of THE guard (a suspension or a close that landed
            // since is honoured), never on the admission's word.
            let gate = match gate {
                Ok(admission) if admission.field_case => readmit_execution(state, &field_case_id)
                    .await
                    .map(|()| admission),
                other => other,
            };
            let response = match gate {
                Err(refusal) => refusal,
                Ok(_) => {
                    delegate_inner(
                        state,
                        &endpoint,
                        &instruction,
                        requested_run_id,
                        model.as_deref(),
                        max_turns,
                        token_budget,
                        criteria,
                        &policy,
                        &entity,
                        &process,
                        verified_role.clone(),
                    )
                    .await
                }
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "agent_run.delegate",
                &response,
            );
            response
        }
        Request::CancelDelegation {
            run_id,
            policy,
            entity,
            process,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "agent_run.cancel_delegation");
            let response =
                cancel_delegation(state, &run_id, &policy, &entity, &process, verified_role).await;
            record_outcome(
                state,
                request_id.as_deref(),
                "agent_run.cancel_delegation",
                &response,
            );
            response
        }
        Request::Ask {
            kind,
            subject,
            purpose,
            case,
            scope,
            actor_id: requested_actor,
        } => {
            let scope = match sea_forge_core::contract::Scope::parse(&scope) {
                Ok(scope) => scope,
                Err(error) => return serde_json::json!({"error": error.to_string()}),
            };
            let Some(question_kind) = sea_forge_thoth::protocol::parse_question_kind(&kind) else {
                return serde_json::json!({"error": format!("unknown question kind: {kind}")});
            };
            // Disclosure is scoped to the asker, so the asker must be the
            // identity the gate verified — not one the request nominated.
            let asker = actor_id.map(str::to_owned).unwrap_or(requested_actor);
            let root = state.root.clone();
            let result = tokio::task::spawn_blocking(move || {
                sea_forge_thoth::service::ask(
                    &root,
                    &asker,
                    &scope,
                    question_kind,
                    &subject,
                    &purpose,
                    case.as_deref(),
                )
            })
            .await
            .map_err(|e| ForgeError::Internal(format!("ask task panic: {e}")))
            .and_then(|result| result);
            match result {
                // Projected through the SFWP view rather than serialized
                // straight out of the kernel type, so the contract the
                // Workbench validates against is generated from something this
                // layer owns (ADR-005, GEN-01).
                Ok(answer) => serde_json::to_value(sfwp::thoth::ThothAnswerView::from(answer))
                    .unwrap_or_else(
                        |_| serde_json::json!({"error": "answer serialization failed"}),
                    ),
                Err(error) => {
                    serde_json::json!({"error": error.to_string(), "error_class": error.class()})
                }
            }
        }

        // --- SFWP additive methods (Task 3) --------------------------------
        Request::SystemHello {
            protocol_version,
            client: _,
        } => match sfwp::hello(&protocol_version) {
            Ok(result) => serde_json::to_value(result)
                .unwrap_or_else(|_| serde_json::json!({"error": "hello serialization failed"})),
            // Rejected protocol versions are an explicit error response (not
            // a struct dump masquerading as a successful result): the
            // `error`/`error_class` discriminators mirror the rest of
            // `handle_request`, and the UnsupportedVersion payload fields are
            // surfaced verbatim for the client to act on.
            Err(unsupported) => serde_json::json!({
                "error": unsupported.error,
                "error_class": unsupported.error_class,
                "requested": unsupported.requested,
                "supported": unsupported.supported,
            }),
        },
        Request::SystemDescribe => serde_json::to_value(sfwp::describe())
            .unwrap_or_else(|_| serde_json::json!({"error": "describe serialization failed"})),
        Request::SystemGetSchema { method } => {
            serde_json::to_value(sfwp::get_schema(method.as_deref()))
                .unwrap_or_else(|_| serde_json::json!({"error": "get_schema serialization failed"}))
        }
        Request::RequestGetStatus {
            request_id,
            owner_actor_id,
        } => request_status(state, verified, request_id, owner_actor_id).await,
        Request::SettlementProofGet { operation_id } => match verified {
            Some(actor) => {
                let config = state.config();
                let caller = sea_forge_core::types::Actor {
                    actor_id: actor.actor_id().to_string(),
                    role: verified_role.clone(),
                };
                let root = state.root.clone();
                tokio::task::spawn_blocking(move || {
                    cep_authority::settlement_proof(&config, &root, &operation_id, &caller)
                })
                .await
                .unwrap_or_else(|_| {
                    serde_json::json!({
                        "error": "settlement proof lookup failed",
                        "error_class": "cep_authority_internal",
                    })
                })
            }
            None => serde_json::json!({
                "error": "settlement_proof_get requires a verified socket identity",
                "error_class": "identity_required",
            }),
        },
        Request::EventsGetRange {
            from_cursor,
            to_cursor,
            limit,
        } => match state
            .events_get_range(from_cursor.as_deref(), to_cursor.as_deref(), limit)
            .await
        {
            Ok(events) => serde_json::json!({"events": events}),
            Err(error) => {
                serde_json::json!({"error": error.to_string(), "error_class": error.class()})
            }
        },
        // Inspect projection: always answers with a shaped view (infallible),
        // per `unknown ≠ unavailable`. Mirrors the thin `system.describe` arm —
        // call the typed builder and serialize its result directly, no wrapper.
        Request::ReadinessGet { intended_operation } => {
            let view = sfwp::readiness::get(
                &state.config(),
                sfwp::readiness::ReadinessGetParams { intended_operation },
            );
            serde_json::to_value(view)
                .unwrap_or_else(|_| serde_json::json!({"error": "readiness serialization failed"}))
        }
        // These two are connection-scoped and handled inside
        // `handle_connection`; reaching here means a caller invoked
        // `handle_request` directly (in-process), where no live subscription
        // exists. Answer cleanly rather than panicking.
        Request::EventsSubscribe { .. } | Request::EventsUnsubscribe => {
            serde_json::json!({
                "error": "events.subscribe/unsubscribe require a live connection",
                "error_class": "input_error",
            })
        }
        // Also connection-scoped: the answer is derived from the peer's uid,
        // which `dispatch_bounded` holds and this level does not. Answer with
        // the honest shape — no peer, therefore nothing claimable — rather than
        // inventing a uid or panicking.
        Request::IdentityGet => serde_json::to_value(state.config().identity.describe(None))
            .unwrap_or_else(|_| serde_json::json!({"error": "identity serialization failed"})),
        // Inspect projections (Task 6): shaped views, never propagated errors.
        Request::CaseEntryOptions => serde_json::to_value(sfwp::case::entry_options(&state.root))
            .unwrap_or_else(|_| serde_json::json!({"error": "entry_options serialization failed"})),
        Request::CasePreflight { params } => {
            serde_json::to_value(sfwp::case::preflight(&state.root, params))
                .unwrap_or_else(|_| serde_json::json!({"error": "preflight serialization failed"}))
        }
        Request::CaseList => case_view_response(sfwp::case_views::checked_list(&state.root)),
        Request::CaseGetOverview { case_id } => {
            // The digest must describe exactly the state returned. Hold the
            // case lock (so `case.add_item`, which commits and materializes
            // under it, cannot land half-way) and bracket the read with the
            // digest: if the ledger moved while reading, read again, and if it
            // keeps moving return the overview without a digest rather than a
            // digest for a different state.
            let _case_lock = state.acquire_case_lock(&case_id).await;
            let mut response = None;
            for _ in 0..3 {
                let before = current_record_digest(&state.root, &case_id, "case", &case_id);
                let overview = sfwp::case_views::get_overview(&state.root, &case_id);
                let after = current_record_digest(&state.root, &case_id, "case", &case_id);
                let stable = before.as_ref().map(|d| &d.expected_digest)
                    == after.as_ref().map(|d| &d.expected_digest);
                response = Some(overview.map(|mut overview| {
                    overview.digest = if stable { after } else { None };
                    overview
                }));
                if stable {
                    break;
                }
            }
            drop(_case_lock);
            state.prune_case_lock(&case_id).await;
            case_view_response(response.expect("loop runs at least once"))
        }
        Request::CaseGetHorizon { case_id } => {
            case_view_response(sfwp::case_views::get_horizon(&state.root, &case_id))
        }
        Request::RunList { case_id } => run_view_response(sfwp::run_views::checked_list(
            &state.root,
            case_id.as_deref(),
        )),
        Request::RunGet { run_id } => run_view_response(sfwp::run_views::get(&state.root, &run_id)),
        Request::AssetList => {
            serde_json::to_value(sfwp::assets::list(&state.root, &state.config().agent))
                .unwrap_or_else(|_| serde_json::json!({"error": "asset list serialization failed"}))
        }
        Request::DelegationList => {
            // Snapshot the live handles under one lock, then project outside it:
            // the projection also touches the filesystem, and holding the
            // delegation map across that would put disk latency on the path of
            // every cancellation.
            let live = state
                .delegations
                .lock()
                .await
                .iter()
                .map(|(run_id, handle)| {
                    (
                        run_id.clone(),
                        sfwp::delegations::LiveDelegation {
                            case_id: handle.case_id.clone(),
                            cancellation_requested: handle.requested.load(Ordering::SeqCst),
                        },
                    )
                })
                .collect();
            serde_json::to_value(sfwp::delegations::list(&state.root, &live)).unwrap_or_else(
                |_| serde_json::json!({"error": "delegation list serialization failed"}),
            )
        }
        Request::DelegationPreview { params } => serde_json::to_value(
            sfwp::delegation_preview::preview(&state.root, &state.config().agent, params),
        )
        .unwrap_or_else(
            |_| serde_json::json!({"error": "delegation preview serialization failed"}),
        ),
        Request::ApprovalList { case_id } => {
            let mut list = sfwp::approvals::list(&state.root, case_id.as_deref());
            for approval in &mut list.approvals {
                approval.digest = current_record_digest(
                    &state.root,
                    &approval.case_id,
                    "approval",
                    &approval.approval_id,
                );
            }
            serde_json::to_value(list).unwrap_or_else(
                |_| serde_json::json!({"error": "approval list serialization failed"}),
            )
        }
        Request::ApprovalDecide {
            case_id,
            approval_id,
            decision,
            note,
            request_id,
            preconditions,
        } => {
            // Route to the same `decide` helper `Approve`/`Reject` use. An
            // unknown verdict is refused outright: defaulting it would resolve
            // a governed decision on the server's guess.
            let (approved, method, event_kind) = match decision.as_str() {
                "approve" => (true, "approval.approve", "approval.approved"),
                "reject" => (false, "approval.reject", "approval.rejected"),
                other => {
                    return serde_json::json!({
                        "error": format!("unknown approval decision {other:?}; expected \"approve\" or \"reject\""),
                        "error_class": "invalid_decision",
                    })
                }
            };
            decide(
                state,
                approved,
                method,
                event_kind,
                &case_id,
                &approval_id,
                note.as_deref(),
                request_id.as_deref(),
                preconditions.as_ref(),
                actor_id,
            )
            .await
        }
        Request::CaseCommit {
            template_ref,
            params,
            policy,
            entity,
            process,
            timeout,
            request_id,
            preconditions,
        } => {
            record_pending(state, request_id.as_deref(), "case.commit");

            // Read the template once. The precondition is checked against these
            // bytes and the plan is instantiated from these same bytes, so an
            // edit between the check and the commit cannot slip a different
            // plan past an accepted digest.
            let loaded = {
                let root = state.root.clone();
                let template_ref = template_ref.clone();
                tokio::task::spawn_blocking(move || {
                    sfwp::case::load_template_once(&root, &template_ref)
                })
                .await
                .map_err(|e| ForgeError::Internal(format!("load template task panic: {e}")))
                .and_then(|result| result)
            };

            // A pinned commit is made under one loaded policy: the value the
            // pin is compared with authorizes everything the commit runs.
            let pinned_policy = match &preconditions {
                Some(precondition) if precondition.policy_bundle_digest.is_some() => {
                    match agent_probe::resolve_policy_path(&state.root, &policy)
                        .and_then(|path| AuthorityPolicyBundle::load(&path))
                    {
                        Ok(bundle) => Some(Arc::new(bundle)),
                        Err(error) => {
                            let response = forge_error_response(&error);
                            record_outcome(state, request_id.as_deref(), "case.commit", &response);
                            return response;
                        }
                    }
                }
                _ => None,
            };

            // Evaluate the precondition first — before any side effect.
            if let Some(precondition) = &preconditions {
                let resolver = PlanRecordResolver {
                    loaded: loaded.as_ref().ok(),
                    template_ref: &template_ref,
                    params: &params,
                    policy: pinned_policy.as_deref(),
                };
                match sfwp::precondition::evaluate(precondition, &resolver) {
                    Ok(Some(rejected)) => {
                        let response = serde_json::to_value(&rejected).unwrap_or_else(|_| {
                            serde_json::json!({"error": "rejected_as_stale serialization failed"})
                        });
                        record_outcome(state, request_id.as_deref(), "case.commit", &response);
                        return response;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        let response = serde_json::json!({
                            "error": error.to_string(),
                            "error_class": error.class(),
                        });
                        record_outcome(state, request_id.as_deref(), "case.commit", &response);
                        return response;
                    }
                }
            }

            if let Some(pause) = take_pause(&COMMIT_PAUSES, &state.root) {
                pause.reached.notify_one();
                pause.resume.notified().await;
            }

            let response = match loaded {
                Ok(loaded) => match instantiate_plan_file(state, &loaded, &params).await {
                    Ok(plan_path) => {
                        let payload = SubmitPayload {
                            intent: None,
                            plan: Some(plan_path),
                            policy,
                            entity,
                            process,
                            timeout,
                            correlation_request_id: request_id.clone(),
                            pinned_policy,
                        };
                        commit_plan(state, payload, verified_role).await
                    }
                    Err(error) => serde_json::json!({
                        "error": error.to_string(),
                        "error_class": error.class(),
                    }),
                },
                Err(error) => serde_json::json!({
                    "error": error.to_string(),
                    "error_class": error.class(),
                }),
            };
            record_outcome(state, request_id.as_deref(), "case.commit", &response);
            response
        }
        // --- Case mutation and execution verbs (T04, ADR-003) -------------
        // All attributed to the identity-gate-verified actor (the historical
        // local-operator default for in-process callers), all executed on a
        // blocking thread, all publishing one EventFrame per case trace
        // append (see `sfwp::case_mutations`).
        Request::CaseAddItem {
            case_id,
            item,
            policy,
            request_id,
            dry_run,
            preconditions,
        } => {
            // A dry run writes no correlation record: it is a read.
            let request_id = request_id.filter(|_| !dry_run);
            record_pending(state, request_id.as_deref(), "case.add_item");
            let actor = actor_id.unwrap_or("operator_local").to_string();
            let response = match sfwp::case_mutations::add_item(
                state,
                &actor,
                &case_id,
                item,
                &policy,
                dry_run,
                preconditions.as_ref(),
            )
            .await
            {
                Ok(result) => result,
                Err(error) => forge_error_response(&error),
            };
            record_outcome(state, request_id.as_deref(), "case.add_item", &response);
            response
        }
        Request::CaseRecordAppend {
            case_id,
            kind,
            payload,
            idempotency_key,
            contract,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "case.record.append");
            // No verified identity means no principal: the shared
            // `operator_local` fallback is not an identity a settlement or a
            // freeze can be attributed to (the kernel refuses an empty one).
            let principal = actor_id.unwrap_or("").to_string();
            // The delegation chain the gate established: the gateway that
            // spoke for the end user (if any), then the end user.
            let chain: Vec<String> = verified
                .and_then(|actor| actor.delegation())
                .map(|d| d.gateway_actor_id().to_string())
                .into_iter()
                .collect();
            let role = serde_json::to_value(&verified_role)
                .ok()
                .and_then(|v| v.as_str().map(String::from))
                .unwrap_or_else(|| "operator".to_string());
            let response = {
                let case_lock = state.acquire_case_lock(&case_id).await;
                let root = state.root.clone();
                let case = case_id.clone();
                let config = state.config();
                let result = tokio::task::spawn_blocking(move || {
                    // The world pin (WP-18) is read inside the case lock, so the
                    // freeze check and the write see one pin.
                    let pinned = cep_authority::pinned_world(&config, &root);
                    sfwp::case_records::run_verb(
                        &root,
                        &case,
                        &principal,
                        &role,
                        kind,
                        payload,
                        idempotency_key,
                        chain,
                        contract,
                        pinned,
                    )
                })
                .await;
                drop(case_lock);
                state.prune_case_lock(&case_id).await;
                // Owed anchors are pushed with the case lock released.
                deliver_field_anchors(state, &case_id).await;
                match result {
                    Ok(Ok(value)) => value,
                    Ok(Err(error)) => forge_error_response(&error),
                    Err(error) => forge_error_response(&ForgeError::Internal(format!(
                        "case.record.append task panic: {error}"
                    ))),
                }
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "case.record.append",
                &response,
            );
            response
        }
        Request::CaseFieldGet { case_id, .. } => {
            let viewer = actor_id.unwrap_or("").to_string();
            field_case_read(state, case_id, viewer, false).await
        }
        Request::CaseContinuation { case_id, .. } => {
            let viewer = actor_id.unwrap_or("").to_string();
            field_case_read(state, case_id, viewer, true).await
        }
        Request::AssignmentBindingGet {
            case_id,
            assignment_id,
            ..
        } => {
            let viewer = actor_id.unwrap_or("").to_string();
            let case_lock = state.acquire_case_lock(&case_id).await;
            let root = state.root.clone();
            let (case, assignment) = (case_id.clone(), assignment_id.clone());
            let result = tokio::task::spawn_blocking(move || {
                sfwp::assignment_binding::get(&root, &case, &assignment, &viewer)
            })
            .await;
            drop(case_lock);
            state.prune_case_lock(&case_id).await;
            match result {
                Ok(Ok(Ok(value))) => value,
                // The trusted read's integrity refusal, or the §9 hidden shape.
                Ok(Ok(Err(frame))) => frame,
                Ok(Err(error)) => forge_error_response(&error),
                Err(error) => forge_error_response(&ForgeError::Internal(format!(
                    "assignment binding read task panic: {error}"
                ))),
            }
        }
        Request::AssignmentDelegateAdmit {
            case_id,
            episode_ref,
            assignment_id,
            assignment,
            instruction,
            delegate_principal,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "assignment.delegate_admit");
            // The delegator is the canonical admission caller (the effective
            // actor, `on_behalf_of` already resolved by the identity gate) —
            // the same attribution a `delegate` link records.
            let gate = admit_episode(
                state,
                sfwp::episode_gate::Verb::DelegateAdmit,
                &case_id,
                None,
                &episode_ref,
                &serde_json::Value::Null,
                assignment_id.as_deref(),
                GateActor {
                    actor: actor_id,
                    role: verified.map(|a| a.role()),
                    gateway: verified
                        .and_then(|a| a.delegation())
                        .map(|d| d.gateway_actor_id()),
                    endpoint: None,
                    timeout_s: 0,
                    assignment: assignment.filter(|_| assignment_id.is_some()),
                    instruction: Some(instruction.clone()),
                    delegate_principal: Some(&delegate_principal),
                },
            )
            .await;
            let response = match gate {
                Err(refusal) => refusal,
                Ok(admission) => match (admission.assignment_binding, admission.episode) {
                    (Some(binding), Some(episode)) => serde_json::json!({
                        "outcome": "admitted",
                        "case_id": case_id,
                        "assignment_id": assignment_id,
                        "episode_ref": episode.episode_ref,
                        "binding": binding,
                        "link_id": binding["link_id"],
                        "run_id": binding["run_id"],
                        "binding_digest": binding["binding_digest"],
                        "reused": admission.binding_reused,
                    }),
                    _ => serde_json::json!({
                        "outcome": "refused", "code": "SCHEMA_INVALID",
                        "message": "assignment_delegate_admit requires a Field Case",
                        "no_side_effect": true,
                    }),
                },
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "assignment.delegate_admit",
                &response,
            );
            response
        }
        Request::CaseReopen {
            case_id,
            policy,
            reason,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "case.reopen");
            let actor = actor_id.unwrap_or("operator_local").to_string();
            let response = match sfwp::case_mutations::reopen(
                state,
                &actor,
                &case_id,
                &policy,
                reason.as_deref(),
            )
            .await
            {
                Ok(result) => serde_json::to_value(result).unwrap_or_else(
                    |_| serde_json::json!({"error": "reopen serialization failed"}),
                ),
                Err(error) => forge_error_response(&error),
            };
            record_outcome(state, request_id.as_deref(), "case.reopen", &response);
            response
        }
        Request::CaseTerminate {
            case_id,
            reason,
            policy,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "case.terminate");
            let actor = actor_id.unwrap_or("operator_local").to_string();
            let response =
                match sfwp::case_mutations::terminate(state, &actor, &case_id, &reason, &policy)
                    .await
                {
                    Ok(result) => serde_json::to_value(result).unwrap_or_else(
                        |_| serde_json::json!({"error": "terminate serialization failed"}),
                    ),
                    Err(error) => forge_error_response(&error),
                };
            record_outcome(state, request_id.as_deref(), "case.terminate", &response);
            response
        }
        Request::CaseAdvance {
            case_id,
            episode_ref,
            transition_items,
            policy,
            timeout,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "case.advance");
            let response = match admit_episode(
                state,
                sfwp::episode_gate::Verb::CaseAdvance,
                &case_id,
                None,
                &episode_ref,
                &transition_items,
                None,
                GateActor {
                    actor: actor_id,
                    role: verified.map(|a| a.role()),
                    gateway: verified
                        .and_then(|a| a.delegation())
                        .map(|d| d.gateway_actor_id()),
                    endpoint: None,
                    timeout_s: timeout,
                    ..GateActor::default()
                },
            )
            .await
            {
                Err(refusal) => refusal,
                Ok(admission) if !admission.transitions.is_empty() => {
                    transition_only(
                        state,
                        actor_id,
                        verified_role,
                        &case_id,
                        admission.transitions,
                        &policy,
                        timeout,
                    )
                    .await
                }
                Ok(_) => {
                    advance_response(
                        state,
                        actor_id,
                        verified_role,
                        &case_id,
                        episode_scope_item(&episode_ref),
                        &policy,
                        timeout,
                    )
                    .await
                }
            };
            record_outcome(state, request_id.as_deref(), "case.advance", &response);
            response
        }
        Request::ItemExecute {
            case_id,
            item_id,
            episode_ref,
            policy,
            timeout,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "item.execute");
            let response = match admit_episode(
                state,
                sfwp::episode_gate::Verb::ItemExecute,
                &case_id,
                Some(&item_id),
                &episode_ref,
                &serde_json::Value::Null,
                None,
                GateActor {
                    actor: actor_id,
                    role: verified.map(|a| a.role()),
                    gateway: verified
                        .and_then(|a| a.delegation())
                        .map(|d| d.gateway_actor_id()),
                    endpoint: None,
                    timeout_s: timeout,
                    ..GateActor::default()
                },
            )
            .await
            {
                Err(refusal) => refusal,
                Ok(_) => {
                    advance_response(
                        state,
                        actor_id,
                        verified_role,
                        &case_id,
                        Some(&item_id),
                        &policy,
                        timeout,
                    )
                    .await
                }
            };
            record_outcome(state, request_id.as_deref(), "item.execute", &response);
            response
        }
        Request::HumanTaskComplete {
            case_id,
            item_id,
            justification,
            policy,
            request_id,
            preconditions,
            expected_digest,
        } => {
            record_pending(state, request_id.as_deref(), "human_task.complete");
            let actor = actor_id.unwrap_or("operator_local").to_string();
            let response = match sfwp::case_mutations::human_task_complete(
                state,
                &actor,
                &case_id,
                &item_id,
                &justification,
                &policy,
                preconditions.as_ref(),
                expected_digest.as_deref(),
            )
            .await
            {
                Ok(result) => result,
                Err(error) => forge_error_response(&error),
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "human_task.complete",
                &response,
            );
            response
        }
        Request::ArtifactGet { digest } => {
            let root = state.root.clone();
            match tokio::task::spawn_blocking(move || {
                sfwp::case_mutations::artifact_get(&root, &digest)
            })
            .await
            {
                Ok(Ok(view)) => serde_json::to_value(view).unwrap_or_else(
                    |_| serde_json::json!({"error": "artifact serialization failed"}),
                ),
                Ok(Err(error)) => forge_error_response(&error),
                Err(error) => serde_json::json!({
                    "error": format!("artifact fetch task panic: {error}"),
                    "error_class": "internal_error",
                }),
            }
        }
        Request::ArtifactSubmit {
            submission,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "artifact.submit");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        match tokio::task::spawn_blocking(move || {
                            artifact_ip::submit(&config, &root, &caller, &submission)
                        })
                        .await
                        {
                            Ok(Ok(value)) => value,
                            Ok(Err(error)) => forge_error_response(&error),
                            Err(error) => serde_json::json!({
                                "error": format!("artifact submit task panic: {error}"),
                                "error_class": "internal_error",
                            }),
                        }
                    }
                }
                None => serde_json::json!({
                    "error": "artifact_submit requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(state, request_id.as_deref(), "artifact.submit", &response);
            response
        }
        Request::ArtifactCandidates => {
            let root = state.root.clone();
            match tokio::task::spawn_blocking(move || artifact_ip::candidates(&root)).await {
                Ok(Ok(value)) => value,
                Ok(Err(error)) => forge_error_response(&error),
                Err(error) => serde_json::json!({
                    "error": format!("artifact candidates task panic: {error}"),
                    "error_class": "internal_error",
                }),
            }
        }
        Request::ArtifactRegister {
            registration,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "artifact.register");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        match tokio::task::spawn_blocking(move || {
                            artifact_ip::register(&config, &root, &caller, &registration)
                        })
                        .await
                        {
                            Ok(Ok(value)) => value,
                            Ok(Err(error)) => forge_error_response(&error),
                            Err(error) => serde_json::json!({
                                "error": format!("artifact register task panic: {error}"),
                                "error_class": "internal_error",
                            }),
                        }
                    }
                }
                None => serde_json::json!({
                    "error": "artifact_register requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(state, request_id.as_deref(), "artifact.register", &response);
            response
        }
        Request::ArtifactTransition {
            kind,
            proposal,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "artifact.transition");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        match tokio::task::spawn_blocking(move || {
                            artifact_ip::transition_artifact(
                                &config, &root, &caller, &kind, &proposal,
                            )
                        })
                        .await
                        {
                            Ok(Ok(value)) => value,
                            Ok(Err(error)) => forge_error_response(&error),
                            Err(error) => serde_json::json!({
                                "error": format!("artifact transition task panic: {error}"),
                                "error_class": "internal_error",
                            }),
                        }
                    }
                }
                None => serde_json::json!({
                    "error": "artifact_transition requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "artifact.transition",
                &response,
            );
            response
        }
        Request::ArtifactVerify { artifact_id } => {
            let root = state.root.clone();
            match tokio::task::spawn_blocking(move || {
                artifact_ip::verify(&root, artifact_id.as_deref())
            })
            .await
            {
                Ok(Ok(value)) => value,
                Ok(Err(error)) => forge_error_response(&error),
                Err(error) => serde_json::json!({
                    "error": format!("artifact verify task panic: {error}"),
                    "error_class": "internal_error",
                }),
            }
        }
        Request::ArtifactAttest {
            artifact_id,
            ledger,
            degraded_mode,
            requester_role,
            approver_role,
            degraded_controls,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "artifact.attest");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        let params = artifact_ip::AttestParams {
                            artifact_id,
                            ledger,
                            degraded_mode,
                            requester_role,
                            approver_role,
                            degraded_controls,
                        };
                        match tokio::task::spawn_blocking(move || {
                            artifact_ip::attest_artifact(&config, &root, &caller, params)
                        })
                        .await
                        {
                            Ok(Ok(value)) => value,
                            Ok(Err(error)) => forge_error_response(&error),
                            Err(error) => serde_json::json!({
                                "error": format!("artifact attest task panic: {error}"),
                                "error_class": "internal_error",
                            }),
                        }
                    }
                }
                None => serde_json::json!({
                    "error": "artifact_attest requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(state, request_id.as_deref(), "artifact.attest", &response);
            response
        }
        Request::ArtifactPin {
            pin,
            request_id,
            require_hardened,
        } => {
            record_pending(state, request_id.as_deref(), "artifact.pin");
            let response = match verified {
                Some(actor) => {
                    let config = state.config();
                    if let Some(refusal) = require_hardened
                        .then(|| cep_authority::require_hardened_profile(&config))
                        .flatten()
                    {
                        refusal
                    } else {
                        let caller = sea_forge_core::types::Actor {
                            actor_id: actor.actor_id().to_string(),
                            role: verified_role.clone(),
                        };
                        let root = state.root.clone();
                        match tokio::task::spawn_blocking(move || {
                            artifact_ip::pin_cas(&config, &root, &caller, &pin)
                        })
                        .await
                        {
                            Ok(Ok(value)) => value,
                            Ok(Err(error)) => forge_error_response(&error),
                            Err(error) => serde_json::json!({
                                "error": format!("artifact pin task panic: {error}"),
                                "error_class": "internal_error",
                            }),
                        }
                    }
                }
                None => serde_json::json!({
                    "error": "artifact_pin requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(state, request_id.as_deref(), "artifact.pin", &response);
            response
        }
        Request::EventBindingPropose {
            event_map,
            binding,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "event_binding.propose");
            let response = match verified {
                Some(actor) => {
                    let (config, root, actor) = (state.config(), state.root.clone(), actor.clone());
                    blocking_response("event binding propose", move || {
                        sfwp::event_bindings::propose(&config, &root, &actor, &event_map, &binding)
                    })
                    .await
                }
                None => serde_json::json!({
                    "error": "event_binding_propose requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "event_binding.propose",
                &response,
            );
            response
        }
        Request::EventBindingDecide {
            proposal_digest,
            decision,
            expected_decision,
            reason,
            request_id,
        } => {
            record_pending(state, request_id.as_deref(), "event_binding.decide");
            let response = match verified {
                Some(actor) => {
                    let (config, root, actor) = (state.config(), state.root.clone(), actor.clone());
                    blocking_response("event binding decide", move || {
                        sfwp::event_bindings::decide(
                            &config,
                            &root,
                            &actor,
                            &proposal_digest,
                            decision,
                            expected_decision,
                            &reason,
                        )
                    })
                    .await
                }
                None => serde_json::json!({
                    "error": "event_binding_decide requires a verified socket identity",
                    "error_class": "identity_required",
                }),
            };
            record_outcome(
                state,
                request_id.as_deref(),
                "event_binding.decide",
                &response,
            );
            response
        }
        Request::EventBindingList => {
            let root = state.root.clone();
            blocking_response("event binding list", move || {
                sfwp::event_bindings::list(&root)
            })
            .await
        }
        Request::ArtifactPinGet { artifact_id } => {
            let root = state.root.clone();
            match tokio::task::spawn_blocking(move || artifact_ip::pin_get(&root, &artifact_id))
                .await
            {
                Ok(Ok(value)) => value,
                Ok(Err(error)) => forge_error_response(&error),
                Err(error) => serde_json::json!({
                    "error": format!("artifact pin_get task panic: {error}"),
                    "error_class": "internal_error",
                }),
            }
        }
    }
}

/// Run a blocking ledger operation off the async executor and shape its result.
async fn blocking_response(
    what: &str,
    work: impl FnOnce() -> Result<serde_json::Value, ForgeError> + Send + 'static,
) -> serde_json::Value {
    match tokio::task::spawn_blocking(work).await {
        Ok(Ok(value)) => value,
        Ok(Err(error)) => forge_error_response(&error),
        Err(error) => serde_json::json!({
            "error": format!("{what} task panic: {error}"),
            "error_class": "internal_error",
        }),
    }
}

/// Shared response shape for a failed case mutation: the error class so a
/// client can distinguish a refusal (input/policy/SoD) from an internal
/// failure, matching the rest of the SFWP error vocabulary.
fn forge_error_response(error: &ForgeError) -> serde_json::Value {
    // A Field Case rule refused at the write (the execution gate's re-check, or
    // `case_ops::field_guard` under any writer): answer with the contract's Error.
    if let ForgeError::Plan {
        class: "episode_gate_refused",
        message,
    } = error
    {
        if let Ok(refusal) = serde_json::from_str::<serde_json::Value>(message) {
            return refusal;
        }
    }
    serde_json::json!({
        "error": error.to_string(),
        "error_class": error.class(),
    })
}

/// Who a gated request is from, as the identity gate established it, plus what
/// a delegate carries for its assignment binding (WP-23).
#[derive(Clone, Default)]
struct GateActor<'a> {
    actor: Option<&'a str>,
    role: Option<&'a ActorRole>,
    gateway: Option<&'a str>,
    endpoint: Option<&'a str>,
    timeout_s: u64,
    /// The approved assignment (`assignment-binding.v1`), as the delegate
    /// request carried it; `None` on every other verb.
    assignment: Option<serde_json::Value>,
    /// The delegate request's instruction (the bound Brief's instruction).
    instruction: Option<String>,
    /// `assignment_delegate_admit`: the Workbench agent principal the admitted
    /// link names as its delegate; `None` on every other verb.
    delegate_principal: Option<&'a str>,
}

/// The execution gate (WP-21, README §7) for one request, under the case's
/// keyed lock: the check and the records it writes are one critical section.
/// A Field Case request that is not admitted is answered here, before any run.
#[allow(clippy::too_many_arguments)]
async fn admit_episode(
    state: &Arc<ServerState>,
    verb: sfwp::episode_gate::Verb,
    case_id: &str,
    item_id: Option<&str>,
    episode_ref: &serde_json::Value,
    transition_items: &serde_json::Value,
    assignment_id: Option<&str>,
    who: GateActor<'_>,
) -> Result<sfwp::episode_gate::Admission, serde_json::Value> {
    let lock = state.acquire_case_lock(case_id).await;
    let root = state.root.clone();
    let (case, item, assignment) = (
        case_id.to_string(),
        item_id.map(str::to_string),
        assignment_id.map(str::to_string),
    );
    let (endpoint, actor, gateway) = (
        who.endpoint.map(str::to_string),
        who.actor.map(str::to_string),
        who.gateway.map(str::to_string),
    );
    let delegate_principal = who.delegate_principal.map(str::to_string);
    // Spelled as the identity gate and `case.record.append` spell it.
    let actor_role = who
        .role
        .and_then(|role| serde_json::to_value(role).ok())
        .and_then(|role| role.as_str().map(str::to_string));
    let timeout_s = who.timeout_s;
    let (approval, instruction) = (who.assignment, who.instruction);
    let (episode_ref, transition_items) = (episode_ref.clone(), transition_items.clone());
    let result = tokio::task::spawn_blocking(move || {
        sfwp::episode_gate::admit(
            &root,
            &sfwp::episode_gate::GateInput {
                verb,
                case_id: &case,
                item_id: item.as_deref(),
                episode_ref: &episode_ref,
                transition_items: &transition_items,
                assignment_id: assignment.as_deref(),
                assignment: approval.as_ref(),
                instruction: instruction.as_deref(),
                delegate_principal: delegate_principal.as_deref(),
                endpoint: endpoint.as_deref(),
                actor: actor.as_deref(),
                actor_role: actor_role.as_deref(),
                gateway_actor: gateway.as_deref(),
                timeout_s,
            },
        )
    })
    .await;
    drop(lock);
    state.prune_case_lock(case_id).await;
    if matches!(result, Ok(Ok(_))) {
        admission_pause(&state.root).await;
    }
    match result {
        Ok(outcome) => outcome.map_err(sfwp::episode_gate::AdmissionError::into_response),
        Err(error) => Err(forge_error_response(&ForgeError::io(
            "execution gate task failed; the case may have changed",
            std::io::Error::other(error),
        ))),
    }
}

/// Re-admit an execution at the moment it starts, under the case lock, with
/// THE guard (`case_guard::admit_write`): the lifecycle is read from the ledger
/// as it is now. The lock is not held through the run; each write the run makes
/// is admitted again.
async fn readmit_execution(
    state: &Arc<ServerState>,
    case_id: &str,
) -> Result<(), serde_json::Value> {
    let dir = state.root.join("cases").join(case_id);
    let admitted = tokio::task::spawn_blocking(move || {
        use sea_forge_case_runner::case_ops::case_guard::{check, Batch, Op};
        // Execution is admitted as a write of run output (the lifecycle's
        // rule for work in flight); nothing is written here.
        check(
            &dir,
            &Batch::new().with(Op::RunFile {
                rel: String::new(),
                bytes: Vec::new(),
            }),
        )
    })
    .await;
    match admitted {
        Ok(Ok(())) => Ok(()),
        Ok(Err(refusal)) => {
            let mut value = refusal.to_value();
            // The admission's own records are already written.
            value["no_side_effect"] = serde_json::json!(false);
            Err(value)
        }
        Err(error) => Err(serde_json::json!({
            "outcome": "refused", "code": "STORE_INTEGRITY",
            "message": format!("execution admission task failed: {error}"),
            "no_side_effect": false,
        })),
    }
}

/// Test hook (WP-21b review item 2): a cell whose root is registered here parks
/// after an admission until the test resumes it, so a test can land a
/// suspension between the admission and the write. Unregistered cells (every
/// production cell) never wait.
#[doc(hidden)]
pub struct AdmissionPause {
    pub reached: tokio::sync::Notify,
    pub resume: tokio::sync::Notify,
}

static ADMISSION_PAUSES: std::sync::Mutex<Vec<(std::path::PathBuf, Arc<AdmissionPause>)>> =
    std::sync::Mutex::new(Vec::new());

/// Parks registered for the `case.add_item` pause (see
/// [`pause_after_add_item_policy_load`]).
pub(crate) static ADD_ITEM_PAUSES: std::sync::Mutex<
    Vec<(std::path::PathBuf, Arc<AdmissionPause>)>,
> = std::sync::Mutex::new(Vec::new());

/// Parks registered for the `approval.decide` pause (see
/// [`pause_after_decide_policy_load`]).
pub(crate) static DECIDE_PAUSES: std::sync::Mutex<Vec<(std::path::PathBuf, Arc<AdmissionPause>)>> =
    std::sync::Mutex::new(Vec::new());

/// Parks registered for the `case.commit` pause (see
/// [`pause_after_commit_policy_load`]).
static COMMIT_PAUSES: std::sync::Mutex<Vec<(std::path::PathBuf, Arc<AdmissionPause>)>> =
    std::sync::Mutex::new(Vec::new());

fn register_pause(
    pauses: &std::sync::Mutex<Vec<(std::path::PathBuf, Arc<AdmissionPause>)>>,
    root: &std::path::Path,
) -> Arc<AdmissionPause> {
    let pause = Arc::new(AdmissionPause {
        reached: tokio::sync::Notify::new(),
        resume: tokio::sync::Notify::new(),
    });
    pauses
        .lock()
        .unwrap()
        .push((root.to_path_buf(), pause.clone()));
    pause
}

/// Test hook (#282): as [`pause_after_add_item_policy_load`], for approve and
/// reject.
#[doc(hidden)]
pub fn pause_after_decide_policy_load(root: &std::path::Path) -> Arc<AdmissionPause> {
    register_pause(&DECIDE_PAUSES, root)
}

/// Test hook (#268): park `case.commit` on `root` once its preconditions are
/// answered, before the case is minted.
#[doc(hidden)]
pub fn pause_after_commit_policy_load(root: &std::path::Path) -> Arc<AdmissionPause> {
    register_pause(&COMMIT_PAUSES, root)
}

/// Parks registered for the pause between the guarded path's check and its
/// write (see [`pause_after_check`]).
pub(crate) static CHECKED_PAUSES: std::sync::Mutex<Vec<(std::path::PathBuf, Arc<AdmissionPause>)>> =
    std::sync::Mutex::new(Vec::new());

/// Test hook (#268): park the next guarded write on `root` after its
/// preconditions were compared and before anything is written.
#[doc(hidden)]
pub fn pause_after_check(root: &std::path::Path) -> Arc<AdmissionPause> {
    register_pause(&CHECKED_PAUSES, root)
}

/// Pop the registered pause for `root`, if any (registration is consumed).
pub(crate) fn take_pause(
    pauses: &std::sync::Mutex<Vec<(std::path::PathBuf, Arc<AdmissionPause>)>>,
    root: &std::path::Path,
) -> Option<Arc<AdmissionPause>> {
    let mut all = pauses.lock().unwrap();
    all.iter()
        .position(|(r, _)| r == root)
        .map(|i| all.remove(i).1)
}

/// Blocking twin of [`admission_pause`]: fire the registered pause and wait
/// on the calling thread. The case-mutation closures run inside
/// `spawn_blocking`, where blocking the thread is legal and a
/// `Handle::block_on` wait drives the same tokio `Notify` the test awaits.
pub(crate) fn fire_pause_sync(
    pauses: &std::sync::Mutex<Vec<(std::path::PathBuf, Arc<AdmissionPause>)>>,
    root: &std::path::Path,
) {
    let Some(pause) = take_pause(pauses, root) else {
        return;
    };
    pause.reached.notify_one();
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        handle.block_on(pause.resume.notified());
    }
}

/// Test hook (#268 review): a cell whose root is registered here parks inside
/// the `case.add_item` mutation, holding the case lock, after the policy is
/// loaded and before the preconditions are checked. Unregistered cells (every
/// production cell) never wait.
#[doc(hidden)]
pub fn pause_after_add_item_policy_load(root: &std::path::Path) -> Arc<AdmissionPause> {
    let pause = Arc::new(AdmissionPause {
        reached: tokio::sync::Notify::new(),
        resume: tokio::sync::Notify::new(),
    });
    ADD_ITEM_PAUSES
        .lock()
        .unwrap()
        .push((root.to_path_buf(), pause.clone()));
    pause
}

/// Parks registered for the `human_task.complete` pause (see
/// [`pause_after_human_task_policy_load`]).
pub(crate) static HUMAN_TASK_PAUSES: std::sync::Mutex<
    Vec<(std::path::PathBuf, Arc<AdmissionPause>)>,
> = std::sync::Mutex::new(Vec::new());

/// Test hook (#268 review): as [`pause_after_add_item_policy_load`], for
/// `human_task.complete`.
#[doc(hidden)]
pub fn pause_after_human_task_policy_load(root: &std::path::Path) -> Arc<AdmissionPause> {
    let pause = Arc::new(AdmissionPause {
        reached: tokio::sync::Notify::new(),
        resume: tokio::sync::Notify::new(),
    });
    HUMAN_TASK_PAUSES
        .lock()
        .unwrap()
        .push((root.to_path_buf(), pause.clone()));
    pause
}

#[doc(hidden)]
pub fn pause_after_admission(root: &std::path::Path) -> Arc<AdmissionPause> {
    let pause = Arc::new(AdmissionPause {
        reached: tokio::sync::Notify::new(),
        resume: tokio::sync::Notify::new(),
    });
    ADMISSION_PAUSES
        .lock()
        .unwrap()
        .push((root.to_path_buf(), pause.clone()));
    pause
}

async fn admission_pause(root: &std::path::Path) {
    let pause = {
        let mut all = ADMISSION_PAUSES.lock().unwrap();
        all.iter()
            .position(|(r, _)| r == root)
            .map(|i| all.remove(i).1)
    };
    if let Some(p) = pause {
        p.reached.notify_one();
        p.resume.notified().await;
    }
}

/// The plan item an `episode_ref` names (scopes a Field Case `case_advance`).
fn episode_scope_item(episode_ref: &serde_json::Value) -> Option<&str> {
    episode_ref["plan_item_id"].as_str()
}

/// A transition-only `case_advance` (README §7 R14): each listed item is
/// skipped or completed by an event; nothing is executed. When that ends the
/// plan, the engine closes the case (it has nothing left to run).
async fn transition_only(
    state: &Arc<ServerState>,
    actor_id: Option<&str>,
    verified_role: ActorRole,
    case_id: &str,
    transitions: Vec<(String, String)>,
    policy: &str,
    timeout: u64,
) -> serde_json::Value {
    let actor = actor_id.unwrap_or("operator_local").to_string();
    let lock = state.acquire_case_lock(case_id).await;
    let (root, case) = (state.root.clone(), case_id.to_string());
    let list = transitions.clone();
    let applied = tokio::task::spawn_blocking(move || {
        // The check adjacent to the write, under this same lock acquisition: the
        // admission above released its lock, so a suspension, a close or a
        // failing gate may have landed since.
        if let Err(refusal) = sfwp::episode_gate::recheck_transitions(&root, &case, &list) {
            return Ok::<Result<(), serde_json::Value>, ForgeError>(Err(refusal));
        }
        // One transaction: the whole batch is admitted before the first write,
        // and the case lock is held until the last one.
        let batch: Vec<(sea_forge_core::types::TraceKind, Option<String>)> = list
            .iter()
            .map(|(item, how)| {
                (
                    if how == "skip" {
                        sea_forge_core::types::TraceKind::ItemTerminated
                    } else {
                        sea_forge_core::types::TraceKind::ItemCompleted
                    },
                    Some(item.clone()),
                )
            })
            .collect();
        let case_dir = root.join("cases").join(&case);
        let _lock = match sea_forge_case_runner::case_ops::case_guard::CaseLock::acquire(&case_dir)
        {
            Ok(lock) => lock,
            Err(refusal) => {
                return Ok::<Result<(), serde_json::Value>, ForgeError>(Err(refusal.to_value()))
            }
        };
        if let Err(refusal) = sea_forge_case_runner::case_ops::case_guard::check(
            &case_dir,
            &sea_forge_case_runner::case_ops::case_guard::Batch::of_events(&batch),
        ) {
            return Ok::<Result<(), serde_json::Value>, ForgeError>(Err(refusal.to_value()));
        }
        for (item, how) in &list {
            let kind = if how == "skip" {
                sea_forge_core::types::TraceKind::ItemTerminated
            } else {
                sea_forge_core::types::TraceKind::ItemCompleted
            };
            sea_forge_case_runner::case_ops::append_case_event(
                &root,
                &case,
                &actor,
                kind,
                Some(item),
                serde_json::json!({"transition_only": true, "transition": how}),
            )?;
        }
        Ok(Ok(()))
    })
    .await;
    drop(lock);
    state.prune_case_lock(case_id).await;
    match applied {
        Ok(Ok(Ok(()))) => {}
        Ok(Ok(Err(refusal))) => return refusal,
        Ok(Err(error)) => return forge_error_response(&error),
        Err(error) => {
            return forge_error_response(&ForgeError::Internal(format!(
                "transition task panic: {error}"
            )))
        }
    }
    // The engine runs nothing for finished items; it closes a finished plan.
    // (Test hook: parks here, between the transition write and the engine pass.)
    admission_pause(&state.root).await;
    let last = transitions.last().map(|(item, _)| item.clone());
    let mut response = advance_response(
        state,
        actor_id,
        verified_role,
        case_id,
        last.as_deref(),
        policy,
        timeout,
    )
    .await;
    response["transitions"] = serde_json::json!(transitions
        .iter()
        .map(|(i, how)| serde_json::json!({"item_id": i, "transition": how}))
        .collect::<Vec<_>>());
    response
}

/// `case.advance` / `item.execute` handler: acquire one run-semaphore permit
/// for the duration of the episodes (the same bounded-concurrency pool a
/// dispatched episode uses), then run the shared engine.
async fn advance_response(
    state: &Arc<ServerState>,
    actor_id: Option<&str>,
    verified_role: ActorRole,
    case_id: &str,
    scope_item: Option<&str>,
    policy: &str,
    timeout: u64,
) -> serde_json::Value {
    let actor = actor_id.unwrap_or("operator_local").to_string();
    let permit = match state.semaphore.clone().acquire_owned().await {
        Ok(permit) => permit,
        Err(_) => {
            return serde_json::json!({
                "error": "server semaphore unavailable",
                "error_class": "server_unavailable",
            })
        }
    };
    match sfwp::case_mutations::advance(
        state,
        &actor,
        verified_role,
        case_id,
        // The verb's wire scope, unchanged: `None` → `All`, `Some` → `Item`.
        // The shared helper (and its per-case lock) is identical for the
        // supervisor, which passes `AdvanceCaller::Supervisor`.
        sfwp::case_mutations::AdvanceCaller::Verb {
            item: scope_item.map(str::to_owned),
        },
        policy,
        timeout,
        permit,
    )
    .await
    {
        Ok(result) => serde_json::to_value(result)
            .unwrap_or_else(|_| serde_json::json!({"error": "advance serialization failed"})),
        // The re-check adjacent to the execution refused (suspended): answer
        // with the contract's refusal, as the admission would have.
        Err(ForgeError::Plan {
            class: "episode_gate_refused",
            message,
        }) => serde_json::from_str(&message).unwrap_or_else(
            |_| serde_json::json!({"error": message, "error_class": "episode_gate_refused"}),
        ),
        Err(error) => forge_error_response(&error),
    }
}

/// Shared commit path for `Submit` and `CaseCommit`: reload config
/// defensively (§8.4), dispatch through `case_dispatch::submit` (the single
/// governance path that mints the case, validates the plan, and drives the
/// dispatch loop), then record the case entry, fire the notify hook, and
/// publish the durable `case.submitted` event on success.
async fn commit_plan(
    state: &Arc<ServerState>,
    payload: SubmitPayload,
    actor_role: ActorRole,
) -> serde_json::Value {
    // The swap has already happened by the time this returns, so the dispatch
    // below runs on the reloaded snapshot. An invalid file keeps the previous
    // one and is reported to the operator — a silent log line would let a cell
    // run for days on a configuration its `server.yaml` no longer describes.
    if let Err(refusal) = state.reload_config() {
        let message = refusal.message;
        tracing::warn!("invalid config reload — keeping last-known-good: {message}");
        let _ = state
            .publish_event(
                "invalid_reload_error",
                None,
                None,
                serde_json::json!({
                    "config_path": state.root.join("server.yaml").display().to_string(),
                    "message": message,
                    "error_class": refusal.error_class,
                }),
            )
            .await;
    }

    match case_dispatch::submit(payload, state, actor_role).await {
        Ok(output) => {
            let case_id = output.case_id;
            let entry = CaseEntry {
                case_id: case_id.clone(),
                state: output.state.into(),
                exit_code: Some(output.exit_code as i32),
                run_dir: None,
            };
            state.cases.lock().await.insert(case_id.clone(), entry);

            // Fire notify_command (failure is logged and ignored — §10.3).
            if let Some(argv) = &state.config().notify_command {
                if !argv.is_empty() {
                    let event = serde_json::json!({
                        "event": "run_finished",
                        "case_id": case_id,
                    });
                    let argv = argv.clone();
                    // F-07: run the (bounded) notify hook on a blocking thread
                    // rather than the async worker, so a slow hook cannot park
                    // the runtime.
                    let _ = tokio::task::spawn_blocking(move || fire_notify(&argv, event)).await;
                }
            }

            // Emit a durable SFWP event for the successful mutation.
            let _ = state
                .publish_event(
                    "case.submitted",
                    Some(&case_id),
                    None,
                    serde_json::json!({"state": output.state}),
                )
                .await;

            serde_json::json!({
                "case_id": case_id,
                "state": output.state,
                "exit_code": output.exit_code,
            })
        }
        // Typed refusals (unsafe path, input, plan) carry their class so a
        // client branches on `error_class`, never on the message text.
        Err(e) => forge_error_response(&e),
    }
}

/// Instantiate `template_ref` + `params` into a `CasePlan` (identical to what
/// `case.preflight` built) and write it to a scratch file under
/// `<root>/drafts/`, so `case.commit` can delegate to the existing
/// `case_dispatch::submit(SubmitPayload{plan: Some(path), ..})` path unchanged
/// — additive, no forked commit logic, no duplicate case-minting path.
async fn instantiate_plan_file(
    state: &Arc<ServerState>,
    loaded: &sfwp::case::LoadedTemplate,
    params: &std::collections::BTreeMap<String, String>,
) -> Result<String, ForgeError> {
    let root = state.root.clone();
    let loaded = loaded.clone();
    let params = params.clone();
    tokio::task::spawn_blocking(move || {
        let plan = sea_forge_planner::templates::instantiate(
            &loaded.template,
            &params,
            "pending",
            "pending",
            "pending",
        )?;
        let drafts_dir = root.join("drafts");
        std::fs::create_dir_all(&drafts_dir)
            .map_err(|e| ForgeError::io("create drafts directory", e))?;
        let scratch = drafts_dir.join(format!("{}.json", random_id("draft")?));
        std::fs::write(
            &scratch,
            serde_json::to_vec(&plan).map_err(|e| ForgeError::Serialization(e.to_string()))?,
        )
        .map_err(|e| ForgeError::io("write draft plan", e))?;
        // F-16: `SubmitPayload.plan` resolves strictly workspace-relative
        // under the state root, so the scratch draft is returned as its
        // cell-relative spelling rather than an absolute path.
        Ok(format!(
            "drafts/{}",
            scratch.file_name().unwrap_or_default().to_string_lossy()
        ))
    })
    .await
    .map_err(|e| ForgeError::Internal(format!("instantiate_plan_file task panic: {e}")))
    .and_then(|result| result)
}

/// Resolves `template:<ref>` and `plan:<ref>` precondition refs for
/// `case.commit` from the one template read the request already made (see
/// [`sfwp::case::LoadedTemplate`]). `case.preflight` returns the expected
/// digests. A ref naming a different template, or a template that could not
/// be loaded, resolves to nothing and so stale-rejects.
struct PlanRecordResolver<'a> {
    loaded: Option<&'a sfwp::case::LoadedTemplate>,
    template_ref: &'a str,
    params: &'a std::collections::BTreeMap<String, String>,
    /// The policy a pinned commit is made under.
    policy: Option<&'a AuthorityPolicyBundle>,
}

impl sfwp::precondition::RecordResolver for PlanRecordResolver<'_> {
    fn active_policy_bundle_digest(&self) -> Result<Option<String>, ForgeError> {
        match self.policy {
            Some(bundle) => policy_bundle_digest_of(bundle),
            None => Ok(None),
        }
    }

    fn resolve(&self, r#ref: &str) -> Result<Option<serde_json::Value>, ForgeError> {
        let Some(loaded) = self.loaded else {
            return Ok(None);
        };
        if let Some(template_ref) = r#ref.strip_prefix("template:") {
            return Ok((template_ref == self.template_ref)
                .then(|| sfwp::case::template_digest_source(loaded)));
        }
        if let Some(plan_ref) = r#ref.strip_prefix("plan:") {
            // A plan digest names the plan this commit would create, so it must
            // name this commit's template.
            if plan_ref != self.template_ref {
                return Ok(None);
            }
            return Ok(sfwp::case::plan_digest_source(loaded, self.params));
        }
        Ok(None)
    }
}

/// Shape a case-view result into a wire response.
///
/// A failed lookup carries a machine-readable `error_class` (`not_found` vs
/// `record_unreadable`) because those need different operator responses: the
/// first means "you asked for something that isn't here", the second means
/// "something that should be readable isn't" — an integrity signal. Collapsing
/// both into a generic error would hide the second inside the first.
/// `case.field.get` and `case.continuation`: both read under the case lock, so
/// the document and the ledger they describe are one state (a read also brings
/// a document left behind by a crash up to its ledger).
async fn field_case_read(
    state: &Arc<ServerState>,
    case_id: String,
    viewer: String,
    continuation: bool,
) -> serde_json::Value {
    let case_lock = state.acquire_case_lock(&case_id).await;
    let root = state.root.clone();
    let config = state.config();
    let case = case_id.clone();
    let result = tokio::task::spawn_blocking(move || {
        if continuation {
            let pinned = cep_authority::pinned_world(&config, &root);
            sfwp::field_continuation::continuation(&root, &case, &viewer, pinned.as_deref())
        } else {
            sfwp::field_continuation::field_get(&root, &case)
        }
    })
    .await;
    drop(case_lock);
    state.prune_case_lock(&case_id).await;
    match result {
        Ok(Ok(value)) => value,
        Ok(Err(error)) => forge_error_response(&error),
        Err(error) => forge_error_response(&ForgeError::Internal(format!(
            "case read task panic: {error}"
        ))),
    }
}

fn run_view_response<T: serde::Serialize>(
    result: Result<T, sfwp::run_views::RunViewError>,
) -> serde_json::Value {
    match result {
        Ok(view) => serde_json::to_value(view)
            .unwrap_or_else(|_| serde_json::json!({"error": "run view serialization failed"})),
        Err(error) => serde_json::json!({"error": error.message(), "error_class": error.class()}),
    }
}

fn case_view_response<T: serde::Serialize>(
    result: Result<T, sfwp::case_views::CaseViewError>,
) -> serde_json::Value {
    match result {
        Ok(view) => serde_json::to_value(view)
            .unwrap_or_else(|_| serde_json::json!({"error": "case view serialization failed"})),
        Err(error) => serde_json::json!({
            "error": error.message(),
            "error_class": error.class(),
        }),
    }
}

/// Record a correlated request as `pending` before its work begins. No-op if
/// the client did not supply a `request_id`. Correlation-store failures are
/// logged, never fatal to the request.
///
/// Passes no payload hash: the dispatch guard upstream has already bound the
/// id to one, and the store carries it forward rather than letting this second
/// write erase it.
fn record_pending(state: &Arc<ServerState>, request_id: Option<&str>, method: &str) {
    if let Some(id) = request_id {
        if let Err(error) = state.correlation.record_pending(id, method, None) {
            tracing::warn!("correlation record_pending failed: {error}");
        }
    }
}

/// Record a correlated request's terminal outcome. No-op without a
/// `request_id`. This is what makes `request.get_status` recover the outcome
/// after a client disconnects mid-request and reconnects.
fn record_outcome(
    state: &Arc<ServerState>,
    request_id: Option<&str>,
    method: &str,
    outcome: &serde_json::Value,
) {
    if let Some(id) = request_id {
        if let Err(error) = state.correlation.record_outcome(id, method, outcome) {
            tracing::warn!("correlation record_outcome failed: {error}");
        }
    }
}

/// Resolves precondition record refs against current ledger/case truth so a
/// stale `expected_digest` can be detected. Supported ref forms:
/// `case:<case_id>` and `approval:<approval_id>` (the latter resolves the
/// latest matching approval-shaped ledger record across the case ledgers).
struct LedgerRecordResolver<'a> {
    root: &'a Path,
    case_id: &'a str,
    /// F-24: the case ledger is opened and read once per resolver — one scan
    /// covers a whole precondition bundle instead of one scan per record.
    entries: std::cell::RefCell<Option<std::sync::Arc<sea_forge_ledger::Entries>>>,
    /// The policy the request is authorized under, when the verb has one. It is
    /// the only way a `policy_bundle_digest` pin can be verified; `None` fails
    /// such a pin closed as stale.
    policy: Option<&'a AuthorityPolicyBundle>,
}

/// The digest of a loaded policy bundle, in the form `sea-forge-authority`
/// records it on a decision: `sha256:<hex>` of its canonical content. It is
/// computed here, never read from the file's own `policy_bundle_hash` field,
/// which nothing verifies on a v0.1 policy.
pub(crate) fn policy_bundle_digest_of(
    bundle: &AuthorityPolicyBundle,
) -> Result<Option<String>, ForgeError> {
    let mut bundle = bundle.clone();
    bundle.refresh_policy_bundle_hash()?;
    Ok(bundle.policy_bundle_hash)
}

impl sfwp::precondition::RecordResolver for LedgerRecordResolver<'_> {
    fn active_policy_bundle_digest(&self) -> Result<Option<String>, ForgeError> {
        match self.policy {
            Some(bundle) => policy_bundle_digest_of(bundle),
            None => Ok(None),
        }
    }

    fn resolve(&self, r#ref: &str) -> Result<Option<serde_json::Value>, ForgeError> {
        let (kind, id) = match r#ref.split_once(':') {
            Some(parts) => parts,
            None => return Ok(None),
        };
        // Do not create the case ledger as a side effect of a read-only
        // precondition check: if it does not exist, the referenced record does
        // not exist and the digest cannot match (correctly triggering a stale
        // rejection with no mutation).
        let ledger_dir = self
            .root
            .join("ledgers")
            .join(format!("case-{}", self.case_id));
        if !ledger_dir.exists() {
            return Ok(None);
        }
        if self.entries.borrow().is_none() {
            let ledger = LedgerStream::open(
                self.root,
                format!("case-{}", self.case_id),
                "sea-forge-server",
            )?;
            *self.entries.borrow_mut() = Some(ledger.read_entries()?);
        }
        let entries_guard = self.entries.borrow();
        let entries: &[sea_forge_ledger::types::LedgerEntry] =
            entries_guard.as_deref().map_or(&[], |entries| entries);
        match kind {
            "case" => {
                // A `case:<id>` ref must name this resolver's own case; a
                // mismatched id is an unresolvable reference (returns the
                // established `None` so the precondition stale-rejects),
                // never a fingerprint of this case's ledger mislabeled with a
                // foreign id.
                if id != self.case_id {
                    return Ok(None);
                }
                // The canonical current case digest is the ordered list of
                // record kinds + payload hashes committed for this case — a
                // stable fingerprint that changes whenever the case advances.
                let fingerprint: Vec<serde_json::Value> = entries
                    .iter()
                    .map(|entry| {
                        serde_json::json!({
                            "kind": entry.record_kind,
                            "payload_hash": entry.payload_hash,
                            "ordinal": entry.append_ordinal,
                        })
                    })
                    .collect();
                Ok(Some(serde_json::json!({
                    "case_id": id,
                    "records": fingerprint,
                })))
            }
            "approval" => {
                // Latest ledger record whose payload names this approval id.
                let latest = entries.iter().rev().find(|entry| {
                    entry.payload["approval_id"].as_str() == Some(id)
                        || entry.payload["approvalId"].as_str() == Some(id)
                });
                Ok(latest.map(|entry| entry.payload.clone()))
            }
            _ => Ok(None),
        }
    }
}

/// The digest `LedgerRecordResolver` would compute for `<kind>:<id>` in
/// `case_id` right now, as a ready-to-send precondition record. Using the
/// resolver itself means a client that echoes it back cannot disagree with the
/// server's check.
fn current_record_digest(
    root: &Path,
    case_id: &str,
    kind: &str,
    id: &str,
) -> Option<sfwp::precondition::RecordDigest> {
    let resolver = LedgerRecordResolver {
        root,
        case_id,
        entries: std::cell::RefCell::new(None),
        policy: None,
    };
    let ref_ = format!("{kind}:{id}");
    let value = sfwp::precondition::RecordResolver::resolve(&resolver, &ref_).ok()??;
    let expected_digest = sfwp::precondition::digest_of(&value).ok()?;
    Some(sfwp::precondition::RecordDigest {
        r#ref: ref_,
        expected_digest,
    })
}

/// Evaluate a request's preconditions against the case's ledger and the policy
/// it is authorized under.
pub(crate) fn evaluate_case_preconditions(
    root: &Path,
    case_id: &str,
    precondition: &sfwp::precondition::Precondition,
    expected_digest: Option<&str>,
    policy: Option<&AuthorityPolicyBundle>,
) -> Result<Option<sfwp::precondition::RejectedAsStale>, ForgeError> {
    let resolver = LedgerRecordResolver {
        root,
        case_id,
        entries: std::cell::RefCell::new(None),
        policy,
    };
    let shorthand = expected_digest.map(|digest| sfwp::precondition::RecordDigest {
        r#ref: format!("case:{case_id}"),
        expected_digest: digest.to_string(),
    });
    sfwp::precondition::evaluate_with_shorthand(precondition, shorthand.as_ref(), &resolver)
}

/// Handle an `approve`/`reject` decision with optional precondition + request
/// correlation. On a stale precondition, no side effect is performed and a
/// structured `rejected_as_stale` body is returned (mirrors the no-side-effect
/// discipline of the authority-deny paths).
#[allow(clippy::too_many_arguments)]
async fn decide(
    state: &Arc<ServerState>,
    approved: bool,
    method: &str,
    event_kind: &str,
    case_id: &str,
    approval_id: &str,
    note: Option<&str>,
    request_id: Option<&str>,
    preconditions: Option<&sfwp::precondition::Precondition>,
    // The actor the identity gate verified, when this arrived over a socket.
    actor_id: Option<&str>,
) -> serde_json::Value {
    record_pending(state, request_id, method);

    // Attribute the resolution to the actor the gate verified. Without this
    // the resolution would be recorded against a generic actor, so every
    // approval resolved over SFWP would name the wrong resolver in the audit
    // trail — and the separation-of-duty check inside the library would
    // compare against the wrong actor. In-process callers with no verified
    // identity keep the CLI's historical default actor.
    let actor = actor_id.unwrap_or("operator_local").to_string();
    // The CLI leg this replaces ran `sea-forge approve` without `--policy`,
    // so it resolved against the cell's active policy at
    // `<root>/authority/active-policy.json`; the same spelling keeps one
    // authorization path over both entrances.
    let policy = state.root.join(active_policy::ACTIVE_POLICY);
    // F-24: the resolution verifies and replays the case ledger and commits
    // authority decisions — blocking work belongs on a blocking thread.
    let root = state.root.clone();
    let case = case_id.to_string();
    let approval = approval_id.to_string();
    let note_owned = note.map(str::to_owned);
    let actor_for_task = actor.clone();
    let preconditions = preconditions.cloned().unwrap_or_default();
    // A test may park the request here: whatever changes the case or the policy
    // before the lock is taken is what the checks and the write see.
    admission_pause(&state.root).await;
    // The resolution is a case write: the guarded path, under the case lock. The
    // one policy it loads is what a pin is compared with and what authorizes.
    let case_lock = state.acquire_case_lock(case_id).await;
    let result = tokio::task::spawn_blocking(move || {
        sfwp::case_mutations::guarded_case_write(
            &root,
            &case,
            &policy,
            // A decision writes approval records, not the case's plan, so a
            // published (versioned) case can still be decided.
            sea_forge_case_runner::case_ops::lock_case_for_resolution,
            &DECIDE_PAUSES,
            preconditions.policy_bundle_digest.is_some(),
            |policy| {
                let rejected =
                    evaluate_case_preconditions(&root, &case, &preconditions, None, policy)?;
                Ok(sfwp::case_mutations::unless_stale(rejected, ()))
            },
            |(), policy| {
                sea_forge_case_runner::case_ops::resolve_approval_with(
                    &root,
                    policy,
                    &case,
                    &approval,
                    &actor_for_task,
                    note_owned.as_deref(),
                    approved,
                )
            },
        )
    })
    .await
    .map_err(|error| ForgeError::Internal(format!("approval resolution task panic: {error}")));
    drop(case_lock);
    state.prune_case_lock(case_id).await;
    let response = match result {
        // No side effect performed; the terminal outcome is still recorded.
        Ok(Ok(sfwp::case_mutations::Guarded::Stale(rejected))) => serde_json::to_value(rejected)
            .unwrap_or_else(
                |_| serde_json::json!({"error": "rejected_as_stale serialization failed"}),
            ),
        Ok(Ok(sfwp::case_mutations::Guarded::Done(resolved))) => {
            let _ = state.permission_broker.resolve(approval_id).await;
            let _ = state
                .publish_event(
                    event_kind,
                    Some(case_id),
                    None,
                    serde_json::json!({"approval_id": approval_id}),
                )
                .await;
            // Render the same lines the CLI printed, so consumers of the
            // `output` field see the shape they always did.
            let output = format!(
                "approval_id={approval_id}\nstatus={:?}\nresolved_by={actor}\n",
                resolved.status
            );
            serde_json::json!({"ok": true, "output": output})
        }
        // The error class matters as much as the message here: an SoD refusal
        // is a typed refusal a client must be able to branch on, not a
        // string to substring-match.
        Ok(Err(error)) => forge_error_response(&error),
        Err(error) => forge_error_response(&error),
    };
    record_outcome(state, request_id, method, &response);
    response
}

/// Inner delegation execution, factored out so the caller can uniformly record
/// the correlated outcome regardless of which early-exit path is taken.
#[allow(clippy::too_many_arguments)]
async fn delegate_inner(
    state: &Arc<ServerState>,
    endpoint: &str,
    instruction: &str,
    requested_run_id: Option<String>,
    model: Option<&str>,
    max_turns: u32,
    token_budget: Option<u64>,
    criteria: sea_forge_core::types::SettlementCriteria,
    policy: &str,
    entity: &str,
    process: &str,
    actor_role: ActorRole,
) -> serde_json::Value {
    let delegation_run_id = match requested_run_id {
        Some(value) if valid_run_id(&value) => value,
        Some(_) => return serde_json::json!({"error":"invalid delegation run_id"}),
        None => match run_id() {
            Ok(value) => value,
            Err(error) => return serde_json::json!({"error": error.to_string()}),
        },
    };
    let delegation_case_id = match case_id() {
        Ok(value) => value,
        Err(error) => return serde_json::json!({"error": error.to_string()}),
    };
    let permit = match state.semaphore.acquire().await {
        Ok(permit) => permit,
        Err(_) => return serde_json::json!({"error":"server semaphore unavailable"}),
    };
    let cancel = Arc::new(AtomicBool::new(false));
    let requested = Arc::new(AtomicBool::new(false));
    let handle = DelegationHandle {
        case_id: delegation_case_id.clone(),
        cancel: Arc::clone(&cancel),
        requested,
    };
    if state
        .delegations
        .lock()
        .await
        .insert(delegation_run_id.clone(), handle)
        .is_some()
    {
        drop(permit);
        return serde_json::json!({"error":"delegation run_id already active"});
    }
    let config = state.config();
    let run_for_execution = delegation_run_id.clone();
    let case_for_execution = delegation_case_id.clone();
    let cancel_for_execution = Arc::clone(&cancel);
    // Resolve retention through the full precedence chain (endpoint → cell
    // `[agent]` → built-in), exactly as `case_dispatch` does for a planned
    // agent task. `DelegationRequest::transcript_retention` is documented as
    // "already resolved by the caller", and taking `Default::default()` here
    // silently pinned every socket-issued delegation to `summarized` — ignoring
    // an endpoint that had explicitly asked for `full` transcripts. There is no
    // item override on this path: `delegate` has no field for one.
    let resolved_retention = match sea_forge_agent::TranscriptRetentionMode::resolve(
        None,
        config.agent.endpoint(endpoint),
        &config.agent,
    ) {
        Ok(mode) => mode,
        Err(message) => {
            state.delegations.lock().await.remove(&delegation_run_id);
            drop(permit);
            return serde_json::json!({"error": message});
        }
    };
    let result = delegation::execute_with_permission_broker(
        &config,
        delegation::DelegationRequest {
            endpoint_id: endpoint,
            instruction,
            model,
            max_turns,
            token_budget,
            criteria,
            policy_path: policy,
            entity,
            process,
            // F-08: the delegation is evaluated for the verified role.
            actor_role,
            transcript_retention: resolved_retention,
            ..Default::default()
        },
        &agent_probe::EnvironmentCredentialResolver,
        delegation::DelegationEpisodeContext::standalone(&case_for_execution, &run_for_execution),
        move || cancel_for_execution.load(Ordering::SeqCst),
        Some(state.permission_broker.clone()),
    )
    .await;
    state.delegations.lock().await.remove(&delegation_run_id);
    drop(permit);
    match result {
        Ok(outcome) => {
            let _ = state
                .publish_event(
                    "agent_run.delegated",
                    Some(&delegation_case_id),
                    Some(&delegation_run_id),
                    serde_json::json!({"endpoint": endpoint}),
                )
                .await;
            serde_json::to_value(outcome).unwrap_or_else(
                |_| serde_json::json!({"error":"delegation response serialization failed"}),
            )
        }
        Err(error) => {
            serde_json::json!({"error": error.to_string(), "error_class": error.class()})
        }
    }
}

#[derive(Serialize)]
struct CancellationRequestRecord {
    version: &'static str,
    control_id: String,
    case_id: String,
    run_id: String,
    plan_item_id: &'static str,
    requester: String,
    authority_decision_ref: String,
    requested_at: String,
    ordinal: u64,
}

async fn cancel_delegation(
    state: &Arc<ServerState>,
    run_id: &str,
    policy_path: &str,
    entity: &str,
    process: &str,
    actor_role: ActorRole,
) -> serde_json::Value {
    let handle = match state.delegations.lock().await.get(run_id).cloned() {
        Some(handle) => handle,
        None => return serde_json::json!({"error":"delegation run not active"}),
    };

    if handle
        .requested
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return serde_json::json!({
            "run_id": run_id,
            "state": "cancellation_already_requested"
        });
    }

    // F-24: the cancellation decision loads the policy bundle and commits to
    // the case ledger — blocking work belongs on a blocking thread.
    let config_snapshot = state.config();
    let handle_case = handle.case_id.clone();
    let run = run_id.to_string();
    let pol = policy_path.to_string();
    let ent = entity.to_string();
    let proc_ = process.to_string();
    let result = match tokio::task::spawn_blocking(move || {
        record_cancellation(
            &config_snapshot,
            &run,
            &handle_case,
            &pol,
            &ent,
            &proc_,
            actor_role,
        )
    })
    .await
    {
        Ok(result) => result,
        Err(error) => Err(ForgeError::Internal(format!(
            "cancellation task panic: {error}"
        ))),
    };
    match result {
        Ok(control_id) => {
            handle.cancel.store(true, Ordering::SeqCst);
            let _ = state
                .publish_event(
                    "agent_run.cancellation_requested",
                    Some(&handle.case_id),
                    Some(run_id),
                    serde_json::json!({"control_id": control_id}),
                )
                .await;
            serde_json::json!({
                "run_id": run_id,
                "state": "cancellation_requested",
                "control_id": control_id
            })
        }
        Err(error) => {
            handle.requested.store(false, Ordering::SeqCst);
            serde_json::json!({"error": error.to_string(), "error_class": error.class()})
        }
    }
}

fn record_cancellation(
    config: &ServerConfig,
    run_id: &str,
    case_id: &str,
    policy_path: &str,
    entity: &str,
    process: &str,
    actor_role: ActorRole,
) -> Result<String, sea_forge_core::ForgeError> {
    let policy = agent_probe::resolve_policy_path(&config.root, policy_path)?;
    let bundle = AuthorityPolicyBundle::load(&policy)?;
    let engine = PolicyAuthorityEngine::new(bundle.clone())?;
    let actor = Actor {
        actor_id: entity.into(),
        // F-08: the cancellation decision is evaluated for the verified role.
        role: actor_role,
    };
    let action = AuthorityAction::Reserved {
        resource_type: "run_cancel".into(),
        resource_id: run_id.into(),
        parameters: serde_json::json!({"process": process}),
    };
    let ledger = LedgerStream::open(&config.root, format!("case-{case_id}"), "sea-forge-server")?;
    let decision = engine.evaluate(AuthorityEvaluation {
        actor: &actor,
        binding: bundle.resolve_identity(&actor.actor_id, actor.role.clone()),
        run_id,
        case_id,
        plan_item_id: "control_cancel",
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
    let authority_ref = agent_probe::commit_view(
        &ledger,
        "authority_decision",
        vec![run_id.into(), "control_cancel".into()],
        &decision,
        &config
            .root
            .join("runs")
            .join(run_id)
            .join("cancellation-authority.json"),
        vec![],
    )?;
    if decision.verdict != Verdict::Allow {
        return Err(sea_forge_core::ForgeError::Input(
            "cancellation authority denied".into(),
        ));
    }
    engine.stands(&decision)?;

    let control_id = random_id("cancel")?;
    let record = CancellationRequestRecord {
        version: "0.2",
        control_id: control_id.clone(),
        case_id: case_id.into(),
        run_id: run_id.into(),
        plan_item_id: "agent_task",
        requester: entity.into(),
        authority_decision_ref: authority_ref.entry_ulid().into(),
        requested_at: sea_forge_core::timefmt::now_rfc3339(),
        ordinal: 1,
    };
    agent_probe::commit_view(
        &ledger,
        "control_request",
        vec![case_id.into(), run_id.into(), "agent_task".into()],
        &record,
        &config
            .root
            .join("runs")
            .join(run_id)
            .join(format!("control-{control_id}.json")),
        vec![authority_ref.entry_ulid().into()],
    )?;
    Ok(control_id)
}

struct DispatchOutcome {
    case_id: String,
    state: &'static str,
    exit_code: u8,
}

/// Wall-clock bound for the operator-configured `notify_command` hook.
const NOTIFY_TIMEOUT_SECS: u64 = 30;

fn fire_notify(argv: &[String], event: serde_json::Value) -> Result<(), String> {
    if argv.is_empty() {
        return Ok(());
    }
    let mut cmd = std::process::Command::new(&argv[0]);
    cmd.args(&argv[1..]);
    // F-07: the notify hook's stdout/stderr are unused, so point them at
    // /dev/null rather than a pipe. A chatty hook that fills a 64 KiB pipe
    // would otherwise deadlock the parent in `wait()` while the child blocks
    // on write.
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().map_err(|e| format!("spawn notify: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        let _ = serde_json::to_writer(&mut stdin, &event);
        let _ = stdin.write_all(b"\n");
    }
    // F-07: bound the wait so a hung hook cannot park the worker forever.
    // `wait_timeout` kills (SIGKILL) and reaps the child on timeout.
    use wait_timeout::ChildExt;
    match child
        .wait_timeout(std::time::Duration::from_secs(NOTIFY_TIMEOUT_SECS))
        .map_err(|e| format!("wait notify: {e}"))?
    {
        Some(status) if status.success() => Ok(()),
        Some(_) => Err("notify hook exited nonzero".into()),
        None => Err("notify hook timed out".into()),
    }
}

#[cfg(test)]
mod cancellation_tests {
    use super::*;

    #[tokio::test]
    async fn cancellation_is_authorized_and_durably_recorded_before_signalling() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("policy.yaml"),
            "version: \"0.1\"\nrules:\n  - name: allow-cancel\n    verdict: allow\n    actor_role: operator\n    operation_kind: run_cancel\n",
        )
        .unwrap();
        let config = ServerConfig {
            root: root.path().to_path_buf(),
            ..ServerConfig::default()
        };
        let state = Arc::new(ServerState::new(config).unwrap());
        let run = run_id().unwrap();
        let case = case_id().unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        state.delegations.lock().await.insert(
            run.clone(),
            DelegationHandle {
                case_id: case.clone(),
                cancel: Arc::clone(&cancel),
                requested: Arc::new(AtomicBool::new(false)),
            },
        );

        let response = cancel_delegation(
            &state,
            &run,
            "policy.yaml",
            "operator_local",
            "test",
            ActorRole::Operator,
        )
        .await;

        assert!(response.get("error").is_none(), "{response}");
        assert_eq!(response["state"], "cancellation_requested");
        assert!(cancel.load(Ordering::SeqCst));
        let ledger = LedgerStream::open(root.path(), format!("case-{case}"), "test").unwrap();
        let entries = ledger.read_entries().unwrap();
        assert!(entries
            .iter()
            .any(|entry| entry.record_kind == "authority_decision"));
        assert!(entries
            .iter()
            .any(|entry| entry.record_kind == "control_request"));
    }
}

#[cfg(test)]
mod socket_contract_tests {
    use super::*;

    #[test]
    fn a_bindable_socket_path_is_accepted() {
        assert!(check_socket_path_length(Path::new("/tmp/cell/server.sock")).is_ok());
    }

    #[test]
    fn an_overlong_socket_path_is_rejected_with_the_fix_named() {
        let long = PathBuf::from("/tmp")
            .join("x".repeat(120))
            .join("server.sock");
        let error = check_socket_path_length(&long).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("SEA_FORGE_ROOT"), "{message}");
        assert!(message.contains("SEA_FORGE_SOCKET"), "{message}");
    }

    #[test]
    fn the_budget_leaves_room_for_the_binding_suffix() {
        // A path that fits sun_path exactly but not once `.binding` is appended
        // must still be rejected — otherwise bind() fails on the staging path.
        let budget = 104 - 1 - LONGEST_SOCKET_SUFFIX;

        // `/` + (budget - 1) characters == exactly `budget` bytes.
        let at_budget = PathBuf::from("/").join("y".repeat(budget - 1));
        assert_eq!(at_budget.as_os_str().as_encoded_bytes().len(), budget);
        assert!(check_socket_path_length(&at_budget).is_ok());

        let over = PathBuf::from("/").join("y".repeat(budget));
        assert_eq!(over.as_os_str().as_encoded_bytes().len(), budget + 1);
        assert!(check_socket_path_length(&over).is_err());
    }
}

#[cfg(test)]
mod lifecycle_contract_tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    use std::time::Duration;

    /// The load-bearing half of the §11.1 timeout: expiry stops *waiting*, it
    /// does not stop the work. A `case.submit` that has already begun appending
    /// to a ledger must finish that append, or the durable record and the
    /// client's view of it diverge permanently.
    ///
    /// Rewriting `bounded` as `timeout(limit, work)` passes every assertion
    /// about the response shape and fails this one.
    #[tokio::test]
    async fn a_timed_out_request_keeps_running() {
        static FINISHED: AtomicBool = AtomicBool::new(false);

        let response = bounded(
            async {
                tokio::time::sleep(Duration::from_millis(300)).await;
                FINISHED.store(true, Ordering::SeqCst);
                serde_json::json!({"ok": true})
            },
            Duration::from_millis(50),
            r#"{"verb":"case_submit","request_id":"req_abc"}"#,
        )
        .await;

        assert_eq!(response["error_class"], "request_timeout");
        assert!(
            !FINISHED.load(Ordering::SeqCst),
            "the bound returned only after the work finished — it did not bound anything"
        );

        tokio::time::sleep(Duration::from_millis(500)).await;
        assert!(
            FINISHED.load(Ordering::SeqCst),
            "the work was cancelled at the timeout; a half-written durable record would be \
             unrecoverable"
        );
    }

    /// The timeout response has to name the request the client should poll, or
    /// `recover_with: request.get_status` is advice the client cannot act on.
    #[tokio::test]
    async fn a_timeout_names_the_request_to_recover_with() {
        let response = bounded(
            std::future::pending::<serde_json::Value>(),
            Duration::from_millis(20),
            r#"{"verb":"case_submit","request_id":"req_recover_me"}"#,
        )
        .await;

        assert_eq!(response["request_id"], "req_recover_me");
        assert_eq!(response["recover_with"], "request.get_status");
        assert_eq!(response["timeout_seconds"], 0);
    }

    /// A verb that carries no `request_id` still gets a typed timeout rather
    /// than a dropped connection.
    #[tokio::test]
    async fn a_timeout_without_a_request_id_is_still_typed() {
        let response = bounded(
            std::future::pending::<serde_json::Value>(),
            Duration::from_millis(20),
            r#"{"verb":"agent_probe"}"#,
        )
        .await;

        assert_eq!(response["error_class"], "request_timeout");
        assert!(response["request_id"].is_null());
    }

    /// A panicking handler is a bug in one request, not a reason to drop a
    /// connection that may be carrying an event subscription.
    #[tokio::test]
    async fn a_panicking_handler_is_reported_not_propagated() {
        let response = bounded(
            async { panic!("handler bug") },
            Duration::from_secs(5),
            r#"{"verb":"case_submit"}"#,
        )
        .await;

        assert_eq!(response["error_class"], "internal_error");
    }

    #[test]
    fn an_unset_notify_command_preflights_clean() {
        assert!(check_notify_command(None).is_ok());
        assert!(check_notify_command(Some(&[])).is_ok());
    }

    #[test]
    #[cfg(unix)]
    fn a_notify_command_on_path_preflights_clean() {
        // `sh` is mandated by POSIX and is on PATH wherever this test runs.
        let argv = ["sh".to_string(), "-c".to_string(), "true".to_string()];
        assert!(check_notify_command(Some(&argv)).is_ok());
    }

    #[test]
    fn a_missing_notify_command_blocks_startup_with_the_fix_named() {
        let argv = ["/nonexistent/notify-hook".to_string()];
        let error = check_notify_command(Some(&argv)).unwrap_err().to_string();
        assert!(error.contains("/nonexistent/notify-hook"), "{error}");
        assert!(error.contains("server.yaml"), "{error}");
    }

    /// A bare name is resolved against PATH at spawn time. Preflighting it as a
    /// relative path would pass or fail on the server's working directory,
    /// which is not where the hook will be looked up.
    #[test]
    fn a_bare_name_is_preflighted_against_path_not_the_cwd() {
        let argv = ["definitely-not-a-real-program-xyzzy".to_string()];
        assert!(check_notify_command(Some(&argv)).is_err());
    }
}

#[cfg(test)]
mod notify_tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn fire_notify_chatty_hook_does_not_deadlock() {
        // F-07 regression: a hook that writes far more than a pipe capacity to
        // stdout must not deadlock the parent in `wait()`.
        let argv = vec![
            "/bin/sh".to_string(),
            "-c".to_string(),
            "head -c 1048576 /dev/zero; exit 0".to_string(),
        ];
        let result = fire_notify(&argv, serde_json::json!({"event": "run_finished"}));
        assert!(result.is_ok(), "chatty hook must complete: {result:?}");
    }

    #[cfg(unix)]
    #[test]
    fn fire_notify_hung_hook_times_out() {
        // F-07 regression: a hook that sleeps forever must be killed by the
        // timeout, not park the caller indefinitely.
        let argv = vec![
            "/bin/sh".to_string(),
            "-c".to_string(),
            "sleep 3600".to_string(),
        ];
        let start = std::time::Instant::now();
        let result = fire_notify(&argv, serde_json::json!({"event": "run_finished"}));
        let elapsed = start.elapsed();
        assert!(result.is_err(), "hung hook must time out");
        assert!(
            elapsed < std::time::Duration::from_secs(60),
            "timeout must be bounded: {elapsed:?}"
        );
    }
}

#[cfg(test)]
mod status_rebuild_tests {
    use super::*;
    use sea_forge_core::types::{Case, CaseState, Intent};
    use serde_json::json;

    // A runnable helper to drop a pre-existing on-disk case into a temp root
    // before a fresh `ServerState` is constructed (F-21).
    fn seed_case_on_disk(root: &std::path::Path, case_id: &str, state: CaseState) {
        let case = Case {
            version: "0.2".to_string(),
            case_id: case_id.to_string(),
            intent: Intent {
                intent_id: "int_x".into(),
                summary: "seeded".into(),
                actor_id: "operator_local".into(),
                process_id: "test".into(),
                created_at: "2026-08-14T00:00:00Z".into(),
            },
            state,
            plan_ref: "plan_x".into(),
            run_ids: vec![],
            stages: vec![],
            close_reason: None,
            created_at: "2026-08-14T00:00:00Z".into(),
            closed_at: None,
        };
        let dir = root.join("cases").join(case_id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("case.json"), serde_json::to_vec(&case).unwrap()).unwrap();
    }

    #[tokio::test]
    async fn status_resolves_a_pre_restart_case_from_disk() {
        // F-21: a fresh `ServerState` (a "restart") must answer `status` for a
        // case that exists only on disk, instead of "case not found".
        let root = tempfile::tempdir().unwrap();
        let case_id = sea_forge_core::ids::case_id().unwrap();
        seed_case_on_disk(root.path(), &case_id, CaseState::Active);

        let config = ServerConfig {
            root: root.path().to_path_buf(),
            ..ServerConfig::default()
        };
        let state = Arc::new(ServerState::new(config).unwrap());

        let request: Request = serde_json::from_value(json!({
            "verb": "status",
            "case_id": case_id,
        }))
        .unwrap();
        let response = handle_request(request, &state).await;
        assert_eq!(response["case_id"], case_id, "{response}");
        assert_eq!(response["state"], "active", "{response}");
        assert!(
            response.get("error").is_none(),
            "status must not report case not found after restart: {response}"
        );
    }
}

#[cfg(test)]
mod continuation_key_tests {
    use super::*;
    use std::cell::Cell;

    fn config_in(root: &std::path::Path) -> ServerConfig {
        ServerConfig {
            root: root.to_path_buf(),
            ..ServerConfig::default()
        }
    }

    fn inventory(root: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut found: Vec<_> = walkdir_paths(root);
        found.sort();
        found
    }

    fn walkdir_paths(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.extend(walkdir_paths(&path));
            }
            out.push(path);
        }
        out
    }

    fn fill_with(byte: u8) -> impl FnOnce(&mut [u8; 32]) -> Result<(), ()> {
        move |seed| {
            seed.fill(byte);
            Ok(())
        }
    }

    #[test]
    fn key_is_derived_from_the_entropy_seed() {
        let root = tempfile::tempdir().unwrap();
        let state =
            ServerState::new_with_continuation_entropy(config_in(root.path()), fill_with(7))
                .unwrap();
        let expected = sea_forge_ledger::signing::SigningKey::from_bytes(&[7u8; 32]);
        let msg = b"continuation";
        let a = sea_forge_ledger::signing::sign_bytes(&state.continuation_signing_key, msg);
        let b = sea_forge_ledger::signing::sign_bytes(&expected, msg);
        assert_eq!(a, b);
    }

    #[test]
    fn distinct_seeds_yield_distinct_signatures() {
        let (r1, r2) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let s1 =
            ServerState::new_with_continuation_entropy(config_in(r1.path()), fill_with(1)).unwrap();
        let s2 =
            ServerState::new_with_continuation_entropy(config_in(r2.path()), fill_with(2)).unwrap();
        let msg = b"continuation";
        assert_ne!(
            sea_forge_ledger::signing::sign_bytes(&s1.continuation_signing_key, msg),
            sea_forge_ledger::signing::sign_bytes(&s2.continuation_signing_key, msg),
        );
    }

    #[test]
    fn entropy_failure_after_partial_fill_fails_before_durable_work() {
        let root = tempfile::tempdir().unwrap();
        let before = inventory(root.path());
        let err = ServerState::new_with_continuation_entropy(config_in(root.path()), |seed| {
            seed[..16].fill(0xAA);
            Err(())
        })
        .err()
        .expect("entropy failure must fail construction");
        match err {
            ForgeError::Internal(m) => {
                assert_eq!(m, "continuation signing key entropy unavailable")
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert_eq!(inventory(root.path()), before, "no durable work on failure");
    }

    #[test]
    fn invalid_configuration_fails_before_requesting_entropy() {
        let root = tempfile::tempdir().unwrap();
        let mut config = config_in(root.path());
        config.max_concurrent_runs = 0;
        let asked = Cell::new(false);
        let result = ServerState::new_with_continuation_entropy(config, |_| {
            asked.set(true);
            Ok(())
        });
        assert!(matches!(result, Err(ForgeError::Input(_))));
        assert!(!asked.get(), "entropy must not be requested for bad config");
    }
}

#[cfg(all(test, windows))]
mod pipe_transport_tests {
    use super::*;

    fn unique_pipe_name(tag: &str) -> String {
        format!(
            r"\\.\pipe\sea-forge-test-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        )
    }

    #[tokio::test]
    async fn named_pipe_round_trip_resolves_the_client_sid() {
        let name = unique_pipe_name("sid");
        let me = sea_forge_os::current_sid().expect("current sid");
        let security = sea_forge_os::PipeSecurity::new(std::slice::from_ref(&me)).expect("dacl");
        let server = pipe_edge::create_pipe_server(&name, &security, true).expect("server");
        // A std client, as the CLI opens it: its default impersonation level
        // lets the server impersonate it. (tokio's ClientOptions defaults to
        // SECURITY_IDENTIFICATION, which correctly cannot be impersonated.)
        let client_name = name.clone();
        let client = std::thread::spawn(move || {
            use std::io::Write;
            let mut pipe = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&client_name)
                .expect("open pipe");
            pipe.write_all(b"{}\n").expect("write");
            pipe
        });
        server.connect().await.expect("connect");
        let Some((_reader, peer)) = identify_pipe_client(server).await else {
            panic!("an identified client was dropped before admission");
        };
        assert_eq!(peer.map(|p| p.sid), Some(me));
        drop(client.join().expect("client thread"));
    }

    #[tokio::test]
    async fn a_second_first_instance_is_refused() {
        let name = unique_pipe_name("squat");
        let security = sea_forge_os::PipeSecurity::new(&[]).expect("dacl");
        let first = pipe_edge::create_pipe_server(&name, &security, true).expect("first");
        assert!(pipe_edge::create_pipe_server(&name, &security, true).is_err());
        drop(first);
    }
}

#[cfg(test)]
mod field_recover_tests {
    use super::*;

    #[tokio::test]
    async fn recover_field_case_waits_for_the_case_lock() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("cases/case-0001")).unwrap();
        let config = ServerConfig {
            root: root.path().to_path_buf(),
            ..ServerConfig::default()
        };
        let state = Arc::new(ServerState::new(config).unwrap());
        let held = state.acquire_case_lock("case-0001").await;
        let task = {
            let state = Arc::clone(&state);
            tokio::spawn(async move { recover_field_case(&state, "case-0001").await })
        };
        let early = tokio::time::timeout(std::time::Duration::from_millis(300), async {
            while !task.is_finished() {
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        })
        .await;
        assert!(
            early.is_err(),
            "recovery must not run while the case lock is held"
        );
        drop(held);
        let out = tokio::time::timeout(std::time::Duration::from_secs(5), task)
            .await
            .expect("recovery runs once the lock is free")
            .unwrap();
        assert_eq!(out.unwrap(), sea_forge_server_recovered_default());
    }

    /// Finding 2 (round 2): every case-mutating verb is one critical section under
    /// the case's keyed lock; while it is held, the verb does not run.
    #[tokio::test]
    async fn review2_case_mutating_verbs_wait_for_the_case_lock() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("cases/case-0001")).unwrap();
        std::fs::write(
            root.path().join("policy.yaml"),
            "version: \"0.1\"\nrules: []\n",
        )
        .unwrap();
        let config = ServerConfig {
            root: root.path().to_path_buf(),
            ..ServerConfig::default()
        };
        let state = Arc::new(ServerState::new(config).unwrap());
        for verb in ["human_task_complete", "reopen", "terminate"] {
            let held = state.acquire_case_lock("case-0001").await;
            let task = {
                let state = Arc::clone(&state);
                tokio::spawn(async move {
                    match verb {
                        "human_task_complete" => sfwp::case_mutations::human_task_complete(
                            &state,
                            "op",
                            "case-0001",
                            "task-a",
                            "why",
                            "policy.yaml",
                            None,
                            None,
                        )
                        .await
                        .map(|_| ()),
                        "reopen" => sfwp::case_mutations::reopen(
                            &state,
                            "op",
                            "case-0001",
                            "policy.yaml",
                            None,
                        )
                        .await
                        .map(|_| ()),
                        _ => sfwp::case_mutations::terminate(
                            &state,
                            "op",
                            "case-0001",
                            "why",
                            "policy.yaml",
                        )
                        .await
                        .map(|_| ()),
                    }
                })
            };
            let early = tokio::time::timeout(std::time::Duration::from_millis(300), async {
                while !task.is_finished() {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
            })
            .await;
            assert!(
                early.is_err(),
                "{verb} must not run while the case lock is held"
            );
            drop(held);
            let _ = tokio::time::timeout(std::time::Duration::from_secs(5), task)
                .await
                .unwrap_or_else(|_| panic!("{verb} runs once the lock is free"));
        }
    }

    fn sea_forge_server_recovered_default() -> sfwp::case_records::Recovered {
        sfwp::case_records::Recovered::default()
    }
}

#[cfg(test)]
mod request_correlation_tests {
    use super::{request_correlation, RequestCorrelation};
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    const TRACE_ID: &str = "0123456789abcdef0123456789abcdef";

    fn authority_line(trace_id: serde_json::Value) -> String {
        // A complete, valid admission binding (the case derivation validates before it reads).
        let digest = |sha256: &str, kind: &str, identity: &str| {
            serde_json::json!({"algorithm": "sha256", "encoding": "jcs-nfc-v1", "sha256": sha256,
                "source": {"owner": "cognate-workbench", "kind": kind,
                           "identity": identity, "revision": "rev-1"}})
        };
        serde_json::json!({
            "verb": "authority_request",
            "request_id": "req-1",
            "envelope": {
                "scope": {"world_ref": "world:demo@sha256:"},
                "extensions": {"godspeed.authority_request": {
                    "trace_id": trace_id,
                    "admission_binding": {
                        "version": "cge.admission-binding.v1",
                        "workspace": {"owner": "sea-forge", "kind": "workspace", "identity": "workspace:demo", "revision": "rev-1"},
                        "task": {"owner": "cognate-workbench", "kind": "task", "identity": "task:config-migrate", "revision": "rev-1"},
                        "criterion": {"owner": "cognate-workbench", "kind": "criterion", "identity": "crit:config-parses", "revision": "rev-1"},
                        "approval_ref": "apr-x",
                        "criterion_digest": digest(&"a".repeat(64), "approved_criterion_snapshot", "crit:config-parses"),
                        "instrument_digest": digest(&"c".repeat(64), "instrument", "instrument:json-check"),
                        "invocation_id": "op-1",
                        "attempt_id": "attempt-op-1",
                        "principal": "cognate-service",
                        "governing_context": "ctx:mode-governed",
                        "verified_assignment": {"owner": "sea-forge", "kind": "case_assignment",
                            "identity": "assign:case-7:step-1:2:1", "revision": "rev-1"},
                        "case_or_plan_item": "case-9/step-9"
                    }
                }}
            }
        })
        .to_string()
    }

    #[test]
    fn an_authority_line_carries_all_four_correlation_fields() {
        let correlation = request_correlation(&authority_line(serde_json::json!(TRACE_ID)));
        assert_eq!(correlation.trace_id.as_deref(), Some(TRACE_ID));
        assert_eq!(correlation.world_ref.as_deref(), Some("world:demo@sha256:"));
        // The binding names no top-level case: the validated verified-assignment case wins.
        assert_eq!(correlation.case_id.as_deref(), Some("case-7"));
        assert_eq!(
            correlation.assignment_id.as_deref(),
            Some("assign:case-7:step-1:2:1")
        );
    }

    #[test]
    fn a_malformed_trace_id_is_omitted_but_the_other_fields_remain() {
        let correlation = request_correlation(&authority_line(serde_json::json!("not-hex")));
        assert_eq!(correlation.trace_id, None);
        assert_eq!(correlation.world_ref.as_deref(), Some("world:demo@sha256:"));
        assert_eq!(correlation.case_id.as_deref(), Some("case-7"));
    }

    #[test]
    fn plain_verbs_carry_only_the_fields_they_name() {
        let line = serde_json::json!({
            "verb": "assignment_delegate_admit",
            "case_id": "case-3",
            "assignment_id": "assign:case-3:step-1:1:1"
        })
        .to_string();
        let correlation = request_correlation(&line);
        assert_eq!(correlation.case_id.as_deref(), Some("case-3"));
        assert_eq!(
            correlation.assignment_id.as_deref(),
            Some("assign:case-3:step-1:1:1")
        );
        assert_eq!(correlation.trace_id, None);
        assert_eq!(correlation.world_ref, None);
    }

    #[test]
    fn a_line_without_correlation_fields_yields_none_everywhere() {
        for line in [
            r#"{"verb":"status","case_id":""}"#,
            r#"{"verb":"authority_approvals"}"#,
            "not json at all",
        ] {
            let correlation = request_correlation(line);
            assert_eq!(correlation.trace_id, None, "{line}");
            assert_eq!(correlation.case_id, None, "{line}");
            assert_eq!(correlation.assignment_id, None, "{line}");
            assert_eq!(correlation.world_ref, None, "{line}");
        }
    }

    #[derive(Clone, Default)]
    struct Buffer(Arc<Mutex<Vec<u8>>>);

    impl Write for Buffer {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().expect("buffer lock").extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Buffer {
        type Writer = Buffer;

        fn make_writer(&'a self) -> Buffer {
            self.clone()
        }
    }

    /// The dispatch-log idiom (#142 S6): an `Option<&str>` field records NOTHING when absent,
    /// so a log line carries exactly the correlation fields the request carried — and always
    /// keeps `request_id`.
    #[test]
    fn dispatch_log_fields_are_present_when_carried_and_omitted_when_absent() {
        let buffer = Buffer::default();
        let subscriber = tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .with_writer(buffer.clone())
            .with_target(false)
            .with_max_level(tracing::Level::INFO)
            .finish();
        let present = RequestCorrelation {
            trace_id: Some(TRACE_ID.to_string()),
            case_id: Some("case-7".to_string()),
            assignment_id: Some("assign:case-7:step-1:2:1".to_string()),
            world_ref: Some("world:demo@sha256:".to_string()),
        };
        let absent = RequestCorrelation::default();
        tracing::subscriber::with_default(subscriber, || {
            for correlation in [&present, &absent] {
                tracing::info!(
                    request_id = "req-1",
                    trace_id = correlation.trace_id.as_deref(),
                    case_id = correlation.case_id.as_deref(),
                    assignment_id = correlation.assignment_id.as_deref(),
                    world_ref = correlation.world_ref.as_deref(),
                    "dispatch probe"
                );
            }
        });
        let captured = String::from_utf8(buffer.0.lock().expect("buffer lock").clone())
            .expect("log output is utf-8");
        let events: Vec<serde_json::Value> = captured
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| serde_json::from_str(line).expect("one JSON object per line"))
            .collect();
        assert_eq!(events.len(), 2, "{captured}");
        let with_fields = &events[0];
        assert_eq!(with_fields["request_id"], "req-1");
        assert_eq!(with_fields["trace_id"], TRACE_ID);
        assert_eq!(with_fields["case_id"], "case-7");
        assert_eq!(with_fields["assignment_id"], "assign:case-7:step-1:2:1");
        assert_eq!(with_fields["world_ref"], "world:demo@sha256:");
        let bare = &events[1];
        assert_eq!(bare["request_id"], "req-1");
        for field in ["trace_id", "case_id", "assignment_id", "world_ref"] {
            assert!(
                bare.get(field).is_none(),
                "{field} must be omitted, not fabricated: {bare}"
            );
        }
    }
}
