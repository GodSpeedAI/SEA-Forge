//! `godspeed doctor`: inspect a Cell without needing it to be running.
//!
//! Every check is best-effort and independent. A missing socket does not stop
//! the store, SDK, ingress or provider checks; a broken `server.yaml` falls back
//! to Cell defaults and is itself reported. The overall status is the worst
//! check, so the exit status distinguishes healthy (`0`), degraded (`1`) and
//! broken (`2`).

use crate::config::{self, ConfigError, Loaded, ServerFile};
use crate::platform::{self, SocketState};
use crate::report::{Check, Report, Status};
use crate::safe_mode::{
    counter_path_in, inspect_counter, inspect_journal, journal_path_in, workbench_home_dir,
    CounterInspection,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const SQLITE_MAGIC: &[u8] = b"SQLite format 3\0";
const MAX_MANIFEST_DEPTH: usize = 4;
const MAX_MANIFESTS: usize = 200;

pub struct DoctorOptions {
    /// `None` means `SEA_FORGE_ROOT`, then `./.sea-forge`.
    pub root: Option<PathBuf>,
}

pub fn run_doctor(options: DoctorOptions) -> Report {
    let root = resolve_root(options.root);
    let server = config::load_server(&root.join("server.yaml"));
    let socket = resolve_socket_path(&root, &server.value);
    let socket_state = platform::inspect_socket(&socket);

    let checks = vec![
        cell_config_check(&server),
        authority_profile_check(&server),
        socket_check(&socket, &socket_state, &server.value),
        peers_check(&socket_state, &server.value),
        durable_store_check(&root),
        cognate_sdk_check(&root),
        tailscale_check(&root),
        provider_keys_check(&server),
        outer_safe_mode_check(&root),
    ];
    Report::new(root.display().to_string(), checks)
}

pub(crate) fn resolve_root(explicit: Option<PathBuf>) -> PathBuf {
    let root = explicit
        .or_else(|| std::env::var_os("SEA_FORGE_ROOT").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(".sea-forge"));
    absolutize(root)
}

pub(crate) fn absolutize(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(&path))
            .unwrap_or(path)
    }
}

fn resolve_socket_path(root: &Path, config: &ServerFile) -> PathBuf {
    if let Some(value) = std::env::var_os("SEA_FORGE_SOCKET") {
        return absolutize(PathBuf::from(value));
    }
    match &config.socket_path {
        Some(path) if path.is_absolute() => path.clone(),
        Some(path) => absolutize(root.join(path)),
        None => root.join("server.sock"),
    }
}

fn cell_config_check(server: &Loaded<ServerFile>) -> Check {
    let path = server
        .error
        .as_ref()
        .map(|error| error.path.display().to_string())
        .unwrap_or_else(|| "server.yaml".to_owned());
    match &server.error {
        None => Check::new(
            "cell-config",
            Status::Ok,
            if server.present {
                "server.yaml read"
            } else {
                "server.yaml absent; Cell defaults apply"
            },
            json!({"path": path, "present": server.present}),
        ),
        Some(error) => Check::new(
            "cell-config",
            Status::Broken,
            format!("{error}; the remaining checks use Cell defaults"),
            json!({
                "path": path,
                "present": true,
                "line": error.line,
                "column": error.column,
            }),
        ),
    }
}

fn authority_profile_check(server: &Loaded<ServerFile>) -> Check {
    let (profile, mut status) = match server.value.authority_profile.as_deref() {
        None => ("hardened", Status::Ok),
        Some("hardened") => ("hardened", Status::Ok),
        Some("rootless_dev") => ("rootless_dev", Status::Ok),
        Some(_) => ("unknown", Status::Broken),
    };
    let mut summary = match server.value.authority_profile.as_deref() {
        None => "hardened (Cell default; authority_profile absent)".to_owned(),
        Some("hardened") => "hardened".to_owned(),
        Some("rootless_dev") => "rootless_dev (explicit opt-in)".to_owned(),
        Some(_) => "authority_profile is not hardened or rootless_dev".to_owned(),
    };
    if profile == "rootless_dev" && server.value.socket_gid.is_some() {
        status = Status::Broken;
        summary.push_str("; rootless_dev cannot be combined with socket_gid");
    }
    Check::new(
        "authority-profile",
        status,
        summary,
        json!({
            "profile": profile,
            "source": if server.value.authority_profile.is_some() { "server.yaml" } else { "default" },
            "socket_gid": server.value.socket_gid,
        }),
    )
}

fn socket_check(path: &Path, state: &SocketState, config: &ServerFile) -> Check {
    match state {
        SocketState::Missing => Check::new(
            "authority-socket",
            Status::Broken,
            format!("authority socket is missing at {}", path.display()),
            json!({"path": path.display().to_string(), "present": false}),
        ),
        SocketState::Unsupported => Check::new(
            "authority-socket",
            Status::Degraded,
            format!(
                "authority socket at {} cannot be inspected on this platform",
                path.display()
            ),
            json!({"path": path.display().to_string(), "supported": false}),
        ),
        SocketState::Unreadable(error) => Check::new(
            "authority-socket",
            Status::Broken,
            format!(
                "cannot stat authority socket at {}: {error}",
                path.display()
            ),
            json!({"path": path.display().to_string(), "error": error}),
        ),
        SocketState::Present(facts) => {
            let expected = if config.socket_gid.is_some() {
                0o660
            } else {
                0o600
            };
            let group = facts
                .group
                .name
                .clone()
                .unwrap_or_else(|| format!("gid {}", facts.gid));
            let details = json!({
                "path": path.display().to_string(),
                "present": true,
                "is_socket": facts.is_socket,
                "mode": format!("0o{:03o}", facts.mode),
                "expected_mode": format!("0o{expected:03o}"),
                "owner_uid": facts.owner_uid,
                "gid": facts.gid,
                "group": group,
                "group_members_known": facts.group.members_known,
            });
            if !facts.is_socket {
                return Check::new(
                    "authority-socket",
                    Status::Broken,
                    format!(
                        "authority socket path exists but is not a Unix socket: {}",
                        path.display()
                    ),
                    details,
                );
            }
            if facts.mode != expected {
                let reached = if config.socket_gid.is_some() {
                    "a group-shared socket (socket_gid is configured)"
                } else {
                    "an owner-only socket"
                };
                return Check::new(
                    "authority-socket",
                    Status::Broken,
                    format!(
                        "{} is mode 0o{:03o} in group {group} (gid {}), expected 0o{expected:03o} for {reached}",
                        path.display(),
                        facts.mode,
                        facts.gid
                    ),
                    details,
                );
            }
            if let Some(configured_gid) = config.socket_gid {
                if facts.gid != configured_gid {
                    return Check::new(
                        "authority-socket",
                        Status::Broken,
                        format!(
                            "{} is owned by group gid {} but socket_gid is {configured_gid}",
                            path.display(),
                            facts.gid
                        ),
                        details,
                    );
                }
            }
            Check::new(
                "authority-socket",
                Status::Ok,
                format!(
                    "{} mode 0o{:03o}, group {group} (gid {}), owner uid {}",
                    path.display(),
                    facts.mode,
                    facts.gid,
                    facts.owner_uid
                ),
                details,
            )
        }
    }
}

fn peers_check(state: &SocketState, config: &ServerFile) -> Check {
    let SocketState::Present(facts) = state else {
        return Check::new(
            "socket-peers",
            Status::Degraded,
            "admitted peer UIDs cannot be determined while the authority socket is unavailable",
            json!({"configured_uids": configured_uids(config)}),
        );
    };
    if !facts.is_socket {
        return Check::new(
            "socket-peers",
            Status::Degraded,
            "admitted peer UIDs cannot be determined for a path that is not a Unix socket",
            json!({"configured_uids": configured_uids(config)}),
        );
    }

    let mut admitted = BTreeSet::new();
    admitted.insert(facts.owner_uid);
    let group_reachable = facts.mode & 0o060 != 0;
    if group_reachable {
        admitted.extend(facts.group.members.iter().copied());
    }

    let configured = configured_uids(config);
    let missing: Vec<u32> = configured.difference(&admitted).copied().collect();
    let (status, summary) = if configured.is_empty() {
        (
            Status::Degraded,
            "no gateway uid or identity bindings configured; the Cell refuses every protected verb"
                .to_owned(),
        )
    } else if missing.is_empty() {
        (
            Status::Ok,
            format!(
                "configured peer uid(s) admitted: {}",
                join_uids(&configured)
            ),
        )
    } else if group_reachable && !facts.group.members_known {
        (
            Status::Degraded,
            format!(
                "configured peer uid(s) {} could not be verified against group membership",
                join_uids(&missing.iter().copied().collect())
            ),
        )
    } else {
        (
            Status::Broken,
            format!(
                "configured peer uid(s) {} are not admitted by the socket's mode/group",
                join_uids(&missing.iter().copied().collect())
            ),
        )
    };

    Check::new(
        "socket-peers",
        status,
        summary,
        json!({
            "configured_uids": configured.iter().copied().collect::<Vec<_>>(),
            "admitted_uids": admitted.iter().copied().collect::<Vec<_>>(),
            "missing_uids": missing,
            "owner_uid": facts.owner_uid,
            "gid": facts.gid,
            "group": facts.group.name,
            "group_members_known": facts.group.members_known,
            "rootless_dev": config.authority_profile.as_deref() == Some("rootless_dev"),
        }),
    )
}

fn configured_uids(config: &ServerFile) -> BTreeSet<u32> {
    let mut uids = BTreeSet::new();
    if let Some(gateway) = &config.gateway {
        if let Some(uid) = gateway.uid {
            uids.insert(uid);
        }
    }
    if let Some(identity) = &config.identity {
        for binding in &identity.bindings {
            if let Some(uid) = binding.uid {
                uids.insert(uid);
            }
        }
    }
    uids
}

fn join_uids(uids: &BTreeSet<u32>) -> String {
    uids.iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn durable_store_check(root: &Path) -> Check {
    let store = root.join("workbench.sqlite");
    let ledgers = root.join("ledgers");

    if store.exists() {
        let metadata = match fs::symlink_metadata(&store) {
            Ok(metadata) => metadata,
            Err(error) => {
                return Check::new(
                    "durable-store",
                    Status::Broken,
                    format!(
                        "durable store {} cannot be inspected: {error}",
                        store.display()
                    ),
                    json!({"store_path": store.display().to_string(), "error": error.to_string()}),
                );
            }
        };
        if !metadata.is_file() {
            return Check::new(
                "durable-store",
                Status::Broken,
                format!(
                    "durable store {} exists but is not a regular file",
                    store.display()
                ),
                json!({"store_path": store.display().to_string(), "regular_file": false}),
            );
        }
        if metadata.len() == 0 {
            return Check::new(
                "durable-store",
                Status::Degraded,
                format!(
                    "durable store {} is empty (not initialized)",
                    store.display()
                ),
                json!({"store_path": store.display().to_string(), "bytes": 0}),
            );
        }
        if metadata.len() < SQLITE_MAGIC.len() as u64 {
            return Check::new(
                "durable-store",
                Status::Degraded,
                format!(
                    "durable store {} is too small to be a SQLite database",
                    store.display()
                ),
                json!({"store_path": store.display().to_string(), "bytes": metadata.len()}),
            );
        }
        let mut file = match fs::File::open(&store) {
            Ok(file) => file,
            Err(error) => {
                return Check::new(
                    "durable-store",
                    Status::Broken,
                    format!("durable store {} is not readable: {error}", store.display()),
                    json!({"store_path": store.display().to_string(), "readable": false}),
                );
            }
        };
        let mut header = [0u8; 16];
        if file.read_exact(&mut header).is_err() {
            return Check::new(
                "durable-store",
                Status::Broken,
                format!("durable store {} header could not be read", store.display()),
                json!({"store_path": store.display().to_string(), "readable": false}),
            );
        }
        if header != SQLITE_MAGIC {
            return Check::new(
                "durable-store",
                Status::Broken,
                format!("durable store {} is not a SQLite database", store.display()),
                json!({"store_path": store.display().to_string(), "sqlite": false}),
            );
        }
        return Check::new(
            "durable-store",
            Status::Ok,
            format!(
                "durable store {} is a readable SQLite database ({} bytes)",
                store.display(),
                metadata.len()
            ),
            json!({
                "store_path": store.display().to_string(),
                "bytes": metadata.len(),
                "sqlite": true,
                "readable": true,
            }),
        );
    }

    if ledgers.exists() {
        return match fs::read_dir(&ledgers) {
            Ok(_) => Check::new(
                "durable-store",
                Status::Ok,
                format!(
                    "workbench.sqlite absent; ledger directory {} is readable",
                    ledgers.display()
                ),
                json!({
                    "store_path": store.display().to_string(),
                    "store_present": false,
                    "ledgers_path": ledgers.display().to_string(),
                    "ledgers_readable": true,
                }),
            ),
            Err(error) => Check::new(
                "durable-store",
                Status::Broken,
                format!(
                    "ledger directory {} is not readable: {error}",
                    ledgers.display()
                ),
                json!({
                    "store_path": store.display().to_string(),
                    "store_present": false,
                    "ledgers_path": ledgers.display().to_string(),
                    "ledgers_readable": false,
                }),
            ),
        };
    }

    Check::new(
        "durable-store",
        Status::Degraded,
        format!(
            "durable store not initialized ({} and {}/ absent)",
            store.display(),
            ledgers.display()
        ),
        json!({
            "store_path": store.display().to_string(),
            "store_present": false,
            "ledgers_present": false,
        }),
    )
}

#[derive(Debug)]
struct SdkPackage {
    manifest: String,
    package: String,
    declared: Option<String>,
    installed: Option<String>,
    status: Status,
    problem: Option<String>,
}

fn cognate_sdk_check(root: &Path) -> Check {
    let manifests = find_package_manifests(root);
    let mut packages = Vec::new();
    let mut unreadable = Vec::new();
    for manifest in &manifests {
        match read_manifest_packages(manifest) {
            Ok(mut found) => packages.append(&mut found),
            Err(()) => unreadable.push(manifest.display().to_string()),
        }
    }

    let broken: Vec<&SdkPackage> = packages
        .iter()
        .filter(|package| package.status == Status::Broken)
        .collect();
    let (status, summary) = if !broken.is_empty() {
        (
            Status::Broken,
            format!(
                "{} Cognate SDK package(s) are not exact and installed: {}",
                broken.len(),
                broken[0]
                    .problem
                    .clone()
                    .unwrap_or_else(|| "unknown mismatch".to_owned())
            ),
        )
    } else if packages.is_empty() {
        (
            Status::Degraded,
            if unreadable.is_empty() {
                "no @cognate/* dependencies declared in the Cell".to_owned()
            } else {
                format!(
                    "no @cognate/* dependencies found; {} package.json file(s) could not be read",
                    unreadable.len()
                )
            },
        )
    } else if !unreadable.is_empty() {
        (
            Status::Degraded,
            format!(
                "{} Cognate SDK package(s) exact and installed; {} package.json file(s) could not be read",
                packages.len(),
                unreadable.len()
            ),
        )
    } else {
        (
            Status::Ok,
            format!(
                "{} Cognate SDK package(s) exact and installed",
                packages.len()
            ),
        )
    };

    let packages_json: Vec<Value> = packages
        .iter()
        .map(|package| {
            json!({
                "manifest": package.manifest,
                "package": package.package,
                "declared": package.declared,
                "installed": package.installed,
                "status": package.status,
                "problem": package.problem,
            })
        })
        .collect();

    Check::new(
        "cognate-sdks",
        status,
        summary,
        json!({
            "packages": packages_json,
            "manifests_scanned": manifests.len(),
            "unreadable_manifests": unreadable,
        }),
    )
}

fn find_package_manifests(root: &Path) -> Vec<PathBuf> {
    let mut manifests = Vec::new();
    let mut queue = vec![(root.to_path_buf(), 0usize)];
    while let Some((directory, depth)) = queue.pop() {
        if manifests.len() >= MAX_MANIFESTS {
            break;
        }
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if file_type.is_dir() {
                let name = entry.file_name();
                let skip = matches!(
                    name.to_str(),
                    Some(".git" | "node_modules" | "target" | ".cache" | ".sea-forge")
                );
                if !skip && depth < MAX_MANIFEST_DEPTH {
                    queue.push((path, depth + 1));
                }
            } else if file_type.is_file() && entry.file_name() == "package.json" {
                manifests.push(path);
            }
        }
    }
    manifests.sort();
    manifests
}

fn read_manifest_packages(path: &Path) -> Result<Vec<SdkPackage>, ()> {
    let text = fs::read_to_string(path).map_err(|_| ())?;
    let value: Value = serde_json::from_str(&text).map_err(|_| ())?;
    let directory = path.parent().ok_or(())?;
    let mut packages = Vec::new();
    for section in ["dependencies", "devDependencies", "optionalDependencies"] {
        let Some(map) = value.get(section).and_then(Value::as_object) else {
            continue;
        };
        for (name, version) in map {
            if !name.starts_with("@cognate/")
                || packages
                    .iter()
                    .any(|package: &SdkPackage| package.package == *name)
            {
                continue;
            }
            let declared = version.as_str().map(str::to_owned);
            let installed = installed_version(directory, name);
            let (status, problem) = match &declared {
                None => (
                    Status::Broken,
                    Some("declaration is not a string".to_owned()),
                ),
                Some(declared) if !is_exact_version(declared) => (
                    Status::Broken,
                    Some(format!("declared {declared:?} is not an exact version pin")),
                ),
                Some(declared) => match &installed {
                    None => (
                        Status::Broken,
                        Some("not installed under node_modules".to_owned()),
                    ),
                    Some(installed) if installed.is_empty() => (
                        Status::Broken,
                        Some("installed manifest has no version".to_owned()),
                    ),
                    Some(installed) if installed != declared => (
                        Status::Broken,
                        Some(format!("declared {declared} but installed {installed}")),
                    ),
                    Some(_) => (Status::Ok, None),
                },
            };
            packages.push(SdkPackage {
                manifest: path.display().to_string(),
                package: name.clone(),
                declared,
                installed,
                status,
                problem,
            });
        }
    }
    Ok(packages)
}

fn installed_version(directory: &Path, package: &str) -> Option<String> {
    let manifest = directory
        .join("node_modules")
        .join(package)
        .join("package.json");
    let text = fs::read_to_string(manifest).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    value
        .get("version")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn is_exact_version(version: &str) -> bool {
    let core = version.split(['-', '+']).next().unwrap_or_default();
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

/// The raw ingress binding as configured, before validation: environment
/// overrides (`GODSPEED_PUBLIC_ORIGIN` / `GODSPEED_RP_ID`) win over
/// `<root>/horizon.yaml` (`public_origin` / `rp_id`), per field. Shared by
/// doctor's `tailscale-origin` check and `godspeed pair --bootstrap` so the
/// two never disagree about precedence.
pub(crate) struct RawIngressBinding {
    pub origin: Option<String>,
    pub rp_id: Option<String>,
    /// True when either value came from the environment (doctor's `source`).
    pub from_env: bool,
    pub load_error: Option<ConfigError>,
}

pub(crate) fn raw_ingress_binding(root: &Path) -> RawIngressBinding {
    let loaded = config::load_horizon(&root.join("horizon.yaml"));
    let env_origin = non_empty_env("GODSPEED_PUBLIC_ORIGIN");
    let env_rp_id = non_empty_env("GODSPEED_RP_ID");
    let from_env = env_origin.is_some() || env_rp_id.is_some();
    let origin = env_origin.or_else(|| loaded.value.public_origin.clone());
    let rp_id = env_rp_id.or_else(|| loaded.value.rp_id.clone());
    RawIngressBinding {
        origin,
        rp_id,
        from_env,
        load_error: loaded.error,
    }
}

/// Why an origin/rpId pair is not a bound ingress. Messages name only the
/// (public) origin and rpId, never secret material.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum IngressValidationError {
    InvalidOrigin {
        origin: String,
        problem: &'static str,
    },
    InvalidRpId {
        rp_id: String,
    },
    RpIdMismatch {
        rp_id: String,
        host: String,
    },
}

impl fmt::Display for IngressValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOrigin { origin, problem } => {
                write!(f, "Tailscale HTTPS origin {origin:?} is invalid: {problem}")
            }
            Self::InvalidRpId { rp_id } => {
                write!(f, "rpId {rp_id:?} is not a bare host name")
            }
            Self::RpIdMismatch { rp_id, host } => {
                write!(f, "rpId {rp_id:?} does not match the origin host {host:?}")
            }
        }
    }
}

/// Validate a present origin/rpId pair: bare `https://host[:port]` origin, a
/// bare-host rpId, and rpId equal to the origin host (case-insensitive).
/// Returns the origin host on success. This is doctor's validation, shared
/// with `godspeed pair --bootstrap` (fail closed on any error).
pub(crate) fn validate_ingress_binding(
    origin: &str,
    rp_id: &str,
) -> Result<String, IngressValidationError> {
    let host =
        parse_https_origin(origin).map_err(|problem| IngressValidationError::InvalidOrigin {
            origin: origin.to_owned(),
            problem,
        })?;
    if !valid_rp_id(rp_id) {
        return Err(IngressValidationError::InvalidRpId {
            rp_id: rp_id.to_owned(),
        });
    }
    if !rp_id.eq_ignore_ascii_case(&host) {
        return Err(IngressValidationError::RpIdMismatch {
            rp_id: rp_id.to_owned(),
            host,
        });
    }
    Ok(host)
}

fn tailscale_check(root: &Path) -> Check {
    let raw = raw_ingress_binding(root);
    if let Some(error) = &raw.load_error {
        return Check::new(
            "tailscale-origin",
            Status::Broken,
            format!("{error}; Tailscale HTTPS origin cannot be verified"),
            json!({"path": error.path.display().to_string()}),
        );
    }

    let details_base = json!({
        "source": if raw.from_env { "environment" } else { "horizon.yaml" },
        "origin": raw.origin,
        "rp_id": raw.rp_id,
    });

    let Some(origin) = &raw.origin else {
        let status = if raw.rp_id.is_some() {
            Status::Broken
        } else {
            Status::Degraded
        };
        let summary = if raw.rp_id.is_some() {
            "rpId is configured without a Tailscale HTTPS origin"
        } else {
            "no Tailscale HTTPS origin configured (local-only Cell)"
        };
        return Check::new("tailscale-origin", status, summary, details_base);
    };

    if let Err(problem) = parse_https_origin(origin) {
        return Check::new(
            "tailscale-origin",
            Status::Broken,
            format!("Tailscale HTTPS origin {origin:?} is invalid: {problem}"),
            details_base,
        );
    }

    let Some(rp_id) = &raw.rp_id else {
        return Check::new(
            "tailscale-origin",
            Status::Broken,
            format!("Tailscale HTTPS origin {origin} has no bound rpId"),
            details_base,
        );
    };

    match validate_ingress_binding(origin, rp_id) {
        Ok(_) => Check::new(
            "tailscale-origin",
            Status::Ok,
            format!("origin {origin} bound to rpId {rp_id}"),
            details_base,
        ),
        Err(error) => Check::new(
            "tailscale-origin",
            Status::Broken,
            error.to_string(),
            details_base,
        ),
    }
}

pub(crate) fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

/// Return the host from a bare `https://host[:port]` origin.
fn parse_https_origin(origin: &str) -> Result<String, &'static str> {
    let trimmed = origin.trim();
    if trimmed.chars().any(char::is_whitespace) {
        return Err("contains whitespace");
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("https://") {
        return Err("must use https");
    }
    let rest = &trimmed["https://".len()..];
    if rest.contains(['@', '?', '#']) {
        return Err("must be a bare origin with no credentials, query or fragment");
    }
    let mut parts = rest.splitn(2, '/');
    let authority = parts.next().unwrap_or_default();
    if let Some(tail) = parts.next() {
        if !tail.is_empty() {
            return Err("must not contain a path");
        }
    }
    if authority.is_empty() {
        return Err("has no host");
    }
    let host = if let Some(bracketed) = authority.strip_prefix('[') {
        bracketed.split(']').next().unwrap_or_default()
    } else {
        match authority.rsplit_once(':') {
            Some((host, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => {
                // Complete authority validation: a digits-only port above 65535 is not a
                // usable origin (URL parsers reject it) — minting must fail closed here.
                if !port.parse::<u32>().is_ok_and(|value| value <= 65_535) {
                    return Err("port out of range");
                }
                host
            }
            _ => authority,
        }
    };
    if host.is_empty() {
        return Err("has no host");
    }
    Ok(host.to_owned())
}

fn valid_rp_id(rp_id: &str) -> bool {
    !rp_id.is_empty()
        && !rp_id.contains(['/', '@', ':'])
        && !rp_id.chars().any(char::is_whitespace)
        && !rp_id.to_ascii_lowercase().contains("://")
}

fn valid_env_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    match bytes.next() {
        Some(first) if first.is_ascii_alphabetic() || first == b'_' => {}
        _ => return false,
    }
    name.len() <= 128 && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn provider_keys_check(server: &Loaded<ServerFile>) -> Check {
    if let Some(error) = &server.error {
        return Check::new(
            "provider-keys",
            Status::Broken,
            format!("provider key presence cannot be determined: {error}"),
            json!({"path": error.path.display().to_string()}),
        );
    }

    let mut credentials = Vec::new();
    let mut missing = Vec::new();
    let mut invalid = false;
    let mut distinct = BTreeSet::new();
    if let Some(agent) = &server.value.agent {
        for endpoint in &agent.endpoints {
            let Some(reference) = &endpoint.credential_ref else {
                continue;
            };
            if !valid_env_name(reference) {
                invalid = true;
                credentials.push(json!({
                    "endpoint": endpoint.id,
                    "credential_ref": Value::Null,
                    "present": false,
                    "problem": "invalid credential_ref (name withheld)",
                }));
                continue;
            }
            if !distinct.insert(reference.clone()) {
                continue;
            }
            let present = std::env::var_os(reference)
                .map(|value| !value.is_empty())
                .unwrap_or(false);
            if !present {
                missing.push(reference.clone());
            }
            // Presence only. The value is never formatted, hashed or truncated.
            credentials.push(json!({
                "endpoint": endpoint.id,
                "credential_ref": reference,
                "present": present,
            }));
        }
    }

    let status = if credentials.is_empty() {
        Status::Degraded
    } else if invalid || !missing.is_empty() {
        Status::Broken
    } else {
        Status::Ok
    };
    let summary = if credentials.is_empty() {
        "no provider credentials declared (no agent endpoint names a credential_ref)".to_owned()
    } else if invalid {
        "an agent endpoint has an invalid credential_ref (name withheld)".to_owned()
    } else if !missing.is_empty() {
        format!("missing provider key(s): {}", missing.join(", "))
    } else {
        format!(
            "{} provider credential reference(s) present: {}",
            distinct.len(),
            distinct.iter().cloned().collect::<Vec<_>>().join(", ")
        )
    };

    Check::new(
        "provider-keys",
        status,
        summary,
        json!({
            "credentials": credentials,
            "missing": missing,
            "present_count": distinct.len(),
        }),
    )
}

/// Metadata inspected for one outer safe-mode root (Cell root or
/// Workbench home). Carries counter fields and the journal line count
/// only — never a `last_failure` value, never journal entries.
struct SafeModeLocationFacts {
    source: &'static str,
    root: PathBuf,
    counter_path: PathBuf,
    journal_path: PathBuf,
    counter_status: &'static str,
    count: Option<u64>,
    last_attempt_at: Option<String>,
    last_failure_present: bool,
    counter_problem: Option<String>,
    journal_present: bool,
    journal_lines: Option<u64>,
    journal_problem: Option<String>,
}

impl SafeModeLocationFacts {
    fn inspect(source: &'static str, root: &Path) -> Self {
        let counter_path = counter_path_in(root);
        let journal_path = journal_path_in(root);
        let (counter_status, count, last_attempt_at, last_failure_present, counter_problem) =
            match inspect_counter(&counter_path) {
                CounterInspection::Missing => ("missing", None, None, false, None),
                CounterInspection::Present(record) => (
                    "ok",
                    Some(record.count),
                    Some(record.last_attempt_at),
                    !record.last_failure.is_empty(),
                    None,
                ),
                CounterInspection::Malformed { reason } => {
                    ("malformed", None, None, false, Some(reason.to_owned()))
                }
                CounterInspection::Io(error) => (
                    "malformed",
                    None,
                    None,
                    false,
                    Some(format!("cannot be read: {error}")),
                ),
            };
        let journal = inspect_journal(&journal_path);
        Self {
            source,
            root: root.to_path_buf(),
            counter_path,
            journal_path,
            counter_status,
            count,
            last_attempt_at,
            last_failure_present,
            counter_problem,
            journal_present: journal.present,
            journal_lines: journal.lines,
            journal_problem: journal.problem.map(str::to_owned),
        }
    }

    /// The first malformation at this location as `(path, reason)`,
    /// counter before journal.
    fn problem(&self) -> Option<(PathBuf, String)> {
        if let Some(reason) = &self.counter_problem {
            return Some((self.counter_path.clone(), reason.clone()));
        }
        self.journal_problem
            .as_ref()
            .map(|reason| (self.journal_path.clone(), reason.clone()))
    }

    fn has_valid_counter(&self) -> bool {
        matches!(self.counter_status, "ok")
    }

    fn details(&self) -> Value {
        json!({
            "source": self.source,
            "root": self.root.display().to_string(),
            "counter_path": self.counter_path.display().to_string(),
            "counter_present": self.counter_status != "missing",
            "counter_status": self.counter_status,
            "count": self.count,
            "last_attempt_at": self.last_attempt_at,
            "last_failure_present": self.last_failure_present,
            "counter_problem": self.counter_problem,
            "journal_path": self.journal_path.display().to_string(),
            "journal_present": self.journal_present,
            "journal_lines": self.journal_lines,
            "journal_problem": self.journal_problem,
        })
    }
}

/// `outer-safe-mode` (#147 slice 4, R5/R9): both doctors are kept, and
/// this check reads outer safe-mode metadata only — the counter's
/// `count`/`last_attempt_at` (and `last_failure` presence, never its
/// value) plus a streaming journal line count, never journal contents.
/// The Cell root is always inspected; when `COGNATE_WORKBENCH_HOME`
/// names a Workbench home, that home's counter/journal are reported too.
///
/// Statuses follow doctor's taxonomy: a present-but-malformed counter or
/// journal is `broken` (path named); no valid counter anywhere is
/// `degraded` (missing — the same treatment as an uninitialized store or
/// an absent ingress binding); a valid counter in either location with
/// nothing malformed is `ok`.
fn outer_safe_mode_check(root: &Path) -> Check {
    let workbench_home = workbench_home_dir().filter(|home| home != root);
    let mut locations = vec![SafeModeLocationFacts::inspect("cell", root)];
    if let Some(home) = &workbench_home {
        locations.push(SafeModeLocationFacts::inspect("workbench", home));
    }
    let cell = &locations[0];

    let broken = locations.iter().find_map(SafeModeLocationFacts::problem);
    let valid = locations
        .iter()
        .find(|location| location.has_valid_counter());
    let (status, summary) = if let Some((path, reason)) = &broken {
        (
            Status::Broken,
            format!(
                "outer safe-mode metadata is malformed at {}: {reason}",
                path.display()
            ),
        )
    } else if let Some(location) = valid {
        let journal_suffix = match (location.journal_present, location.journal_lines) {
            (true, Some(lines)) => format!(
                "; audit journal {} has {lines} line(s)",
                location.journal_path.display()
            ),
            (true, None) => String::new(),
            (false, _) => format!("; no audit journal at {}", location.journal_path.display()),
        };
        (
            Status::Ok,
            format!(
                "outer safe-mode counter at {} records {} attempt(s), last attempt {}{journal_suffix}",
                location.counter_path.display(),
                location.count.unwrap_or_default(),
                location.last_attempt_at.as_deref().unwrap_or_default(),
            ),
        )
    } else {
        let missing: Vec<String> = locations
            .iter()
            .map(|location| location.counter_path.display().to_string())
            .collect();
        (
            Status::Degraded,
            format!(
                "outer safe-mode counter missing at {}; no boot attempt recorded",
                missing.join(", ")
            ),
        )
    };

    Check::new(
        "outer-safe-mode",
        status,
        summary,
        json!({
            "counter_path": cell.counter_path.display().to_string(),
            "counter_present": cell.counter_status != "missing",
            "counter_status": cell.counter_status,
            "count": cell.count,
            "last_attempt_at": cell.last_attempt_at,
            "last_failure_present": cell.last_failure_present,
            "counter_problem": cell.counter_problem,
            "journal_path": cell.journal_path.display().to_string(),
            "journal_present": cell.journal_present,
            "journal_lines": cell.journal_lines,
            "journal_problem": cell.journal_problem,
            "workbench_home": workbench_home.map(|home| home.display().to_string()),
            "locations": locations.iter().map(SafeModeLocationFacts::details).collect::<Vec<_>>(),
        }),
    )
}
