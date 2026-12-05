//! A missing decision-class policy makes every improvement operation owner class (#169, fail closed).

#![cfg(unix)]

use sea_forge_authority::cep::{CepAuthorityService, SettlementCriteria};
use sea_forge_authority::contract_binding::CONTRACTS_UID_ENV;
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::contract::{manifest, CONTRACTS_ROOT_ENV, MANIFEST_FILE};
use sea_forge_core::types::{Actor, ActorRole, Verdict};
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::os::unix::fs::MetadataExt;

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";
const OPEN: &str = "version: \"0.1\"\nrules:\n  \
  - name: open\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n";

fn table(kind: &str, extra: &str, header: &[&str], rows: &[String]) -> String {
    format!(
        "---\ntype: {kind}\n{extra}---\n\n| {} |\n|{}|\n{}",
        header.join(" | "),
        header.iter().map(|_| "---").collect::<Vec<_>>().join("|"),
        rows.iter()
            .map(|r| format!("| {r} |\n"))
            .collect::<String>()
    )
}

/// Frozen directories must not be group- or other-writable whatever the umask of the machine running the tests.
fn lock_down(dir: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    for f in std::fs::read_dir(dir).unwrap() {
        std::fs::set_permissions(f.unwrap().path(), std::fs::Permissions::from_mode(0o644))
            .unwrap();
    }
}

#[test]
fn no_policy_file_escalates_everything() {
    let dir = tempfile::tempdir().unwrap().keep();
    let uid = std::fs::metadata(&dir).unwrap().uid();
    std::env::set_var(CONTRACTS_ROOT_ENV, &dir);
    std::env::set_var(CONTRACTS_UID_ENV, uid.to_string());
    let c = dir.join("owner").join("gate");
    std::fs::create_dir_all(&c).unwrap();
    let w = |n: &str, t: String| std::fs::write(c.join(n), t).unwrap();
    w(
        "criteria.md",
        table(
            "godspeed-contract-criteria",
            "contract_version: 1\n",
            &[
                "claim_id",
                "statement",
                "mandatory",
                "ground",
                "rule",
                "evidence",
            ],
            &["G1 | s | yes | structural | fields_present(fields=a;b) | e".into()],
        ),
    );
    let t: Vec<String> = (0..30).map(|i| format!("T{i} | c{i}")).collect();
    w(
        "tasks.md",
        table("godspeed-contract-tasks", "", &["task_id", "input"], &t),
    );
    w(
        "regression.md",
        table(
            "godspeed-contract-regression",
            "",
            &["task_id", "input"],
            &["R | x".into()],
        ),
    );
    w(
        "prediction.md",
        table(
            "godspeed-contract-prediction",
            "",
            &["claim_id", "p"],
            &["G1 | y".into()],
        ),
    );
    let m = manifest(&c).unwrap();
    std::fs::write(c.join(MANIFEST_FILE), m.text()).unwrap();
    lock_down(&c);

    let mut worlds = WorldRegistry::new();
    let set = SeaSourceSet {
        entry_uri: "demo.sea".into(),
        files: vec![SourceFile {
            uri: "demo.sea".into(),
            sha256: hex::encode(Sha256::digest(SRC.as_bytes())),
            content: SRC.into(),
        }],
    };
    let world = worlds
        .register_source_set("demo", &set)
        .unwrap()
        .to_string();
    let root = tempfile::tempdir().unwrap();
    let bundle: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(OPEN).unwrap();
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    let service = CepAuthorityService {
        engine: &engine,
        bundle: &bundle,
        worlds: &worlds,
        root: root.path(),
        approval_ttl: time::Duration::hours(24),
        criteria: SettlementCriteria::default(),
    };
    let req = json!({
        "envelope_id": "env-authority_request-op-1",
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "authority_request",
        "created_at": "2026-10-04T12:00:00Z", "created_by": "cognate",
        "scope": {"evaluation_context": "cognate-authority_request", "world_ref": world},
        "boundary_record": {"scope": "s", "included_sections": ["authority"], "excluded_sections": [],
            "known_omissions": ["payload not carried"], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": ["prov-1"], "validation_status": "valid", "lineage_refs": [],
        "provenance": [{"provenance_id": "prov-1", "source_system_refs": ["cognate"],
            "producer_refs": ["cognate"], "production_method": "governed_operation", "created_at": "2026-10-04T12:00:00Z"}],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": "actor:alice"}],
        "transformations": [{"transformation_id": "tr-1", "transformation_type": "capability_invocation"}],
        "references": [{"ref_id": "r1", "ref_type": "artifact_id", "target_uri_or_id": "tool.ping",
            "availability_status": "available", "integrity_status": "verifiable"}],
        "states": [{"state_id": "s1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": {
                "operation_id": "op-1", "correlation_id": "corr-1", "operation_kind": "action",
                "operation_name": "run.start", "resource_id": "agent.echo", "operation_type": "test_addition",
                "contract_ref": {"id": "gate", "sha256": m.digest()}
            }
        }
    });
    let d = service
        .decide(
            &req,
            &Actor {
                actor_id: "cognate-service".into(),
                role: ActorRole::Service,
            },
        )
        .unwrap();
    assert_eq!(d.decision.verdict, Verdict::Escalate);
    assert_eq!(d.decision.reason_codes, vec!["owner_class"]);
}
