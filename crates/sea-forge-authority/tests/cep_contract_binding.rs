//! Binding a frozen contract into a CEP allow (#163): the decider resolves it, records `contract:<sha256>`,
//! and settlement refuses a contract that changed afterwards.

#![cfg(unix)]

use sea_forge_authority::cep::{CepAuthorityError, CepAuthorityService, SettlementCriteria};
use sea_forge_authority::contract_binding::{
    resolve_bound_contract_in, ContractClaim, CONTRACTS_UID_ENV,
};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::contract::{manifest, Scope, CONTRACTS_ROOT_ENV, MANIFEST_FILE};
use sea_forge_core::types::{Actor, ActorRole, Verdict};
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::OnceLock;

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";

fn rule(name: &str, kind: &str) -> String {
    format!("  - name: {name}\n    verdict: allow\n    actor_role: service\n    operation_kind: {kind}\n")
}
fn policy(kinds: &[&str]) -> String {
    format!(
        "version: \"0.1\"\nrules:\n{}",
        kinds.iter().map(|k| rule(k, k)).collect::<String>()
    )
}
fn full_policy() -> String {
    policy(&[
        "cognate_action",
        "evidence_mutation",
        "settlement_declaration",
    ])
}

struct Cell {
    root: tempfile::TempDir,
    worlds: WorldRegistry,
    world: String,
}

fn register(worlds: &mut WorldRegistry, name: &str, src: &str) -> String {
    let set = SeaSourceSet {
        entry_uri: "demo.sea".into(),
        files: vec![SourceFile {
            uri: "demo.sea".into(),
            sha256: hex::encode(Sha256::digest(src.as_bytes())),
            content: src.into(),
        }],
    };
    worlds.register_source_set(name, &set).unwrap().to_string()
}

fn cell() -> Cell {
    let mut worlds = WorldRegistry::new();
    let world = register(&mut worlds, "demo", SRC);
    Cell {
        root: tempfile::tempdir().unwrap(),
        worlds,
        world,
    }
}
fn with<T>(
    c: &Cell,
    policy_yaml: &str,
    criteria: SettlementCriteria,
    f: impl FnOnce(&CepAuthorityService<'_>) -> T,
) -> T {
    let bundle: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(policy_yaml).unwrap();
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    let service = CepAuthorityService {
        engine: &engine,
        bundle: &bundle,
        worlds: &c.worlds,
        root: c.root.path(),
        approval_ttl: time::Duration::hours(24),
        criteria,
    };
    f(&service)
}

fn svc() -> Actor {
    Actor {
        actor_id: "cognate-service".into(),
        role: ActorRole::Service,
    }
}
fn auth_request(world: &str, op: &str) -> Value {
    json!({
        "envelope_id": format!("env-authority_request-{op}"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "authority_request",
        "created_at": "2026-10-04T12:00:00Z", "created_by": "cognate",
        "scope": {"evaluation_context": "cognate-authority_request", "world_ref": world},
        "boundary_record": {"scope": "s", "included_sections": ["authority"], "excluded_sections": [],
            "known_omissions": ["payload not carried"], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}")], "validation_status": "valid", "lineage_refs": [],
        "provenance": [{"provenance_id": format!("prov-{op}"), "source_system_refs": ["cognate"],
            "producer_refs": ["cognate"], "production_method": "governed_operation", "created_at": "2026-10-04T12:00:00Z"}],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": "actor:alice"}],
        "transformations": [{"transformation_id": format!("tr-{op}"), "transformation_type": "capability_invocation"}],
        "references": [{"ref_id": "r1", "ref_type": "artifact_id", "target_uri_or_id": "tool.ping",
            "availability_status": "available", "integrity_status": "verifiable"}],
        "states": [{"state_id": "s1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": {"operation_id": op, "correlation_id": "corr-1",
                "operation_kind": "action", "operation_name": "run.start", "resource_id": "agent.echo"}
        }
    })
}

fn item(id: &str, direction: &str, reliability: &str) -> Value {
    json!({"evidence_id": id, "evidence_type": "test_result", "question_ref": "q-1",
           "target_entity_ref": "concept:runtime_execution", "direction": direction, "reliability": reliability})
}

fn packet(world: &str, op: &str, envelope: &str, items: Vec<Value>) -> Value {
    json!({
        "envelope_id": envelope,
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "evidence_packet",
        "created_at": "2026-10-04T12:05:00Z", "created_by": "cognate-realitytrace-adapter",
        "scope": {"evaluation_context": "godspeed-evidence_packet", "world_ref": world},
        "boundary_record": {"scope": "evidence for one operation", "included_sections": ["evidence", "questions"],
            "excluded_sections": [], "known_omissions": ["only RealityTrace-recorded evidence"], "unknowns": [],
            "redactions": [], "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{envelope}")], "validation_status": "valid",
        "lineage_refs": [format!("env-execution_trace-{op}")],
        "provenance": [{"provenance_id": format!("prov-{envelope}"), "source_system_refs": ["realitytrace"],
            "producer_refs": ["cognate-realitytrace-adapter"], "production_method": "evidence_packaging", "created_at": "2026-10-04T12:05:00Z"}],
        "questions": [{"question_id": "q-1", "question_form": "Did the operation reach the declared state?"}],
        "evidence": items,
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.evidence_packet", "profile_version": "1.0.0"},
            "godspeed.evidence_packet": {"operation_id": op,
                "authority_decision_ref": format!("env-authority_decision-{op}"),
                "execution_trace_ref": format!("env-execution_trace-{op}")}
        }
    })
}

fn submit(c: &Cell, p: &Value) -> Result<(), CepAuthorityError> {
    with(c, &full_policy(), SettlementCriteria::default(), |s| {
        s.submit_evidence(p, &svc()).map(|_| ())
    })
}

fn settle(
    c: &Cell,
    op: &str,
) -> Result<sea_forge_authority::cep::SettlementOutcome, CepAuthorityError> {
    with(c, &full_policy(), SettlementCriteria::default(), |s| {
        s.settle(op, &svc())
    })
}

// ---- contracts ------------------------------------------------------------------------------------------

fn table(kind: &str, extra: &str, header: &[&str], rows: &[String]) -> String {
    let sep = vec!["---"; header.len()].join("|");
    let body: String = rows.iter().map(|r| format!("| {r} |\n")).collect();
    format!(
        "---\ntype: {kind}\n{extra}---\n| {} |\n|{sep}|\n{body}",
        header.join(" | ")
    )
}

/// The frozen decision-class policy for tests: both operation names these tests use are two-way with no conditions.
/// Frozen directories must not be group- or other-writable whatever the umask of the machine running the tests.
fn lock_down(dir: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    for f in std::fs::read_dir(dir).unwrap() {
        std::fs::set_permissions(f.unwrap().path(), std::fs::Permissions::from_mode(0o644))
            .unwrap();
    }
}

fn write_policy(root: &std::path::Path) {
    let dir = root.join("policy");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("decision-classes.md"),
        "---\ntype: godspeed-decision-classes\n---\n\n| operation | blast_radius | automatic_when | owner_when |\n|---|---|---|---|\n| run.start | contained | none | never |\n| improve.open | contained | none | never |\n",
    )
    .unwrap();
    let m = manifest(&dir).unwrap();
    std::fs::write(dir.join(MANIFEST_FILE), m.text()).unwrap();
    lock_down(&dir);
}

/// One contracts root for the whole test binary, owned by the current user, so the environment is set once.
fn root() -> &'static PathBuf {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap().keep();
        let uid = std::fs::metadata(&dir).unwrap().uid();
        std::env::set_var(CONTRACTS_ROOT_ENV, &dir);
        std::env::set_var(CONTRACTS_UID_ENV, uid.to_string());
        write_policy(&dir);
        dir
    })
}

fn uid() -> u32 {
    std::fs::metadata(root()).unwrap().uid()
}

/// Write a frozen contract `id` under the owner scope; returns its directory and digest.
fn freeze(id: &str) -> (PathBuf, String) {
    let dir = root().join("owner").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    let w = |name: &str, text: String| std::fs::write(dir.join(name), text).unwrap();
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
            &["C1 | s | yes | empirical | static_ratio(max=0.90) | e".into()],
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
            &["C1 | y".into()],
        ),
    );
    let m = manifest(&dir).unwrap();
    std::fs::write(dir.join(MANIFEST_FILE), m.text()).unwrap();
    lock_down(&dir);
    (dir, m.digest())
}

fn with_contract(mut request: Value, contract_ref: Value) -> Value {
    request["extensions"]["godspeed.authority_request"]["contract_ref"] = contract_ref;
    request
}

fn decide(c: &Cell, request: &Value) -> sea_forge_authority::cep::CepDecision {
    with(c, &full_policy(), SettlementCriteria::default(), |s| {
        s.decide(request, &svc()).unwrap()
    })
}

fn contract_refs(d: &sea_forge_authority::cep::CepDecision) -> Vec<&String> {
    d.decision
        .policy_refs
        .iter()
        .filter(|r| r.starts_with("contract:"))
        .collect()
}

fn assert_unbound(c: &Cell, op: &str, contract_ref: Value) {
    root();
    let d = decide(c, &with_contract(auth_request(&c.world, op), contract_ref));
    assert_eq!(d.decision.verdict, Verdict::Deny);
    assert_eq!(
        d.decision.reason_codes,
        vec!["contract_unbound".to_string()]
    );
    assert!(contract_refs(&d).is_empty());
    assert_eq!(
        d.envelope["extensions"]["godspeed.authority_decision"]["decision"],
        "deny"
    );
}

#[test]
fn an_allow_binds_the_frozen_contract_digest() {
    root();
    let c = cell();
    let (_, digest) = freeze("bind-ok");
    let d = decide(
        &c,
        &with_contract(
            auth_request(&c.world, "op-bind"),
            json!({"id": "bind-ok", "sha256": digest}),
        ),
    );
    assert_eq!(d.decision.verdict, Verdict::Allow);
    assert_eq!(contract_refs(&d), vec![&format!("contract:{digest}")]);
    assert!(d
        .decision
        .policy_refs
        .iter()
        .any(|r| r.starts_with("settlement-criteria:")));
}

#[test]
fn an_operation_without_a_contract_binds_none() {
    root();
    let c = cell();
    let d = decide(&c, &auth_request(&c.world, "op-plain"));
    assert_eq!(d.decision.verdict, Verdict::Allow);
    assert!(contract_refs(&d).is_empty());
}

#[test]
fn a_file_changed_after_the_allow_makes_settlement_refuse() {
    root();
    let c = cell();
    let (dir, digest) = freeze("bind-change");
    let op = "op-change";
    decide(
        &c,
        &with_contract(
            auth_request(&c.world, op),
            json!({"id": "bind-change", "sha256": digest}),
        ),
    );
    submit(
        &c,
        &packet(
            &c.world,
            op,
            "env-evidence_packet-change",
            vec![item("ev-1", "supports", "medium")],
        ),
    )
    .unwrap();
    // Untouched: it settles.
    let untouched = settle(&c, op).unwrap();
    assert_eq!(untouched.status, "settled");

    let op2 = "op-change-2";
    decide(
        &c,
        &with_contract(
            auth_request(&c.world, op2),
            json!({"id": "bind-change", "sha256": digest}),
        ),
    );
    submit(
        &c,
        &packet(
            &c.world,
            op2,
            "env-evidence_packet-change-2",
            vec![item("ev-2", "supports", "medium")],
        ),
    )
    .unwrap();
    let tasks = dir.join("tasks.md");
    let mut text = std::fs::read_to_string(&tasks).unwrap();
    text.push_str("| T99 | tampered |\n");
    std::fs::write(&tasks, text).unwrap();
    match settle(&c, op2) {
        Err(CepAuthorityError::Evidence(m)) => {
            assert!(m.starts_with("contract_digest_mismatch"), "{m}")
        }
        other => panic!("expected contract_digest_mismatch, got {other:?}"),
    }
}

#[test]
fn a_wrong_claimed_digest_is_denied() {
    let c = cell();
    freeze("bind-wrong");
    assert_unbound(
        &c,
        "op-wrong",
        json!({"id": "bind-wrong", "sha256": "0".repeat(64)}),
    );
}

#[test]
fn dotdot_absolute_and_unknown_ids_are_denied() {
    let c = cell();
    let (_, digest) = freeze("bind-path");
    for (n, id) in ["../owner/bind-path", "/etc", "..", "no-such-contract"]
        .iter()
        .enumerate()
    {
        assert_unbound(
            &c,
            &format!("op-path-{n}"),
            json!({"id": id, "sha256": digest}),
        );
    }
}

#[test]
fn malformed_and_client_scoped_references_are_denied() {
    let c = cell();
    let (_, digest) = freeze("bind-shape");
    assert_unbound(&c, "op-shape-1", json!("bind-shape"));
    assert_unbound(&c, "op-shape-2", json!({"id": "bind-shape"}));
    assert_unbound(
        &c,
        "op-shape-3",
        json!({"id": "bind-shape", "scope": "client:acme", "sha256": digest}),
    );
}

#[test]
fn a_file_owned_by_another_account_is_not_bound() {
    root();
    let (_, digest) = freeze("bind-owner");
    let claim = ContractClaim {
        id: "bind-owner".into(),
        scope: Scope::Owner,
        sha256: digest,
    };
    // The files belong to this user; the contracts account is taken to be a different uid.
    assert!(resolve_bound_contract_in(root(), uid(), &claim).is_ok());
    let err = resolve_bound_contract_in(root(), uid() + 1, &claim).unwrap_err();
    assert!(err.to_string().contains("owned by uid"), "{err}");
}
