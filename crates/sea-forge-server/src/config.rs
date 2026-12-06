use crate::identity::PrincipalKey;
use sea_forge_agent::AgentConfig;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Upper bounds prevent a malformed operator file from turning startup into
/// unbounded semaphore allocation or approvals that effectively never expire.
const MAX_CONCURRENT_RUNS: usize = 64;
const MAX_APPROVAL_TTL_HOURS: u64 = 8_760;

/// Bounds for the opt-in case-advance supervisor (plan T04 step 5, decision
/// D-3). The poll ceiling keeps a malformed interval from starving the loop
/// into uselessness; the concurrency ceiling exists because every supervisor
/// pass also holds one permit from the shared run pool for its duration, so
/// beyond roughly twice the pool (`max_concurrent_runs`, itself capped at 64)
/// extra passes would only queue — 8 bounds task and permit allocation while
/// staying a sane parallelism for any realistic pool.
const MIN_SUPERVISOR_POLL_INTERVAL_SECS: u64 = 1;
const MAX_SUPERVISOR_POLL_INTERVAL_SECS: u64 = 3600;
const MAX_SUPERVISOR_CONCURRENT_CASES: usize = 8;
const MAX_SUPERVISOR_ACTOR_LEN: usize = 128;

/// Bounds for the gateway delegation section (plan T02, decision D-2).
/// Actor ids ride into ledger/trace records, so they share the
/// supervisor-actor identifier grammar; the allowlist length cap keeps a
/// malformed operator file from turning the per-request membership scan
/// into an unbounded loop.
const MAX_GATEWAY_ACTOR_LEN: usize = 128;
const MAX_GATEWAY_DELEGABLE_ACTORS: usize = 256;

/// The config key that names the gateway's native principal.
#[cfg(unix)]
const GATEWAY_KEY_NAME: &str = "uid";
/// The config key that names the gateway's native principal.
#[cfg(windows)]
const GATEWAY_KEY_NAME: &str = "sid";

/// Which OS uid is the multi-user gateway, and which end-user actors it
/// may speak for (plan T02, operator decision D-2).
///
/// Absent (`None`) means delegation is *unconfigured*, and unconfigured
/// refuses every `on_behalf_of` block rather than letting any uid assert
/// any actor. There is deliberately no uid default: this section names one
/// concrete principal, and a default would be a fail-open that let
/// whatever connected first claim the gateway's standing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatewayConfig {
    /// The OS uid of the gateway process, as `SO_PEERCRED` reports it. Required on Unix.
    #[cfg(unix)]
    pub uid: u32,
    /// The Windows user SID of the gateway process, as the pipe token reports it.
    /// Required on Windows.
    #[cfg(windows)]
    pub sid: String,
    /// The gateway principal's own actor id (bound to `uid` with the
    /// gateway role). Defaults to `"gateway"`.
    #[serde(default = "default_gateway_actor")]
    pub actor: String,
    /// End-user actor ids the gateway may present `on_behalf_of`. Empty by
    /// default — a gateway with no allowlist delegates nothing.
    #[serde(default)]
    pub delegable_actors: Vec<String>,
}

impl GatewayConfig {
    /// The gateway's native principal key (uid on Unix, SID on Windows).
    pub fn principal(&self) -> PrincipalKey {
        #[cfg(unix)]
        return self.uid;
        #[cfg(windows)]
        return self.sid.clone();
    }

    /// The bare key value as written in config (uid number or SID string).
    pub fn raw_key(&self) -> String {
        #[cfg(unix)]
        return self.uid.to_string();
        #[cfg(windows)]
        return self.sid.clone();
    }
}

fn default_gateway_actor() -> String {
    "gateway".into()
}

///
/// Every field carries a serde default so an absent `supervisor:` section
/// parses to [`SupervisorConfig::default`] — which is *disabled*. The
/// supervisor is fail-closed off: only an operator who writes
/// `supervisor: {enabled: true}` gets a background task that advances cases.
///
/// These settings are read once at server startup (the task is spawned from
/// `run()`); a config reload does not resize, restart, or stop a running
/// supervisor — that takes a restart, consistent with `server.yaml` living
/// inside the cell it configures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupervisorConfig {
    /// Whether the supervisor task is spawned at startup. Default `false`.
    #[serde(default)]
    pub enabled: bool,
    /// Seconds between poll passes. Valid range 1..=3600. Default 5.
    #[serde(default = "default_supervisor_poll_interval_secs")]
    pub poll_interval_secs: u64,
    /// How many case passes may run concurrently inside one poll wave, on top
    /// of (not instead of) a permit from the shared run pool. Valid range
    /// 1..=8. Default 2.
    #[serde(default = "default_supervisor_max_concurrent_cases")]
    pub max_concurrent_cases: usize,
    /// The supervisor's attributed effective actor — the actor id recorded
    /// honestly in every ledger/trace record a supervisor pass produces.
    /// Never an end user's identity. Default `"supervisor"`.
    #[serde(default = "default_supervisor_actor")]
    pub actor: String,
}

impl Default for SupervisorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_interval_secs: default_supervisor_poll_interval_secs(),
            max_concurrent_cases: default_supervisor_max_concurrent_cases(),
            actor: default_supervisor_actor(),
        }
    }
}

/// The gateway's ledger signing key (#190 D5). When set, `authority_request` answers with an inclusion proof
/// under a checkpoint signed by this key, and the gateway publishes the public half as `<socket file stem>.ledger-trust.json`
/// beside the socket. Absent, decisions carry no proof (`proof_unavailable`) and a verifying client refuses them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerSigningConfig {
    /// Absolute directory holding `<key_id>.key` (created mode 0600 on first start).
    pub key_dir: PathBuf,
    /// File-name-safe identifier recorded in every checkpoint (`[A-Za-z0-9._-]`, not starting with `.`).
    pub key_id: String,
}

impl LedgerSigningConfig {
    fn validate(&self) -> Result<(), String> {
        if !self.key_dir.is_absolute() {
            return Err("ledger_signing.key_dir must be an absolute path".into());
        }
        let ok = !self.key_id.is_empty()
            && self.key_id.len() <= 64
            && !self.key_id.starts_with('.')
            && self
                .key_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
        if !ok {
            return Err(
                "ledger_signing.key_id must be 1..=64 characters of [A-Za-z0-9._-] and not start with '.'"
                    .into(),
            );
        }
        Ok(())
    }
}

/// One semantic world this cell can bind CEP authority requests to (migration
/// Stage 6). `base` is a directory relative to the cell root; `entry` and
/// `files` are paths relative to `base` and are the world's *logical* URIs,
/// exactly as DomainForge's CLI derives them from an entry's directory. The
/// `world_ref` is derived from the DomainForge identity, never configured.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CepWorldConfig {
    pub name: String,
    pub base: String,
    pub entry: String,
    pub files: Vec<String>,
    /// Superseded identities of this world: `DomainModelIdentity` JSON files, relative to the cell root (not to
    /// `base`). Each is registered under this world's name as a *prior* identity, so work can be transitioned
    /// out of it (`compiler_upgrade`) but never acted in. At most `MAX_PRIOR_IDENTITIES_PER_WORLD`. Host-owned
    /// configuration, trusted like the world sources: the digest proves document/ref consistency, not authenticity.
    #[serde(default)]
    pub prior_identities: Vec<String>,
}

/// Most prior identities one world may name.
pub const MAX_PRIOR_IDENTITIES_PER_WORLD: usize = 16;

/// The CEP authority loop (`authority_request` verb). Fail-closed off: absent
/// means disabled, and a disabled cell refuses every request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CepAuthorityConfig {
    #[serde(default)]
    pub enabled: bool,
    /// Authority policy bundle, relative to the cell root.
    #[serde(default = "default_cep_policy")]
    pub policy: String,
    #[serde(default)]
    pub worlds: Vec<CepWorldConfig>,
    /// The name of the configured world that is pinned before any promotion.
    /// Required to promote or re-pin when more than one world is configured
    /// (no "first configured world" guess); with exactly one it is that one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_baseline: Option<String>,
    /// Settlement criteria, bound into every allow decision when it is made.
    #[serde(default)]
    pub settlement: CepSettlementConfig,
    /// How long an escalation stays approvable, in hours. 1..=720.
    #[serde(default = "default_cep_approval_ttl_hours")]
    pub approval_ttl_hours: u64,
    /// RealityTrace, read to corroborate evidence. Absent: evidence packets are taken as stated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realitytrace: Option<CepRealityTraceConfig>,
}

/// Where SEA-Forge reads RealityTrace's ledger, read-only, to check evidence packets against it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CepRealityTraceConfig {
    /// Absolute path of the `realitytrace` binary.
    pub bin: String,
    /// RealityTrace's data home (its `XDG_DATA_HOME`), absolute.
    pub data_home: String,
    /// RealityTrace's state home (its `XDG_STATE_HOME`), absolute.
    pub state_home: String,
    /// Refuse evidence not from RealityTrace, and settle only on corroborated packets. Default true.
    #[serde(default = "default_true")]
    pub require_corroboration: bool,
}

fn default_true() -> bool {
    true
}

fn default_cep_approval_ttl_hours() -> u64 {
    24
}

/// Criteria for settling a Cognate operation from evidence (migration Stage 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CepSettlementConfig {
    /// Supporting evidence items needed per question. At least 1.
    #[serde(default = "default_min_supporting")]
    pub min_supporting: u32,
    /// `low`, `medium` or `high`: the minimum reliability that counts.
    #[serde(default = "default_min_reliability")]
    pub min_reliability: String,
}

fn default_min_supporting() -> u32 {
    1
}

fn default_min_reliability() -> String {
    "medium".into()
}

impl Default for CepSettlementConfig {
    fn default() -> Self {
        Self {
            min_supporting: default_min_supporting(),
            min_reliability: default_min_reliability(),
        }
    }
}

fn default_cep_policy() -> String {
    "sea-forge-policy.yaml".into()
}

impl Default for CepAuthorityConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            policy: default_cep_policy(),
            worlds: Vec::new(),
            pinned_baseline: None,
            approval_ttl_hours: default_cep_approval_ttl_hours(),
            settlement: CepSettlementConfig::default(),
            realitytrace: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthorityProfile {
    #[default]
    Hardened,
    RootlessDev,
}

impl AuthorityProfile {
    /// Stable wire/receipt identifier for the Cell's authority profile.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hardened => "hardened",
            Self::RootlessDev => "rootless_dev",
        }
    }

    /// True when the Cell operates under hardened multi-UID standing.
    pub const fn is_hardened(self) -> bool {
        matches!(self, Self::Hardened)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    /// Explicit Cell security profile (`hardened` or opt-in `rootless_dev`).
    ///
    /// Absent defaults to `hardened` (especially when `socket_gid` or gateway
    /// bindings are active) so a Cell never silently downgrades to `rootless_dev`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authority_profile: Option<AuthorityProfile>,
    #[serde(default = "default_max_concurrent")]
    pub max_concurrent_runs: usize,
    #[serde(default = "default_socket_path")]
    pub socket_path: PathBuf,
    /// Opt-in group that may connect to the socket (a numeric gid, never root).
    ///
    /// Absent (the default), the socket is `0600`: only the gateway account
    /// can connect. Set, the socket is published as `0660` with this group,
    /// and the group is applied before the rename, so no user outside the
    /// group can ever reach it.
    #[serde(default)]
    pub socket_gid: Option<u32>,
    #[serde(default)]
    pub notify_command: Option<Vec<String>>,
    #[serde(default = "default_approval_ttl")]
    pub approval_ttl_hours: u64,
    #[serde(default = "default_root")]
    pub root: PathBuf,
    #[serde(default)]
    pub agent: AgentConfig,
    /// The opt-in case-advance supervisor (plan T04 step 5, D-3).
    ///
    /// Absent means [`SupervisorConfig::default`], whose `enabled` is `false`:
    /// existing configs keep parsing (this section's key is new, and
    /// `deny_unknown_fields` above rejects only *unknown* keys) and the
    /// supervisor stays fail-closed off until an operator opts in.
    #[serde(default)]
    pub supervisor: SupervisorConfig,
    /// The gateway delegation principal (plan T02, operator decision D-2).
    ///
    /// Absent means [`GatewayConfig`] is `None`, which refuses every
    /// `on_behalf_of` block: existing configs keep parsing (this section's
    /// key is new, and `deny_unknown_fields` above rejects only *unknown*
    /// keys) and delegation stays fail-closed off until an operator binds a
    /// gateway uid with a delegable allowlist.
    #[serde(default)]
    pub gateway: Option<GatewayConfig>,
    /// uid -> actor bindings for protected verbs (SF-005, decision U-07).
    ///
    /// Absent means *unconfigured*, and an unconfigured cell refuses every
    /// protected verb rather than deriving an actor from whoever connects.
    /// Reloadable, so an operator can bind a second actor for two-person
    /// approval without restarting a cell that has work in flight.
    #[serde(default)]
    pub identity: crate::identity::IdentityBindings,
    /// The CEP authority loop for Cognate (migration Stage 6). Off unless enabled.
    #[serde(default)]
    pub cep_authority: CepAuthorityConfig,
    /// The ledger signing key for verifiable authority decisions (#190). Absent: no proof is issued.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger_signing: Option<LedgerSigningConfig>,
    /// Upstream MCP servers offered to `isolated` ACP agents only, always
    /// through the per-workload broker socket (ADR-011 decision 7). Empty by
    /// default: agents get no MCP servers.
    #[serde(default)]
    pub mcp_servers: Vec<crate::mcp::McpServerConfig>,
    /// PostgreSQL resources whose workload-bound sessions isolated agents may
    /// receive (authority decides each scope). Empty by default.
    #[serde(default)]
    pub postgres: Vec<crate::postgres::PostgresResourceConfig>,
    /// Runtime trees (agent installation, interpreter prefix) an `isolated`
    /// workload may read besides the system set (SEC-06). Each must be
    /// absolute and canonical and may not contain the control-plane root or
    /// be a whole home directory. Empty by default.
    #[serde(default)]
    pub workload_read_paths: Vec<PathBuf>,
}

/// The socket file name inside a cell root. Every surface (server, CLI,
/// desktop host) composes this under the resolved root, so one root names one
/// socket. See `docs/CELL_CONTRACT.md`.
pub const SOCKET_FILE_NAME: &str = "server.sock";

/// The conventional cell root, relative to the current directory when
/// `SEA_FORGE_ROOT` is unset. Matches the CLI's `--root` default.
pub const DEFAULT_ROOT_DIR: &str = ".sea-forge";

fn default_max_concurrent() -> usize {
    4
}
fn default_socket_path() -> PathBuf {
    PathBuf::from(SOCKET_FILE_NAME)
}
fn default_approval_ttl() -> u64 {
    24
}
fn default_root() -> PathBuf {
    PathBuf::from(DEFAULT_ROOT_DIR)
}
fn default_supervisor_poll_interval_secs() -> u64 {
    5
}
fn default_supervisor_max_concurrent_cases() -> usize {
    2
}
fn default_supervisor_actor() -> String {
    "supervisor".into()
}

/// Make `path` absolute without requiring it to exist yet.
///
/// `std::fs::canonicalize` cannot be used here: the root and socket are
/// resolved *before* the cell directory is created on a first run.
fn absolutize(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        return path;
    }
    match std::env::current_dir() {
        Ok(cwd) => cwd.join(path),
        // ponytail: a process with no readable CWD cannot resolve a relative
        // root at all; returning it unchanged lets the caller fail on the real
        // filesystem error rather than on a fabricated one.
        Err(_) => path,
    }
}

/// Resolve the absolute cell root: `SEA_FORGE_ROOT` when set, otherwise
/// `.sea-forge` under the current directory.
///
/// The result is always absolute so that a server, a CLI invocation, and a
/// desktop host name the same cell regardless of their working directories.
pub fn resolve_cell_root() -> PathBuf {
    let root = std::env::var_os("SEA_FORGE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(default_root);
    absolutize(root)
}

/// The `SEA_FORGE_SOCKET` override, absolutized, when the operator set one.
///
/// This outranks both the configured `socket_path` and the root-composed
/// default, and is the single documented escape hatch for pointing a surface at
/// a socket outside its own cell.
pub fn resolve_socket_override() -> Option<PathBuf> {
    std::env::var_os("SEA_FORGE_SOCKET").map(|value| absolutize(PathBuf::from(value)))
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            authority_profile: None,
            max_concurrent_runs: default_max_concurrent(),
            socket_path: default_socket_path(),
            socket_gid: None,
            notify_command: None,
            approval_ttl_hours: default_approval_ttl(),
            root: default_root(),
            agent: AgentConfig::default(),
            // Empty by default, and empty refuses every protected verb. A cell
            // that has not said who may act does not get to guess.
            identity: crate::identity::IdentityBindings::default(),
            // Disabled by default: the supervisor is opt-in (fail-closed).
            supervisor: SupervisorConfig::default(),
            // Absent by default: no gateway principal, no delegation.
            gateway: None,
            // Disabled by default: no CEP authority loop until an operator opts in.
            cep_authority: CepAuthorityConfig::default(),
            ledger_signing: None,
            mcp_servers: Vec::new(),
            postgres: Vec::new(),
            workload_read_paths: Vec::new(),
        }
    }
}

impl ServerConfig {
    pub fn load(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        let config: Self = sea_forge_core::yaml::from_str(&text)
            .map_err(|e| format!("parse {}: {e}", path.display()))?;
        config.validate().map_err(|message| {
            format!(
                "{}: invalid server configuration: {message}",
                path.display()
            )
        })?;
        Ok(config)
    }

    /// Validate every operator-controlled value before startup creates cell
    /// records or binds a socket.
    fn validate_cep_worlds(&self) -> Result<(), String> {
        if let Some(name) = &self.cep_authority.pinned_baseline {
            if !self.cep_authority.worlds.iter().any(|w| &w.name == name) {
                return Err(format!(
                    "cep_authority.pinned_baseline {name:?} names no configured world"
                ));
            }
        }
        for world in &self.cep_authority.worlds {
            if world.prior_identities.len() > MAX_PRIOR_IDENTITIES_PER_WORLD {
                return Err(format!(
                    "cep_authority.worlds {}: prior_identities must hold at most {MAX_PRIOR_IDENTITIES_PER_WORLD} paths (got {})",
                    world.name,
                    world.prior_identities.len()
                ));
            }
            for path in &world.prior_identities {
                sea_forge_core::path::validate_relative_path(path).map_err(|e| {
                    format!(
                        "cep_authority.worlds {}: prior_identities path {path:?} must be a relative path under the cell root: {e}",
                        world.name
                    )
                })?;
            }
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String> {
        validate_socket_gid(self.socket_gid)?;
        if self.authority_profile == Some(AuthorityProfile::RootlessDev)
            && self.socket_gid.is_some()
        {
            return Err("authority_profile rootless_dev cannot be combined with socket_gid".into());
        }
        self.validate_cep_worlds()?;
        if let Some(signing) = &self.ledger_signing {
            signing.validate()?;
        }
        if let Some(rt) = &self.cep_authority.realitytrace {
            for (name, path) in [
                ("bin", &rt.bin),
                ("data_home", &rt.data_home),
                ("state_home", &rt.state_home),
            ] {
                if !std::path::Path::new(path).is_absolute() {
                    return Err(format!(
                        "cep_authority.realitytrace.{name} must be an absolute path"
                    ));
                }
            }
        }
        if self.max_concurrent_runs == 0 || self.max_concurrent_runs > MAX_CONCURRENT_RUNS {
            return Err(format!(
                "max_concurrent_runs must be between 1 and {MAX_CONCURRENT_RUNS}"
            ));
        }
        if self.approval_ttl_hours == 0 || self.approval_ttl_hours > MAX_APPROVAL_TTL_HOURS {
            return Err(format!(
                "approval_ttl_hours must be between 1 and {MAX_APPROVAL_TTL_HOURS}"
            ));
        }
        // Supervisor bounds (T04C). Validated even while disabled: a section
        // an operator wrote must be coherent before the first side effect, and
        // an out-of-range value must never silently re-enable or reshape a
        // task that a later `enabled: true` would spawn.
        if !(MIN_SUPERVISOR_POLL_INTERVAL_SECS..=MAX_SUPERVISOR_POLL_INTERVAL_SECS)
            .contains(&self.supervisor.poll_interval_secs)
        {
            return Err(format!(
                "supervisor.poll_interval_secs must be between {MIN_SUPERVISOR_POLL_INTERVAL_SECS} and {MAX_SUPERVISOR_POLL_INTERVAL_SECS} (got {})",
                self.supervisor.poll_interval_secs
            ));
        }
        if self.supervisor.max_concurrent_cases == 0
            || self.supervisor.max_concurrent_cases > MAX_SUPERVISOR_CONCURRENT_CASES
        {
            return Err(format!(
                "supervisor.max_concurrent_cases must be between 1 and {MAX_SUPERVISOR_CONCURRENT_CASES} (got {})",
                self.supervisor.max_concurrent_cases
            ));
        }
        // The actor id is attributed in ledgers, traces and authority
        // evaluations, so it must be a bounded identifier — never empty, never
        // free text that could masquerade as a sentence or smuggle control
        // characters into a record.
        if !sea_forge_core::path::valid_id_segment(&self.supervisor.actor, MAX_SUPERVISOR_ACTOR_LEN)
        {
            return Err(format!(
                "supervisor.actor must be a non-empty identifier of at most {MAX_SUPERVISOR_ACTOR_LEN} characters using only [A-Za-z0-9_-] (got {:?})",
                self.supervisor.actor
            ));
        }
        // Identity bindings (SF-005, one uid maps to one actor). A cell that
        // binds two actors to one operating-system user would load and then
        // silently refuse every binding after the first, so it is refused here,
        // before startup creates cell records or binds the socket.
        self.identity.validate()?;
        // Gateway delegation bounds (T02, D-2). Validated even with an empty
        // allowlist: a section an operator wrote must be coherent before the
        // first delegated side effect, and duplicates are refused (not
        // silently deduped) so the operator sees exactly the allowlist that
        // will be enforced.
        if let Some(gateway) = &self.gateway {
            if !sea_forge_core::path::valid_id_segment(&gateway.actor, MAX_GATEWAY_ACTOR_LEN) {
                return Err(format!(
                    "gateway.actor must be a non-empty identifier of at most {MAX_GATEWAY_ACTOR_LEN} characters using only [A-Za-z0-9_-] (got {:?})",
                    gateway.actor
                ));
            }
            if gateway.delegable_actors.len() > MAX_GATEWAY_DELEGABLE_ACTORS {
                return Err(format!(
                    "gateway.delegable_actors must hold at most {MAX_GATEWAY_DELEGABLE_ACTORS} actors (got {})",
                    gateway.delegable_actors.len()
                ));
            }
            let mut seen = std::collections::HashSet::new();
            for actor in &gateway.delegable_actors {
                if !sea_forge_core::path::valid_id_segment(actor, MAX_GATEWAY_ACTOR_LEN) {
                    return Err(format!(
                        "gateway.delegable_actors must be non-empty identifiers of at most {MAX_GATEWAY_ACTOR_LEN} characters using only [A-Za-z0-9_-] (got {actor:?})",
                    ));
                }
                if !seen.insert(actor) {
                    return Err(format!(
                        "gateway.delegable_actors must not contain duplicates (got {actor:?} twice)"
                    ));
                }
                if *actor == gateway.actor {
                    return Err(format!(
                        "gateway.delegable_actors must not contain the gateway actor itself (got {actor:?})"
                    ));
                }
                if *actor == self.supervisor.actor {
                    return Err(format!(
                        "gateway.delegable_actors must not contain the supervisor actor (got {actor:?}); supervisor passes are never end-user work"
                    ));
                }
            }
            // Both halves of a delegation must be resolvable, or the section is
            // a promise the cell cannot keep: the gateway could never present
            // its own claim, or an allowlisted actor could never resolve to any
            // standing. Refused at load, where the operator can fix the file,
            // rather than discovered as a runtime refusal at the first
            // delegated request in production.
            if !self.identity.bindings.iter().any(|binding| {
                binding.principal() == Some(gateway.principal())
                    && binding.actor_id == gateway.actor
            }) {
                return Err(format!(
                    "gateway.{} {} must be bound to the gateway actor {:?} in `identity.bindings` \
                     (expected `- {}: {}, actor_id: {}, roles: [...]`), or the gateway can never \
                     present its own claim",
                    GATEWAY_KEY_NAME,
                    gateway.raw_key(),
                    gateway.actor,
                    GATEWAY_KEY_NAME,
                    gateway.raw_key(),
                    gateway.actor
                ));
            }
            for actor in &gateway.delegable_actors {
                if !self
                    .identity
                    .bindings
                    .iter()
                    .any(|binding| binding.actor_id == *actor && !binding.roles.is_empty())
                {
                    return Err(format!(
                        "gateway.delegable_actors names {actor:?}, which no `identity.bindings` \
                         entry binds to a role, so a delegation to it could never resolve"
                    ));
                }
            }
        }
        self.agent
            .validate()
            .map_err(|message| format!("invalid agent configuration: {message}"))
    }

    /// Resolve the effective security profile (`hardened` unless `rootless_dev` is explicitly opted in).
    pub fn effective_authority_profile(&self) -> AuthorityProfile {
        self.authority_profile.unwrap_or(AuthorityProfile::Hardened)
    }

    /// The one socket path this configuration names.
    ///
    /// A relative `socket_path` composes under `root`, so relocating the root
    /// relocates the socket with it — records and socket never split across two
    /// cells. An absolute `socket_path` is an explicit operator override and is
    /// honored verbatim.
    ///
    /// This reads no environment; `SEA_FORGE_SOCKET` is applied by the binary
    /// entry point (see `resolve_socket_override`) so that in-process tests
    /// cannot leak one run's override into another's.
    pub fn resolved_socket_path(&self) -> PathBuf {
        if self.socket_path.is_absolute() {
            return self.socket_path.clone();
        }
        absolutize(self.root.join(&self.socket_path))
    }
}

/// Error class for a reload refused because it would change the SIDs the
/// Windows server pipe admits (F30). The pipe's security descriptor is built
/// once at startup, so the transport cannot enforce the change until restart.
pub const IDENTITY_RELOAD_REQUIRES_RESTART: &str = "identity_reload_requires_restart";

/// The SIDs the Windows server pipe admits for `config`: every identity
/// binding's SID, plus the gateway's SID. Sorted and deduplicated, so the
/// comparison does not depend on declaration order.
#[cfg(any(windows, test))]
pub fn pipe_admitted_sids(config: &ServerConfig) -> Vec<String> {
    let mut sids: Vec<String> = config
        .identity
        .bindings
        .iter()
        .filter_map(|binding| binding.sid.clone())
        .collect();
    #[cfg(windows)]
    sids.extend(config.gateway.as_ref().map(|gateway| gateway.sid.clone()));
    sids.sort();
    sids.dedup();
    sids
}

/// Whether reloading from `active` to `next` changes the SIDs the Windows
/// pipe admits. A change of that set needs a restart, so the reload is refused.
#[cfg(any(windows, test))]
pub fn reload_changes_pipe_admission(active: &ServerConfig, next: &ServerConfig) -> bool {
    pipe_admitted_sids(active) != pipe_admitted_sids(next)
}

/// Error class for a reload refused because it would change `socket_gid`. The
/// group is applied when the socket is published, so a live reload cannot move it.
pub const SOCKET_GID_RELOAD_REQUIRES_RESTART: &str = "socket_gid_reload_requires_restart";

/// Whether reloading from `active` to `next` changes `socket_gid`. A changed
/// group would leave the live socket with the old group, so the reload is refused.
pub fn reload_changes_socket_gid(active: &ServerConfig, next: &ServerConfig) -> bool {
    active.socket_gid != next.socket_gid
}

/// Error class for a reload refused because it would change `authority_profile`.
pub const AUTHORITY_PROFILE_RELOAD_REQUIRES_RESTART: &str =
    "authority_profile_reload_requires_restart";

/// Whether reloading from `active` to `next` changes the effective `authority_profile`.
pub fn reload_changes_authority_profile(active: &ServerConfig, next: &ServerConfig) -> bool {
    active.effective_authority_profile() != next.effective_authority_profile()
}

/// `socket_gid` is the group the socket is published to. Root is refused, and so is
/// `u32::MAX`: `chown` reads that value as "leave the group unchanged", so a
/// configured `4294967295` would silently publish the socket with no group.
pub fn validate_socket_gid(socket_gid: Option<u32>) -> Result<(), String> {
    match socket_gid {
        Some(0) => Err("socket_gid must not be root (0)".into()),
        Some(u32::MAX) => Err(
            "socket_gid must be a real group id, not 4294967295 (chown treats that value as \"leave unchanged\")"
                .into(),
        ),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod socket_gid_tests {
    use super::*;

    #[test]
    fn root_and_the_chown_sentinel_are_refused() {
        assert!(validate_socket_gid(Some(0)).is_err());
        assert!(validate_socket_gid(Some(u32::MAX)).is_err());
        assert!(validate_socket_gid(Some(983)).is_ok());
        assert!(validate_socket_gid(None).is_ok());
    }

    #[test]
    fn any_change_to_the_group_is_a_restart_change() {
        let active = ServerConfig::default();
        let same = ServerConfig::default();
        assert!(!reload_changes_socket_gid(&active, &same));
        let granted = ServerConfig {
            socket_gid: Some(983),
            ..ServerConfig::default()
        };
        assert!(reload_changes_socket_gid(&active, &granted));
        let moved = ServerConfig {
            socket_gid: Some(984),
            ..ServerConfig::default()
        };
        assert!(reload_changes_socket_gid(&granted, &moved));
    }
}

#[cfg(test)]
mod authority_profile_tests {
    use super::*;

    fn load_yaml(yaml: &str) -> Result<ServerConfig, String> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(&path, yaml).unwrap();
        ServerConfig::load(&path)
    }

    #[test]
    fn defaults_to_hardened_and_keeps_hardened_when_socket_gid_or_gateway_active() {
        let default_cfg = ServerConfig::default();
        assert_eq!(default_cfg.authority_profile, None);
        assert_eq!(
            default_cfg.effective_authority_profile(),
            AuthorityProfile::Hardened
        );

        let gid_cfg = load_yaml("socket_gid: 983\n").unwrap();
        assert_eq!(
            gid_cfg.effective_authority_profile(),
            AuthorityProfile::Hardened
        );

        // Gateway bindings name an OS principal: `uid` on Unix, `sid` on Windows. Either way an
        // explicitly bound gateway keeps the Cell hardened.
        #[cfg(unix)]
        let gateway_yaml = "identity:\n  bindings:\n    - uid: 1001\n      actor_id: cognate-service\n      roles: [\"service\"]\ngateway:\n  uid: 1001\n  actor: cognate-service\n  delegable_actors: []\n";
        #[cfg(windows)]
        let gateway_yaml = "identity:\n  bindings:\n    - sid: S-1-5-21-1001\n      actor_id: cognate-service\n      roles: [\"service\"]\ngateway:\n  sid: S-1-5-21-1001\n  actor: cognate-service\n  delegable_actors: []\n";
        let gw_cfg = load_yaml(gateway_yaml).unwrap();
        assert_eq!(
            gw_cfg.effective_authority_profile(),
            AuthorityProfile::Hardened
        );
    }

    #[test]
    fn explicit_rootless_dev_is_opt_in_and_rejects_socket_gid() {
        let rootless = load_yaml("authority_profile: rootless_dev\n").unwrap();
        assert_eq!(
            rootless.authority_profile,
            Some(AuthorityProfile::RootlessDev)
        );
        assert_eq!(
            rootless.effective_authority_profile(),
            AuthorityProfile::RootlessDev
        );

        let hardened = load_yaml("authority_profile: hardened\nsocket_gid: 983\n").unwrap();
        assert_eq!(
            hardened.effective_authority_profile(),
            AuthorityProfile::Hardened
        );

        let conflict = load_yaml("authority_profile: rootless_dev\nsocket_gid: 983\n").unwrap_err();
        assert!(
            conflict.contains("rootless_dev") && conflict.contains("socket_gid"),
            "{conflict}"
        );
    }

    #[test]
    fn reload_refuses_changing_effective_authority_profile() {
        let active = ServerConfig::default();
        let explicit_hardened = ServerConfig {
            authority_profile: Some(AuthorityProfile::Hardened),
            ..ServerConfig::default()
        };
        assert!(!reload_changes_authority_profile(
            &active,
            &explicit_hardened
        ));

        let rootless = ServerConfig {
            authority_profile: Some(AuthorityProfile::RootlessDev),
            ..ServerConfig::default()
        };
        assert!(reload_changes_authority_profile(&active, &rootless));
        assert!(reload_changes_authority_profile(
            &rootless,
            &explicit_hardened
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ledger_signing_is_validated_and_refuses_unknown_keys() {
        // An absolute path on every platform (`/k` is not absolute on Windows).
        let abs = std::env::temp_dir().join("k");
        let abs = abs.to_str().unwrap();
        let ok = load_yaml(&format!(
            "ledger_signing:\n  key_dir: '{abs}'\n  key_id: gw-1\n"
        ))
        .unwrap();
        assert_eq!(ok.ledger_signing.unwrap().key_id, "gw-1");
        for (yaml, needle) in [
            (
                "ledger_signing:\n  key_dir: rel\n  key_id: gw\n".to_owned(),
                "absolute",
            ),
            (
                format!("ledger_signing:\n  key_dir: '{abs}'\n  key_id: ../x\n"),
                "key_id",
            ),
            (
                format!("ledger_signing:\n  key_dir: '{abs}'\n  key_id: gw\n  extra: 1\n"),
                "extra",
            ),
        ] {
            let error = load_yaml(&yaml).unwrap_err();
            assert!(error.contains(needle), "{error}");
        }
    }

    #[test]
    fn load_rejects_invalid_agent_endpoint_with_asserted_status() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "agent:\n  endpoints:\n    - id: bad\n      kind: open_ai_compatible\n      base_url: https://example.com\n      status: probed\n",
        )
        .unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("evidence-derived"), "{error}");
    }

    #[test]
    fn load_rejects_non_loopback_http_endpoint_without_test_flag() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "agent:\n  endpoints:\n    - id: bad\n      kind: open_ai_compatible\n      base_url: http://example.com\n",
        )
        .unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("HTTPS"), "{error}");
    }

    #[test]
    fn load_rejects_unknown_top_level_field_before_startup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(&path, "max_concurrent_rnns: 4\n").unwrap();

        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("unknown field"), "{error}");
    }

    #[test]
    fn load_rejects_unbounded_startup_limits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(&path, "max_concurrent_runs: 0\n").unwrap();
        let zero_error = ServerConfig::load(&path).unwrap_err();
        assert!(zero_error.contains("between 1"), "{zero_error}");

        std::fs::write(&path, "approval_ttl_hours: 8761\n").unwrap();
        let ttl_error = ServerConfig::load(&path).unwrap_err();
        assert!(ttl_error.contains("between 1"), "{ttl_error}");
    }

    #[test]
    #[cfg(unix)]
    fn relative_socket_path_composes_under_root() {
        let config = ServerConfig {
            root: PathBuf::from("/tmp/cell"),
            ..Default::default()
        };
        assert_eq!(
            config.resolved_socket_path(),
            PathBuf::from("/tmp/cell/server.sock"),
            "relocating the root must relocate the socket with it"
        );
    }

    #[test]
    #[cfg(unix)]
    fn absolute_socket_path_is_honored_verbatim() {
        let config = ServerConfig {
            root: PathBuf::from("/tmp/cell"),
            socket_path: PathBuf::from("/run/user/1000/sea-forge.sock"),
            ..Default::default()
        };
        assert_eq!(
            config.resolved_socket_path(),
            PathBuf::from("/run/user/1000/sea-forge.sock")
        );
    }

    #[test]
    fn resolved_socket_path_is_always_absolute() {
        let config = ServerConfig::default();
        assert!(
            config.resolved_socket_path().is_absolute(),
            "every surface must name the same socket regardless of its CWD"
        );
    }

    #[test]
    fn default_layout_matches_the_conventional_cell() {
        // The pre-contract default was a standalone `.sea-forge/server.sock`.
        // Composition under the default root must land on the same file so no
        // existing cell moves underneath an operator.
        let config = ServerConfig::default();
        let cwd = std::env::current_dir().unwrap();
        assert_eq!(
            config.resolved_socket_path(),
            cwd.join(".sea-forge").join("server.sock")
        );
    }

    #[test]
    fn load_accepts_explicit_loopback_test_endpoint() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "agent:\n  endpoints:\n    - id: local\n      kind: open_ai_compatible\n      base_url: http://127.0.0.1:11434/v1\n      allow_loopback_test: true\n",
        )
        .unwrap();

        let config = ServerConfig::load(&path).unwrap();
        assert_eq!(config.agent.endpoints.len(), 1);
        assert!(config.agent.endpoints[0].allow_loopback_test);
    }

    #[test]
    fn load_accepts_valid_agent_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "agent:\n  endpoints:\n    - id: prod\n      kind: open_ai_compatible\n      base_url: https://api.example.com\n      credential_ref: OPENAI_API_KEY\n",
        )
        .unwrap();
        let config = ServerConfig::load(&path).unwrap();
        assert_eq!(config.agent.endpoints.len(), 1);
    }

    // -----------------------------------------------------------------------
    // The opt-in case-advance supervisor section (T04C, requirement 7a/7f).
    // -----------------------------------------------------------------------

    #[test]
    fn an_absent_supervisor_section_parses_to_disabled_bounded_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(&path, "max_concurrent_runs: 4\n").unwrap();

        let config = ServerConfig::load(&path).unwrap();
        // Opt-in, fail-closed: no section means no supervisor task.
        assert!(!config.supervisor.enabled);
        assert_eq!(config.supervisor.poll_interval_secs, 5);
        assert_eq!(config.supervisor.max_concurrent_cases, 2);
        assert_eq!(config.supervisor.actor, "supervisor");
        // The parse default and the struct default must be the same value, or
        // a missing file and an empty file would disagree.
        let default = ServerConfig::default();
        assert!(!default.supervisor.enabled);
        assert_eq!(default.supervisor, config.supervisor);
    }

    #[test]
    fn an_explicit_supervisor_section_parses_field_by_field() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "supervisor:\n  enabled: true\n  poll_interval_secs: 60\n  max_concurrent_cases: 4\n  actor: cell_supervisor\n",
        )
        .unwrap();

        let config = ServerConfig::load(&path).unwrap();
        assert!(config.supervisor.enabled);
        assert_eq!(config.supervisor.poll_interval_secs, 60);
        assert_eq!(config.supervisor.max_concurrent_cases, 4);
        assert_eq!(config.supervisor.actor, "cell_supervisor");
    }

    #[test]
    fn an_unknown_supervisor_field_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "supervisor:\n  enabled: true\n  pol_interval_secs: 5\n",
        )
        .unwrap();

        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("unknown field"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn load_rejects_out_of_range_supervisor_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");

        std::fs::write(&path, "supervisor:\n  poll_interval_secs: 0\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("supervisor.poll_interval_secs"), "{error}");
        assert!(error.contains("between 1 and 3600"), "{error}");

        std::fs::write(&path, "supervisor:\n  poll_interval_secs: 3601\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("between 1 and 3600"), "{error}");

        std::fs::write(&path, "supervisor:\n  max_concurrent_cases: 0\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("supervisor.max_concurrent_cases"), "{error}");
        assert!(error.contains("between 1 and 8"), "{error}");

        std::fs::write(&path, "supervisor:\n  max_concurrent_cases: 9\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("between 1 and 8"), "{error}");

        // The actor id is attributed in durable records: empty and free text
        // are both refused.
        std::fs::write(&path, "supervisor:\n  actor: \"\"\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("supervisor.actor"), "{error}");

        std::fs::write(&path, "supervisor:\n  actor: \"two words\"\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("supervisor.actor"), "{error}");

        std::fs::write(&path, "supervisor:\n  actor: \"a;rm -rf\"\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("supervisor.actor"), "{error}");
    }

    // -----------------------------------------------------------------------
    // Identity bindings: one uid, one actor (SF-005 follow-up).
    // -----------------------------------------------------------------------

    fn load_yaml(yaml: &str) -> Result<ServerConfig, String> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(&path, yaml).unwrap();
        ServerConfig::load(&path)
    }

    #[cfg(unix)]
    #[test]
    fn two_actors_on_one_uid_fail_to_load() {
        // The regression guard: this config used to load, and every binding
        // after the first could never act directly.
        let error = load_yaml(
            "identity:\n  bindings:\n    - uid: 1000\n      actor_id: op-alice\n      roles: [\"operator\"]\n    - uid: 1000\n      actor_id: op-bob\n      roles: [\"operator\"]\n",
        )
        .unwrap_err();
        assert!(error.contains("uid 1000"), "{error}");
        assert!(
            error.contains("op-alice") && error.contains("op-bob"),
            "{error}"
        );
        assert!(
            error.contains("one operating-system user maps to exactly one actor"),
            "{error}"
        );
        assert!(error.contains("on_behalf_of"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn the_same_actor_bound_twice_fails_to_load() {
        let error = load_yaml(
            "identity:\n  bindings:\n    - uid: 1000\n      actor_id: op-alice\n      roles: [\"operator\"]\n    - uid: 1001\n      actor_id: op-alice\n      roles: [\"operator\"]\n",
        )
        .unwrap_err();
        assert!(error.contains("op-alice"), "{error}");
        assert!(error.contains("more than once"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn many_uid_less_actors_and_one_direct_principal_load() {
        let config = load_yaml(
            "identity:\n  bindings:\n    - uid: 2000\n      actor_id: cell_gateway\n      roles: [\"service\"]\n    - actor_id: op-alice\n      roles: [\"operator\"]\n    - actor_id: op-bob\n      roles: [\"operator\"]\n",
        )
        .expect("uid-less actors are valid");
        assert_eq!(config.identity.bindings[1].uid, None);
        assert_eq!(config.identity.bindings[2].uid, None);
    }

    #[cfg(unix)]
    #[test]
    fn a_binding_without_a_uid_parses_as_none() {
        let config = load_yaml(
            "identity:\n  bindings:\n    - actor_id: op-alice\n      roles: [\"operator\"]\n",
        )
        .unwrap();
        assert_eq!(config.identity.bindings[0].uid, None);
    }

    // -----------------------------------------------------------------------
    // The gateway delegation section (T02, decision D-2).
    // -----------------------------------------------------------------------

    #[test]
    fn an_absent_gateway_section_parses_to_none_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(&path, "max_concurrent_runs: 4\n").unwrap();

        let config = ServerConfig::load(&path).unwrap();
        // Fail-closed: no section means no delegation principal.
        assert!(config.gateway.is_none());
        let default = ServerConfig::default();
        assert!(default.gateway.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn an_explicit_gateway_section_parses_field_by_field() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "identity:\n  bindings:\n    - uid: 2000\n      actor_id: cell_gateway\n      roles: [\"service\"]\n    - actor_id: operator_a\n      roles: [\"operator\"]\n    - actor_id: operator_b\n      roles: [\"operator\"]\ngateway:\n  uid: 2000\n  actor: cell_gateway\n  delegable_actors: [operator_a, operator_b]\n",
        )
        .unwrap();

        let config = ServerConfig::load(&path).unwrap();
        let gateway = config.gateway.expect("gateway section must parse");
        assert_eq!(gateway.uid, 2000);
        assert_eq!(gateway.actor, "cell_gateway");
        assert_eq!(gateway.delegable_actors, vec!["operator_a", "operator_b"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_gateway_actor_defaults_to_gateway() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "identity:\n  bindings:\n    - uid: 2000\n      actor_id: gateway\n      roles: [\"service\"]\ngateway:\n  uid: 2000\n",
        )
        .unwrap();

        let config = ServerConfig::load(&path).unwrap();
        let gateway = config.gateway.expect("gateway section must parse");
        assert_eq!(gateway.actor, "gateway");
        assert!(gateway.delegable_actors.is_empty());
    }

    /// A gateway section that names a uid no binding covers is a cell where
    /// delegation could never resolve. Refused at load: an operator who wrote
    /// the section meant it to work.
    #[cfg(unix)]
    #[test]
    fn load_rejects_a_gateway_uid_with_no_binding() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "identity:\n  bindings:\n    - uid: 3101\n      actor_id: operator_a\n      roles: [\"operator\"]\ngateway:\n  uid: 2000\n  actor: gateway\n  delegable_actors: [operator_a]\n",
        )
        .unwrap();

        let error = ServerConfig::load(&path).unwrap_err();
        assert!(
            error.contains("gateway.uid 2000 must be bound to the gateway actor"),
            "{error}"
        );
    }

    /// ... and an allowlisted actor no binding covers, for the same reason on
    /// the other side of the delegation.
    #[cfg(unix)]
    #[test]
    fn load_rejects_a_delegable_actor_with_no_binding() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "identity:\n  bindings:\n    - uid: 2000\n      actor_id: gateway\n      roles: [\"service\"]\ngateway:\n  uid: 2000\n  actor: gateway\n  delegable_actors: [operator_a]\n",
        )
        .unwrap();

        let error = ServerConfig::load(&path).unwrap_err();
        assert!(
            error.contains("gateway.delegable_actors names \"operator_a\""),
            "{error}"
        );

        // A binding that exists but declares no role is not standing either:
        // the actor could claim nothing, so the allowlist entry would be a
        // promise the cell cannot keep.
        std::fs::write(
            &path,
            "identity:\n  bindings:\n    - uid: 2000\n      actor_id: gateway\n      roles: [\"service\"]\n    - uid: 3101\n      actor_id: operator_a\n      roles: []\ngateway:\n  uid: 2000\n  actor: gateway\n  delegable_actors: [operator_a]\n",
        )
        .unwrap();

        let error = ServerConfig::load(&path).unwrap_err();
        assert!(
            error.contains("gateway.delegable_actors names \"operator_a\""),
            "{error}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn an_unknown_gateway_field_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(&path, "gateway:\n  uid: 2000\n  uidd: 2000\n").unwrap();

        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("unknown field"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn load_rejects_invalid_gateway_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");

        std::fs::write(&path, "gateway:\n  uid: 2000\n  actor: \"\"\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("gateway.actor"), "{error}");

        std::fs::write(&path, "gateway:\n  uid: 2000\n  actor: \"two words\"\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("gateway.actor"), "{error}");

        std::fs::write(&path, "gateway:\n  uid: 2000\n  delegable_actors: [\"\"]\n").unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("gateway.delegable_actors"), "{error}");

        std::fs::write(
            &path,
            "gateway:\n  uid: 2000\n  delegable_actors: [\"two words\"]\n",
        )
        .unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("gateway.delegable_actors"), "{error}");

        // Duplicates are refused, not silently deduped: the operator sees
        // exactly the allowlist that will be enforced.
        std::fs::write(
            &path,
            "gateway:\n  uid: 2000\n  delegable_actors: [operator_a, operator_a]\n",
        )
        .unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("duplicates"), "{error}");

        // The gateway may never speak as itself through delegation.
        std::fs::write(
            &path,
            "gateway:\n  uid: 2000\n  delegable_actors: [gateway]\n",
        )
        .unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("gateway actor itself"), "{error}");

        // The supervisor actor is never delegable (D-2 / D-3).
        std::fs::write(
            &path,
            "gateway:\n  uid: 2000\n  delegable_actors: [supervisor]\n",
        )
        .unwrap();
        let error = ServerConfig::load(&path).unwrap_err();
        assert!(error.contains("supervisor actor"), "{error}");
    }
}

#[cfg(test)]
mod cep_prior_identity_config_tests {
    use super::*;

    fn load_with_priors(priors: &[&str]) -> Result<ServerConfig, String> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        let list = priors
            .iter()
            .map(|p| format!("\"{p}\""))
            .collect::<Vec<_>>()
            .join(", ");
        std::fs::write(
            &path,
            format!(
                "cep_authority:\n  enabled: true\n  worlds:\n    - name: demo\n      base: worlds\n      entry: demo.sea\n      files: [demo.sea]\n      prior_identities: [{list}]\n"
            ),
        )
        .unwrap();
        ServerConfig::load(&path)
    }

    #[test]
    fn relative_prior_identity_paths_load() {
        let config = load_with_priors(&["identities/demo.domainforge-0.21.0.json"]).unwrap();
        assert_eq!(
            config.cep_authority.worlds[0].prior_identities,
            vec!["identities/demo.domainforge-0.21.0.json".to_string()]
        );
    }

    #[test]
    fn prior_identities_default_to_none() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("server.yaml");
        std::fs::write(
            &path,
            "cep_authority:\n  enabled: true\n  worlds:\n    - name: demo\n      base: worlds\n      entry: demo.sea\n      files: [demo.sea]\n",
        )
        .unwrap();
        let config = ServerConfig::load(&path).unwrap();
        assert!(config.cep_authority.worlds[0].prior_identities.is_empty());
    }

    #[test]
    fn an_absolute_prior_identity_path_is_refused() {
        let error = load_with_priors(&["/etc/demo.json"]).unwrap_err();
        assert!(error.contains("prior_identities"), "{error}");
        assert!(error.contains("relative"), "{error}");
    }

    #[test]
    fn a_traversing_prior_identity_path_is_refused() {
        let error = load_with_priors(&["../outside/demo.json"]).unwrap_err();
        assert!(error.contains("prior_identities"), "{error}");
    }

    #[test]
    fn too_many_prior_identities_are_refused() {
        let many: Vec<String> = (0..=MAX_PRIOR_IDENTITIES_PER_WORLD)
            .map(|i| format!("identities/{i}.json"))
            .collect();
        let refs: Vec<&str> = many.iter().map(String::as_str).collect();
        let error = load_with_priors(&refs).unwrap_err();
        assert!(error.contains("at most 16"), "{error}");
    }

    #[test]
    fn the_maximum_number_of_prior_identities_is_accepted() {
        let many: Vec<String> = (0..MAX_PRIOR_IDENTITIES_PER_WORLD)
            .map(|i| format!("identities/{i}.json"))
            .collect();
        let refs: Vec<&str> = many.iter().map(String::as_str).collect();
        assert!(load_with_priors(&refs).is_ok());
    }
}

#[cfg(test)]
mod pipe_sid_reload_tests {
    use super::*;
    use crate::identity::{IdentityBinding, IdentityBindings};

    fn bound(sid: &str) -> IdentityBinding {
        IdentityBinding {
            uid: None,
            sid: Some(sid.to_string()),
            actor_id: format!("actor-{sid}"),
            roles: Vec::new(),
        }
    }

    fn with_sids(sids: &[&str]) -> ServerConfig {
        ServerConfig {
            identity: IdentityBindings {
                bindings: sids.iter().map(|sid| bound(sid)).collect(),
            },
            ..ServerConfig::default()
        }
    }

    #[test]
    fn adding_a_distinct_sid_changes_pipe_admission() {
        let active = with_sids(&["S-1-5-21-1-1-1-1001"]);
        let next = with_sids(&["S-1-5-21-1-1-1-1001", "S-1-5-21-1-1-1-1002"]);
        assert!(reload_changes_pipe_admission(&active, &next));
    }

    #[test]
    fn removing_a_sid_changes_pipe_admission() {
        let active = with_sids(&["S-1-5-21-1-1-1-1001", "S-1-5-21-1-1-1-1002"]);
        let next = with_sids(&["S-1-5-21-1-1-1-1001"]);
        assert!(reload_changes_pipe_admission(&active, &next));
    }

    #[test]
    fn the_same_sid_set_in_another_order_does_not_change_admission() {
        let active = with_sids(&["S-1-5-21-1-1-1-1001", "S-1-5-21-1-1-1-1002"]);
        let next = with_sids(&[
            "S-1-5-21-1-1-1-1002",
            "S-1-5-21-1-1-1-1001",
            "S-1-5-21-1-1-1-1001",
        ]);
        assert!(!reload_changes_pipe_admission(&active, &next));
        assert_eq!(pipe_admitted_sids(&next).len(), 2);
    }

    #[test]
    fn a_change_that_touches_no_sid_does_not_change_admission() {
        let active = with_sids(&["S-1-5-21-1-1-1-1001"]);
        let next = ServerConfig {
            max_concurrent_runs: 9,
            ..with_sids(&["S-1-5-21-1-1-1-1001"])
        };
        assert!(!reload_changes_pipe_admission(&active, &next));
    }

    #[test]
    fn a_binding_without_a_sid_is_not_admitted_by_the_pipe() {
        let mut next = with_sids(&["S-1-5-21-1-1-1-1001"]);
        next.identity.bindings.push(IdentityBinding {
            uid: Some(1000),
            sid: None,
            actor_id: "uid-only".to_string(),
            roles: Vec::new(),
        });
        assert_eq!(
            pipe_admitted_sids(&next),
            vec!["S-1-5-21-1-1-1-1001".to_string()]
        );
    }
}
