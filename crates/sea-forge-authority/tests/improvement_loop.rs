//! Improvement operations (#165): open against a frozen contract, settle from a runner report with a residue,
//! and read the settlement back as a card and a weekly digest.

#![cfg(unix)]

use sea_forge_authority::cep::{CepAuthorityError, CepAuthorityService, SettlementCriteria};
use sea_forge_authority::contract_binding::CONTRACTS_UID_ENV;
use sea_forge_authority::improvement::{self, OpenParams, SettleParams};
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

/// A frozen contract: C1 and C2 mandatory, C3 not.
fn freeze(id: &str, mandatory: &[&str]) -> String {
    let dir = root().join("owner").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    let w = |name: &str, text: String| std::fs::write(dir.join(name), text).unwrap();
    let yn = |c: &str| if mandatory.contains(&c) { "yes" } else { "no" };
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
            &[
                format!(
                    "C1 | tokens fall | {} | empirical | static_ratio(max=0.90) | e",
                    yn("C1")
                ),
                format!(
                    "C2 | no regression | {} | empirical | regression_majority(min=2) | e",
                    yn("C2")
                ),
                format!(
                    "C3 | notes present | {} | structural | fields_present(fields=a;b) | e",
                    yn("C3")
                ),
            ],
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
            &["claim_id", "prediction"],
            &["C1 | tokens fall by at least 10 percent".into()],
        ),
    );
    let m = manifest(&dir).unwrap();
    std::fs::write(dir.join(MANIFEST_FILE), m.text()).unwrap();
    lock_down(&dir);
    m.digest()
}

const RUNNER: &str = "ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12";

fn proposer() -> Actor {
    Actor {
        actor_id: "proposer-1".into(),
        role: ActorRole::Service,
    }
}

fn open_op(c: &Cell, contract: &str, op: &str) -> sea_forge_authority::cep::CepDecision {
    open_with_verifier(c, contract, op, RUNNER).unwrap()
}

fn open_with_verifier(
    c: &Cell,
    contract: &str,
    op: &str,
    verifier: &str,
) -> Result<sea_forge_authority::cep::CepDecision, CepAuthorityError> {
    root();
    with(c, &full_policy(), SettlementCriteria::default(), |s| {
        improvement::open(
            s,
            &OpenParams {
                world_ref: &c.world,
                operation_id: op,
                contract_id: contract,
                scope: &Scope::Owner,
                operation_type: "improve.open",
                stated_class: None,
                condition_receipts: &Default::default(),
                proposer: &proposer().actor_id,
                verifier_sha256: verifier,
            },
        )
    })
}

fn decision_rows(c: &Cell) -> usize {
    sea_forge_ledger::LedgerStream::open(
        c.root.path(),
        sea_forge_authority::cep::LEDGER_ID,
        "sea-forge-cep-authority",
    )
    .unwrap()
    .read_entries()
    .unwrap()
    .len()
}

fn report(contract_sha: &str, verifier: &str, outcomes: &[(&str, &str)]) -> Vec<u8> {
    let rule_outputs: serde_json::Map<String, Value> = outcomes
        .iter()
        .map(|(claim, outcome)| {
            let mut out = json!({"mandatory": *claim != "C3", "outcome": outcome});
            match *claim {
                "C1" => {
                    out["rule"] = json!("static_ratio");
                    out["ratio"] = json!(0.8);
                    out["difference"] = json!(-0.12);
                    out["lower_bound"] = json!(-0.2);
                    out["upper_bound"] = json!(-0.05);
                }
                "C2" => {
                    out["rule"] = json!("regression_majority");
                    out["failing"] = json!(["R7"]);
                    out["pending"] = json!([]);
                }
                _ => {}
            }
            (claim.to_string(), out)
        })
        .collect();
    serde_json::to_vec(&json!({
        "contract_sha256": contract_sha, "verifier_sha256": verifier,
        "baseline": "A", "candidate": "B",
        "arms": {"A": "aaaa111", "B": "bbbb222"},
        "model": "m-1", "agent_cmd": "agent --go", "repository": "cognate",
        "rule_outputs": rule_outputs,
        "results": {
            "A": {"T0": {"0": {"pass": true, "tokens": 100, "seconds": 2.0, "oracle_log_sha256": "11"}}},
            "B": {"T0": {"0": {"pass": true, "tokens": 70, "seconds": 1.5, "oracle_log_sha256": "22"}}},
        },
        "totals": {"tokens": 170, "seconds": 3.5},
    }))
    .unwrap()
}

fn settle_report(
    c: &Cell,
    op: &str,
    evaluator: &str,
    bytes: &[u8],
) -> Result<improvement::Settled, CepAuthorityError> {
    with(c, &full_policy(), SettlementCriteria::default(), |s| {
        improvement::settle(
            s,
            &SettleParams {
                operation_id: op,
                evaluator,
                report: bytes,
                problem_key: "tool-bloat",
                cause_hypothesis: "unused tools inflate context",
                generation: "1",
                owner_minutes: 2.0,
                candidate_digest: None,
            },
        )
    })
}

fn evidence_rows(c: &Cell, op: &str) -> usize {
    let ledger = sea_forge_ledger::LedgerStream::open(
        c.root.path(),
        sea_forge_authority::cep::LEDGER_ID,
        "sea-forge-cep-authority",
    )
    .unwrap();
    ledger
        .read_entries()
        .unwrap()
        .iter()
        .filter(|e| {
            e.record_kind == "evidence_packet"
                && e.subject_refs.get(1).map(String::as_str) == Some(op)
        })
        .count()
}

fn refused(r: Result<improvement::Settled, CepAuthorityError>, code: &str) {
    match r {
        Err(CepAuthorityError::Evidence(m)) => {
            assert!(m.starts_with(code), "wanted {code}, got {m}")
        }
        other => panic!("wanted {code}, got {other:?}"),
    }
}

#[test]
fn a_supporting_report_is_accepted_with_residue_and_a_receipt_digest() {
    let c = cell();
    let digest = freeze("loop-ok", &["C1", "C2"]);
    let d = open_op(&c, "loop-ok", "op-ok");
    assert_eq!(d.decision.verdict, Verdict::Allow);
    let bytes = report(
        &digest,
        RUNNER,
        &[
            ("C1", "supported"),
            ("C2", "supported"),
            ("C3", "unresolved"),
        ],
    );
    let done = settle_report(&c, "op-ok", "evaluator-1", &bytes).unwrap();
    assert_eq!(done.disposition, "accepted");
    let receipt = done.receipt.expect("a final settlement has a receipt");
    assert_eq!(
        receipt.residue_sha256.as_deref(),
        Some(done.residue_sha256.as_str())
    );
    // The digest is of the residue body carried on the packet.
    let body = &done.outcome.envelope["extensions"]["godspeed.settlement_packet"]["residue"];
    assert_eq!(
        sea_forge_core::residue::residue_value_digest(body).unwrap(),
        done.residue_sha256
    );
    assert!(body["prediction"]
        .as_str()
        .unwrap()
        .contains("at least 10 percent"));
    assert_eq!(body["cost"]["tokens_delta"], -30);
    assert_eq!(body["rollback_ref"], "aaaa111");
    assert_eq!(body["candidate_digest"], "bbbb222");
    assert_eq!(
        done.outcome.envelope["extensions"]["godspeed.settlement_packet"]["contract_sha256"],
        digest
    );
}

#[test]
fn a_contradicting_report_is_rejected() {
    let c = cell();
    let digest = freeze("loop-bad", &["C1", "C2"]);
    open_op(&c, "loop-bad", "op-bad");
    let bytes = report(
        &digest,
        RUNNER,
        &[("C1", "supported"), ("C2", "contradicted")],
    );
    let done = settle_report(&c, "op-bad", "evaluator-1", &bytes).unwrap();
    assert_eq!(done.disposition, "rejected");
    assert!(done.outcome.final_status);
    assert!(done.receipt.unwrap().residue_sha256.is_some());
}

#[test]
fn a_report_missing_a_mandatory_claim_is_escalated_not_accepted() {
    let c = cell();
    let digest = freeze("loop-miss", &["C1", "C2"]);
    open_op(&c, "loop-miss", "op-miss");
    // C2 is absent from the report: nothing evidences it.
    let bytes = report(&digest, RUNNER, &[("C1", "supported")]);
    let done = settle_report(&c, "op-miss", "evaluator-1", &bytes).unwrap();
    assert_eq!(done.disposition, "escalated");
    assert!(!done.outcome.final_status);
    assert!(done.receipt.is_none());
    // An unresolved claim is the same: no evidence item.
    let digest = freeze("loop-unres", &["C1", "C2"]);
    open_op(&c, "loop-unres", "op-unres");
    let bytes = report(
        &digest,
        RUNNER,
        &[("C1", "unresolved"), ("C2", "unresolved")],
    );
    let done = settle_report(&c, "op-unres", "evaluator-1", &bytes).unwrap();
    assert_eq!(done.disposition, "escalated");
    assert_eq!(evidence_rows(&c, "op-unres"), 0);
}

#[test]
fn only_mandatory_claims_decide() {
    let c = cell();
    let digest = freeze("loop-opt", &["C1"]);
    open_op(&c, "loop-opt", "op-opt");
    let bytes = report(
        &digest,
        RUNNER,
        &[("C1", "supported"), ("C2", "contradicted")],
    );
    assert_eq!(
        settle_report(&c, "op-opt", "evaluator-1", &bytes)
            .unwrap()
            .disposition,
        "accepted"
    );
    // A contract with no mandatory claim accepts nothing.
    let digest = freeze("loop-none", &[]);
    open_op(&c, "loop-none", "op-none");
    let bytes = report(
        &digest,
        RUNNER,
        &[
            ("C1", "supported"),
            ("C2", "supported"),
            ("C3", "supported"),
        ],
    );
    assert_eq!(
        settle_report(&c, "op-none", "evaluator-1", &bytes)
            .unwrap()
            .disposition,
        "escalated"
    );
}

#[test]
fn a_fabricated_report_with_another_runner_digest_is_refused_and_commits_nothing() {
    let c = cell();
    let digest = freeze("loop-fab", &["C1", "C2"]);
    open_op(&c, "loop-fab", "op-fab");
    let other = "cd34".repeat(16);
    let bytes = report(&digest, &other, &[("C1", "supported"), ("C2", "supported")]);
    refused(
        settle_report(&c, "op-fab", "evaluator-1", &bytes),
        "verifier_digest_mismatch",
    );
    assert_eq!(evidence_rows(&c, "op-fab"), 0);
    // The genuine report still settles afterwards.
    let bytes = report(&digest, RUNNER, &[("C1", "supported"), ("C2", "supported")]);
    assert_eq!(
        settle_report(&c, "op-fab", "evaluator-1", &bytes)
            .unwrap()
            .disposition,
        "accepted"
    );
}

#[test]
fn the_proposer_cannot_evaluate_its_own_proposal() {
    let c = cell();
    let digest = freeze("loop-self", &["C1", "C2"]);
    open_op(&c, "loop-self", "op-self");
    let bytes = report(&digest, RUNNER, &[("C1", "supported"), ("C2", "supported")]);
    refused(
        settle_report(&c, "op-self", "proposer-1", &bytes),
        "evaluator_not_independent",
    );
    assert_eq!(evidence_rows(&c, "op-self"), 0);
}

#[test]
fn a_report_for_another_contract_or_with_an_unknown_claim_is_refused() {
    let c = cell();
    let digest = freeze("loop-other", &["C1", "C2"]);
    open_op(&c, "loop-other", "op-other");
    let wrong = "ee".repeat(32);
    let bytes = report(&wrong, RUNNER, &[("C1", "supported"), ("C2", "supported")]);
    refused(
        settle_report(&c, "op-other", "evaluator-1", &bytes),
        "report_refused",
    );
    let bytes = report(&digest, RUNNER, &[("C1", "supported"), ("C9", "supported")]);
    refused(
        settle_report(&c, "op-other", "evaluator-1", &bytes),
        "report_refused",
    );
    let bytes = report(&digest, RUNNER, &[("C1", "maybe")]);
    refused(
        settle_report(&c, "op-other", "evaluator-1", &bytes),
        "report_refused",
    );
    assert_eq!(evidence_rows(&c, "op-other"), 0);
}

#[test]
fn a_report_with_unknown_token_usage_is_refused_not_zero_filled() {
    let c = cell();
    let digest = freeze("loop-usage", &["C1", "C2"]);
    open_op(&c, "loop-usage", "op-usage");
    let ok = report(&digest, RUNNER, &[("C1", "supported"), ("C2", "supported")]);
    let edits: [fn(&mut Value); 2] = [
        |v| v["totals"]["tokens"] = Value::Null,
        |v| v["results"]["B"]["T0"]["0"]["tokens"] = Value::Null,
    ];
    for edit in edits {
        let mut v: Value = serde_json::from_slice(&ok).unwrap();
        edit(&mut v);
        refused(
            settle_report(
                &c,
                "op-usage",
                "evaluator-1",
                &serde_json::to_vec(&v).unwrap(),
            ),
            "usage_unknown",
        );
    }
    assert_eq!(evidence_rows(&c, "op-usage"), 0);
}

#[test]
fn an_operation_not_opened_against_a_contract_cannot_be_settled_as_an_improvement() {
    let c = cell();
    let digest = freeze("loop-plain", &["C1", "C2"]);
    let bytes = report(&digest, RUNNER, &[("C1", "supported"), ("C2", "supported")]);
    refused(
        settle_report(&c, "never-opened", "evaluator-1", &bytes),
        "not_an_improvement_operation",
    );
}

#[test]
fn an_improvement_operation_cannot_be_settled_on_plain_evidence() {
    let c = cell();
    freeze("loop-plain-settle", &["C1", "C2"]);
    open_op(&c, "loop-plain-settle", "op-plain-settle");
    let evaluator = Actor {
        actor_id: "evaluator-1".into(),
        role: ActorRole::Service,
    };
    with(&c, &full_policy(), SettlementCriteria::default(), |s| {
        for r in [
            s.settle("op-plain-settle", &evaluator).map(|_| ()),
            s.settle_with("op-plain-settle", &evaluator, None)
                .map(|_| ()),
            s.settle_for_receipt("op-plain-settle", &evaluator, None)
                .map(|_| ()),
        ] {
            match r {
                Err(CepAuthorityError::Evidence(m)) => assert!(
                    m.starts_with("improvement_requires_improve_settle"),
                    "got {m}"
                ),
                other => panic!("plain settle of an improvement operation: {other:?}"),
            }
        }
    });
    assert_eq!(evidence_rows(&c, "op-plain-settle"), 0);
}

#[test]
fn a_settled_operation_settles_again_as_a_replay_without_a_second_receipt() {
    let c = cell();
    let digest = freeze("loop-twice", &["C1", "C2"]);
    open_op(&c, "loop-twice", "op-twice");
    let bytes = report(&digest, RUNNER, &[("C1", "supported"), ("C2", "supported")]);
    settle_report(&c, "op-twice", "evaluator-1", &bytes).unwrap();
    let again = settle_report(&c, "op-twice", "evaluator-1", &bytes).unwrap();
    assert!(again.outcome.replayed);
    assert!(again.receipt.is_none());
    assert_eq!(again.disposition, "accepted");
}

#[test]
fn a_settle_retried_after_the_clock_moves_on_still_replays() {
    let c = cell();
    let digest = freeze("loop-late", &["C1", "C2"]);
    open_op(&c, "loop-late", "op-late");
    let bytes = report(&digest, RUNNER, &[("C1", "supported"), ("C2", "supported")]);
    settle_report(&c, "op-late", "evaluator-1", &bytes).unwrap();
    let rows = evidence_rows(&c, "op-late");
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let again = settle_report(&c, "op-late", "evaluator-1", &bytes).unwrap();
    assert!(again.outcome.replayed);
    assert!(again.receipt.is_none());
    assert_eq!(again.disposition, "accepted");
    assert_eq!(evidence_rows(&c, "op-late"), rows);
}

#[test]
fn a_different_report_for_a_settled_operation_is_refused_not_replayed() {
    let c = cell();
    let digest = freeze("loop-diff", &["C1", "C2"]);
    open_op(&c, "loop-diff", "op-diff");
    let bytes = report(&digest, RUNNER, &[("C1", "supported"), ("C2", "supported")]);
    settle_report(&c, "op-diff", "evaluator-1", &bytes).unwrap();
    let rows = evidence_rows(&c, "op-diff");
    let other = report(
        &digest,
        RUNNER,
        &[("C1", "contradicted"), ("C2", "supported")],
    );
    refused(
        settle_report(&c, "op-diff", "evaluator-1", &other),
        "report_refused",
    );
    assert_eq!(evidence_rows(&c, "op-diff"), rows);
}

#[test]
fn a_settlement_without_residue_is_unchanged_for_readers_that_do_not_know_the_field() {
    let c = cell();
    // No improvement: a plain operation settles through the unchanged path.
    let request = serde_json::json!({
        "envelope_id": "env-authority_request-plain",
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "authority_request",
        "created_at": "2026-10-04T12:00:00Z", "created_by": "cognate",
        "scope": {"evaluation_context": "cognate-authority_request", "world_ref": c.world},
        "boundary_record": {"scope": "s", "included_sections": ["authority"], "excluded_sections": [],
            "known_omissions": ["payload not carried"], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": ["prov-plain"], "validation_status": "valid", "lineage_refs": [],
        "provenance": [{"provenance_id": "prov-plain", "source_system_refs": ["cognate"],
            "producer_refs": ["cognate"], "production_method": "governed_operation", "created_at": "2026-10-04T12:00:00Z"}],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": "actor:alice"}],
        "transformations": [{"transformation_id": "tr-plain", "transformation_type": "capability_invocation"}],
        "references": [{"ref_id": "r1", "ref_type": "artifact_id", "target_uri_or_id": "tool.ping",
            "availability_status": "available", "integrity_status": "verifiable"}],
        "states": [{"state_id": "s1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": {"operation_id": "plain", "correlation_id": "corr-1",
                "operation_kind": "action", "operation_name": "run.start", "resource_id": "agent.echo"}
        }
    });
    with(&c, &full_policy(), SettlementCriteria::default(), |s| {
        s.decide(&request, &svc()).unwrap();
    });
    let packet = serde_json::json!({
        "envelope_id": "env-evidence_packet-plain",
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "evidence_packet",
        "created_at": "2026-10-04T12:05:00Z", "created_by": "cognate-realitytrace-adapter",
        "scope": {"evaluation_context": "godspeed-evidence_packet", "world_ref": c.world},
        "boundary_record": {"scope": "e", "included_sections": ["evidence", "questions"],
            "excluded_sections": [], "known_omissions": ["x"], "unknowns": [],
            "redactions": [], "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": ["prov-e"], "validation_status": "valid",
        "lineage_refs": ["env-execution_trace-plain"],
        "provenance": [{"provenance_id": "prov-e", "source_system_refs": ["realitytrace"],
            "producer_refs": ["cognate-realitytrace-adapter"], "production_method": "evidence_packaging", "created_at": "2026-10-04T12:05:00Z"}],
        "questions": [{"question_id": "q-1", "question_form": "Did it reach the state?"}],
        "evidence": [{"evidence_id": "e1", "evidence_type": "test_result", "question_ref": "q-1",
            "target_entity_ref": "concept:runtime_execution", "direction": "supports", "reliability": "high"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.evidence_packet", "profile_version": "1.0.0"},
            "godspeed.evidence_packet": {"operation_id": "plain",
                "authority_decision_ref": "env-authority_decision-plain",
                "execution_trace_ref": "env-execution_trace-plain"}
        }
    });
    let receipt = with(&c, &full_policy(), SettlementCriteria::default(), |s| {
        s.submit_evidence(&packet, &svc()).unwrap();
        s.settle_for_receipt("plain", &svc(), None).unwrap()
    });
    assert_eq!(receipt.status, "settled");
    assert_eq!(receipt.residue_sha256, None);
}

#[test]
fn the_card_shows_each_claim_the_interval_regressions_cost_prediction_and_rollback() {
    let c = cell();
    let digest = freeze("loop-card", &["C1", "C2"]);
    open_op(&c, "loop-card", "op-card");
    let bytes = report(
        &digest,
        RUNNER,
        &[
            ("C1", "supported"),
            ("C2", "contradicted"),
            ("C3", "unresolved"),
        ],
    );
    settle_report(&c, "op-card", "evaluator-1", &bytes).unwrap();
    let card = improvement::read_card(c.root.path(), "op-card").unwrap();
    let page = improvement::render_card(&card);
    for needle in [
        "Operation op-card",
        "**rejected**",
        "| C1 | yes | supported |",
        "paired difference -0.1200, interval [-0.2000, -0.0500]",
        "| C2 | yes | contradicted |",
        "regressions: [R7]",
        "| C3 | no | unresolved |",
        "candidate minus baseline: -30",
        "tokens fall by at least 10 percent",
        "Rollback reference: aaaa111",
        &format!("contract:{digest}"),
    ] {
        assert!(page.contains(needle), "card lacks {needle:?}:\n{page}");
    }
}

#[test]
fn the_digest_collects_the_weeks_cards_and_nothing_from_other_weeks() {
    let c = cell();
    let digest = freeze("loop-week", &["C1", "C2"]);
    open_op(&c, "loop-week", "op-week");
    let bytes = report(&digest, RUNNER, &[("C1", "supported"), ("C2", "supported")]);
    settle_report(&c, "op-week", "evaluator-1", &bytes).unwrap();
    let now = sea_forge_core::timefmt::now();
    let (y, w, _) = now.date().to_iso_week_date();
    let this = format!("{y}-W{w:02}");
    let cards = improvement::week_cards(c.root.path(), &this).unwrap();
    assert_eq!(cards.len(), 1);
    let page = improvement::render_digest(&this, &cards);
    assert!(page.contains("Operation op-week"));
    let other = improvement::week_cards(c.root.path(), "2020-W01").unwrap();
    assert!(other.is_empty());
    assert!(improvement::render_digest("2020-W01", &other).contains("No improvement operation"));
    assert!(improvement::parse_iso_week("2026-W54").is_err());
    assert!(improvement::parse_iso_week("nonsense").is_err());
}

#[test]
fn an_open_retried_after_the_clock_moves_on_replays_the_original_allow() {
    let c = cell();
    freeze("open-late", &["C1"]);
    let first = open_op(&c, "open-late", "op-open-late");
    let rows = decision_rows(&c);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let again = open_op(&c, "open-late", "op-open-late");
    assert_eq!(again.decision, first.decision);
    assert_eq!(again.committed, first.committed);
    assert_eq!(decision_rows(&c), rows);
}

#[test]
fn a_different_open_for_the_same_operation_is_refused_not_replayed() {
    let c = cell();
    freeze("open-diff", &["C1"]);
    open_op(&c, "open-diff", "op-open-diff");
    let rows = decision_rows(&c);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let other = "cd34cd34cd34cd34cd34cd34cd34cd34cd34cd34cd34cd34cd34cd34cd34cd34";
    assert!(open_with_verifier(&c, "open-diff", "op-open-diff", other).is_err());
    assert_eq!(decision_rows(&c), rows);
}
