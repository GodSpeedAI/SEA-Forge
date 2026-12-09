//! Frozen evidence-chain contracts (#201, ADR-018): the golden cross-language digest vectors and
//! the fail-closed rejected cases. No product path is enabled; this exercises the contracts only.
//!
//! The vectors in `contracts/convergent-governed-execution/` were produced by an independent encoder
//! (a JSON key sorter plus Unicode NFC), so reproducing them byte-for-byte is a real cross-language
//! check, not a tautology. The TypeScript implementation must reproduce the same bytes.

use sea_forge_authority::evidence_chain::{
    canonical_record_bytes, canonical_sha256, measured_material_matches, sha256_hex,
    validate_admission_binding, validate_criterion_decision, AdmissionBinding, ClaimedDigest,
    ContractRejection, CriterionDecision, DigestSource, LinkQualification, MeasuredMaterial,
    ADMISSION_BINDING_VERSION, CANONICAL_ENCODING, CRITERION_DECISION_VERSION, DIGEST_ALGORITHM,
};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/convergent-governed-execution")
}

fn read_json(name: &str) -> Value {
    let path = fixture_dir().join(name);
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()))
}

/// The `input` record of one named vector, as raw JSON.
fn vector_input(fixture: &str, vector: &str) -> Value {
    let doc = read_json(fixture);
    doc["vectors"]
        .as_array()
        .unwrap_or_else(|| panic!("{fixture}: vectors must be an array"))
        .iter()
        .find(|v| v["name"] == vector)
        .unwrap_or_else(|| panic!("{fixture}: no vector named {vector}"))["input"]
        .clone()
}

fn admission(fixture: &str, vector: &str) -> AdmissionBinding {
    serde_json::from_value(vector_input(fixture, vector)).expect("admission binding parses")
}

fn decision(fixture: &str, vector: &str) -> CriterionDecision {
    serde_json::from_value(vector_input(fixture, vector)).expect("criterion decision parses")
}

// ── Golden cross-language digest vectors ──

#[test]
fn admission_binding_golden_vectors_reproduce() {
    let doc = read_json("admission-binding.v1.vectors.json");
    assert_eq!(
        doc["record_version"].as_str().unwrap(),
        ADMISSION_BINDING_VERSION
    );
    assert_eq!(doc["cross_language"], Value::Bool(true));

    for vector in doc["vectors"].as_array().unwrap() {
        let name = vector["name"].as_str().unwrap();
        let binding: AdmissionBinding = serde_json::from_value(vector["input"].clone()).unwrap();

        let bytes = canonical_record_bytes(&binding).unwrap();
        assert_eq!(
            String::from_utf8(bytes.clone()).unwrap(),
            vector["canonical_utf8"].as_str().unwrap(),
            "canonical bytes for {name}"
        );
        assert_eq!(
            canonical_sha256(&binding).unwrap(),
            vector["sha256"].as_str().unwrap(),
            "digest for {name}"
        );
        validate_admission_binding(&binding)
            .unwrap_or_else(|e| panic!("{name} should validate: {e}"));

        let reloaded: AdmissionBinding = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(reloaded, binding, "round-trip for {name}");
    }
}

#[test]
fn criterion_decision_golden_vectors_reproduce() {
    let doc = read_json("criterion-decision.v1.vectors.json");
    assert_eq!(
        doc["record_version"].as_str().unwrap(),
        CRITERION_DECISION_VERSION
    );
    assert_eq!(doc["cross_language"], Value::Bool(true));

    for vector in doc["vectors"].as_array().unwrap() {
        let name = vector["name"].as_str().unwrap();
        let decision: CriterionDecision = serde_json::from_value(vector["input"].clone()).unwrap();

        let bytes = canonical_record_bytes(&decision).unwrap();
        assert_eq!(
            String::from_utf8(bytes.clone()).unwrap(),
            vector["canonical_utf8"].as_str().unwrap(),
            "canonical bytes for {name}"
        );
        assert_eq!(
            canonical_sha256(&decision).unwrap(),
            vector["sha256"].as_str().unwrap(),
            "digest for {name}"
        );
        validate_criterion_decision(&decision)
            .unwrap_or_else(|e| panic!("{name} should validate: {e}"));

        let reloaded: CriterionDecision = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(reloaded, decision, "round-trip for {name}");
    }
}

// ── Rejected cases: admission binding ──

#[test]
fn admission_unsupported_version_is_refused() {
    let mut binding = admission("admission-binding.v1.vectors.json", "minimal");
    binding.version = "cge.admission-binding.v2".into();
    assert_eq!(
        validate_admission_binding(&binding),
        Err(ContractRejection::UnsupportedVersion {
            found: "cge.admission-binding.v2".into(),
            expected: ADMISSION_BINDING_VERSION,
        })
    );
}

#[test]
fn admission_missing_required_link_is_refused() {
    let mut binding = admission("admission-binding.v1.vectors.json", "minimal");
    binding.principal.clear();
    assert_eq!(
        validate_admission_binding(&binding),
        Err(ContractRejection::MissingRequiredLink("principal"))
    );
}

#[test]
fn admission_stale_link_is_refused() {
    let mut binding = admission("admission-binding.v1.vectors.json", "minimal");
    binding.criterion.qualification = LinkQualification::Stale;
    assert_eq!(
        validate_admission_binding(&binding),
        Err(ContractRejection::StaleLink("criterion"))
    );
}

#[test]
fn admission_unqualified_link_is_refused() {
    let mut binding = admission("admission-binding.v1.vectors.json", "minimal");
    binding.task.qualification = LinkQualification::Unqualified;
    assert_eq!(
        validate_admission_binding(&binding),
        Err(ContractRejection::UnqualifiedLink("task"))
    );
}

#[test]
fn admission_mismatched_criterion_digest_is_refused() {
    let mut binding = admission("admission-binding.v1.vectors.json", "minimal");
    binding.criterion_digest.source.as_mut().unwrap().identity = "crit:some-other".into();
    assert_eq!(
        validate_admission_binding(&binding),
        Err(ContractRejection::MismatchedLink("criterion_digest"))
    );
}

#[test]
fn admission_criterion_digest_from_another_owner_is_refused() {
    let mut binding = admission("admission-binding.v1.vectors.json", "minimal");
    let source = binding.criterion_digest.source.as_mut().unwrap();
    assert_ne!(source.owner, "another-owner");
    source.owner = "another-owner".into();
    assert_eq!(
        validate_admission_binding(&binding),
        Err(ContractRejection::MismatchedLink("criterion_digest"))
    );
}

#[test]
fn admitted_digest_without_its_authenticated_source_is_refused() {
    // The approved snapshot's digest must be computed from the authenticated record source: a
    // claimed digest presented without that source proves nothing and is refused.
    let mut binding = admission("admission-binding.v1.vectors.json", "minimal");
    binding.criterion_digest.source = None;
    assert_eq!(
        validate_admission_binding(&binding),
        Err(ContractRejection::DigestSourceMissing("criterion_digest"))
    );
}

#[test]
fn admission_malformed_digest_is_refused() {
    let mut binding = admission("admission-binding.v1.vectors.json", "minimal");
    binding.instrument_digest.sha256 = "not-a-digest".into();
    assert_eq!(
        validate_admission_binding(&binding),
        Err(ContractRejection::MalformedDigest("instrument_digest"))
    );
}

#[test]
fn admission_malformed_input_is_refused() {
    // Wrong field type.
    assert!(serde_json::from_str::<AdmissionBinding>(r#"{"version": 1}"#).is_err());
    // Not JSON at all.
    assert!(serde_json::from_str::<AdmissionBinding>("{ not json").is_err());
}

// ── Rejected cases: criterion decision ──

#[test]
fn decision_unsupported_version_is_refused() {
    let mut decision = decision(
        "criterion-decision.v1.vectors.json",
        "accepted-with-showing",
    );
    decision.version = "cge.criterion-decision.v9".into();
    assert_eq!(
        validate_criterion_decision(&decision),
        Err(ContractRejection::UnsupportedVersion {
            found: "cge.criterion-decision.v9".into(),
            expected: CRITERION_DECISION_VERSION,
        })
    );
}

#[test]
fn accepted_decision_without_matching_showing_is_refused() {
    let mut decision = decision(
        "criterion-decision.v1.vectors.json",
        "accepted-with-showing",
    );
    decision.matching_showing = None;
    assert_eq!(
        validate_criterion_decision(&decision),
        Err(ContractRejection::MissingRequiredLink("matching_showing"))
    );
}

#[test]
fn refused_decision_without_matching_showing_is_accepted() {
    let decision = decision(
        "criterion-decision.v1.vectors.json",
        "refused-without-showing",
    );
    assert!(validate_criterion_decision(&decision).is_ok());
}

#[test]
fn decision_stale_observation_link_is_refused() {
    let mut decision = decision(
        "criterion-decision.v1.vectors.json",
        "accepted-with-showing",
    );
    decision.observation.qualification = LinkQualification::Stale;
    assert_eq!(
        validate_criterion_decision(&decision),
        Err(ContractRejection::StaleLink("observation"))
    );
}

/// An unsettled diagnostic preserves the observation it was judged on even when that evidence is
/// unqualified — that is why the decision is unsettled. Only an accepted decision requires a
/// qualified observation link.
#[test]
fn unsettled_decision_preserves_an_unqualified_observation() {
    let mut unsettled = decision(
        "criterion-decision.v1.vectors.json",
        "refused-without-showing",
    );
    unsettled.observation.qualification = LinkQualification::Unqualified;
    assert!(validate_criterion_decision(&unsettled).is_ok());

    let mut accepted = decision(
        "criterion-decision.v1.vectors.json",
        "accepted-with-showing",
    );
    accepted.observation.qualification = LinkQualification::Unqualified;
    assert_eq!(
        validate_criterion_decision(&accepted),
        Err(ContractRejection::UnqualifiedLink("observation"))
    );
}

#[test]
fn decision_mismatched_measured_material_digest_is_refused() {
    let mut decision = decision(
        "criterion-decision.v1.vectors.json",
        "accepted-with-showing",
    );
    decision
        .measured_material
        .digest
        .source
        .as_mut()
        .unwrap()
        .revision = "rev-2".into();
    assert_eq!(
        validate_criterion_decision(&decision),
        Err(ContractRejection::MismatchedLink(
            "measured_material.digest"
        ))
    );
}

#[test]
fn decision_missing_operation_receipts_is_refused() {
    let mut decision = decision(
        "criterion-decision.v1.vectors.json",
        "accepted-with-showing",
    );
    decision.operation_receipts.clear();
    assert_eq!(
        validate_criterion_decision(&decision),
        Err(ContractRejection::MissingRequiredLink("operation_receipts"))
    );
}

// ── Measured material: a later revision cannot stand in for an earlier acceptance ──

fn material_from_revision(doc: &Value, index: usize) -> (MeasuredMaterial, Vec<u8>) {
    let revisions = doc["revisions"].as_array().unwrap();
    let revision = &revisions[index];
    let identity = doc["material_identity"].as_str().unwrap().to_string();
    let revision_id = revision["revision"].as_str().unwrap().to_string();
    let bytes = revision["bytes_utf8"].as_str().unwrap().as_bytes().to_vec();
    let material = MeasuredMaterial {
        identity: identity.clone(),
        revision: revision_id.clone(),
        digest: ClaimedDigest {
            algorithm: DIGEST_ALGORITHM.into(),
            encoding: CANONICAL_ENCODING.into(),
            sha256: revision["sha256"].as_str().unwrap().to_string(),
            source: Some(DigestSource {
                owner: "realitytrace".into(),
                kind: "measured_material".into(),
                identity,
                revision: revision_id,
            }),
        },
    };
    (material, bytes)
}

#[test]
fn edited_later_revision_does_not_match_the_earlier_acceptance() {
    let doc = read_json("measured-material.revisions.json");
    assert_eq!(doc["cross_language"], Value::Bool(true));
    let (earlier, earlier_bytes) = material_from_revision(&doc, 0);
    let (later, later_bytes) = material_from_revision(&doc, 1);

    // The fixture bytes really hash to the fixture digests.
    assert_eq!(sha256_hex(&earlier_bytes), earlier.digest.sha256);
    assert_eq!(sha256_hex(&later_bytes), later.digest.sha256);
    assert_ne!(earlier.digest.sha256, later.digest.sha256);

    // An acceptance pinned to the earlier revision matches only its own bytes; the edited later
    // revision cannot be presented as that acceptance.
    assert!(measured_material_matches(&earlier, &earlier_bytes));
    assert!(
        !measured_material_matches(&earlier, &later_bytes),
        "an edited later revision must not match the earlier revision's acceptance"
    );

    // The bounded per-run scope: the measured material fixture is labelled cross-language.
    assert_eq!(
        doc["contract"].as_str().unwrap(),
        "urn:sea-forge:cge:measured-material-revisions:v1"
    );
}
