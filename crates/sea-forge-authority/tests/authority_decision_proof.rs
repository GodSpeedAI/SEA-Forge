//! #190: the committed, provable authority decision. The envelope is committed as its own ledger entry, and a
//! signed checkpoint plus an inclusion proof let a verifier check it without trusting the transport.
//! `authority-decision-proof-v1.json` is the cross-language golden vector; see its README.md.

use sea_forge_authority::cep::{CepAuthorityService, DecisionProof, ENVELOPE_KIND};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::types::{Actor, ActorRole};
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";

fn world_registry() -> (WorldRegistry, String) {
    let mut reg = WorldRegistry::new();
    let set = SeaSourceSet {
        entry_uri: "demo.sea".into(),
        files: vec![SourceFile {
            uri: "demo.sea".into(),
            sha256: hex::encode(Sha256::digest(SRC.as_bytes())),
            content: SRC.into(),
        }],
    };
    let world = reg.register_source_set("demo", &set).unwrap().to_string();
    (reg, world)
}

fn bundle(rules: &str) -> AuthorityPolicyBundle {
    sea_forge_core::yaml::from_str(&format!(
        "version: \"0.1\"\nallow_degraded: true\nrules:\n{rules}"
    ))
    .unwrap()
}

fn rule(name: &str, kind: &str, extra: &str) -> String {
    format!("  - name: {name}\n    verdict: allow\n    actor_role: service\n    operation_kind: {kind}\n{extra}")
}

fn request(world: &str, op: &str, kind: &str, name: &str, resource: &str) -> Value {
    let id = format!("env-authority_request-{op}");
    json!({
        "envelope_id": id,
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "authority_request",
        "created_at": "2026-10-04T12:00:00Z", "created_by": "cognate",
        "scope": {"evaluation_context": "cognate-authority_request", "world_ref": world},
        "boundary_record": {
            "scope": "authority request for one Cognate operation",
            "included_sections": ["authority", "references", "states", "transformations"],
            "excluded_sections": [], "known_omissions": ["payload content is not carried"],
            "unknowns": [], "redactions": [], "compression_notes": [],
            "out_of_scope_entities": [], "classification": "internal", "limitations": []
        },
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}")],
        "validation_status": "valid", "lineage_refs": [],
        "provenance": [{
            "provenance_id": format!("prov-{op}"), "source_system_refs": ["cognate"],
            "producer_refs": ["cognate"], "production_method": "governed_operation",
            "created_at": "2026-10-04T12:00:00Z"
        }],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": "actor:alice"}],
        "transformations": [{"transformation_id": "tr-1", "transformation_type": "capability_invocation"}],
        "references": [{
            "ref_id": "ref-resource-1", "ref_type": "artifact_id", "target_uri_or_id": resource,
            "availability_status": "available", "integrity_status": "verifiable"
        }],
        "states": [{"state_id": "st-1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": {
                "operation_id": op, "correlation_id": "corr-1",
                "operation_kind": kind, "operation_name": name, "resource_id": resource
            }
        }
    })
}

fn caller() -> Actor {
    Actor {
        actor_id: "cognate-service".into(),
        role: ActorRole::Service,
    }
}

struct Fixture {
    root: tempfile::TempDir,
    bundle: AuthorityPolicyBundle,
    engine: PolicyAuthorityEngine,
    worlds: WorldRegistry,
    world: String,
}

fn fixture(rules: &str) -> Fixture {
    let (worlds, world) = world_registry();
    let bundle = bundle(rules);
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    Fixture {
        root: tempfile::tempdir().unwrap(),
        bundle,
        engine,
        worlds,
        world,
    }
}

impl Fixture {
    fn service(&self) -> CepAuthorityService<'_> {
        CepAuthorityService {
            engine: &self.engine,
            bundle: &self.bundle,
            worlds: &self.worlds,
            root: self.root.path(),
            approval_ttl: time::Duration::hours(24),
            criteria: Default::default(),
        }
    }
}

use sea_forge_ledger::signing::{sign_bytes, verify_signature, SigningKey, VerifyingKey};
use sea_forge_ledger::types::{
    entry_hash, hash_canonical, payload_hash, stream_root, verify_proof, MmrState,
};
use sea_forge_ledger::{LedgerCheckpoint, LedgerEntry, MerkleProof};

const GOLDEN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/authority-decision-proof-v1.json"
);
const KEY_ID: &str = "golden-key-v1";

fn golden_key() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

fn other_key() -> SigningKey {
    SigningKey::from_bytes(&[9u8; 32])
}

fn trust(key: &SigningKey) -> Value {
    json!({
        "key_id": KEY_ID,
        "algorithm": "ed25519",
        "public_key": hex::encode(key.verifying_key().to_bytes()),
    })
}

fn sha256_domain(domain: &str, bytes: &[u8]) -> String {
    let mut payload = domain.as_bytes().to_vec();
    payload.push(0);
    payload.extend_from_slice(bytes);
    format!("sha256:{}", hex::encode(Sha256::digest(&payload)))
}

/// One full response bundle for an allowed operation, signed with `key`.
fn produce(key: &SigningKey) -> Value {
    let f = fixture(&rule("allow-actions", "cognate_action", ""));
    let req = request(&f.world, "op-golden", "action", "run.start", "agent.echo");
    let service = f.service();
    let out = service.decide(&req, &caller()).unwrap();
    let proof: DecisionProof = service.prove_decision(&out, key, KEY_ID).unwrap();
    json!({
        "bundle_version": "authority-decision-proof-v1",
        "trust": trust(key),
        "request": req,
        "envelope": out.envelope,
        "proof": proof,
    })
}

/// What Cognate's verifier must check, in the order it must check it. Uses the ledger's own hash functions;
/// the checkpoint preimage is rebuilt here exactly as `checkpoint_canonical_bytes` builds it.
fn verify_bundle(bundle: &Value) -> Result<(), String> {
    let entry: LedgerEntry = serde_json::from_value(bundle["proof"]["entry"].clone())
        .map_err(|e| format!("entry: {e}"))?;
    let checkpoint: LedgerCheckpoint =
        serde_json::from_value(bundle["proof"]["checkpoint"].clone())
            .map_err(|e| format!("checkpoint: {e}"))?;
    let inclusion: MerkleProof = serde_json::from_value(bundle["proof"]["inclusion"].clone())
        .map_err(|e| format!("inclusion: {e}"))?;
    if entry.record_kind != ENVELOPE_KIND {
        return Err("record_kind mismatch".into());
    }
    // Bind the decision to the request the verifier itself holds: the request's canonical hash must be the one
    // the signed envelope commits to, and the entry's first subject must be that request's operation.
    let ext = &bundle["envelope"]["extensions"]["godspeed.authority_decision"];
    if ext["action_request_hash"] != json!(hash_canonical(&bundle["request"]).unwrap()) {
        return Err("request hash mismatch".into());
    }
    if entry.subject_refs.first().map(String::as_str) != ext["operation_id"].as_str()
        || ext["operation_id"]
            != bundle["request"]["extensions"]["godspeed.authority_request"]["operation_id"]
    {
        return Err("operation mismatch".into());
    }
    if entry.canonicalization != "jcs-nfc-v1" || entry.hash_algorithm != "sha256-v1" {
        return Err("unsupported canonicalization".into());
    }
    if bundle["envelope"] != entry.payload {
        return Err("envelope is not the committed payload".into());
    }
    if payload_hash(&entry.payload).unwrap() != entry.payload_hash {
        return Err("payload_hash mismatch".into());
    }
    if entry_hash(&entry).unwrap() != entry.entry_hash {
        return Err("entry_hash mismatch".into());
    }
    let mut preimage = serde_json::to_value(&checkpoint).unwrap();
    preimage.as_object_mut().unwrap().remove("signature");
    preimage.as_object_mut().unwrap().remove("checkpoint_hash");
    let bytes = sea_forge_core::canonical::canonical_json(&preimage).unwrap();
    if sha256_domain("sea-forge/checkpoint/v1", &bytes) != checkpoint.checkpoint_hash {
        return Err("checkpoint_hash mismatch".into());
    }
    let public: [u8; 32] = hex::decode(bundle["trust"]["public_key"].as_str().unwrap())
        .unwrap()
        .try_into()
        .unwrap();
    let verifying = VerifyingKey::from_bytes(&public).unwrap();
    if checkpoint.signing_key_id != bundle["trust"]["key_id"].as_str().unwrap() {
        return Err("checkpoint key id mismatch".into());
    }
    verify_signature(&verifying, &bytes, &checkpoint.signature)
        .map_err(|_| "checkpoint signature invalid".to_string())?;
    let mmr: MmrState =
        serde_json::from_value(bundle["proof"]["mmr"].clone()).map_err(|e| format!("mmr: {e}"))?;
    if stream_root(&mmr).unwrap() != checkpoint.mmr_root {
        return Err("mmr state does not hash to the checkpoint root".into());
    }
    // The proof must be for THIS entry's position, inside the signed leaf count.
    if inclusion.leaf_index != entry.mmr_leaf_index || inclusion.leaf_index >= mmr.leaf_count {
        return Err("inclusion leaf index mismatch".into());
    }
    if !mmr
        .peaks
        .iter()
        .any(|peak| verify_proof(&entry.entry_hash, peak, &inclusion))
    {
        return Err("inclusion proof invalid".into());
    }
    Ok(())
}

#[test]
fn envelope_is_committed_proven_and_binds_the_request() {
    let b = produce(&golden_key());
    verify_bundle(&b).unwrap();
    let ext = &b["envelope"]["extensions"]["godspeed.authority_decision"];
    assert_eq!(
        ext["action_request_hash"],
        json!(hash_canonical(&b["request"]).unwrap())
    );
    // The test bundle resolves no identity binding, so the fact is an explicit null, not an omission.
    assert!(ext
        .as_object()
        .unwrap()
        .contains_key("identity_binding_hash"));
    assert_eq!(b["proof"]["entry"]["record_kind"], ENVELOPE_KIND);
    let subjects = b["proof"]["entry"]["subject_refs"].as_array().unwrap();
    assert_eq!(subjects[0], "op-golden");
    assert_eq!(subjects[1], ext["ledger_entry"]);
}

#[test]
fn redelivery_returns_the_committed_envelope_not_a_rebuilt_one() {
    let f = fixture(&rule("allow-actions", "cognate_action", ""));
    let req = request(
        &f.world,
        "op-redeliver",
        "action",
        "run.start",
        "agent.echo",
    );
    let first = f.service().decide(&req, &caller()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let again = f.service().decide(&req, &caller()).unwrap();
    assert_eq!(first.envelope, again.envelope);
    assert_eq!(
        first.envelope_committed.entry_ulid(),
        again.envelope_committed.entry_ulid()
    );
    let ledger = sea_forge_ledger::LedgerStream::open(
        f.root.path(),
        sea_forge_authority::cep::LEDGER_ID,
        "sea-forge-cep-authority",
    )
    .unwrap();
    let kinds = ledger.read_entries().unwrap();
    assert_eq!(
        kinds
            .iter()
            .filter(|e| e.record_kind == ENVELOPE_KIND)
            .count(),
        1
    );
}

#[test]
fn committed_golden_vector_verifies() {
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        let b = produce(&golden_key());
        let text = serde_json::to_string_pretty(&b).unwrap() + "\n";
        // Also printed, so a remote run can hand the fixture back through its log.
        println!("GOLDEN_BEGIN\n{text}GOLDEN_END");
        std::fs::write(GOLDEN, text).unwrap();
    }
    let raw =
        std::fs::read_to_string(GOLDEN).expect("golden vector missing; run with UPDATE_GOLDEN=1");
    let b: Value = serde_json::from_str(&raw).unwrap();
    verify_bundle(&b).unwrap();
    assert_eq!(b["trust"], trust(&golden_key()));
    assert_eq!(
        b["envelope"]["extensions"]["godspeed.authority_decision"]["action_request_hash"],
        json!(hash_canonical(&b["request"]).unwrap())
    );
}

#[test]
fn altered_envelope_field_breaks_the_payload_hash() {
    let mut b = produce(&golden_key());
    b["proof"]["entry"]["payload"]["extensions"]["godspeed.authority_decision"]["decision"] =
        json!("deny");
    b["envelope"] = b["proof"]["entry"]["payload"].clone();
    assert_eq!(verify_bundle(&b).unwrap_err(), "payload_hash mismatch");
}

#[test]
fn altered_inclusion_hash_fails_verification() {
    let mut b = produce(&golden_key());
    // The decision and its envelope are two leaves, so the path has exactly one sibling.
    b["proof"]["inclusion"]["proof_hashes"][0] = json!(format!("sha256:{}", "0".repeat(64)));
    assert_eq!(verify_bundle(&b).unwrap_err(), "inclusion proof invalid");
    let mut d = produce(&golden_key());
    d["proof"]["mmr"]["peaks"][0] = json!(format!("sha256:{}", "2".repeat(64)));
    assert_eq!(
        verify_bundle(&d).unwrap_err(),
        "mmr state does not hash to the checkpoint root"
    );
    let mut c = produce(&golden_key());
    c["proof"]["checkpoint"]["mmr_root"] = json!(format!("sha256:{}", "1".repeat(64)));
    assert_eq!(verify_bundle(&c).unwrap_err(), "checkpoint_hash mismatch");
}

#[test]
fn checkpoint_signed_by_another_key_fails_the_signature() {
    let mut b = produce(&golden_key());
    // Re-sign the same checkpoint preimage with a different key: hash still matches, signature must not.
    let mut preimage = b["proof"]["checkpoint"].clone();
    preimage.as_object_mut().unwrap().remove("signature");
    preimage.as_object_mut().unwrap().remove("checkpoint_hash");
    let bytes = sea_forge_core::canonical::canonical_json(&preimage).unwrap();
    b["proof"]["checkpoint"]["signature"] = json!(sign_bytes(&other_key(), &bytes));
    assert_eq!(
        verify_bundle(&b).unwrap_err(),
        "checkpoint signature invalid"
    );
    // And a bundle produced wholly by the other key fails against the pinned golden key.
    let mut c = produce(&other_key());
    c["trust"] = trust(&golden_key());
    assert_eq!(
        verify_bundle(&c).unwrap_err(),
        "checkpoint signature invalid"
    );
}

#[test]
fn a_changed_request_does_not_verify_against_the_committed_hash() {
    let mut b = produce(&golden_key());
    b["request"]["extensions"]["godspeed.authority_request"]["resource_id"] = json!("agent.other");
    assert_eq!(verify_bundle(&b).unwrap_err(), "request hash mismatch");
    // A request for another operation whose hash was also swapped in is caught by the operation binding.
    let mut c = produce(&golden_key());
    c["request"]["extensions"]["godspeed.authority_request"]["operation_id"] = json!("op-other");
    c["envelope"]["extensions"]["godspeed.authority_decision"]["action_request_hash"] =
        json!(hash_canonical(&c["request"]).unwrap());
    assert!(verify_bundle(&c).is_err());
}

#[test]
fn an_inclusion_proof_for_another_position_is_refused() {
    let mut b = produce(&golden_key());
    let honest = b["proof"]["inclusion"]["leaf_index"].as_u64().unwrap();
    assert_eq!(honest, 1, "the envelope is the second leaf");
    b["proof"]["inclusion"]["leaf_index"] = json!(3);
    assert_eq!(
        verify_bundle(&b).unwrap_err(),
        "inclusion leaf index mismatch"
    );
}

#[test]
fn a_request_whose_envelope_would_be_refused_leaves_no_decision_behind() {
    let f = fixture(&rule("allow-actions", "cognate_action", ""));
    let mut req = request(&f.world, "op-secret", "action", "run.start", "agent.echo");
    // The envelope copies `transformations`; the ledger's redaction policy refuses this sentinel.
    req["transformations"][0]["transformation_id"] = json!("password-reset");
    assert!(f.service().decide(&req, &caller()).is_err());
    let ledger = sea_forge_ledger::LedgerStream::open(
        f.root.path(),
        sea_forge_authority::cep::LEDGER_ID,
        "sea-forge-cep-authority",
    )
    .unwrap();
    assert!(
        !ledger
            .read_entries()
            .unwrap()
            .iter()
            .any(|e| e.record_kind == "authority_decision" || e.record_kind == ENVELOPE_KIND),
        "a refused request must not commit a decision"
    );
}

fn bound_bundle_yaml() -> String {
    format!(
        "version: \"0.1\"\nallow_degraded: true\nidentity_bindings:\n  - principal: cognate-service\n    actor_type: service\n    role: service\nrules:\n{}",
        rule("allow-actions", "cognate_action", "")
    )
}

fn service<'a>(
    engine: &'a PolicyAuthorityEngine,
    bundle: &'a AuthorityPolicyBundle,
    worlds: &'a WorldRegistry,
    root: &'a std::path::Path,
) -> CepAuthorityService<'a> {
    CepAuthorityService {
        engine,
        bundle,
        worlds,
        root,
        approval_ttl: time::Duration::hours(24),
        criteria: Default::default(),
    }
}

#[test]
fn replay_seals_the_binding_hash_used_at_evaluation() {
    let with_binding = bound_bundle_yaml();
    let (worlds, world) = world_registry();
    let bound: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(&with_binding).unwrap();
    let engine = PolicyAuthorityEngine::new(bound.clone()).unwrap();
    let root = tempfile::tempdir().unwrap();
    let req = request(&world, "op-binding", "action", "run.start", "agent.echo");
    let first = service(&engine, &bound, &worlds, root.path())
        .decide(&req, &caller())
        .unwrap();
    let ext = |d: &sea_forge_authority::cep::CepDecision| {
        d.envelope["extensions"]["godspeed.authority_decision"]["identity_binding_hash"].clone()
    };
    assert!(
        ext(&first).is_string(),
        "the bound actor has a binding hash"
    );
    // The binding is removed from the bundle; the replay must still seal the evaluated hash.
    let unbound = bundle(&rule("allow-actions", "cognate_action", ""));
    let unbound_engine = PolicyAuthorityEngine::new(unbound.clone()).unwrap();
    let again = service(&unbound_engine, &unbound, &worlds, root.path())
        .decide(&req, &caller())
        .unwrap();
    assert_eq!(ext(&again), ext(&first));
    assert_eq!(first.envelope, again.envelope);
}

#[test]
fn recovery_seals_the_binding_hash_used_at_evaluation() {
    let (worlds, world) = world_registry();
    let bound: AuthorityPolicyBundle =
        sea_forge_core::yaml::from_str(&bound_bundle_yaml()).unwrap();
    let engine = PolicyAuthorityEngine::new(bound.clone()).unwrap();
    let root = tempfile::tempdir().unwrap();
    let req = request(&world, "op-recover", "action", "run.start", "agent.echo");

    // The decision commits under the bound bundle, then the envelope append fails.
    sea_forge_authority::cep::test_seam::fail_next_envelope_append();
    assert!(service(&engine, &bound, &worlds, root.path())
        .decide(&req, &caller())
        .is_err());

    // The retry runs against a bundle without the binding and still seals the evaluated hash.
    let unbound = bundle(&rule("allow-actions", "cognate_action", ""));
    let unbound_engine = PolicyAuthorityEngine::new(unbound.clone()).unwrap();
    let recovered = service(&unbound_engine, &unbound, &worlds, root.path())
        .decide(&req, &caller())
        .unwrap();
    let hash =
        &recovered.envelope["extensions"]["godspeed.authority_decision"]["identity_binding_hash"];
    assert!(
        hash.is_string(),
        "the recovered envelope keeps the bound hash"
    );

    // The bound evaluation of a fresh operation yields the same hash for the same actor.
    let other = tempfile::tempdir().unwrap();
    let reference = service(&engine, &bound, &worlds, other.path())
        .decide(&req, &caller())
        .unwrap();
    assert_eq!(
        hash,
        &reference.envelope["extensions"]["godspeed.authority_decision"]["identity_binding_hash"]
    );
    // Re-delivery returns the sealed envelope.
    let again = service(&unbound_engine, &unbound, &worlds, root.path())
        .decide(&req, &caller())
        .unwrap();
    assert_eq!(again.envelope, recovered.envelope);
}
