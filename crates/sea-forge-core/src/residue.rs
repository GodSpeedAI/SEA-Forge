//! The residue of an improvement operation (design section 7): what one settled attempt leaves behind so a
//! later attempt does not repeat it. It rides on the CEP settlement packet as an optional object and its
//! digest is carried by the receipt. Readers that do not know the field ignore it.

use crate::canonical::canonical_json;
use crate::contract::Scope;
use crate::errors::ForgeError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Cost of the attempt. `tokens` and `seconds` are totals over every run; the `_delta` fields are the
/// candidate arm minus the baseline arm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResidueCost {
    pub tokens: u64,
    pub seconds: f64,
    pub owner_minutes: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_delta: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds_delta: Option<f64>,
}

/// Where the result holds: the repository, the model and the agent command it was measured with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResidueApplicability {
    pub repository: String,
    pub model: String,
    pub agent_command: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Residue {
    pub problem_key: String,
    pub cause_hypothesis: String,
    pub candidate_digest: String,
    /// Copied from the frozen `prediction.md`.
    pub prediction: String,
    /// The rule outputs of the runner report, unchanged.
    pub observed: Value,
    pub cost: ResidueCost,
    pub applicability: ResidueApplicability,
    /// The improvement-policy version this attempt ran under.
    pub generation: String,
    pub proposer: String,
    pub evaluator: String,
    pub scope: Scope,
    /// RealityTrace or runner digests the result rests on.
    pub evidence: Vec<String>,
    /// The configuration to restore: the baseline arm's digest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollback_ref: Option<String>,
}

/// SHA-256 (lowercase hex) of the canonical JSON of a residue value, the digest a receipt carries.
pub fn residue_value_digest(value: &Value) -> Result<String, ForgeError> {
    Ok(hex::encode(Sha256::digest(canonical_json(value)?)))
}

impl Residue {
    pub fn to_value(&self) -> Result<Value, ForgeError> {
        serde_json::to_value(self).map_err(|e| ForgeError::Serialization(e.to_string()))
    }

    pub fn digest(&self) -> Result<String, ForgeError> {
        residue_value_digest(&self.to_value()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Residue {
        Residue {
            problem_key: "cognate-toolprune".into(),
            cause_hypothesis: "unused tools inflate context".into(),
            candidate_digest: "abc123".into(),
            prediction: "tokens fall by 10%".into(),
            observed: serde_json::json!({"c1": {"outcome": "supported", "difference": 0.01}}),
            cost: ResidueCost {
                tokens: 10,
                seconds: 1.5,
                owner_minutes: 0.0,
                tokens_delta: Some(-4),
                seconds_delta: None,
            },
            applicability: ResidueApplicability {
                repository: "cognate".into(),
                model: "m".into(),
                agent_command: "agent".into(),
            },
            generation: "1".into(),
            proposer: "p".into(),
            evaluator: "e".into(),
            scope: Scope::Client("acme".into()),
            evidence: vec!["report:1".into()],
            rollback_ref: None,
        }
    }

    #[test]
    fn it_round_trips_and_its_digest_is_stable() {
        let r = sample();
        let value = r.to_value().unwrap();
        assert_eq!(value["scope"], "client:acme");
        let back: Residue = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(back, r);
        assert_eq!(r.digest().unwrap(), residue_value_digest(&value).unwrap());
        let mut other = r.clone();
        other.proposer = "q".into();
        assert_ne!(other.digest().unwrap(), r.digest().unwrap());
    }

    #[test]
    fn an_unknown_scope_is_refused() {
        let mut value = sample().to_value().unwrap();
        value["scope"] = "nowhere".into();
        assert!(serde_json::from_value::<Residue>(value).is_err());
    }
}
