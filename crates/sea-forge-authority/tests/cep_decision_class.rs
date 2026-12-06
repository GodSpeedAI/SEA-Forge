//! Decision triage (#169): triage only raises. An allow of an improvement operation stands only when the
//! frozen decision-class policy classes it two-way and every automatic condition is a settled claim in the
//! same scope; everything else escalates `owner_class`. A deny is never changed.

#![cfg(unix)]

use sea_forge_authority::cep::{CepAuthorityService, CepDecision, SettlementCriteria};
use sea_forge_authority::contract_binding::CONTRACTS_UID_ENV;
use sea_forge_authority::improvement::{self, OpenExtra, OpenParams, SettleParams};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::contract::{manifest, Scope, CONTRACTS_ROOT_ENV, MANIFEST_FILE};
use sea_forge_core::types::{Actor, ActorRole};
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::OnceLock;

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";
const OPEN: &str = "version: \"0.1\"\nrules:\n  \
  - name: open\n    verdict: allow\n    actor_role: service\n    operation_kind: cognate_action\n  \
  - name: evidence\n    verdict: allow\n    actor_role: service\n    operation_kind: evidence_mutation\n  \
  - name: settle\n    verdict: allow\n    actor_role: service\n    operation_kind: settlement_declaration\n  \
  - name: approvers\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n";
const NO_RULES: &str = "version: \"0.1\"\nrules: []\n";
const RUNNER: &str = "ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12ab12";

struct Cell {
    root: tempfile::TempDir,
    worlds: WorldRegistry,
    world: String,
}

fn cell() -> Cell {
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
    Cell {
        root: tempfile::tempdir().unwrap(),
        worlds,
        world,
    }
}

fn with<T>(c: &Cell, policy: &str, f: impl FnOnce(&CepAuthorityService<'_>) -> T) -> T {
    let bundle: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(policy).unwrap();
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    let service = CepAuthorityService {
        engine: &engine,
        bundle: &bundle,
        worlds: &c.worlds,
        root: c.root.path(),
        approval_ttl: time::Duration::hours(24),
        criteria: SettlementCriteria::default(),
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
    format!(
        "---\ntype: {kind}\n{extra}---\n\n| {} |\n|{}|\n{}",
        header.join(" | "),
        header.iter().map(|_| "---").collect::<Vec<_>>().join("|"),
        rows.iter()
            .map(|r| format!("| {r} |\n"))
            .collect::<String>()
    )
}

const POLICY: &str = "---\ntype: godspeed-decision-classes\n---\n\n| operation | blast_radius | automatic_when | owner_when |\n|---|---|---|---|\n\
| test_addition | contained | ci_green | never |\n\
| tool_pruning | local | ci_green, regression_passed | never |\n\
| data_deletion | irreversible | none | always |\n\
| library_activate | local | ci_green | never |\n\
| improve.open | contained | none | never |\n";

fn freeze_dir(dir: &std::path::Path) -> String {
    let m = manifest(dir).unwrap();
    std::fs::write(dir.join(MANIFEST_FILE), m.text()).unwrap();
    lock_down(dir);
    m.digest()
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

fn root() -> &'static PathBuf {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap().keep();
        let uid = std::fs::metadata(&dir).unwrap().uid();
        std::env::set_var(CONTRACTS_ROOT_ENV, &dir);
        std::env::set_var(CONTRACTS_UID_ENV, uid.to_string());
        let p = dir.join("policy");
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("decision-classes.md"), POLICY).unwrap();
        freeze_dir(&p);
        dir
    })
}

fn policy_digest() -> String {
    manifest(&root().join("policy")).unwrap().digest()
}

/// A frozen owner contract whose claims are `claims` (all mandatory, structural rule).
fn freeze(id: &str, claims: &[&str]) -> String {
    let dir = root().join("owner").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    let w = |name: &str, text: String| std::fs::write(dir.join(name), text).unwrap();
    let rows: Vec<String> = claims
        .iter()
        .map(|c| format!("{c} | s | yes | structural | fields_present(fields=a;b) | e"))
        .collect();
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
            &rows,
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
            &[format!("{} | y", claims[0])],
        ),
    );
    freeze_dir(&dir)
}

/// Settle an improvement operation whose claims are `claims`, all supported; returns its packet's ledger entry.
fn settled_packet(c: &Cell, contract: &str, claims: &[&str], op: &str) -> String {
    settled_packet_with(c, contract, claims, op, &OpenExtra::default())
}

fn settled_packet_with(
    c: &Cell,
    contract: &str,
    claims: &[&str],
    op: &str,
    extra: &OpenExtra<'_>,
) -> String {
    root();
    let digest = freeze(contract, claims);
    let proposer = "proposer-1";
    let d = with(c, OPEN, |s| {
        improvement::open_with(
            s,
            &OpenParams {
                world_ref: &c.world,
                operation_id: op,
                contract_id: contract,
                scope: &Scope::Owner,
                operation_type: "improve.open",
                stated_class: None,
                condition_receipts: &Default::default(),
                proposer,
                verifier_sha256: RUNNER,
            },
            extra,
        )
        .unwrap()
    });
    assert_eq!(
        d.decision.verdict,
        sea_forge_core::types::Verdict::Allow,
        "{d:?}"
    );
    let outcomes: serde_json::Map<String, Value> = claims
        .iter()
        .map(|c| {
            (
                c.to_string(),
                json!({"mandatory": true, "outcome": "supported"}),
            )
        })
        .collect();
    let bytes = serde_json::to_vec(&json!({
        "contract_sha256": digest, "verifier_sha256": RUNNER,
        "baseline": "A", "candidate": "B", "arms": {"A": "aaaa111", "B": "bbbb222"},
        "model": "m-1", "agent_cmd": "agent --go", "repository": "cognate",
        "rule_outputs": outcomes,
        "results": {
            "A": {"T0": {"0": {"pass": true, "tokens": 100, "seconds": 2.0, "oracle_log_sha256": "11"}}},
            "B": {"T0": {"0": {"pass": true, "tokens": 70, "seconds": 1.5, "oracle_log_sha256": "22"}}},
        },
        "totals": {"tokens": 170, "seconds": 3.5},
    }))
    .unwrap();
    let done = with(c, OPEN, |s| {
        improvement::settle(
            s,
            &SettleParams {
                operation_id: op,
                evaluator: "evaluator-1",
                report: &bytes,
                problem_key: "p",
                cause_hypothesis: "h",
                generation: "1",
                owner_minutes: 1.0,
                candidate_digest: None,
            },
        )
        .unwrap()
    });
    assert_eq!(done.disposition, "accepted");
    done.receipt.unwrap().ledger_entry
}

/// An authority request for operation type `ty`, bound to the frozen contract `gate`.
fn request(c: &Cell, op: &str, ty: &str, extra: Value) -> Value {
    let digest = freeze_once("gate");
    let mut ext = json!({
        "operation_id": op, "correlation_id": "corr-1", "operation_kind": "action",
        "operation_name": "run.start", "resource_id": "agent.echo", "operation_type": ty,
        "contract_ref": {"id": "gate", "sha256": digest},
    });
    for (k, v) in extra.as_object().unwrap() {
        ext[k] = v.clone();
    }
    json!({
        "envelope_id": format!("env-authority_request-{op}"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "authority_request",
        "created_at": "2026-10-04T12:00:00Z", "created_by": "cognate",
        "scope": {"evaluation_context": "cognate-authority_request", "world_ref": c.world},
        "boundary_record": {"scope": "s", "included_sections": ["authority"], "excluded_sections": [],
            "known_omissions": ["payload not carried"], "unknowns": [], "redactions": [],
            "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}")], "validation_status": "valid",
        "lineage_refs": extra.get("lineage").cloned().unwrap_or(json!([])),
        "provenance": [{"provenance_id": format!("prov-{op}"), "source_system_refs": ["cognate"],
            "producer_refs": ["cognate"], "production_method": "governed_operation", "created_at": "2026-10-04T12:00:00Z"}],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": "actor:alice"}],
        "transformations": [{"transformation_id": format!("tr-{op}"), "transformation_type": "capability_invocation"}],
        "references": [{"ref_id": "r1", "ref_type": "artifact_id", "target_uri_or_id": "tool.ping",
            "availability_status": "available", "integrity_status": "verifiable"}],
        "states": [{"state_id": "s1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": ext
        }
    })
}

fn freeze_once(id: &str) -> String {
    static GATE: OnceLock<String> = OnceLock::new();
    assert_eq!(id, "gate");
    GATE.get_or_init(|| freeze("gate", &["G1"])).clone()
}

fn decide(c: &Cell, policy: &str, req: &Value) -> CepDecision {
    root();
    with(c, policy, |s| s.decide(req, &svc()).unwrap())
}

fn reasons(d: &CepDecision) -> Vec<String> {
    d.decision.reason_codes.clone()
}

use sea_forge_core::types::Verdict;

#[test]
fn an_operation_not_in_the_policy_escalates_owner_class() {
    let c = cell();
    let d = decide(&c, OPEN, &request(&c, "op-unknown", "mystery", json!({})));
    assert_eq!(d.decision.verdict, Verdict::Escalate);
    assert_eq!(reasons(&d), vec!["owner_class"]);
    assert!(d
        .decision
        .policy_refs
        .contains(&format!("decision-classes:{}", policy_digest())));
}

#[test]
fn a_two_way_class_with_its_conditions_settled_is_automatic() {
    let c = cell();
    let e = settled_packet(&c, "proof-a", &["ci_green"], "op-proof-a");
    let req = request(
        &c,
        "op-auto",
        "test_addition",
        json!({"condition_receipts": {"ci_green": e}}),
    );
    let d = decide(&c, OPEN, &req);
    assert_eq!(
        d.decision.verdict,
        Verdict::Allow,
        "{:?}",
        d.decision.reason
    );
    assert!(d.decision.policy_refs.contains(&"class:auto".to_string()));
    assert!(d
        .decision
        .policy_refs
        .contains(&format!("decision-classes:{}", policy_digest())));

    // The week's digest lists it.
    let now = sea_forge_core::timefmt::now().to_offset(time::UtcOffset::UTC);
    let (y, w, _) = now.date().to_iso_week_date();
    let autos = improvement::week_auto_decisions(c.root.path(), &format!("{y}-W{w:02}")).unwrap();
    let hit = autos
        .iter()
        .find(|a| a.operation_id == "op-auto")
        .expect("listed");
    assert_eq!(hit.operation_type, "test_addition");
    assert_eq!(hit.scope, "owner");
    assert_eq!(hit.policy, policy_digest());
    assert!(improvement::render_week("w", &[], &autos).contains("op-auto"));
}

#[test]
fn one_unmet_condition_escalates() {
    let c = cell();
    let e = settled_packet(&c, "proof-b", &["ci_green"], "op-proof-b");
    // tool_pruning also needs regression_passed.
    let req = request(
        &c,
        "op-prune",
        "tool_pruning",
        json!({"condition_receipts": {"ci_green": e}}),
    );
    let d = decide(&c, OPEN, &req);
    assert_eq!(d.decision.verdict, Verdict::Escalate);
    assert_eq!(reasons(&d), vec!["owner_class"]);
    // A receipt cited for the wrong claim name does not count either.
    let req = request(
        &c,
        "op-prune2",
        "tool_pruning",
        json!({"condition_receipts": {"ci_green": e, "regression_passed": e}}),
    );
    assert_eq!(decide(&c, OPEN, &req).decision.verdict, Verdict::Escalate);
}

#[test]
fn a_stated_class_can_only_raise() {
    let c = cell();
    let e = settled_packet(&c, "proof-c", &["ci_green"], "op-proof-c");
    let cited = json!({"condition_receipts": {"ci_green": e}, "stated_class": "contained"});
    // Stating a lower class on a one-way row changes nothing.
    let d = decide(
        &c,
        OPEN,
        &request(&c, "op-lower", "data_deletion", cited.clone()),
    );
    assert_eq!(d.decision.verdict, Verdict::Escalate);
    // Stating the policy's own class keeps the automatic decision.
    let d = decide(&c, OPEN, &request(&c, "op-same", "test_addition", cited));
    assert_eq!(d.decision.verdict, Verdict::Allow);
    // Stating a higher class raises it.
    let up = json!({"condition_receipts": {"ci_green": e}, "stated_class": "cross_cutting"});
    let d = decide(&c, OPEN, &request(&c, "op-higher", "test_addition", up));
    assert_eq!(d.decision.verdict, Verdict::Escalate);
}

#[test]
fn a_receipt_from_another_scope_or_the_requests_own_operation_does_not_hold() {
    let c = cell();
    let e = settled_packet(&c, "proof-d", &["ci_green"], "op-proof-d");
    // The receipt settled in owner scope; the request is global.
    let req = request(
        &c,
        "op-global",
        "test_addition",
        json!({"scope": "global", "condition_receipts": {"ci_green": e}}),
    );
    // The contract_ref is owner scope, so a global request is malformed rather than silently owner.
    let res = with(&c, OPEN, |s| s.decide(&req, &svc()));
    assert!(res.is_err(), "{res:?}");
    // A cited receipt that does not exist has no scope, so it is visible nowhere: deny, not escalate.
    let req = request(
        &c,
        "op-bogus",
        "test_addition",
        json!({"condition_receipts": {"ci_green": "01NOSUCHENTRY"}}),
    );
    let d = decide(&c, OPEN, &req);
    assert_eq!(d.decision.verdict, Verdict::Deny);
    assert_eq!(reasons(&d), vec!["scope_violation".to_string()]);
}

/// A plain (non-improvement) operation settled with a question named like the condition.
fn throwaway_packet(c: &Cell, op: &str, question: &str) -> String {
    root();
    let mut req = request(c, op, "improve.open", json!({}));
    let ext = req["extensions"]["godspeed.authority_request"]
        .as_object_mut()
        .unwrap();
    ext.remove("contract_ref");
    ext.remove("operation_type");
    let d = decide(c, OPEN, &req);
    assert_eq!(
        d.decision.verdict,
        Verdict::Allow,
        "{:?}",
        d.decision.reason
    );
    let packet = json!({
        "envelope_id": format!("env-evidence_packet-{op}"),
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "evidence_packet",
        "created_at": "2026-10-04T12:05:00Z", "created_by": "cognate-realitytrace-adapter",
        "scope": {"evaluation_context": "godspeed-evidence_packet", "world_ref": c.world},
        "boundary_record": {"scope": "evidence for one operation", "included_sections": ["evidence", "questions"],
            "excluded_sections": [], "known_omissions": ["only RealityTrace-recorded evidence"], "unknowns": [],
            "redactions": [], "compression_notes": [], "out_of_scope_entities": [], "classification": "internal", "limitations": []},
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}-ev")], "validation_status": "valid",
        "lineage_refs": [format!("env-execution_trace-{op}")],
        "provenance": [{"provenance_id": format!("prov-{op}-ev"), "source_system_refs": ["realitytrace"],
            "producer_refs": ["cognate-realitytrace-adapter"], "production_method": "evidence_packaging", "created_at": "2026-10-04T12:05:00Z"}],
        "questions": [{"question_id": question, "question_form": "Is it green?"}],
        "evidence": [{"evidence_id": "ev-1", "evidence_type": "test_result", "question_ref": question,
            "target_entity_ref": "concept:runtime_execution", "direction": "supports", "reliability": "high"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.evidence_packet", "profile_version": "1.0.0"},
            "godspeed.evidence_packet": {"operation_id": op,
                "authority_decision_ref": format!("env-authority_decision-{op}"),
                "execution_trace_ref": format!("env-execution_trace-{op}")}
        }
    });
    with(c, OPEN, |s| {
        s.submit_evidence(&packet, &svc()).unwrap();
        let done = s.settle(op, &svc()).unwrap();
        assert_eq!(done.status, "settled");
        done.committed.entry_ulid().to_string()
    })
}

#[test]
fn a_throwaway_settlement_with_a_question_named_like_the_condition_does_not_hold() {
    let c = cell();
    let fake = throwaway_packet(&c, "op-throwaway", "ci_green");
    let req = request(
        &c,
        "op-fake-auto",
        "test_addition",
        json!({"condition_receipts": {"ci_green": fake}}),
    );
    assert_eq!(decide(&c, OPEN, &req).decision.verdict, Verdict::Escalate);
    // The same cell accepts a real improvement settlement for the same condition.
    let real = settled_packet(&c, "proof-real", &["ci_green"], "op-proof-real");
    let req = request(
        &c,
        "op-real-auto",
        "test_addition",
        json!({"condition_receipts": {"ci_green": real}}),
    );
    assert_eq!(decide(&c, OPEN, &req).decision.verdict, Verdict::Allow);
}

#[test]
fn a_policy_deny_is_never_changed() {
    let c = cell();
    let d = decide(
        &c,
        NO_RULES,
        &request(&c, "op-deny", "test_addition", json!({})),
    );
    assert_eq!(d.decision.verdict, Verdict::Deny);
    assert!(!reasons(&d).contains(&"owner_class".to_string()));
}

#[test]
fn an_owner_class_escalation_can_be_approved() {
    let c = cell();
    let d = decide(&c, OPEN, &request(&c, "op-appr", "mystery", json!({})));
    assert_eq!(d.decision.verdict, Verdict::Escalate);
    let id = "apr-op-appr";
    let op = Actor {
        actor_id: "op-alice".into(),
        role: ActorRole::Operator,
    };
    with(&c, OPEN, |s| s.resolve_approval(id, true, &op)).unwrap();
    let req = request(
        &c,
        "op-appr2",
        "mystery",
        json!({"approval_id": id, "lineage": ["env-authority_request-op-appr"]}),
    );
    let d = decide(&c, OPEN, &req);
    assert_eq!(
        d.decision.verdict,
        Verdict::Allow,
        "{:?}",
        d.decision.reason
    );
    assert!(!d.decision.policy_refs.contains(&"class:auto".to_string()));
}

#[test]
fn client_scope_is_unavailable_and_library_activation_needs_global_scope() {
    let c = cell();
    let mut req = request(&c, "op-client", "test_addition", json!({}));
    req["extensions"]["godspeed.authority_request"]
        .as_object_mut()
        .unwrap()
        .remove("contract_ref");
    req["extensions"]["godspeed.authority_request"]["scope"] = json!("client:acme");
    let d = decide(&c, OPEN, &req);
    assert_eq!(d.decision.verdict, Verdict::Deny);
    assert_eq!(reasons(&d), vec!["client_scope_unavailable"]);

    let mut req = request(&c, "op-lib", "library_activate", json!({}));
    req["extensions"]["godspeed.authority_request"]
        .as_object_mut()
        .unwrap()
        .remove("contract_ref");
    let d = decide(&c, OPEN, &req);
    assert_eq!(d.decision.verdict, Verdict::Deny);
    assert_eq!(reasons(&d), vec!["scope_violation"]);

    // Global scope passes the scope rule, and the unmet condition then escalates it.
    req["extensions"]["godspeed.authority_request"]["scope"] = json!("global");
    req["extensions"]["godspeed.authority_request"]["operation_id"] = json!("op-lib2");
    req["envelope_id"] = json!("env-authority_request-op-lib2");
    let d = decide(&c, OPEN, &req);
    assert_eq!(d.decision.verdict, Verdict::Escalate);
    assert_eq!(reasons(&d), vec!["owner_class"]);
}

#[test]
fn improve_open_refuses_client_scope_and_library_activation_outside_global() {
    let c = cell();
    root();
    let open = |scope: Scope, ty: &str| {
        with(&c, OPEN, |s| {
            improvement::open(
                s,
                &OpenParams {
                    world_ref: &c.world,
                    operation_id: "op-x",
                    contract_id: "gate",
                    scope: &scope,
                    operation_type: ty,
                    stated_class: None,
                    condition_receipts: &Default::default(),
                    proposer: "proposer-1",
                    verifier_sha256: RUNNER,
                },
            )
        })
    };
    let e = open(Scope::Client("acme".into()), "test_addition")
        .unwrap_err()
        .to_string();
    assert!(e.contains("client_scope_unavailable"), "{e}");
    let e = open(Scope::Owner, "library_activate")
        .unwrap_err()
        .to_string();
    assert!(e.contains("scope_violation"), "{e}");
}

// ---- circuit breaker (#170) ---------------------------------------------------------------------

fn held(c: &Cell) -> Vec<String> {
    sea_forge_authority::decision_holds::active(c.root.path())
        .unwrap()
        .into_iter()
        .collect()
}

/// An automatic `test_addition` decision `op`, its ci_green receipt returned.
fn automatic(c: &Cell, op: &str, proof: &str) -> String {
    let e = settled_packet(c, proof, &["ci_green"], &format!("op-{proof}"));
    let d = decide(
        c,
        OPEN,
        &request(
            c,
            op,
            "test_addition",
            json!({"condition_receipts": {"ci_green": e}}),
        ),
    );
    assert_eq!(
        d.decision.verdict,
        Verdict::Allow,
        "{:?}",
        d.decision.reason
    );
    assert!(d.decision.policy_refs.contains(&"class:auto".to_string()));
    e
}

fn next_test_addition(c: &Cell, op: &str, receipt: &str) -> CepDecision {
    decide(
        c,
        OPEN,
        &request(
            c,
            op,
            "test_addition",
            json!({"condition_receipts": {"ci_green": receipt}}),
        ),
    )
}

#[test]
fn a_for_cause_rollback_of_an_automatic_decision_holds_its_type_and_the_next_one_escalates() {
    let c = cell();
    let e = automatic(&c, "op-auto", "proof-h1");
    assert!(held(&c).is_empty());
    // The rollback is opened and settled; only then does the breaker act.
    settled_packet_with(
        &c,
        "proof-h1rb",
        &["ci_green"],
        "op-rb",
        &OpenExtra {
            reverts: Some(("op-auto", "regression")),
            clears_hold: None,
        },
    );
    assert_eq!(held(&c), vec!["test_addition"]);
    let d = next_test_addition(&c, "op-next", &e);
    assert_eq!(d.decision.verdict, Verdict::Escalate);
    assert_eq!(reasons(&d), vec!["owner_class"]);
    assert!(d.decision.reason.contains("hold"), "{}", d.decision.reason);
    // A deny stays a deny; a hold never turns anything into an allow.
    let d = decide(
        &c,
        NO_RULES,
        &request(&c, "op-denied", "test_addition", json!({})),
    );
    assert_eq!(d.decision.verdict, Verdict::Deny);
}

#[test]
fn a_hold_raises_only_the_held_type() {
    let c = cell();
    automatic(&c, "op-auto", "proof-h2");
    settled_packet_with(
        &c,
        "proof-h2rb",
        &["ci_green"],
        "op-rb",
        &OpenExtra {
            reverts: Some(("op-auto", "owner_objection")),
            clears_hold: None,
        },
    );
    assert_eq!(held(&c), vec!["test_addition"]);
    // `improve.open` (contained, no conditions) is another type and stays automatic.
    let d = decide(
        &c,
        OPEN,
        &request(&c, "op-other", "improve.open", json!({})),
    );
    assert_eq!(d.decision.verdict, Verdict::Allow);
}

#[test]
fn a_rollback_of_an_owner_approved_decision_adds_no_hold() {
    let c = cell();
    let first = decide(&c, OPEN, &request(&c, "op-owner", "mystery", json!({})));
    assert_eq!(first.decision.verdict, Verdict::Escalate);
    let op = Actor {
        actor_id: "op-alice".into(),
        role: ActorRole::Operator,
    };
    with(&c, OPEN, |s| s.resolve_approval("apr-op-owner", true, &op)).unwrap();
    let approved = decide(
        &c,
        OPEN,
        &request(
            &c,
            "op-owner2",
            "mystery",
            json!({"approval_id": "apr-op-owner", "lineage": ["env-authority_request-op-owner"]}),
        ),
    );
    assert_eq!(approved.decision.verdict, Verdict::Allow);
    assert!(!approved
        .decision
        .policy_refs
        .contains(&"class:auto".to_string()));
    settled_packet_with(
        &c,
        "proof-h3rb",
        &["ci_green"],
        "op-rb",
        &OpenExtra {
            reverts: Some(("op-owner2", "regression")),
            clears_hold: None,
        },
    );
    assert!(held(&c).is_empty());
    // Reverting something that never existed holds nothing either.
    settled_packet_with(
        &c,
        "proof-h3rb2",
        &["ci_green"],
        "op-rb2",
        &OpenExtra {
            reverts: Some(("op-nothing", "regression")),
            clears_hold: None,
        },
    );
    assert!(held(&c).is_empty());
}

#[test]
fn clearing_a_hold_is_owner_class_and_takes_effect_on_approval() {
    let c = cell();
    let e = automatic(&c, "op-auto", "proof-h4");
    settled_packet_with(
        &c,
        "proof-h4rb",
        &["ci_green"],
        "op-rb",
        &OpenExtra {
            reverts: Some(("op-auto", "rollback_check_failed")),
            clears_hold: None,
        },
    );
    assert_eq!(held(&c), vec!["test_addition"]);
    let clear = |op: &str, extra: Value| {
        let mut x = json!({"clears_hold": "test_addition"});
        for (k, v) in extra.as_object().unwrap() {
            x[k] = v.clone();
        }
        request(&c, op, "decision_class_hold_clear", x)
    };
    // Without the owner it escalates, whatever the policy rows say, and the hold stands.
    let d = decide(&c, OPEN, &clear("op-clear", json!({})));
    assert_eq!(d.decision.verdict, Verdict::Escalate);
    assert_eq!(reasons(&d), vec!["owner_class"]);
    assert_eq!(held(&c), vec!["test_addition"]);
    assert_eq!(
        next_test_addition(&c, "op-n1", &e).decision.verdict,
        Verdict::Escalate
    );
    // An unapproved or malformed clear changes nothing.
    let res = with(&c, OPEN, |s| {
        s.decide(
            &request(&c, "op-bad", "decision_class_hold_clear", json!({})),
            &svc(),
        )
    });
    assert!(res.is_err());
    // The owner approves; spending the approval clears the hold.
    let owner = Actor {
        actor_id: "op-alice".into(),
        role: ActorRole::Operator,
    };
    with(&c, OPEN, |s| {
        s.resolve_approval("apr-op-clear", true, &owner)
    })
    .unwrap();
    let d = decide(
        &c,
        OPEN,
        &clear(
            "op-clear2",
            json!({"approval_id": "apr-op-clear", "lineage": ["env-authority_request-op-clear"]}),
        ),
    );
    assert_eq!(
        d.decision.verdict,
        Verdict::Allow,
        "{:?}",
        d.decision.reason
    );
    assert!(held(&c).is_empty());
    assert_eq!(
        next_test_addition(&c, "op-n2", &e).decision.verdict,
        Verdict::Allow
    );
}

#[test]
fn a_failed_hold_clear_after_the_approval_use_is_completed_by_a_retry() {
    let c = cell();
    automatic(&c, "op-auto", "proof-h5");
    settled_packet_with(
        &c,
        "proof-h5rb",
        &["ci_green"],
        "op-rb",
        &OpenExtra {
            reverts: Some(("op-auto", "rollback_check_failed")),
            clears_hold: None,
        },
    );
    assert_eq!(held(&c), vec!["test_addition"]);
    let clear = |op: &str, extra: Value| {
        let mut x = json!({"clears_hold": "test_addition"});
        for (k, v) in extra.as_object().unwrap() {
            x[k] = v.clone();
        }
        request(&c, op, "decision_class_hold_clear", x)
    };
    assert_eq!(
        decide(&c, OPEN, &clear("op-clear", json!({})))
            .decision
            .verdict,
        Verdict::Escalate
    );
    let owner = Actor {
        actor_id: "op-alice".into(),
        role: ActorRole::Operator,
    };
    with(&c, OPEN, |s| {
        s.resolve_approval("apr-op-clear", true, &owner)
    })
    .unwrap();
    let retry = clear(
        "op-clear2",
        json!({"approval_id": "apr-op-clear", "lineage": ["env-authority_request-op-clear"]}),
    );

    // The approval-use decision commits, then the clear write fails: the hold still stands.
    sea_forge_authority::cep::test_seam::fail_next_hold_clear();
    assert!(with(&c, OPEN, |s| s.decide(&retry, &svc())).is_err());
    assert_eq!(held(&c), vec!["test_addition"]);

    // The retry completes the clear without consuming the approval again.
    let d = decide(&c, OPEN, &retry);
    assert_eq!(d.decision.verdict, Verdict::Allow);
    assert!(held(&c).is_empty(), "the retry cleared the hold");
    let ledger = sea_forge_ledger::LedgerStream::open(
        c.root.path(),
        sea_forge_authority::cep::LEDGER_ID,
        "sea-forge-cep-authority",
    )
    .unwrap();
    let uses = ledger
        .read_entries()
        .unwrap()
        .iter()
        .filter(|e| e.idempotency_key.as_deref() == Some("cep-approval-use:apr-op-clear"))
        .count();
    assert_eq!(uses, 1, "the approval was consumed exactly once");
}
