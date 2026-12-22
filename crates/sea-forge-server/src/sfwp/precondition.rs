//! SFWP precondition / expected-digest checks (Task 3).
//!
//! A published (versioned) case cannot be written: a write verb answers its
//! integrity refusal before any precondition, for a dry run as for the real call.
//!
//! Protected verbs (`approve`, `reject`, `case.commit`, `case.add_item`,
//! `human_task.complete`) may carry a [`Precondition`] that
//! pins the caller's expected digest of the record(s) they are acting on. If
//! the record's *current* digest (sha256 of its canonical JSON serialization)
//! no longer matches, the decision is stale: the server returns a structured
//! `rejected_as_stale` response and performs **no side effect** — mirroring the
//! "no side effect on deny" discipline already used on the authority-deny
//! paths in `lib.rs`. Never silently retried; recovery is the client's job.

use schemars::JsonSchema;
use sea_forge_core::errors::ForgeError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// A precondition bundle attached to a protected request.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct Precondition {
    /// Optional digest of the active policy bundle the caller assumed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_bundle_digest: Option<String>,
    /// Per-record expected digests.
    #[serde(default)]
    pub records: Vec<RecordDigest>,
}

/// F-24: an upper bound on caller-supplied precondition records. Each record
/// costs a full ledger scan to resolve, so an unbounded 1 MiB request could
/// otherwise drive thousands of scans; legitimate staleness guards name a
/// handful of records. Enforced before any resolution runs (pre-side-effect,
/// so rejection is safe by construction).
pub const MAX_PRECONDITION_RECORDS: usize = 16;

/// A single `{ref, expected_digest}` precondition entry.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RecordDigest {
    /// Opaque record reference (e.g. `case:<case_id>`, `approval:<id>`).
    pub r#ref: String,
    /// The sha256 digest the caller expects the referenced record to have.
    pub expected_digest: String,
}

/// A record whose current digest diverged from the caller's expectation.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChangedRecord {
    pub r#ref: String,
    pub expected_digest: String,
    /// The record's actual current digest, or `null` if it no longer exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_digest: Option<String>,
}

/// The structured `rejected_as_stale` response body. No side effect has been
/// performed when this is returned.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RejectedAsStale {
    /// Always `"rejected_as_stale"`.
    pub outcome: String,
    /// Always `"precondition_failed"`.
    pub code: String,
    pub changed_records: Vec<ChangedRecord>,
    /// Repair guidance the client should follow before any retry.
    pub next_actions: Vec<String>,
}

impl RejectedAsStale {
    pub fn new(changed_records: Vec<ChangedRecord>) -> Self {
        Self {
            outcome: "rejected_as_stale".into(),
            code: "precondition_failed".into(),
            changed_records,
            next_actions: vec![
                "refetch the authoritative record view".into(),
                "recompute the decision against current state".into(),
                "resubmit as a new episode if still intended".into(),
            ],
        }
    }
}

/// Compute the sha256 digest (`sha256:<hex>`) of a record's canonical JSON.
pub fn digest_of(value: &serde_json::Value) -> Result<String, ForgeError> {
    // Canonical form: serde_json with sorted keys via a BTreeMap round-trip is
    // overkill here; the ledger already uses a canonical_json helper, but that
    // is private. For precondition digests we serialize deterministically by
    // sorting object keys ourselves.
    let canonical = canonicalize(value);
    let bytes = serde_json::to_vec(&canonical)?;
    Ok(format!("sha256:{}", hex::encode(Sha256::digest(&bytes))))
}

/// Recursively sort object keys so digests are stable across map orderings.
fn canonicalize(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut sorted: std::collections::BTreeMap<String, serde_json::Value> =
                std::collections::BTreeMap::new();
            for (key, val) in map {
                sorted.insert(key.clone(), canonicalize(val));
            }
            serde_json::to_value(sorted).unwrap_or(serde_json::Value::Null)
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.iter().map(canonicalize).collect())
        }
        other => other.clone(),
    }
}

/// Resolves a record reference to its current authoritative value (or `None`
/// if it does not exist), so its digest can be recomputed.
pub trait RecordResolver {
    fn resolve(&self, r#ref: &str) -> Result<Option<serde_json::Value>, ForgeError>;

    /// The digest of the policy bundle the request's authorization path will
    /// evaluate, as `sea-forge-authority` records it on a decision
    /// (`sha256:<hex>` of the bundle's canonical content). `None` — the
    /// default — means the resolver does not know which bundle applies, so a
    /// caller-supplied `policy_bundle_digest` fails closed as stale. Only
    /// called when the request actually pinned a digest, so implementations may
    /// load the bundle lazily.
    fn active_policy_bundle_digest(&self) -> Result<Option<String>, ForgeError> {
        Ok(None)
    }
}

/// Evaluate a precondition against current state. Returns `Ok(None)` when all
/// digests match (proceed with the side effect) or `Ok(Some(rejected))` when
/// any digest is stale (perform no side effect, return the structured body).
pub fn evaluate<R: RecordResolver>(
    precondition: &Precondition,
    resolver: &R,
) -> Result<Option<RejectedAsStale>, ForgeError> {
    evaluate_with_shorthand(precondition, None, resolver)
}

/// [`evaluate`], plus the request's shorthand record (`expected_digest`). The
/// shorthand is a field of the request, not an entry of `records`, so it does
/// not count toward [`MAX_PRECONDITION_RECORDS`].
pub fn evaluate_with_shorthand<R: RecordResolver>(
    precondition: &Precondition,
    shorthand: Option<&RecordDigest>,
    resolver: &R,
) -> Result<Option<RejectedAsStale>, ForgeError> {
    if precondition.records.len() > MAX_PRECONDITION_RECORDS {
        return Err(ForgeError::Input(format!(
            "too many precondition records: {} > {MAX_PRECONDITION_RECORDS}",
            precondition.records.len()
        )));
    }
    let mut changed = Vec::new();
    for record in precondition.records.iter().chain(shorthand) {
        let current = resolver.resolve(&record.r#ref)?;
        let current_digest = match &current {
            Some(value) => Some(digest_of(value)?),
            None => None,
        };
        if current_digest.as_deref() != Some(record.expected_digest.as_str()) {
            changed.push(ChangedRecord {
                r#ref: record.r#ref.clone(),
                expected_digest: record.expected_digest.clone(),
                current_digest,
            });
        }
    }
    // The caller's policy pin is enforced, never silently accepted. A resolver
    // that does not know the active bundle answers `None`, which matches no
    // pin, so the request is stale and nothing is written.
    if let Some(expected) = &precondition.policy_bundle_digest {
        let current = resolver.active_policy_bundle_digest()?;
        if current.as_deref() != Some(expected.as_str()) {
            changed.push(ChangedRecord {
                r#ref: "policy_bundle".into(),
                expected_digest: expected.clone(),
                current_digest: current,
            });
        }
    }
    if changed.is_empty() {
        Ok(None)
    } else {
        Ok(Some(RejectedAsStale::new(changed)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const PIN: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
    const ACTIVE: &str = "sha256:3333333333333333333333333333333333333333333333333333333333333333";

    /// A resolver that cannot know the active policy bundle (the default).
    struct Unverifiable;
    impl RecordResolver for Unverifiable {
        fn resolve(&self, _: &str) -> Result<Option<serde_json::Value>, ForgeError> {
            Ok(None)
        }
    }

    /// A resolver that knows the active policy bundle's digest.
    struct KnowsBundle;
    impl RecordResolver for KnowsBundle {
        fn resolve(&self, _: &str) -> Result<Option<serde_json::Value>, ForgeError> {
            Ok(None)
        }
        fn active_policy_bundle_digest(&self) -> Result<Option<String>, ForgeError> {
            Ok(Some(ACTIVE.to_string()))
        }
    }

    fn pinned(digest: &str) -> Precondition {
        Precondition {
            policy_bundle_digest: Some(digest.to_string()),
            records: Vec::new(),
        }
    }

    #[test]
    fn a_matching_policy_bundle_digest_passes() {
        let rejected = evaluate(&pinned(ACTIVE), &KnowsBundle).unwrap();
        assert!(rejected.is_none(), "{rejected:?}");
    }

    #[test]
    fn a_differing_policy_bundle_digest_is_stale_with_the_policy_bundle_record() {
        let rejected = evaluate(&pinned(PIN), &KnowsBundle).unwrap().unwrap();
        assert_eq!(rejected.changed_records.len(), 1);
        assert_eq!(rejected.changed_records[0].r#ref, "policy_bundle");
        assert_eq!(rejected.changed_records[0].expected_digest, PIN);
        assert_eq!(
            rejected.changed_records[0].current_digest.as_deref(),
            Some(ACTIVE)
        );
    }

    #[test]
    fn an_unverifiable_policy_bundle_digest_fails_closed() {
        // The default resolver cannot verify any bundle, so the pin can never
        // match: stale, with no current digest to report.
        let rejected = evaluate(&pinned(PIN), &Unverifiable).unwrap().unwrap();
        assert_eq!(rejected.changed_records.len(), 1);
        assert_eq!(rejected.changed_records[0].r#ref, "policy_bundle");
        assert_eq!(rejected.changed_records[0].expected_digest, PIN);
        assert!(rejected.changed_records[0].current_digest.is_none());
    }

    #[test]
    fn a_request_without_a_pin_is_not_made_stale_by_an_unverifiable_bundle() {
        // Failing closed applies to a supplied pin only: a request that pins
        // nothing is judged by its records alone, whatever the resolver knows.
        let precondition = Precondition::default();
        assert!(evaluate(&precondition, &Unverifiable).unwrap().is_none());
    }

    #[test]
    fn record_and_policy_staleness_are_reported_together() {
        let precondition = Precondition {
            policy_bundle_digest: Some(PIN.to_string()),
            records: vec![RecordDigest {
                r#ref: "case:case-1".into(),
                expected_digest: PIN.to_string(),
            }],
        };
        struct KnownCase;
        impl RecordResolver for KnownCase {
            fn resolve(&self, _: &str) -> Result<Option<serde_json::Value>, ForgeError> {
                Ok(Some(json!({"case_id": "case-1"})))
            }
        }
        let rejected = evaluate(&precondition, &KnownCase).unwrap().unwrap();
        assert_eq!(rejected.changed_records.len(), 2);
        assert_eq!(rejected.changed_records[0].r#ref, "case:case-1");
        assert_eq!(rejected.changed_records[1].r#ref, "policy_bundle");
    }
}
