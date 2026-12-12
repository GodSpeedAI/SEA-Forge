//! Read-only parsing of the Cell's configuration files.
//!
//! Doctor parses a *subset* of `server.yaml` without `deny_unknown_fields`, so
//! the full server document loads even though doctor only needs the security
//! profile, socket naming, peer bindings and provider credential references.
//! Parse failures are reported with a location only — never by echoing the
//! document, which could reproduce an operator's secret.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};

/// The subset of `<root>/server.yaml` doctor needs. Unknown keys are ignored on
/// purpose: the authoritative server type is stricter, and doctor must keep
/// reporting when that stricter parse would refuse the file.
#[derive(Debug, Default, Deserialize)]
pub struct ServerFile {
    #[serde(default)]
    pub authority_profile: Option<String>,
    #[serde(default)]
    pub socket_path: Option<PathBuf>,
    #[serde(default)]
    pub socket_gid: Option<u32>,
    #[serde(default)]
    pub gateway: Option<GatewayFile>,
    #[serde(default)]
    pub identity: Option<IdentityFile>,
    #[serde(default)]
    pub agent: Option<AgentFile>,
}

#[derive(Debug, Default, Deserialize)]
pub struct GatewayFile {
    #[serde(default)]
    pub uid: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
pub struct IdentityFile {
    #[serde(default)]
    pub bindings: Vec<BindingFile>,
}

#[derive(Debug, Default, Deserialize)]
pub struct BindingFile {
    #[serde(default)]
    pub uid: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AgentFile {
    #[serde(default)]
    pub endpoints: Vec<EndpointFile>,
}

#[derive(Debug, Default, Deserialize)]
pub struct EndpointFile {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub credential_ref: Option<String>,
}

/// `<root>/horizon.yaml`: the Cell-local copy of the remote ingress binding.
#[derive(Debug, Default, Deserialize)]
pub struct HorizonFile {
    #[serde(default)]
    pub public_origin: Option<String>,
    #[serde(default)]
    pub rp_id: Option<String>,
}

/// `<root>/horizon-bootstrap.json`: the #141 (S7/R5) bootstrap file seam
/// written by `godspeed pair --bootstrap` and consumed by Horizon.
///
/// File contract (the Horizon redeem consumer must match this verbatim):
///
/// - Path: `<cell-root>/horizon-bootstrap.json` by default; both sides may be
///   pointed at the same file via `HORIZON_BOOTSTRAP_FILE` (or `--file` on the
///   godspeed side). Written `0600`, atomically (same-directory tmp file,
///   then link/rename). Horizon deletes the file on successful redeem
///   (single-use).
/// - `verifier_sha256`: string, lowercase hex SHA-256 of the 32 raw token
///   bytes. The token presented in the redeem URL fragment (`#t=...`) is the
///   lowercase hex encoding of those bytes, so the redeemer hex-decodes the
///   presented token, hashes the bytes, and compares lowercase hex.
/// - `expires_at`: string, RFC3339 UTC timestamp, mint time + 300 seconds.
///   The token is valid only while `now < expires_at`; at or after that
///   instant it is expired and must be refused.
/// - `operator`: string, the non-empty operator id the redeem enrols.
/// - `tenant`: string, the non-empty tenant id the redeem enrols under.
///
/// The raw token is never stored in this file; it exists only in the redeem
/// URL printed by `godspeed pair --bootstrap` (the SSH credential handoff).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HorizonBootstrapFile {
    pub verifier_sha256: String,
    pub expires_at: String,
    pub operator: String,
    pub tenant: String,
}

impl HorizonBootstrapFile {
    /// Default bootstrap file name under the Cell root.
    pub const FILE_NAME: &'static str = "horizon-bootstrap.json";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigErrorKind {
    Read,
    Parse,
}

/// A config failure with no document content attached.
#[derive(Debug, Clone)]
pub struct ConfigError {
    pub path: PathBuf,
    pub kind: ConfigErrorKind,
    pub line: Option<u64>,
    pub column: Option<u64>,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            ConfigErrorKind::Read => {
                write!(f, "{} is not readable", self.path.display())
            }
            ConfigErrorKind::Parse => match (self.line, self.column) {
                (Some(line), Some(column)) => write!(
                    f,
                    "{} is not valid YAML or does not match the Cell schema at line {line}, column {column}",
                    self.path.display()
                ),
                _ => write!(
                    f,
                    "{} is not valid YAML or does not match the Cell schema",
                    self.path.display()
                ),
            },
        }
    }
}

pub struct Loaded<T> {
    pub value: T,
    pub present: bool,
    pub error: Option<ConfigError>,
}

pub fn load_server(path: &Path) -> Loaded<ServerFile> {
    load(path)
}

pub fn load_horizon(path: &Path) -> Loaded<HorizonFile> {
    load(path)
}

fn load<T: Default + for<'de> Deserialize<'de>>(path: &Path) -> Loaded<T> {
    if !path.exists() {
        return Loaded {
            value: T::default(),
            present: false,
            error: None,
        };
    }
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => {
            return Loaded {
                value: T::default(),
                present: true,
                error: Some(ConfigError {
                    path: path.to_path_buf(),
                    kind: ConfigErrorKind::Read,
                    line: None,
                    column: None,
                }),
            };
        }
    };
    match serde_saphyr::from_str::<T>(&text) {
        Ok(value) => Loaded {
            value,
            present: true,
            error: None,
        },
        Err(error) => {
            let location = error.location();
            Loaded {
                value: T::default(),
                present: true,
                error: Some(ConfigError {
                    path: path.to_path_buf(),
                    kind: ConfigErrorKind::Parse,
                    line: location.map(|at| at.line()),
                    column: location.map(|at| at.column()),
                }),
            }
        }
    }
}
