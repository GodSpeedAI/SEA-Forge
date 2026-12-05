//! Binding of a frozen contract into an allow decision (design section 4, "At allow" / "At settlement").
//!
//! The decider, not the runner, checks the contract: the id is resolved under the contracts root only,
//! every file must be owned by the contracts account, the manifest digest is recomputed and compared
//! with the one the request claims. Unix only; elsewhere every contract is unbound.

use sea_forge_core::contract::{
    contracts_root, load_contract, lookup_uid, verify_frozen, Contract, Scope, CONTRACT_ACCOUNT,
};
use serde_json::Value;
use std::path::Path;

/// Name of the test-only override of the contracts account's uid. It is read only in builds with the
/// `contract-test-overrides` feature, as is `SEA_FORGE_CONTRACTS_ROOT`. A release build ignores both: the
/// deciding process runs where the improving agent can set its environment, so a runtime override would let
/// it bind a contract it wrote itself.
pub const CONTRACTS_UID_ENV: &str = "SEA_FORGE_CONTRACTS_UID_OVERRIDE";

/// Reason code of a deny when the named contract cannot be bound.
pub const CONTRACT_UNBOUND: &str = "contract_unbound";
/// Refusal prefix when a bound contract changed after the allow.
pub const CONTRACT_DIGEST_MISMATCH: &str = "contract_digest_mismatch";

#[derive(Debug, PartialEq, Eq)]
pub enum ContractBindError {
    /// `contract_ref` is not `{id, scope?, sha256}` or names a path outside the contracts root.
    Malformed(String),
    /// Not a Unix host: ownership cannot be proved.
    Unsupported,
    /// The contracts account does not exist on this host.
    NoAccount,
    /// Directory missing, files not owned by the contracts account, or manifest differs from the files.
    Unverified(String),
    /// The recomputed digest is not the claimed one.
    DigestMismatch { claimed: String, actual: String },
}

impl std::fmt::Display for ContractBindError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Malformed(m) => write!(f, "malformed contract_ref: {m}"),
            Self::Unsupported => {
                write!(f, "contract ownership cannot be verified on this platform")
            }
            Self::NoAccount => write!(f, "contracts account {CONTRACT_ACCOUNT} does not exist"),
            Self::Unverified(m) => write!(f, "{m}"),
            Self::DigestMismatch { claimed, actual } => {
                write!(
                    f,
                    "claimed digest {claimed} but the contract hashes to {actual}"
                )
            }
        }
    }
}

/// A claimed contract: id and scope select the directory, `sha256` is the digest the requester expects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractClaim {
    pub id: String,
    pub scope: Scope,
    pub sha256: String,
}

impl ContractClaim {
    pub fn parse(value: &Value) -> Result<Self, ContractBindError> {
        let malformed = |m: &str| ContractBindError::Malformed(m.into());
        let obj = value
            .as_object()
            .ok_or_else(|| malformed("must be an object"))?;
        let field = |k: &str| obj.get(k).and_then(Value::as_str);
        let id = field("id").ok_or_else(|| malformed("id must be a string"))?;
        if id.is_empty()
            || id.starts_with('.')
            || !id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err(malformed(
                "id must be a plain name (letters, digits, - _ .)",
            ));
        }
        let scope = match field("scope") {
            None => Scope::Owner,
            Some(s) => Scope::parse(s).map_err(|e| ContractBindError::Malformed(e.to_string()))?,
        };
        // DR-2: no client-scoped contract is allowed before S7.
        if matches!(scope, Scope::Client(_)) {
            return Err(malformed("client_scope_unavailable"));
        }
        let sha256 = field("sha256").ok_or_else(|| malformed("sha256 must be a string"))?;
        if !sea_forge_core::contract::is_sha256_hex(sha256) {
            return Err(malformed("sha256 must be 64 hex characters"));
        }
        Ok(Self {
            id: id.to_string(),
            scope,
            sha256: sha256.to_ascii_lowercase(),
        })
    }
}

pub(crate) fn account_uid() -> Result<u32, ContractBindError> {
    #[cfg(feature = "contract-test-overrides")]
    if let Some(v) = std::env::var_os(CONTRACTS_UID_ENV) {
        return v
            .to_string_lossy()
            .parse()
            .map_err(|_| ContractBindError::NoAccount);
    }
    lookup_uid(CONTRACT_ACCOUNT).ok_or(ContractBindError::NoAccount)
}

/// Resolve `claim` under `root` and return the verified digest. Fails closed.
pub fn resolve_bound_contract_in(
    root: &Path,
    owner_uid: u32,
    claim: &ContractClaim,
) -> Result<String, ContractBindError> {
    if !cfg!(unix) {
        return Err(ContractBindError::Unsupported);
    }
    let dir = root.join(claim.scope.dir_name()).join(&claim.id);
    let actual = verify_frozen(&dir, Some(owner_uid))
        .map_err(|e| ContractBindError::Unverified(e.to_string()))?;
    if actual != claim.sha256 {
        return Err(ContractBindError::DigestMismatch {
            claimed: claim.sha256.clone(),
            actual,
        });
    }
    Ok(actual)
}

/// Resolve a `contract_ref` JSON value against the configured contracts root and account.
pub fn resolve_bound_contract(contract_ref: &Value) -> Result<String, ContractBindError> {
    let claim = ContractClaim::parse(contract_ref)?;
    resolve_bound_contract_in(&contracts_root(), account_uid()?, &claim)
}

/// A contract resolved from the contracts root: its verified digest and its parsed claims.
#[derive(Debug)]
pub struct ResolvedContract {
    pub sha256: String,
    pub contract: Contract,
}

fn resolved_in(
    root: &Path,
    owner_uid: u32,
    claim: &ContractClaim,
) -> Result<ResolvedContract, ContractBindError> {
    let sha256 = resolve_bound_contract_in(root, owner_uid, claim)?;
    let dir = root.join(claim.scope.dir_name()).join(&claim.id);
    let contract = load_contract(&dir, claim.scope.clone())
        .map_err(|e| ContractBindError::Unverified(e.to_string()))?;
    Ok(ResolvedContract { sha256, contract })
}

/// [`resolve_bound_contract`], also returning the parsed contract (settlement needs its claims).
pub fn resolve_bound_contract_full(
    contract_ref: &Value,
) -> Result<ResolvedContract, ContractBindError> {
    let claim = ContractClaim::parse(contract_ref)?;
    resolved_in(&contracts_root(), account_uid()?, &claim)
}

/// Resolve a contract by name, without a claimed digest: `improve open` learns the digest from the
/// verified directory, so the digest in the request is the one SEA-Forge saw and the decider checks again.
pub fn resolve_named(id: &str, scope: &Scope) -> Result<ResolvedContract, ContractBindError> {
    let probe = serde_json::json!({"id": id, "scope": scope.to_string(), "sha256": "0".repeat(64)});
    let claim = ContractClaim::parse(&probe)?;
    let root = contracts_root();
    let uid = account_uid()?;
    if !cfg!(unix) {
        return Err(ContractBindError::Unsupported);
    }
    let dir = root.join(claim.scope.dir_name()).join(&claim.id);
    let sha256 =
        verify_frozen(&dir, Some(uid)).map_err(|e| ContractBindError::Unverified(e.to_string()))?;
    let contract = load_contract(&dir, claim.scope.clone())
        .map_err(|e| ContractBindError::Unverified(e.to_string()))?;
    Ok(ResolvedContract { sha256, contract })
}

#[cfg(all(test, not(feature = "contract-test-overrides")))]
mod no_override_tests {
    /// Compiled only without the feature: the uid comes from the account lookup whatever the environment says.
    #[test]
    fn the_uid_ignores_the_environment() {
        std::env::set_var(super::CONTRACTS_UID_ENV, "4242");
        assert_ne!(super::account_uid().ok(), Some(4242));
    }
}
