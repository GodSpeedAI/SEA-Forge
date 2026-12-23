//! `<root>/authority/active-policy.json`: the policy that resolves approvals and
//! that unattended passes run under.
//!
//! The operator owns it. A run records the bundle it ran under in its ledger and
//! may fill the file in while the cell has none; only [`install`], which an
//! operator asks for, replaces it.

use crate::AuthorityPolicyBundle;
use sea_forge_core::{errors::ForgeError, ids};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const ACTIVE_POLICY: &str = "authority/active-policy.json";

/// Publish `bundle()` as the cell's active policy, only while the cell has none.
/// `bundle` runs under the lock and may decline with `None`.
pub fn publish_if_missing(
    root: &Path,
    bundle: impl FnOnce() -> Option<AuthorityPolicyBundle>,
) -> Result<(), ForgeError> {
    let _lock = lock(root)?;
    let target = root.join(ACTIVE_POLICY);
    // Anything at that name, a dangling link included, is the operator's.
    if target.symlink_metadata().is_ok() {
        return Ok(());
    }
    let Some(bundle) = bundle() else {
        return Ok(());
    };
    let staged = stage(root, &bundle)?;
    // A link, not a rename: it cannot replace a file installed meanwhile by a
    // writer that does not take this lock.
    let published = fs::hard_link(&staged, &target);
    fs::remove_file(&staged).map_err(|error| ForgeError::io("remove staged policy", error))?;
    match published {
        Err(error) if error.kind() != ErrorKind::AlreadyExists => {
            Err(ForgeError::io("publish active policy", error))
        }
        _ => Ok(()),
    }
}

/// Make `bundle` the cell's active policy, replacing the one it has.
pub fn install(root: &Path, bundle: &AuthorityPolicyBundle) -> Result<PathBuf, ForgeError> {
    let _lock = lock(root)?;
    let target = root.join(ACTIVE_POLICY);
    let staged = stage(root, bundle)?;
    fs::rename(&staged, &target).map_err(|error| ForgeError::io("install active policy", error))?;
    Ok(target)
}

fn lock(root: &Path) -> Result<File, ForgeError> {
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
    Ok(lock)
}

fn stage(root: &Path, bundle: &AuthorityPolicyBundle) -> Result<PathBuf, ForgeError> {
    let staged = root
        .join("authority")
        .join(format!(".{}.tmp", ids::random_id("policy")?));
    let mut file =
        File::create_new(&staged).map_err(|error| ForgeError::io("stage active policy", error))?;
    file.write_all(&serde_json::to_vec_pretty(bundle)?)
        .and_then(|()| file.sync_all())
        .map_err(|error| ForgeError::io("stage active policy", error))?;
    Ok(staged)
}
