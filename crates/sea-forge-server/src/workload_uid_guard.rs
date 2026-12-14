//! Key isolation (#117 D2): a process that can sign never shares a uid with a workload.
//!
//! The ledger signing key is a 0600 file readable by the server uid. A workload class that runs as the server
//! uid (`local`, the ordinary `jail`: Landlock grants read on `/`) could read it. So when `ledger_signing` is
//! configured the server refuses, at launch, every class that is not known to run under a different identity.
//! The allowlist is closed: an unknown or future class is refused too.

use crate::ServerConfig;
use sea_forge_core::errors::ForgeError;

/// Classes that run under an identity other than the server's: the isolated class (subordinate uid from
/// /etc/subuid) and OpenShell (a separate VM, never a host process).
const DISTINCT_IDENTITY_CLASSES: [&str; 2] = ["isolated", "openshell"];

pub(crate) const REFUSAL_CLASS: &str = "workload_shares_signing_uid";

/// Pure decision: may `class` run when signing is (not) configured?
pub(crate) fn check(signing_configured: bool, class: &str) -> Result<(), String> {
    if !signing_configured || DISTINCT_IDENTITY_CLASSES.contains(&class) {
        return Ok(());
    }
    Err(format!(
        "sandbox class '{class}' runs as the server uid, which holds the ledger signing key; \
         use the isolated class or remove ledger_signing"
    ))
}

/// Refuse a workload class that would share the signing uid. Call before any grant is consumed or process
/// is spawned.
pub(crate) fn require_distinct_uid(config: &ServerConfig, class: &str) -> Result<(), ForgeError> {
    check(config.ledger_signing.is_some(), class).map_err(|message| ForgeError::Config {
        class: REFUSAL_CLASS,
        path: config.root.join("server.yaml"),
        message,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signing_refuses_every_server_uid_class() {
        for class in ["jail", "local", "microvm", "unknown"] {
            assert!(check(true, class).is_err(), "{class}");
        }
    }

    #[test]
    fn signing_allows_isolated_and_openshell() {
        for class in ["isolated", "openshell"] {
            assert!(check(true, class).is_ok(), "{class}");
        }
    }

    #[test]
    fn without_signing_every_class_is_unchanged() {
        for class in ["jail", "local", "isolated", "openshell"] {
            assert!(check(false, class).is_ok(), "{class}");
        }
    }

    #[test]
    fn refusal_is_typed_and_fail_closed_through_config() {
        let mut config = ServerConfig::default();
        config.ledger_signing = Some(crate::config::LedgerSigningConfig {
            key_dir: "/tmp/keys".into(),
            key_id: "k".into(),
        });
        let error = require_distinct_uid(&config, "jail").unwrap_err();
        assert_eq!(error.class(), REFUSAL_CLASS);
        assert!(require_distinct_uid(&config, "isolated").is_ok());
        config.ledger_signing = None;
        assert!(require_distinct_uid(&config, "jail").is_ok());
    }
}
