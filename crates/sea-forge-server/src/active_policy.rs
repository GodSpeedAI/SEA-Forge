//! The cell's active policy, as the server fills it in. A cell used only over
//! SFWP may have none, so the first episode that opens an approval publishes the
//! cell's configured policy (`cep_authority.policy`, by default
//! `sea-forge-policy.yaml`), never the path a request named.

use crate::agent_probe::resolve_policy_path;
use crate::ServerConfig;
use sea_forge_authority::{active_policy, AuthorityPolicyBundle};
use sea_forge_core::errors::ForgeError;
use std::path::Path;

pub(crate) use active_policy::ACTIVE_POLICY;

/// Publish the configured policy as the cell's active policy, only while the
/// cell has none. With no readable configured policy nothing is published, and
/// an approval fails closed until the operator installs one.
pub(crate) fn publish_if_missing(config: &ServerConfig, root: &Path) -> Result<(), ForgeError> {
    active_policy::publish_if_missing(root, || {
        configured(config, root)
            .inspect_err(|error| {
                tracing::warn!(
                    policy = %config.cep_authority.policy,
                    "no active policy published: {error}"
                );
            })
            .ok()
    })
}

/// The configured policy itself. Reads only.
pub(crate) fn configured(
    config: &ServerConfig,
    root: &Path,
) -> Result<AuthorityPolicyBundle, ForgeError> {
    resolve_policy_path(root, &config.cep_authority.policy)
        .and_then(|source| AuthorityPolicyBundle::load(&source))
}
