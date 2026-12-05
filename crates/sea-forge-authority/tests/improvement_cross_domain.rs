//! Cross-domain demonstration (#167, S5b): a synthetic insurance triage note is judged under a frozen
//! contract with no code and no tests. Three claims: the cited clause is verbatim in the policy document
//! pinned by digest (`reference_match`), the required fields are present (`fields_present`), and a named
//! reviewer's recorded judgment (`human_judgment`). Settled twice: reviewer absent, then present.
//!
//! The report comes from the real runner phases (`paired_runner.py score` and `report`) fed by a stub
//! `sea-forge` that serves the contract this test froze into a temporary root. Set `SEA_UPDATE_EVIDENCE=1`
//! to print the reports and cards committed under `.agents/evidence/improvement/insurance-triage-1/results/`.

#![cfg(unix)]

use sea_forge_authority::cep::{CepAuthorityService, SettlementCriteria};
use sea_forge_authority::contract_binding::CONTRACTS_UID_ENV;
use sea_forge_authority::improvement::{self, OpenParams, SettleParams};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::contract::{
    contract_ref, load_contract, manifest, Scope, CONTRACTS_ROOT_ENV, MANIFEST_FILE,
};
use sea_forge_core::types::Verdict;
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CONTRACT_ID: &str = "insurance-triage-1";
const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";
const STUB_FORGE: &str = r#"import os, sys
d = os.environ["STUB_DIR"]
if sys.argv[2] == "show":
    sys.stdout.write(open(os.path.join(d, "contract.json")).read())
elif sys.argv[2] == "verify":
    sha = __import__("json").load(open(os.path.join(d, "contract.json")))["sha256"]
    print("contract:%s: verified" % sha)
"#;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.agents/evidence/improvement/insurance-triage-1")
}
fn runner() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/improvement/paired_runner.py")
}

fn policy_yaml() -> String {
    let rule = |k: &str| {
        format!(
            "  - name: {k}\n    verdict: allow\n    actor_role: service\n    operation_kind: {k}\n"
        )
    };
    format!(
        "version: \"0.1\"\nrules:\n{}",
        [
            "cognate_action",
            "evidence_mutation",
            "settlement_declaration"
        ]
        .map(rule)
        .concat()
    )
}

fn contracts_root() -> &'static PathBuf {
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap().keep();
        let uid = std::fs::metadata(&dir).unwrap().uid();
        std::env::set_var(CONTRACTS_ROOT_ENV, &dir);
        std::env::set_var(CONTRACTS_UID_ENV, uid.to_string());
        // The frozen decision-class policy (#169): this operation type is two-way with no conditions.
        use std::os::unix::fs::PermissionsExt;
        let policy = dir.join("policy");
        std::fs::create_dir_all(&policy).unwrap();
        std::fs::write(
            policy.join("decision-classes.md"),
            "---\ntype: godspeed-decision-classes\n---\n\n| operation | blast_radius | automatic_when | owner_when |\n|---|---|---|---|\n| improve.open | contained | none | never |\n",
        )
        .unwrap();
        std::fs::write(policy.join(MANIFEST_FILE), manifest(&policy).unwrap().text()).unwrap();
        for entry in std::fs::read_dir(&policy).unwrap() {
            std::fs::set_permissions(entry.unwrap().path(), std::fs::Permissions::from_mode(0o644))
                .unwrap();
        }
        std::fs::set_permissions(&policy, std::fs::Permissions::from_mode(0o755)).unwrap();
        dir
    })
}

/// Install the committed draft as the frozen contract (the test root stands in for `contract freeze`).
/// Runs once: the tests share one root and run in parallel, so a second copy could truncate a file
/// another test is reading.
fn freeze_draft() -> String {
    static DIGEST: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    DIGEST.get_or_init(install_draft).clone()
}

fn install_draft() -> String {
    let dir = contracts_root().join("owner").join(CONTRACT_ID);
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["criteria.md", "tasks.md", "regression.md", "prediction.md"] {
        std::fs::copy(fixtures().join("contract").join(name), dir.join(name)).unwrap();
    }
    let m = manifest(&dir).unwrap();
    std::fs::write(dir.join(MANIFEST_FILE), m.text()).unwrap();
    // The worker's umask may leave group-write bits; a frozen directory has none.
    use std::os::unix::fs::PermissionsExt;
    let set = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap()
    };
    for entry in std::fs::read_dir(&dir).unwrap() {
        set(&entry.unwrap().path(), 0o644);
    }
    set(&dir, 0o755);
    m.digest()
}

fn python(args: &[&str], cwd: &Path, env: &[(&str, &Path)]) -> String {
    let mut cmd = Command::new("python3");
    cmd.args(args).current_dir(cwd);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("python3 is required for this test");
    assert!(
        out.status.success(),
        "python3 {args:?} failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// Runner digest as the runner computes it, so `improve open` records the same one.
fn runner_digest() -> String {
    let dir = runner().parent().unwrap().to_path_buf();
    python(
        &[
            "-c",
            "import paired_runner as p; print(p.verifier_sha256())",
        ],
        &dir,
        &[],
    )
    .trim()
    .to_string()
}

/// `score` then `report` with the committed claim inputs; returns the bytes of `report.json`.
fn runner_report(inputs: &Path, work: &Path) -> Vec<u8> {
    let stub_dir = work.join("stub");
    std::fs::create_dir_all(&stub_dir).unwrap();
    std::fs::write(stub_dir.join("forge.py"), STUB_FORGE).unwrap();
    let dir = contracts_root().join("owner").join(CONTRACT_ID);
    let contract = load_contract(&dir, Scope::Owner).unwrap();
    let digest = manifest(&dir).unwrap().digest();
    std::fs::write(
        stub_dir.join("contract.json"),
        serde_json::to_vec(&json!({
            "sha256": digest, "contract_ref": contract_ref(&digest),
            "contract": contract, "files": [], "tasks": [], "regression": [],
        }))
        .unwrap(),
    )
    .unwrap();
    let evidence = work.join("evidence");
    let forge = format!("python3 {}", stub_dir.join("forge.py").display());
    let common = |phase: &'static str| {
        let mut a = vec![
            "--sea-forge".to_string(),
            forge.clone(),
            phase.to_string(),
            "--repo".into(),
            work.display().to_string(),
            "--evidence-dir".into(),
            evidence.display().to_string(),
            "--contract".into(),
            CONTRACT_ID.into(),
        ];
        if phase == "score" {
            a.extend(["--baseline", "A", "--candidate", "B"].map(String::from));
        }
        a.extend(["--claim-inputs".into(), inputs.display().to_string()]);
        a
    };
    for phase in ["score", "report"] {
        let args = common(phase);
        let mut all = vec![runner().display().to_string()];
        all.extend(args);
        let refs: Vec<&str> = all.iter().map(String::as_str).collect();
        python(&refs, &fixtures(), &[("STUB_DIR", &stub_dir)]);
    }
    std::fs::read(evidence.join("report.json")).unwrap()
}

fn outcomes(report: &[u8]) -> Vec<(String, String)> {
    let v: Value = serde_json::from_slice(report).unwrap();
    v["rule_outputs"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, o)| (k.clone(), o["outcome"].as_str().unwrap().to_string()))
        .collect()
}

#[test]
fn a_triage_note_is_deferred_without_the_reviewer_and_decided_with_one() {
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
    let cell_root = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let bundle: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(&policy_yaml()).unwrap();
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    let service = CepAuthorityService {
        engine: &engine,
        bundle: &bundle,
        worlds: &worlds,
        root: cell_root.path(),
        approval_ttl: time::Duration::hours(24),
        criteria: SettlementCriteria::default(),
    };

    freeze_draft();
    let candidate = hex::encode(Sha256::digest(
        std::fs::read(fixtures().join("triage-note.json")).unwrap(),
    ));
    let verifier = runner_digest();
    let opened = improvement::open(
        &service,
        &OpenParams {
            world_ref: &world,
            operation_id: "op-triage-1",
            contract_id: CONTRACT_ID,
            scope: &Scope::Owner,
            operation_type: "improve.open",
            stated_class: None,
            condition_receipts: &Default::default(),
            proposer: "triage-agent",
            verifier_sha256: &verifier,
        },
    )
    .unwrap();
    assert_eq!(opened.decision.verdict, Verdict::Allow);

    let settle = |report: &[u8]| {
        improvement::settle(
            &service,
            &SettleParams {
                operation_id: "op-triage-1",
                evaluator: "triage-evaluator",
                report,
                problem_key: "claim-triage-note",
                cause_hypothesis: "synthetic demonstration, no hypothesis",
                generation: "1",
                owner_minutes: 0.0,
                candidate_digest: Some(&candidate),
            },
        )
        .unwrap()
    };

    // Reviewer absent: C1 and C2 have outcomes, C3 is unresolved, the operation is deferred.
    let absent = runner_report(
        &fixtures().join("claim-inputs-reviewer-absent.json"),
        work.path(),
    );
    assert_eq!(
        outcomes(&absent),
        [
            ("C1", "supported"),
            ("C2", "supported"),
            ("C3", "unresolved")
        ]
        .map(|(a, b)| (a.to_string(), b.to_string()))
    );
    let deferred = settle(&absent);
    assert_eq!(deferred.disposition, "escalated");
    assert!(!deferred.outcome.final_status);
    assert!(deferred.receipt.is_none());
    let deferred_card = improvement::read_card(cell_root.path(), "op-triage-1").unwrap();
    assert_eq!(deferred_card.disposition, "escalated");
    let deferred_page = improvement::render_card(&deferred_card);

    // Reviewer present: the same operation is decided.
    let work2 = tempfile::tempdir().unwrap();
    let present = runner_report(
        &fixtures().join("claim-inputs-reviewer-present.json"),
        work2.path(),
    );
    assert!(outcomes(&present).iter().all(|(_, o)| o == "supported"));
    let decided = settle(&present);
    assert_eq!(decided.disposition, "accepted");
    assert!(decided.outcome.final_status);
    assert_eq!(
        decided.receipt.unwrap().residue_sha256.as_deref(),
        Some(decided.residue_sha256.as_str())
    );
    let decided_card = improvement::read_card(cell_root.path(), "op-triage-1").unwrap();
    assert_eq!(decided_card.disposition, "accepted");
    let decided_page = improvement::render_card(&decided_card);

    // The reports and cards are the committed evidence (see SEA_UPDATE_EVIDENCE).
    if std::env::var_os("SEA_UPDATE_EVIDENCE").is_some() {
        // Printed, not written: the build may run on another machine. Copy the block into `results/`.
        let files: serde_json::Map<String, Value> = [
            (
                "report-reviewer-absent.json",
                String::from_utf8(absent).unwrap(),
            ),
            (
                "report-reviewer-present.json",
                String::from_utf8(present).unwrap(),
            ),
            ("card-reviewer-absent.md", deferred_page),
            ("card-reviewer-present.md", decided_page),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), Value::String(v)))
        .collect();
        println!("EVIDENCE-BEGIN{}EVIDENCE-END", Value::Object(files));
    }
}

#[test]
fn a_clause_the_policy_does_not_contain_contradicts_the_first_claim() {
    freeze_draft();
    let work = tempfile::tempdir().unwrap();
    let mut inputs: Value = serde_json::from_slice(
        &std::fs::read(fixtures().join("claim-inputs-reviewer-present.json")).unwrap(),
    )
    .unwrap();
    inputs["C1"]["quote"] = json!("Flood damage is covered without limit.");
    inputs["C1"]["document_path"] = json!(fixtures().join("policy-document.md"));
    let path = work.path().join("inputs.json");
    std::fs::write(&path, serde_json::to_vec(&inputs).unwrap()).unwrap();
    let got = outcomes(&runner_report(&path, work.path()));
    assert_eq!(got[0], ("C1".to_string(), "contradicted".to_string()));
}
