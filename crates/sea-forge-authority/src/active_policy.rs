//! `<root>/authority/active-policy.json`: the policy that resolves approvals and
//! that unattended passes run under.
//!
//! The operator owns it. A run records the bundle it ran under in its ledger and
//! may fill the file in while the cell has none; only [`install`], which an
//! operator asks for, replaces it.

use crate::AuthorityPolicyBundle;
use sea_forge_core::{errors::ForgeError, ids, standing::open_lock};
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const ACTIVE_POLICY: &str = "authority/active-policy.json";
const LOCK: &str = ".active-policy.lock";

/// The lock that whoever replaces the policy at `path` has to take. Only the
/// active policy has one: it is the only one that SEA-Forge itself replaces. Any
/// other is a file that an editor saves over.
pub(crate) fn lock_of(path: &Path) -> Option<PathBuf> {
    path.ends_with(ACTIVE_POLICY)
        .then(|| path.with_file_name(LOCK))
}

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
    if let Err(error) = fs::rename(&staged, &target) {
        // The policy it has stays; the copy goes.
        let _ = fs::remove_file(&staged);
        return Err(ForgeError::io("install active policy", error));
    }
    Ok(target)
}

fn lock(root: &Path) -> Result<File, ForgeError> {
    let directory = root.join("authority");
    fs::create_dir_all(&directory)
        .map_err(|error| ForgeError::io("create authority directory", error))?;
    let lock = open_lock(&directory.join(LOCK))
        .map_err(|error| ForgeError::io("open active policy lock", error))?;
    lock.lock()
        .map_err(|error| ForgeError::io("lock active policy", error))?;
    Ok(lock)
}

fn stage(root: &Path, bundle: &AuthorityPolicyBundle) -> Result<PathBuf, ForgeError> {
    let mut bundle = bundle.clone();
    // It is read from any directory later, so its sources cannot be named from this one.
    if bundle.version == "0.2" {
        if let Some(base) = &mut bundle.source_base {
            *base = std::path::absolute(&*base)
                .map_err(|error| ForgeError::io("resolve policy sources", error))?;
        }
    }
    let staged = root
        .join("authority")
        .join(format!(".{}.tmp", ids::random_id("policy")?));
    let mut file =
        File::create_new(&staged).map_err(|error| ForgeError::io("stage active policy", error))?;
    file.write_all(&serde_json::to_vec_pretty(&bundle)?)
        .and_then(|()| file.sync_all())
        .map_err(|error| ForgeError::io("stage active policy", error))?;
    Ok(staged)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle() -> AuthorityPolicyBundle {
        serde_json::from_value(serde_json::json!({ "version": "0.1", "rules": [] })).unwrap()
    }

    #[test]
    fn the_sources_of_an_installed_policy_are_found_from_any_directory() {
        let root = tempfile::tempdir().unwrap();
        let mut bundle = bundle();
        bundle.version = "0.2".into();
        bundle.source_base = Some("policies".into());
        let installed = install(root.path(), &bundle).unwrap();
        let read: serde_json::Value =
            serde_json::from_slice(&fs::read(installed).unwrap()).unwrap();
        let expected = std::env::current_dir().unwrap().join("policies");
        assert_eq!(read["source_base"], expected.to_str().unwrap());
    }

    #[test]
    fn a_failed_install_leaves_no_copy() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join(ACTIVE_POLICY).join("in-the-way")).unwrap();
        assert!(install(root.path(), &bundle()).is_err());
        let left = fs::read_dir(root.path().join("authority")).unwrap();
        let copies = left.filter(|entry| {
            let path = entry.as_ref().unwrap().path();
            path.extension().is_some_and(|extension| extension == "tmp")
        });
        assert_eq!(copies.count(), 0);
    }
}
