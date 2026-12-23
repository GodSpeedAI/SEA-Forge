//! The cell's active policy, installed by the operator.

use sea_forge_authority::{active_policy, AuthorityPolicyBundle};
use sea_forge_core::errors::ForgeError;
use std::path::Path;

pub fn install(root: &Path, bundle: &Path) -> Result<u8, ForgeError> {
    let bundle = AuthorityPolicyBundle::load(bundle)?;
    let installed = active_policy::install(root, &bundle)?;
    println!("active_policy={}", installed.display());
    if let Some(hash) = &bundle.policy_bundle_hash {
        println!("policy_bundle_hash={hash}");
    }
    Ok(0)
}
