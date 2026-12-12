//! `godspeed pair --bootstrap` (#141 S7, coordinator ruling R5): mint a
//! single-use, 5-minute headless bootstrap credential for a host with no
//! desk passkey.
//!
//! Flow: resolve the Horizon ingress binding exactly as doctor's
//! `tailscale-origin` check does (env `GODSPEED_PUBLIC_ORIGIN` /
//! `GODSPEED_RP_ID` over `<root>/horizon.yaml`, validated by the shared
//! `doctor` helpers — fail closed on a non-HTTPS origin or an rpId that is
//! not the origin host), mint a 32-byte token from the OS RNG, write only its
//! SHA-256 verifier to the bootstrap file (`0600`, atomic same-directory tmp
//! then link/rename), and print the redeem URL
//! `{origin}/m/pair-bootstrap#t=<hex token>` to stdout.
//! That printed URL is the credential handoff (SSH, operator present): the
//! raw token appears nowhere else — not in the file, not in stderr/logs.
//!
//! Bootstrap file contract (see `config::HorizonBootstrapFile`): default
//! path `<root>/horizon-bootstrap.json`, overridable by `--file` here and by
//! `HORIZON_BOOTSTRAP_FILE` on both sides; JSON fields `verifier_sha256`
//! (lowercase hex SHA-256 of the 32 raw token bytes), `expires_at` (RFC3339
//! UTC string, now + 300s; valid only while `now < expires_at`), `operator`,
//! `tenant`. Horizon reads the file, verifies a presented token against the
//! verifier, and deletes the file on redeem. An unconsumed, unexpired file
//! is never overwritten; an expired file may be replaced; a malformed file
//! is refused and left untouched for manual inspection.

use crate::config::HorizonBootstrapFile;
use crate::doctor::{
    absolutize, non_empty_env, raw_ingress_binding, resolve_root, validate_ingress_binding,
};
use sha2::{Digest, Sha256};
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// Bootstrap token lifetime: 5 minutes (#141 AC3).
pub const BOOTSTRAP_TTL_SECONDS: i64 = 300;
/// Raw bootstrap token length in bytes (256 bits from the OS RNG).
pub const BOOTSTRAP_TOKEN_BYTES: usize = 32;
/// Upper bound on an existing bootstrap file pair will parse when deciding
/// whether it may be replaced; anything larger is refused as malformed.
const MAX_EXISTING_BOOTSTRAP_BYTES: u64 = 64 * 1024;

pub struct PairOptions {
    /// `None` means `SEA_FORGE_ROOT`, then `./.sea-forge` (doctor's rule).
    pub root: Option<PathBuf>,
    /// Operator id recorded in the bootstrap file; falls back to env
    /// `GODSPEED_BOOTSTRAP_OPERATOR`.
    pub operator: Option<String>,
    /// Tenant id recorded in the bootstrap file; falls back to env
    /// `GODSPEED_BOOTSTRAP_TENANT`.
    pub tenant: Option<String>,
    /// Explicit bootstrap file path; falls back to env
    /// `HORIZON_BOOTSTRAP_FILE`, then `<root>/horizon-bootstrap.json`.
    pub file: Option<PathBuf>,
}

pub struct PairOutcome {
    /// The redeem URL to print on stdout. This string carries the raw token
    /// in its fragment; treat it as a credential.
    pub redeem_url: String,
    /// The bootstrap file that was written (contains no raw token).
    pub bootstrap_file: PathBuf,
    /// RFC3339 UTC expiry recorded in the bootstrap file.
    pub expires_at: String,
}

/// Why `pair --bootstrap` refused. No variant ever carries the raw token.
#[derive(Debug)]
pub enum PairError {
    /// The ingress binding is missing or invalid (message is doctor's).
    Ingress(String),
    /// Neither the flag nor the env var named the identity field.
    MissingIdentity {
        field: &'static str,
        env_name: &'static str,
    },
    /// The identity field was present but empty or whitespace-bearing.
    InvalidIdentity {
        field: &'static str,
    },
    /// An unconsumed, unexpired bootstrap file already exists.
    BootstrapFileActive {
        path: PathBuf,
        expires_at: String,
    },
    /// An existing bootstrap file could not be interpreted (bad JSON, bad
    /// expiry, oversized, not a regular file); left untouched.
    BootstrapFileMalformed {
        path: PathBuf,
        reason: &'static str,
    },
    /// The bootstrap file appeared between the existence check and commit.
    BootstrapFileRace {
        path: PathBuf,
    },
    /// The OS RNG failed before any token existed.
    Entropy(String),
    Io {
        path: PathBuf,
        error: io::Error,
    },
    Internal(String),
}

impl fmt::Display for PairError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ingress(message) => write!(f, "{message}"),
            Self::MissingIdentity { field, env_name } => write!(
                f,
                "no {field} configured: pass --{field} or set {env_name}"
            ),
            Self::InvalidIdentity { field } => write!(
                f,
                "{field} must be a non-empty value without whitespace"
            ),
            Self::BootstrapFileActive { path, expires_at } => write!(
                f,
                "refusing to overwrite unconsumed bootstrap file {} (expires {expires_at}); \
                 redeem it, wait for it to expire, or remove it manually",
                path.display()
            ),
            Self::BootstrapFileMalformed { path, reason } => write!(
                f,
                "refusing to replace {}: {reason}; inspect it and remove it manually if it is stale",
                path.display()
            ),
            Self::BootstrapFileRace { path } => write!(
                f,
                "bootstrap file {} was created concurrently; refusing to overwrite it",
                path.display()
            ),
            Self::Entropy(error) => write!(f, "OS RNG failed: {error}"),
            Self::Io { path, error } => write!(f, "{}: {error}", path.display()),
            Self::Internal(message) => write!(f, "{message}"),
        }
    }
}

pub fn run_pair_bootstrap(options: PairOptions) -> Result<PairOutcome, PairError> {
    let root = resolve_root(options.root);
    let origin = resolve_validated_origin(&root)?;
    let operator = required_identity(options.operator, "GODSPEED_BOOTSTRAP_OPERATOR", "operator")?;
    let tenant = required_identity(options.tenant, "GODSPEED_BOOTSTRAP_TENANT", "tenant")?;
    let path = resolve_bootstrap_path(&root, options.file);

    let now = OffsetDateTime::now_utc();
    let expires_at = now
        .checked_add(time::Duration::seconds(BOOTSTRAP_TTL_SECONDS))
        .ok_or_else(|| PairError::Internal("bootstrap expiry overflowed".to_owned()))?;
    // Serialize expiry-check + commit per file: a second process waits, then re-reads
    // under the lock and sees the first mint's live record instead of replacing it.
    let _lock = BootstrapLock::acquire(&path)?;
    let replace_expired = check_existing_bootstrap(&path, now)?;

    let mut token = [0_u8; BOOTSTRAP_TOKEN_BYTES];
    getrandom::fill(&mut token).map_err(|error| PairError::Entropy(error.to_string()))?;
    let verifier_sha256 = hex::encode(Sha256::digest(token.as_slice()));
    let expires_at_text = expires_at
        .format(&Rfc3339)
        .map_err(|error| PairError::Internal(format!("cannot format bootstrap expiry: {error}")))?;
    let record = HorizonBootstrapFile {
        verifier_sha256,
        expires_at: expires_at_text.clone(),
        operator,
        tenant,
    };
    let json = serde_json::to_string_pretty(&record)
        .map_err(|error| PairError::Internal(format!("cannot encode bootstrap file: {error}")))?;
    // Enforce the same 64 KiB ceiling on generated records (+ trailing newline) that
    // later calls apply to existing files: an oversized record would be rejected by
    // every later call (even after expiry) and strand the workflow. Reject pre-write.
    if json.len() as u64 + 1 > MAX_EXISTING_BOOTSTRAP_BYTES {
        return Err(PairError::Internal(format!(
            "generated bootstrap record exceeds {} bytes",
            MAX_EXISTING_BOOTSTRAP_BYTES
        )));
    }

    write_bootstrap_file(&path, &json, replace_expired)?;

    let redeem_url = format!(
        "{}/m/pair-bootstrap#t={}",
        origin.trim_end_matches('/'),
        hex::encode(token)
    );
    token.fill(0);

    Ok(PairOutcome {
        redeem_url,
        bootstrap_file: path,
        expires_at: expires_at_text,
    })
}

/// Doctor's precedence and validation, fail closed: env over
/// `<root>/horizon.yaml`, HTTPS only, rpId bound to the origin host.
fn resolve_validated_origin(root: &Path) -> Result<String, PairError> {
    let raw = raw_ingress_binding(root);
    if let Some(error) = &raw.load_error {
        return Err(PairError::Ingress(format!(
            "{error}; Tailscale HTTPS origin cannot be verified"
        )));
    }
    let Some(origin) = raw.origin else {
        return Err(PairError::Ingress(
            "no Tailscale HTTPS origin configured (set GODSPEED_PUBLIC_ORIGIN or \
             public_origin in horizon.yaml)"
                .to_owned(),
        ));
    };
    let Some(rp_id) = raw.rp_id else {
        return Err(PairError::Ingress(format!(
            "Tailscale HTTPS origin {origin} has no bound rpId (set GODSPEED_RP_ID or \
             rp_id in horizon.yaml)"
        )));
    };
    // Return the same trimmed value validation accepted (the raw value may carry
    // surrounding whitespace that must never reach the printed redeem URL).
    let trimmed = origin.trim().to_owned();
    validate_ingress_binding(&trimmed, &rp_id)
        .map(|_| trimmed)
        .map_err(|error| PairError::Ingress(error.to_string()))
}

fn required_identity(
    flag: Option<String>,
    env_name: &'static str,
    field: &'static str,
) -> Result<String, PairError> {
    let value = flag.or_else(|| non_empty_env(env_name));
    let Some(value) = value else {
        return Err(PairError::MissingIdentity { field, env_name });
    };
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(PairError::InvalidIdentity { field });
    }
    Ok(trimmed.to_owned())
}

fn resolve_bootstrap_path(root: &Path, explicit: Option<PathBuf>) -> PathBuf {
    if let Some(path) = explicit {
        return absolutize(path);
    }
    if let Some(path) = non_empty_env("HORIZON_BOOTSTRAP_FILE") {
        return absolutize(PathBuf::from(path.trim()));
    }
    root.join(HorizonBootstrapFile::FILE_NAME)
}

/// Decide whether committing over `path` is allowed. Returns `true` only when
/// an existing file is present and expired; `false` when no file exists.
/// An unexpired file is refused by name and expiry; a file whose expiry
/// cannot be established is refused as malformed (never clobbered blind).
fn check_existing_bootstrap(path: &Path, now: OffsetDateTime) -> Result<bool, PairError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(PairError::Io {
                path: path.to_path_buf(),
                error,
            });
        }
    };
    let malformed = |reason: &'static str| PairError::BootstrapFileMalformed {
        path: path.to_path_buf(),
        reason,
    };
    if !metadata.is_file() {
        return Err(malformed("not a regular file"));
    }
    if metadata.len() > MAX_EXISTING_BOOTSTRAP_BYTES {
        return Err(malformed("exceeds 64 KiB"));
    }
    let text = fs::read_to_string(path).map_err(|error| PairError::Io {
        path: path.to_path_buf(),
        error,
    })?;
    let record: HorizonBootstrapFile = serde_json::from_str(&text)
        .map_err(|_| malformed("not valid JSON for the bootstrap file schema"))?;
    // Field contract (config.rs): verifier is lowercase hex SHA-256; identities are the
    // trimmed non-empty values required_identity accepts. A record failing these is
    // malformed — left untouched for inspection, never silently replaced.
    let verifier_ok = record.verifier_sha256.len() == 64
        && record
            .verifier_sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let identity_ok = |value: &str| {
        !value.trim().is_empty() && !value.chars().any(|c| c.is_whitespace() || c.is_control())
    };
    if !verifier_ok || !identity_ok(&record.operator) || !identity_ok(&record.tenant) {
        return Err(malformed(
            "record fields do not match the bootstrap file schema",
        ));
    }
    let expires_at = OffsetDateTime::parse(&record.expires_at, &Rfc3339)
        .map_err(|_| malformed("expires_at is not an RFC3339 timestamp"))?;
    if expires_at > now {
        return Err(PairError::BootstrapFileActive {
            path: path.to_path_buf(),
            expires_at: record.expires_at,
        });
    }
    Ok(true)
}

/// Write `json` to a same-directory tmp file (0600 on Unix), sync it, then
/// commit: hard-link for a fresh path (fails if a racing writer appeared),
/// rename over an expired predecessor.
fn write_bootstrap_file(path: &Path, json: &str, replace_expired: bool) -> Result<(), PairError> {
    let parent = path.parent().ok_or_else(|| {
        PairError::Internal(format!(
            "bootstrap file path {} has no parent directory",
            path.display()
        ))
    })?;
    fs::create_dir_all(parent).map_err(|error| PairError::Io {
        path: parent.to_path_buf(),
        error,
    })?;

    let tmp = tmp_path(path);
    let mut file = create_tmp(&tmp)?;
    if let Err(error) = file
        .write_all(json.as_bytes())
        .and_then(|()| file.write_all(b"\n"))
        .and_then(|()| file.sync_all())
    {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(PairError::Io {
            path: tmp.clone(),
            error,
        });
    }
    drop(file);
    set_owner_only(&tmp)?;

    commit_tmp(&tmp, path, replace_expired)
}

fn tmp_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| HorizonBootstrapFile::FILE_NAME.to_owned());
    path.with_file_name(format!("{file_name}.tmp-{}", std::process::id()))
}

fn open_create_new(tmp: &Path) -> io::Result<fs::File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    // Create owner-only from the first byte (default mode is 0666 & ~umask):
    // the tmp holds verifier + identity values during the write window.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(tmp)
}

fn create_tmp(tmp: &Path) -> Result<fs::File, PairError> {
    let io_error = |error: io::Error| PairError::Io {
        path: tmp.to_path_buf(),
        error,
    };
    match open_create_new(tmp) {
        Ok(file) => Ok(file),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            // A same-pid tmp can only be stale (crashed prior run). The tmp
            // holds no credential (the token is never written to disk), so
            // removing it is safe; retry exactly once.
            fs::remove_file(tmp).map_err(io_error)?;
            open_create_new(tmp).map_err(io_error)
        }
        Err(error) => Err(io_error(error)),
    }
}

/// Per-file lock serializing the expiry check and the commit (#142 review): without it,
/// two processes can both observe an expired record and the second rename would replace
/// the first's live record, stranding its printed token. Directory-create is the atomic
/// primitive (no new dependency); a lock dir older than 30s is stolen as crashed-holder
/// residue. The guard removes the directory on drop.
struct BootstrapLock {
    dir: PathBuf,
}

impl BootstrapLock {
    fn acquire(path: &Path) -> Result<BootstrapLock, PairError> {
        let io_error = |error: io::Error| PairError::Io {
            path: path.to_path_buf(),
            error,
        };
        let parent = path.parent().ok_or_else(|| {
            PairError::Internal(format!(
                "bootstrap file path {} has no parent directory",
                path.display()
            ))
        })?;
        fs::create_dir_all(parent).map_err(|error| PairError::Io {
            path: parent.to_path_buf(),
            error,
        })?;
        let file_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| HorizonBootstrapFile::FILE_NAME.to_owned());
        let dir = path.with_file_name(format!("{file_name}.lock"));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            match fs::create_dir(&dir) {
                Ok(()) => return Ok(BootstrapLock { dir }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    // Steal a stale lock (holder crashed mid-mint), else wait bounded.
                    // Removal is NON-recursive and errors propagate: lock dirs this code
                    // creates are empty, so a non-empty/non-directory entry is foreign
                    // data we must never delete — fail closed instead.
                    let stale = fs::metadata(&dir).ok().is_some_and(|m| {
                        m.is_dir()
                            && m.modified().ok().is_some_and(|modified| {
                                modified
                                    .elapsed()
                                    .is_ok_and(|age| age > std::time::Duration::from_secs(30))
                            })
                    });
                    if stale {
                        fs::remove_dir(&dir).map_err(|error| PairError::Io {
                            path: dir.clone(),
                            error,
                        })?;
                        continue;
                    }
                    if std::time::Instant::now() >= deadline {
                        return Err(PairError::BootstrapFileRace {
                            path: path.to_path_buf(),
                        });
                    }
                    std::thread::sleep(std::time::Duration::from_millis(25));
                }
                Err(error) => return Err(io_error(error)),
            }
        }
    }
}

impl Drop for BootstrapLock {
    fn drop(&mut self) {
        // Non-recursive: our lock dirs are empty; never delete foreign contents.
        let _ = fs::remove_dir(&self.dir);
    }
}

#[cfg(unix)]
fn set_owner_only(path: &Path) -> Result<(), PairError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|error| PairError::Io {
        path: path.to_path_buf(),
        error,
    })
}

#[cfg(not(unix))]
fn set_owner_only(_path: &Path) -> Result<(), PairError> {
    Ok(())
}

fn commit_tmp(tmp: &Path, path: &Path, replace_expired: bool) -> Result<(), PairError> {
    let io_error = |error: io::Error| PairError::Io {
        path: path.to_path_buf(),
        error,
    };
    let remove_tmp = |result: Result<(), PairError>| {
        let _ = fs::remove_file(tmp);
        result
    };

    if replace_expired {
        // Atomic replace on Unix. Where rename refuses an existing target
        // (non-Unix), the predecessor is already proven expired above, so
        // removing it before the rename cannot destroy a live credential.
        return remove_tmp(match fs::rename(tmp, path) {
            Ok(()) => Ok(()),
            Err(_) => fs::remove_file(path)
                .and_then(|()| fs::rename(tmp, path))
                .map_err(io_error),
        });
    }

    match fs::hard_link(tmp, path) {
        Ok(()) => remove_tmp(Ok(())),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            remove_tmp(Err(PairError::BootstrapFileRace {
                path: path.to_path_buf(),
            }))
        }
        Err(error) => remove_tmp(Err(io_error(error))),
    }
}
