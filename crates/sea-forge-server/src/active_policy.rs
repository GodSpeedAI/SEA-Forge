//! `<root>/authority/active-policy.json`: the policy that resolves approvals and
//! that unattended passes run under.
//!
//! The operator owns it, and installs or replaces it. The server never
//! overwrites it: an episode records the bundle it ran under in its case ledger
//! and nowhere else. A cell used only over SFWP may have none, so the first
//! episode that opens an approval publishes the cell's configured policy
//! (`cep_authority.policy`, by default `sea-forge-policy.yaml`), never the path
//! a request named.

use crate::agent_probe::resolve_policy_path;
use crate::ServerConfig;
use sea_forge_authority::AuthorityPolicyBundle;
use sea_forge_core::{errors::ForgeError, ids};
use std::fs::{self, OpenOptions};
use std::path::Path;

pub(crate) const ACTIVE_POLICY: &str = "authority/active-policy.json";

/// Publish the configured policy as the cell's active policy, only while the
/// cell has none. With no readable configured policy nothing is published, and
/// an approval fails closed until the operator installs one.
pub(crate) fn publish_if_missing(config: &ServerConfig, root: &Path) -> Result<(), ForgeError> {
    let directory = root.join("authority");
    fs::create_dir_all(&directory)
        .map_err(|error| ForgeError::io("create authority directory", error))?;
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(directory.join(".active-policy.lock"))
        .map_err(|error| ForgeError::io("open active policy lock", error))?;
    lock.lock()
        .map_err(|error| ForgeError::io("lock active policy", error))?;
    let target = root.join(ACTIVE_POLICY);
    // Anything at that name, a dangling link included, is the operator's.
    if target.symlink_metadata().is_ok() {
        return Ok(());
    }
    let bundle = resolve_policy_path(root, &config.cep_authority.policy)
        .and_then(|source| AuthorityPolicyBundle::load(&source));
    let bundle = match bundle {
        Ok(bundle) => bundle,
        Err(error) => {
            tracing::warn!(
                policy = %config.cep_authority.policy,
                "no active policy published: {error}"
            );
            return Ok(());
        }
    };
    let staged = directory.join(format!(".{}.tmp", ids::random_id("policy")?));
    fs::write(&staged, serde_json::to_vec_pretty(&bundle)?)
        .map_err(|error| ForgeError::io("stage active policy", error))?;
    // A link, not a rename: it cannot replace a file installed meanwhile by a
    // writer that does not take this lock.
    let published = fs::hard_link(&staged, &target);
    fs::remove_file(&staged).map_err(|error| ForgeError::io("remove staged policy", error))?;
    match published {
        Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => {
            Err(ForgeError::io("publish active policy", error))
        }
        _ => Ok(()),
    }
}
