#![cfg(unix)]
//! M8 artifact-IP conformance tests driven end-to-end through `sea-forge-server`
//! SFWP verbs (`artifact_register`, `artifact_transition`, `artifact_verify`,
//! `artifact_attest`) via `sea-forge artifact` CLI and direct socket calls (IP-2).

use sea_forge_server::identity::IdentityBindings;
use sea_forge_server::ServerConfig;
use std::os::unix::net::UnixStream;
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

fn cli_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_sea-forge-server")).with_file_name("sea-forge")
}

struct TestServer {
    child: Child,
}

impl TestServer {
    fn start(root: &Path, policy_path: &Path) -> Self {
        fs::create_dir_all(root).unwrap();
        let cell_policy = root.join("policy.yaml");
        fs::copy(policy_path, &cell_policy).unwrap();
        let active_policy = root.join(sea_forge_authority::active_policy::ACTIVE_POLICY);
        let _ = fs::remove_file(&active_policy);
        let socket_path = root.join("server.sock");
        let _ = fs::remove_file(&socket_path);
        let mut config = ServerConfig {
            socket_path: socket_path.clone(),
            root: root.to_path_buf(),
            identity: IdentityBindings::local_operator("operator_local"),
            ..ServerConfig::default()
        };
        config.cep_authority.policy = "policy.yaml".into();
        fs::write(
            root.join("server.yaml"),
            serde_json::to_string_pretty(&config).unwrap(),
        )
        .unwrap();

        let log_path = root.join("server.log");
        let log_file = fs::File::create(&log_path).unwrap();
        let err_file = log_file.try_clone().unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_sea-forge-server"))
            .env("SEA_FORGE_ROOT", root)
            .env_remove("SEA_FORGE_SOCKET")
            .stdout(Stdio::from(log_file))
            .stderr(Stdio::from(err_file))
            .spawn()
            .expect("spawn sea-forge-server");

        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            if socket_path.exists() && UnixStream::connect(&socket_path).is_ok() {
                return Self { child };
            }
            if let Some(status) = child.try_wait().unwrap() {
                let log = fs::read_to_string(&log_path).unwrap_or_default();
                panic!("sea-forge-server exited early ({status}):\n{log}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = child.kill();
        let _ = child.wait();
        let log = fs::read_to_string(&log_path).unwrap_or_default();
        panic!(
            "sea-forge-server socket did not appear at {}:\n{log}",
            socket_path.display()
        );
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn call_sfwp(root: &Path, request: &serde_json::Value) -> serde_json::Value {
    use std::io::{BufRead, BufReader, Write};
    let mut stream = UnixStream::connect(root.join("server.sock")).unwrap();
    stream
        .write_all(format!("{}\n", serde_json::to_string(request).unwrap()).as_bytes())
        .unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    serde_json::from_str(line.trim()).unwrap()
}

use sea_forge_artifact_ip::{
    append_domain_model_ref, append_registration, append_rights_profile, append_value_evidence,
    append_value_evidence_source, authorize_rights_profile, canonical_rights_action,
    seal_pending_transition, store_gate_profile, ArtifactGateProfile, IdentityStatus,
    PendingArtifactTransition, RightsProfileRecord, SemanticAnchor, SemanticReferenceClass,
    TransitionInput, TransitionKind, TransitionMode, TransitionProposal, ValueEvidenceRecord,
    ValueEvidenceRef, ValueEvidenceSourceRecord, VerifiedArtifactRegistrationInput,
};
use sea_forge_authority::cep::{
    settlement_approval_id, settlement_pending_records, CepAuthorityService, SettlementCriteria,
};
use sea_forge_authority::{AuthorityEvaluation, AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::types::{
    Actor, ActorRole, ApprovalRequest, ArtifactDescriptor, ArtifactProducer, ArtifactStage,
    ArtifactType, EvidenceKind, EvidenceRecord, ReviewStatus,
};
use sea_forge_ledger::LedgerStream;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The work product the fixtures register. A gate judges these bytes, so the cell has to hold them.
const WORK: &str = "Entity \"A\"\n";

fn work_digest() -> String {
    sea_forge_evidence::sha256_bytes(WORK.as_bytes())
}

fn descriptor() -> ArtifactDescriptor {
    ArtifactDescriptor {
        artifact_id: "art_model".into(),
        artifact_type: ArtifactType::SeaModel,
        stage: Some(ArtifactStage::Intellectual),
        producer: ArtifactProducer {
            entity_id: "operator_local".into(),
            process_id: "cli".into(),
            run_id: "run_source".into(),
            plan_item_id: "item".into(),
        },
        owner: "operator_local".into(),
        license: "internal".into(),
        review_status: ReviewStatus::Approved,
        source_refs: vec![],
        content_sha256: work_digest(),
        pre_mint_identity: "ifl:hash:legacy".into(),
    }
}

fn evidence() -> EvidenceRecord {
    let descriptor = descriptor();
    EvidenceRecord {
        version: "0.2".into(),
        evidence_id: "evi_artifact".into(),
        run_id: "run_source".into(),
        kind: EvidenceKind::Artifact,
        uri: "artifacts/model.sea".into(),
        sha256: Some(work_digest()),
        source_event_id: "evt".into(),
        metadata: BTreeMap::from([("artifact".into(), serde_json::to_value(descriptor).unwrap())]),
        cell_id: None,
    }
}

fn commit_evidence(root: &Path) -> String {
    let ev = evidence();
    let held = root.join("submissions/run_source");
    fs::create_dir_all(held.join("artifacts")).unwrap();
    fs::write(held.join(&ev.uri), WORK).unwrap();
    fs::write(
        held.join("evidence.jsonl"),
        format!("{}\n", serde_json::to_string(&ev).unwrap()),
    )
    .unwrap();
    LedgerStream::open(root, "artifact-ip", "operator_local")
        .unwrap()
        .commit_typed(
            "artifact_evidence",
            vec![ev.evidence_id.clone()],
            &ev,
            vec![],
        )
        .unwrap();
    ev.evidence_id
}

/// The distinct operator identity that approves an external settlement. It is not the requester (`operator_local`),
/// and the approval it resolves names that requester, so the requester cannot resolve it.
const SETTLEMENT_APPROVER: &str = "settlement_approver";

/// Add the external settlement gate to a policy: an external declaration needs an approval, and the approval is
/// resolved by an operator identity other than the requester. The requester's own rules are not changed.
fn with_settlement_approval(policy_text: &str) -> String {
    let with_identity = policy_text.replacen(
        "  - principal: security_officer\n    actor_type: human\n    role: R-SO\n",
        "  - principal: security_officer\n    actor_type: human\n    role: R-SO\n  - principal: settlement_approver\n    actor_type: human\n    role: operator\n",
        1,
    );
    assert!(with_identity.contains(SETTLEMENT_APPROVER));
    format!(
        "{with_identity}  - name: settle-external-gated\n    verdict: allow\n    actor_role: operator\n    operation_kind: settlement_declaration\n    requires_approval: true\n    boundary_constraints:\n      settlement_authority_class: [external]\n  - name: approve-settlement\n    verdict: allow\n    actor_role: operator\n    operation_kind: approval_resolution\n"
    )
}

/// Resolve the one open settlement approval through the real CEP resolution path, as `approver`.
fn approve_pending_settlement(root: &Path, policy_path: &Path, approver: &str) {
    resolve_pending_settlement(root, policy_path, approver).unwrap();
}

fn resolve_pending_settlement(
    root: &Path,
    policy_path: &Path,
    approver: &str,
) -> Result<(), sea_forge_authority::cep::CepAuthorityError> {
    let bundle = AuthorityPolicyBundle::load(policy_path).unwrap();
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    let worlds = sea_forge_domainforge::WorldRegistry::new();
    let service = CepAuthorityService {
        engine: &engine,
        bundle: &bundle,
        worlds: &worlds,
        root,
        approval_ttl: time::Duration::hours(24),
        criteria: SettlementCriteria::default(),
    };
    let pending = settlement_pending_records(root).unwrap();
    assert_eq!(pending.len(), 1, "one settlement awaits approval");
    let approver = Actor {
        actor_id: approver.into(),
        role: ActorRole::Operator,
    };
    service
        .resolve_approval(
            &settlement_approval_id(&pending[0].pending_id),
            true,
            &approver,
        )
        .map(|_| ())
}

fn policy(path: &Path) {
    let bin = cli_bin();
    let bin = bin.display();
    fs::write(
        path,
        format!(
            r#"version: "0.1"
identity:
  source: test
  allow_unresolved: false
identity_bindings:
  - principal: operator_local
    actor_type: human
    role: operator
  - principal: security_officer
    actor_type: human
    role: R-SO
sod_rules:
  - name: capitalization_requester_approver
    requester_role: operator
    approver_role: R-SO
    operation_kind: transition_artifact_stage
    transition_kind: capitalize
    allow_same_principal: false
settlement_authorities:
  - authority_ref: swe_seed_test
    adapter: swe_seed
    command: ["{bin}", "internal-test-swe-seed"]
    timeout_secs: 5
    trust_anchor_ref: test-anchor
    declarer_actor_id: swe_seed_verifier
    permitted_declarer_roles: [R-AA]
    standing_basis: test-attested-verifier
    may_issue_strong: true
rules:
  - name: transition
    verdict: allow
    actor_role: operator
    operation_kind: transition_artifact_stage
    transition_kind: synthesize
    from_stage: cognitive
    to_stage: intellectual
    modes: [promote]
    gate_profile_ref: synthesize@1
    required_settlement_strength: local
    qualifying_value_evidence_kinds: []
    requires_approval: false
    license_allowlist: [internal]
  - name: write
    verdict: allow
    actor_role: operator
    operation_kind: write_file
    path_prefix: ""
  - name: evaluate
    verdict: allow
    actor_role: operator
    operation_kind: execute_command
    argv0: sea-forge
    environment: transition_env@0.1.0
  - name: lifecycle
    verdict: allow
    actor_role: operator
    operation_kind: artifact_lifecycle
  - name: attest
    verdict: allow
    actor_role: operator
    operation_kind: attest_artifact_identity
    ledger: ifl
    requester_roles: [operator]
    approver_roles: [R-SO]
    degraded_mode: forbidden
  - name: resolve-approval
    verdict: allow
    actor_role: R-SO
    operation_kind: approval_resolution
"#
        ),
    )
    .unwrap();
}

fn profile() -> ArtifactGateProfile {
    ArtifactGateProfile {
        version: "0.2".into(),
        profile_ref: "synthesize@1".into(),
        artifact_types: vec![ArtifactType::SeaModel],
        transition_kind: TransitionKind::Synthesize,
        required_metadata: vec![],
        evaluator_refs: vec!["transition_env@0.1.0.stage_gate".into()],
        evaluator_thresholds: BTreeMap::from([("transition_env@0.1.0.stage_gate".into(), 1.0)]),
        semantic_reference_classes: vec![],
        required_rights_review: vec![],
        required_settlement_strength: Some("local".into()),
        qualifying_value_evidence_kinds: vec![],
        requires_approval: false,
        attestation_mode: None,
    }
}

fn environment(root: &Path, bin: &Path, succeeds: bool) {
    let path = root.join("environments/transition_env@0.1.0.yaml");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let argv = if succeeds {
        vec![
            bin.display().to_string(),
            "internal-test-sleep".into(),
            "0".into(),
        ]
    } else {
        vec![bin.display().to_string(), "internal-test-sleep".into()]
    };
    fs::write(
        path,
        sea_forge_core::yaml::to_string(&sea_forge_sandbox::EnvironmentSpec {
            name: "transition_env".into(),
            version: "0.1.0".into(),
            description: String::new(),
            base: vec![],
            provides: sea_forge_sandbox::environment::Provides {
                commands: vec!["sea-forge".into()],
            },
            evaluators: BTreeMap::from([(
                "stage_gate".into(),
                sea_forge_sandbox::Evaluator::Command {
                    argv,
                    score_from: sea_forge_sandbox::environment::ScoreFrom::Exit,
                },
            )]),
        })
        .unwrap(),
    )
    .unwrap();
}

fn input(
    registration: &sea_forge_artifact_ip::ArtifactRegistrationRecord,
    hash: String,
    kind: TransitionKind,
) -> TransitionInput {
    let (from_stage, to_stage) = match kind {
        TransitionKind::Synthesize => (ArtifactStage::Cognitive, ArtifactStage::Intellectual),
        TransitionKind::Productize => (ArtifactStage::Intellectual, ArtifactStage::Product),
        TransitionKind::Capitalize => (ArtifactStage::Product, ArtifactStage::Capital),
        TransitionKind::Demote => (ArtifactStage::Product, ArtifactStage::Intellectual),
    };
    TransitionInput {
        transition_token_id: "tok_synth".into(),
        transition_kind: kind,
        mode: TransitionMode::Promote,
        from_stage,
        to_stage,
        source_artifact_ids: vec![registration.artifact_id.clone()],
        result_artifact_id: registration.artifact_id.clone(),
        derived_from: vec![],
        input_content_identities: vec![registration.content_identity.clone()],
        output_content_identity: registration.content_identity.clone(),
        parent_transition_token_ids: vec![],
        gate_profile_ref: "synthesize@1".into(),
        gate_profile_hash: hash,
        actor_id: "operator_local".into(),
        approver_id: None,
        approval_ref: None,
        authority_decision_refs: vec!["placeholder".into()],
        criteria_ref: "placeholder".into(),
        evidence_refs: vec![],
        settlement_ref: "placeholder".into(),
        strong_declaration_refs: vec![],
        value_evidence_refs: vec![],
        value_evidence: vec![],
        rights_profile_ref: None,
        semantic_refs: vec![],
        semantic_model_ref: None,
        identity_status_before: IdentityStatus::PreMint,
        identity_status_after: IdentityStatus::PreMint,
        attestation_ref: None,
        degraded_controls: vec![],
        case_id: "case_source".into(),
        run_id: "run_source".into(),
        operation_id: Some("op_source".into()),
        plan_item_id: "transition".into(),
        created_at: "now".into(),
    }
}

fn proposal(
    registration: &sea_forge_artifact_ip::ArtifactRegistrationRecord,
    hash: String,
    kind: TransitionKind,
) -> TransitionProposal {
    TransitionProposal::from(&input(registration, hash, kind))
}

fn run_governed_transition(bin: &Path, root: &Path, kind: &str, input_path: &Path) {
    let output = Command::new(bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            kind,
            input_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{} {}",
        kind,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn last_transition_token_id(root: &Path) -> String {
    let ledger = fs::read_to_string(root.join("ledgers/artifact-ip/entries.jsonl")).unwrap();
    let last = ledger
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .rfind(|entry| entry["record_kind"] == "artifact_transition")
        .unwrap();
    last["payload"]["transition_token_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn append_authorized_rights_profile(
    root: &Path,
    registration: &sea_forge_artifact_ip::ArtifactRegistrationRecord,
) {
    let action = canonical_rights_action(registration, &["approved".into()]);
    let bundle: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(
        "version: \"0.1\"\nrules:\n  - name: rights\n    verdict: allow\n    actor_role: operator\n    operation_kind: review_artifact_rights\n",
    )
    .unwrap();
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    let actor = Actor {
        actor_id: "operator_local".into(),
        role: ActorRole::Operator,
    };
    let decision = engine
        .evaluate(AuthorityEvaluation {
            actor: &actor,
            binding: bundle.resolve_identity(&actor.actor_id, actor.role.clone()),
            run_id: "rights_review",
            case_id: "rights_review",
            plan_item_id: "rights_review",
            sequence: 1,
            action: &action,
            workspace_root: root,
            evidence_refs: vec![],
            artifacts_root: None,
            timeout_secs: None,
            env_keys: Default::default(),
            opa_candidate: None,
            environment: None,
        })
        .unwrap();
    let committed = LedgerStream::open(root, "case-governance", "operator_local")
        .unwrap()
        .commit_typed("authority_decision", vec![], &decision, vec![])
        .unwrap();
    let grant = engine.grant(&decision, &committed, &action, None).unwrap();
    let authorization = authorize_rights_profile(
        grant,
        &action,
        root,
        "operator_local",
        registration,
        &["approved".into()],
        &decision,
        &committed,
    )
    .unwrap();
    append_rights_profile(
        authorization,
        RightsProfileRecord {
            version: String::new(),
            rights_profile_id: "rights@1".into(),
            artifact_id: registration.artifact_id.clone(),
            license: "internal".into(),
            review_status: ReviewStatus::Approved,
            accepted: true,
            authority_decision_ref: String::new(),
            authority_decision_hash: String::new(),
            authority_action_hash: String::new(),
            created_at: "now".into(),
            record_hash: String::new(),
        },
    )
    .unwrap();
}

fn append_validated_domain_model(root: &Path) -> String {
    let content = "@namespace \"demo\"\n@version \"1.0.0\"\nEntity \"concept:artifact\" in demo\nResource \"class:artifact\" units in demo\nFlow \"class:artifact\" from \"concept:artifact\" to \"concept:artifact\" quantity 1\n";
    let model = sea_forge_domainforge::load_validate(&sea_forge_domainforge::SeaSourceSet {
        entry_uri: "demo.sea".into(),
        files: vec![sea_forge_domainforge::SourceFile {
            uri: "demo.sea".into(),
            sha256: "418a156fd7e1237309bf4bdae37cb6a96993062a76d98bca8f950330fb59a4cc".into(),
            content: content.into(),
        }],
    })
    .unwrap();
    for source in &model.model_ref.source_refs {
        LedgerStream::open(root, "artifact-ip", "operator_local")
            .unwrap()
            .commit_typed(
                "artifact_evidence",
                vec![format!("evi_source_{}", source.uri)],
                &EvidenceRecord {
                    version: "0.2".into(),
                    evidence_id: format!("evi_source_{}", source.uri),
                    run_id: "run_source".into(),
                    kind: EvidenceKind::Artifact,
                    uri: source.uri.clone(),
                    sha256: Some(source.sha256.clone()),
                    source_event_id: "evt_source".into(),
                    metadata: BTreeMap::new(),
                    cell_id: None,
                },
                vec![],
            )
            .unwrap();
    }
    append_domain_model_ref(root, "operator_local", &model).unwrap();
    model.model_ref.semantic_model_sha256
}

#[test]
fn conformance_m8_cli_rejects_caller_governance_refs_before_side_effects() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    let policy_path = temp.path().join("policy.yaml");
    policy(&policy_path);
    let input_path = temp.path().join("hostile.json");
    fs::write(
        &input_path,
        serde_json::json!({
            "transition_token_id": "tok_hostile",
            "transition_kind": "synthesize",
            "mode": "promote",
            "from_stage": "cognitive",
            "to_stage": "intellectual",
            "source_artifact_ids": ["art_model"],
            "result_artifact_id": "art_model",
            "derived_from": [],
            "input_content_identities": ["sha256:content"],
            "output_content_identity": "sha256:content",
            "parent_transition_token_ids": [],
            "gate_profile_ref": "synthesize@1",
            "gate_profile_hash": "sha256:profile",
            "value_evidence_refs": [],
            "value_evidence": [],
            "rights_profile_ref": null,
            "semantic_refs": [],
            "semantic_model_ref": null,
            "identity_status_before": "pre_mint",
            "identity_status_after": "pre_mint",
            "attestation_ref": null,
            "degraded_controls": [],
            "criteria_ref": "caller-controlled"
        })
        .to_string(),
    )
    .unwrap();

    let output = Command::new(cli_bin())
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "synthesize",
            input_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        !root.exists(),
        "schema rejection must precede all state effects"
    );
}

#[test]
fn conformance_m8_cli_capitalize_commits_one_pending_and_approval_then_exits_5() {
    let temp = tempfile::tempdir().unwrap();
    // The cell is reached through a symlink, as every temp path is on macOS.
    fs::create_dir(temp.path().join("real")).unwrap();
    std::os::unix::fs::symlink(temp.path().join("real"), temp.path().join("link")).unwrap();
    let root = temp.path().join("link").join("state");
    let policy_path = temp.path().join("policy.yaml");
    fs::write(
        &policy_path,
        with_settlement_approval(&format!(
            r#"version: "0.1"
identity:
  source: test
  allow_unresolved: false
identity_bindings:
  - principal: operator_local
    actor_type: human
    role: operator
  - principal: security_officer
    actor_type: human
    role: R-SO
sod_rules:
  - name: capitalization_requester_approver
    requester_role: operator
    approver_role: R-SO
    operation_kind: transition_artifact_stage
    transition_kind: capitalize
    allow_same_principal: false
settlement_authorities:
  - authority_ref: swe_seed_test
    adapter: swe_seed
    command: ["{}", "internal-test-swe-seed"]
    timeout_secs: 5
    trust_anchor_ref: test-anchor
    declarer_actor_id: swe_seed_verifier
    permitted_declarer_roles: [R-AA]
    standing_basis: test-attested-verifier
    may_issue_strong: true
rules:
  - name: synthesize
    verdict: allow
    actor_role: operator
    operation_kind: transition_artifact_stage
    transition_kind: synthesize
    from_stage: cognitive
    to_stage: intellectual
    modes: [promote]
    gate_profile_ref: synthesize@1
    required_settlement_strength: local
    qualifying_value_evidence_kinds: []
    requires_approval: false
    license_allowlist: [internal]
  - name: productize
    verdict: allow
    actor_role: operator
    operation_kind: transition_artifact_stage
    transition_kind: productize
    from_stage: intellectual
    to_stage: product
    modes: [promote]
    gate_profile_ref: productize@1
    required_settlement_strength: local
    qualifying_value_evidence_kinds: []
    requires_approval: false
    license_allowlist: [internal]
  - name: capitalize
    verdict: allow
    actor_role: operator
    operation_kind: transition_artifact_stage
    transition_kind: capitalize
    from_stage: product
    to_stage: capital
    modes: [promote]
    gate_profile_ref: capitalize@1
    required_settlement_strength: strong
    qualifying_value_evidence_kinds: [adoption]
    requires_approval: true
    license_allowlist: [internal]
  - name: evaluate
    verdict: allow
    actor_role: operator
    operation_kind: execute_command
    argv0: sea-forge
    environment: transition_env@0.1.0
  - name: resolve-approval
    verdict: allow
    actor_role: R-SO
    operation_kind: approval_resolution
"#,
            cli_bin().display()
        )),
    )
    .unwrap();
    let bin = cli_bin();
    environment(&root, &bin, true);
    let registration = append_registration(
        &root,
        "operator_local",
        &commit_evidence(&root).clone(),
        VerifiedArtifactRegistrationInput {
            name: "model.sea".into(),
            version: "1".into(),
            rights_profile_ref: Some("rights@1".into()),
            case_id: "case_source".into(),
            derived_from: vec![],
            created_at: "now".into(),
        },
    )
    .unwrap();
    let semantic_model_ref = append_validated_domain_model(&root);
    let synth_hash = store_gate_profile(&root, &profile()).unwrap();
    let synth_path = temp.path().join("synthesize.json");
    fs::write(
        &synth_path,
        serde_json::to_vec(&proposal(
            &registration,
            synth_hash,
            TransitionKind::Synthesize,
        ))
        .unwrap(),
    )
    .unwrap();
    let _server = TestServer::start(&root, &policy_path);
    run_governed_transition(&bin, &root, "synthesize", &synth_path);
    let synth_token_id = last_transition_token_id(&root);

    let mut productize_profile = profile();
    productize_profile.profile_ref = "productize@1".into();
    productize_profile.transition_kind = TransitionKind::Productize;
    let productize_hash = store_gate_profile(&root, &productize_profile).unwrap();
    let mut productize_input = input(&registration, productize_hash, TransitionKind::Productize);
    productize_input.gate_profile_ref = "productize@1".into();
    productize_input.transition_token_id = "tok_product".into();
    productize_input.parent_transition_token_ids = vec![synth_token_id];
    let productize_path = temp.path().join("productize.json");
    fs::write(
        &productize_path,
        serde_json::to_vec(&TransitionProposal::from(&productize_input)).unwrap(),
    )
    .unwrap();
    run_governed_transition(&bin, &root, "productize", &productize_path);
    let product_token_id = last_transition_token_id(&root);

    let mut gate = profile();
    gate.profile_ref = "capitalize@1".into();
    gate.transition_kind = TransitionKind::Capitalize;
    gate.required_settlement_strength = Some("strong".into());
    gate.qualifying_value_evidence_kinds = vec!["adoption".into()];
    gate.required_rights_review = vec!["approved".into()];
    gate.semantic_reference_classes = vec![SemanticReferenceClass::Concept];
    gate.requires_approval = true;
    let hash = store_gate_profile(&root, &gate).unwrap();
    let mut capital = input(&registration, hash, TransitionKind::Capitalize);
    capital.gate_profile_ref = "capitalize@1".into();
    capital.transition_token_id = "tok_capital".into();
    capital.parent_transition_token_ids = vec![product_token_id];
    capital.value_evidence_refs = vec!["value_adoption".into()];
    capital.value_evidence = vec![ValueEvidenceRef {
        reference: "value_adoption".into(),
        case_id: "case_other".into(),
        kind: "adoption".into(),
    }];
    capital.rights_profile_ref = Some("rights@1".into());
    capital.semantic_refs = vec![SemanticAnchor {
        class: SemanticReferenceClass::Concept,
        reference: "concept:artifact".into(),
    }];
    capital.semantic_model_ref = Some(semantic_model_ref);
    let input_path = temp.path().join("capitalize.json");
    fs::write(
        &input_path,
        serde_json::to_vec(&TransitionProposal::from(&capital)).unwrap(),
    )
    .unwrap();

    let output = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "capitalize",
            input_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(5),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let case_id = String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("case_id="))
        .unwrap()
        .to_owned();
    let case_ledger = root.join("ledgers").join(format!("case-{case_id}"));
    let entries = fs::read_to_string(case_ledger.join("entries.jsonl")).unwrap();
    let records = entries
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        records
            .iter()
            .filter(|entry| entry["record_kind"] == "pending_artifact_transition")
            .count(),
        1
    );
    assert_eq!(
        records
            .iter()
            .filter(|entry| entry["record_kind"] == "approval_request")
            .count(),
        1
    );
    let decision = records
        .iter()
        .find(|entry| {
            entry["record_kind"] == "authority_decision"
                && entry["payload"]["operation"]["resource_type"] == "transition_artifact_stage"
        })
        .unwrap();
    let pending = records
        .iter()
        .find(|entry| entry["record_kind"] == "pending_artifact_transition")
        .unwrap();
    let criteria = records
        .iter()
        .find(|entry| entry["record_kind"] == "settlement_criteria")
        .unwrap();
    let approval = records
        .iter()
        .find(|entry| entry["record_kind"] == "approval_request")
        .unwrap();
    assert_eq!(decision["payload"]["verdict"], "escalate");
    assert_eq!(
        decision["payload"]["operation"]["parameters"]["transition_kind"],
        "capitalize"
    );
    assert_eq!(
        pending["payload"]["case_id"],
        decision["payload"]["audit_record"]["case_id"]
    );
    assert_eq!(pending["payload"]["run_id"], decision["payload"]["run_id"]);
    assert_eq!(
        pending["payload"]["authority_decision_ref"],
        decision["payload"]["decision_id"]
    );
    assert_eq!(
        pending["payload"]["authority_decision_hash"],
        decision["payload_hash"]
    );
    assert_eq!(
        pending["payload"]["approval_ref"],
        approval["payload"]["approval_id"]
    );
    assert_eq!(
        pending["payload"]["criteria_sha256"],
        criteria["payload"]["criteria_sha256"]
    );
    assert_eq!(
        pending["payload"]["criteria_record_hash"],
        criteria["payload"]["criteria_record_hash"]
    );

    let source_run_id = "run_adoption_source";
    let source_settlement_ref = "settlement_adoption_source";
    let source_evidence_ref = "evi_adoption_source";
    let source_stream = LedgerStream::open(&root, "case-case_other", "operator_local").unwrap();
    source_stream
        .commit_typed(
            "run_evidence",
            vec![source_evidence_ref.into()],
            &EvidenceRecord {
                version: "0.2".into(),
                evidence_id: source_evidence_ref.into(),
                run_id: source_run_id.into(),
                kind: EvidenceKind::ExecutionResult,
                uri: "runs/run_adoption_source/evidence.json".into(),
                sha256: Some("sha256:adoption".into()),
                source_event_id: "evt_adoption".into(),
                metadata: BTreeMap::from([(
                    "canonical_value_evidence_kind".into(),
                    "adoption".into(),
                )]),
                cell_id: None,
            },
            vec![],
        )
        .unwrap();
    source_stream
        .commit_typed(
            "settlement_event",
            vec![source_settlement_ref.into()],
            &serde_json::json!({
                "version": "0.2", "settlement_id": source_settlement_ref,
                "run_id": source_run_id, "status": "accepted",
                "basis": ["source_value_demonstrated"], "review_required": false,
                "settled_at": "now", "criteria_ref": "criteria_source"
            }),
            vec![],
        )
        .unwrap();
    append_value_evidence_source(
        &root,
        "operator_local",
        ValueEvidenceSourceRecord {
            version: String::new(),
            evidence_id: "value_adoption_source".into(),
            kind: "adoption".into(),
            case_id: "case_other".into(),
            originating_case_id: case_id.clone(),
            evidence_refs: vec![source_evidence_ref.into()],
            source_run_id: source_run_id.into(),
            settlement_ref: source_settlement_ref.into(),
            created_at: "now".into(),
            record_hash: String::new(),
        },
    )
    .unwrap();
    append_value_evidence(
        &root,
        "operator_local",
        ValueEvidenceRecord {
            version: String::new(),
            value_evidence_id: "value_adoption".into(),
            kind: "adoption".into(),
            case_id: "case_other".into(),
            evidence_refs: vec!["value_adoption_source".into()],
            accepted: false,
            created_at: "now".into(),
            record_hash: String::new(),
        },
    )
    .unwrap();
    append_authorized_rights_profile(&root, &registration);
    let rights = LedgerStream::open(&root, "artifact-ip", "operator_local")
        .unwrap()
        .read_entries()
        .unwrap()
        .iter()
        .find(|entry| entry.record_kind == "artifact_rights_profile")
        .cloned()
        .unwrap();
    assert_eq!(
        rights.payload["authority_action_hash"],
        sea_forge_ledger::types::hash_canonical(&canonical_rights_action(
            &registration,
            &["approved".into()],
        ))
        .unwrap(),
    );
    let approval_id = approval["payload"]["approval_id"].as_str().unwrap();
    let approved = Command::new(&bin)
        .args([
            "approve",
            &case_id,
            approval_id,
            "--root",
            root.to_str().unwrap(),
            "--policy",
            policy_path.to_str().unwrap(),
            "--actor",
            "security_officer",
        ])
        .output()
        .unwrap();
    assert!(approved.status.success());
    let resume_args = [
        "resume",
        &case_id,
        "--root",
        root.to_str().unwrap(),
        "--policy",
        policy_path.to_str().unwrap(),
    ];
    // The gate judges what was registered. Content changed while the approval waited is refused, not judged.
    let held = fs::read_dir(root.join("cases").join(&case_id).join("runs"))
        .unwrap()
        .map(|entry| entry.unwrap().path().join("sources/1"))
        .find(|path| path.is_file())
        .expect("the registered content is set aside when approval is asked for");
    let kept = fs::read(&held).unwrap();
    fs::write(&held, "something else").unwrap();
    let changed = Command::new(&bin).args(resume_args).output().unwrap();
    assert!(!changed.status.success());
    let why = String::from_utf8_lossy(&changed.stderr);
    assert!(why.contains("is not what was registered"), "{why}");
    fs::write(&held, &kept).unwrap();
    // The case is approved, but the external settlement it needs is not: resume parks with exit 5 before any
    // declaration is made.
    let awaiting = Command::new(&bin).args(resume_args).output().unwrap();
    assert_eq!(
        awaiting.status.code(),
        Some(5),
        "{}",
        String::from_utf8_lossy(&awaiting.stderr)
    );
    assert!(String::from_utf8_lossy(&awaiting.stdout).contains("settlement_pending_id="));
    let parked_entries = fs::read_to_string(case_ledger.join("entries.jsonl")).unwrap();
    assert!(!parked_entries.contains("\"record_kind\":\"settlement_declaration\""));
    // The requester cannot approve its own settlement, even with the approval rule in force.
    assert!(resolve_pending_settlement(&root, &policy_path, "operator_local").is_err());
    // The same refusal holds through the CLI approve path, which resolves settlement approvals.
    let settlement_pending = settlement_pending_records(&root).unwrap();
    assert_eq!(
        settlement_pending.len(),
        1,
        "one settlement awaits approval"
    );
    let settlement_approval = settlement_approval_id(&settlement_pending[0].pending_id);
    let approve_args = |actor: &str| {
        vec![
            "approve".to_string(),
            case_id.clone(),
            settlement_approval.clone(),
            "--root".to_string(),
            root.to_str().unwrap().to_string(),
            "--policy".to_string(),
            policy_path.to_str().unwrap().to_string(),
            "--actor".to_string(),
            actor.to_string(),
        ]
    };
    let requester = Command::new(&bin)
        .args(approve_args("operator_local"))
        .output()
        .unwrap();
    assert!(
        !requester.status.success(),
        "the requester approved its own settlement"
    );
    // A distinct operator approves the settlement through the CLI; then resume completes it.
    let approved = Command::new(&bin)
        .args(approve_args(SETTLEMENT_APPROVER))
        .output()
        .unwrap();
    assert!(
        approved.status.success(),
        "{}",
        String::from_utf8_lossy(&approved.stderr)
    );
    let resumed = Command::new(&bin).args(resume_args).output().unwrap();
    assert!(
        resumed.status.success(),
        "{}",
        String::from_utf8_lossy(&resumed.stderr)
    );
    let case_entries = fs::read_to_string(case_ledger.join("entries.jsonl")).unwrap();
    assert_eq!(
        case_entries
            .matches("\"record_kind\":\"artifact_transition_claim_manifest\"")
            .count(),
        1
    );
    assert_eq!(
        case_entries
            .matches("\"record_kind\":\"settlement_declaration\"")
            .count(),
        1
    );
    let artifact_entries =
        fs::read_to_string(root.join("ledgers/artifact-ip/entries.jsonl")).unwrap();
    assert_eq!(
        artifact_entries
            .matches("\"record_kind\":\"artifact_transition\"")
            .count(),
        3
    );
}

#[test]
fn conformance_m8_cli_transition_uses_completed_case_and_rejects_teleport_without_case() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    let policy_path = temp.path().join("policy.yaml");
    policy(&policy_path);
    let registration = append_registration(
        &root,
        "operator_local",
        &commit_evidence(&root).clone(),
        VerifiedArtifactRegistrationInput {
            name: "model.sea".into(),
            version: "1".into(),
            rights_profile_ref: Some("rights@1".into()),
            case_id: "case_source".into(),
            derived_from: vec![],
            created_at: "now".into(),
        },
    )
    .unwrap();
    let hash = store_gate_profile(&root, &profile()).unwrap();
    let input_path = temp.path().join("input.json");
    fs::write(
        &input_path,
        serde_json::to_vec(&proposal(&registration, hash, TransitionKind::Synthesize)).unwrap(),
    )
    .unwrap();
    let bin = cli_bin();
    environment(&root, &bin, true);
    // An evaluator command the policy escalates cannot be parked: resume could not commit
    // the transition. The request is refused, with no approval left waiting.
    let escalating = temp.path().join("escalating.yaml");
    let policy_text = fs::read_to_string(&policy_path).unwrap();
    let escalating_text = policy_text.replace(
        "- name: evaluate\n    verdict: allow",
        "- name: evaluate\n    verdict: escalate",
    );
    assert_ne!(escalating_text, policy_text);
    fs::write(&escalating, escalating_text).unwrap();
    {
        let _server = TestServer::start(&root, &escalating);
        let refused = Command::new(&bin)
            .args([
                "artifact",
                "--root",
                root.to_str().unwrap(),
                "synthesize",
                input_path.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(!refused.status.success());
        let stderr = String::from_utf8_lossy(&refused.stderr);
        assert!(stderr.contains("escalates the transition"), "{stderr}");
        assert!(sea_forge_core::approvals::pending(&root)
            .unwrap()
            .is_empty());
        let opened = fs::read_dir(root.join("cases"))
            .into_iter()
            .flatten()
            .any(|case| case.unwrap().path().join("case.json").exists());
        assert!(!opened, "a refused transition must not open a case");
    }
    // The same holds when the transition itself needs approval: approving it would not
    // approve the command.
    {
        let root = temp.path().join("gated-state");
        let registration = append_registration(
            &root,
            "operator_local",
            &commit_evidence(&root).clone(),
            VerifiedArtifactRegistrationInput {
                name: "model.sea".into(),
                version: "1".into(),
                rights_profile_ref: Some("rights@1".into()),
                case_id: "case_source".into(),
                derived_from: vec![],
                created_at: "now".into(),
            },
        )
        .unwrap();
        environment(&root, &bin, true);
        let mut gate = profile();
        gate.requires_approval = true;
        let hash = store_gate_profile(&root, &gate).unwrap();
        let gated_input = temp.path().join("gated.json");
        fs::write(
            &gated_input,
            serde_json::to_vec(&proposal(&registration, hash, TransitionKind::Synthesize)).unwrap(),
        )
        .unwrap();
        let gated_policy = temp.path().join("gated.yaml");
        fs::write(
            &gated_policy,
            fs::read_to_string(&escalating)
                .unwrap()
                .replace("requires_approval: false", "requires_approval: true"),
        )
        .unwrap();
        let _server = TestServer::start(&root, &gated_policy);
        let refused = Command::new(&bin)
            .args([
                "artifact",
                "--root",
                root.to_str().unwrap(),
                "synthesize",
                gated_input.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&refused.stderr);
        assert!(!refused.status.success());
        assert!(stderr.contains("escalates the transition"), "{stderr}");
        assert!(sea_forge_core::approvals::pending(&root)
            .unwrap()
            .is_empty());
    }
    let refused_cases = fs::read_dir(root.join("cases")).map_or(0, Iterator::count);
    let _server = TestServer::start(&root, &policy_path);
    let unauthorized = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "attest",
            &registration.artifact_id,
            "--requester-role",
            "R-AA",
        ])
        .output()
        .unwrap();
    assert!(!unauthorized.status.success());
    assert!(!root.join("ledgers/ifl/entries.jsonl").exists());
    let authorized = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "attest",
            &registration.artifact_id,
        ])
        .output()
        .unwrap();
    assert!(
        authorized.status.success(),
        "{}",
        String::from_utf8_lossy(&authorized.stderr)
    );
    assert!(fs::read_to_string(root.join("ledgers/ifl/entries.jsonl"))
        .unwrap()
        .contains("artifact_identity_attestation"));
    let verified = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "verify",
            "--artifact-id",
            &registration.artifact_id,
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&verified.stdout);
    assert!(
        stdout.contains("\"identity_status\": \"attested\""),
        "{stdout}{}",
        String::from_utf8_lossy(&verified.stderr)
    );
    let allowed = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "synthesize",
            input_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        allowed.status.success(),
        "{}",
        String::from_utf8_lossy(&allowed.stderr)
    );
    let cases = fs::read_dir(root.join("cases")).unwrap().count();
    assert_eq!(cases, refused_cases + 1);
    let artifact_ledger =
        fs::read_to_string(root.join("ledgers/artifact-ip/entries.jsonl")).unwrap();
    let transition_entry = artifact_ledger
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|entry| entry["record_kind"] == "artifact_transition")
        .unwrap();
    assert_eq!(
        transition_entry["payload"]["authority_decision_refs"],
        serde_json::json!(["auth_02"])
    );

    let bad_path = temp.path().join("bad.json");
    let mut bad = input(
        &registration,
        store_gate_profile(&root, &profile()).unwrap(),
        TransitionKind::Productize,
    );
    bad.from_stage = ArtifactStage::Cognitive;
    bad.to_stage = ArtifactStage::Product;
    fs::write(
        &bad_path,
        serde_json::to_vec(&TransitionProposal::from(&bad)).unwrap(),
    )
    .unwrap();
    let denied = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "productize",
            bad_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!denied.status.success());
    assert_eq!(fs::read_dir(root.join("cases")).unwrap().count(), cases);
}

#[test]
fn conformance_m8_cli_profile_evaluator_controls_token_commit() {
    let bin = cli_bin();
    for succeeds in [false, true] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("state");
        let policy_path = temp.path().join("policy.yaml");
        policy(&policy_path);
        environment(&root, &bin, succeeds);
        let registration = append_registration(
            &root,
            "operator_local",
            &commit_evidence(&root).clone(),
            VerifiedArtifactRegistrationInput {
                name: "model.sea".into(),
                version: "1".into(),
                rights_profile_ref: Some("rights@1".into()),
                case_id: "case_source".into(),
                derived_from: vec![],
                created_at: "now".into(),
            },
        )
        .unwrap();
        let hash = store_gate_profile(&root, &profile()).unwrap();
        let input_path = temp.path().join("input.json");
        fs::write(
            &input_path,
            serde_json::to_vec(&proposal(&registration, hash, TransitionKind::Synthesize)).unwrap(),
        )
        .unwrap();

        let _server = TestServer::start(&root, &policy_path);
        let output = Command::new(&bin)
            .args([
                "artifact",
                "--root",
                root.to_str().unwrap(),
                "synthesize",
                input_path.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert_eq!(
            output.status.success(),
            succeeds,
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        let artifact_ledger =
            fs::read_to_string(root.join("ledgers/artifact-ip/entries.jsonl")).unwrap();
        assert_eq!(artifact_ledger.contains("artifact_transition"), succeeds);
        let case_ledger = fs::read_dir(root.join("ledgers"))
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("case-case_"))
            })
            .unwrap();
        let entries = fs::read_to_string(case_ledger.join("entries.jsonl")).unwrap();
        assert!(entries.contains(&format!(
            "evaluator_score:transition_env@0.1.0.stage_gate={}",
            u8::from(succeeds)
        )));
        assert!(entries.contains("evi_artifact"));
        let case_dir = fs::read_dir(root.join("cases"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let events = fs::read_to_string(case_dir.join("case-events.jsonl")).unwrap();
        let item_events: Vec<(String, serde_json::Value)> = events
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .filter(|event| event["plan_item_id"].is_string())
            .inspect(|event| {
                // The horizon links the item to this run, so it must be a real one.
                let run = event["run_id"].as_str().unwrap();
                assert!(case_dir.join("runs").join(run).is_dir(), "{event}");
            })
            .map(|event| {
                (
                    event["kind"].as_str().unwrap().to_owned(),
                    event["payload"].clone(),
                )
            })
            .collect();
        // The check ran to completion either way, so its settlement is accepted and carries
        // the score. The profile threshold is what withholds the token, asserted above.
        assert_eq!(item_events[0].0, "settlement_recorded");
        assert_eq!(item_events[0].1["status"], "accepted");
        assert_eq!(item_events[1].0, "item_completed");
        let plan: serde_json::Value =
            serde_json::from_slice(&fs::read(case_dir.join("plan.json")).unwrap()).unwrap();
        assert_eq!(plan["items"][0]["operations"], serde_json::json!([]));
        assert_eq!(
            plan["items"][0]["settlement_criteria"]["evaluator"],
            "transition_env@0.1.0.stage_gate"
        );
        assert_eq!(plan["items"][0]["environment"], "transition_env@0.1.0");
        assert!(!serde_json::to_string(&plan)
            .unwrap()
            .contains("transition.ok"));
    }
}

#[test]
fn conformance_m8_cli_parks_external_gate_profiles_without_fabricating_records() {
    for (requires_approval, expires) in [(true, false), (true, true), (false, false)] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("state");
        let policy_path = temp.path().join("policy.yaml");
        policy(&policy_path);
        let bin = cli_bin();
        environment(&root, &bin, true);
        let registration = append_registration(
            &root,
            "operator_local",
            &commit_evidence(&root).clone(),
            VerifiedArtifactRegistrationInput {
                name: "model.sea".into(),
                version: "1".into(),
                rights_profile_ref: Some("rights@1".into()),
                case_id: "case_source".into(),
                derived_from: vec![],
                created_at: "now".into(),
            },
        )
        .unwrap();
        let mut gate = profile();
        gate.requires_approval = requires_approval;
        gate.required_settlement_strength = (!requires_approval).then(|| "strong".into());
        let hash = store_gate_profile(&root, &gate).unwrap();
        let mut policy_text = fs::read_to_string(&policy_path)
            .unwrap()
            .replace("requires_approval: false", "requires_approval: true");
        let authority_command = temp.path().join("swe-seed-authority");
        if gate.required_settlement_strength.as_deref() == Some("strong") {
            policy_text = policy_text.replace(
                "required_settlement_strength: local",
                "required_settlement_strength: strong",
            );
            // The authority command is its own copy of the binary, so an outage can be simulated by removing it:
            // a command that cannot be started cannot have declared anything.
            policy_text = policy_text.replace(
                &format!("\"{}\", \"internal-test-swe-seed\"", bin.display()),
                &format!(
                    "\"{}\", \"internal-test-swe-seed\"",
                    authority_command.display()
                ),
            );
            assert!(policy_text.contains(&authority_command.display().to_string()));
            fs::copy(&bin, &authority_command).unwrap();
            policy_text = with_settlement_approval(&policy_text);
        }
        fs::write(&policy_path, policy_text).unwrap();
        let _server = TestServer::start(&root, &policy_path);
        let input_path = temp.path().join("input.json");
        fs::write(
            &input_path,
            serde_json::to_vec(&proposal(&registration, hash, TransitionKind::Synthesize)).unwrap(),
        )
        .unwrap();

        let output = Command::new(&bin)
            .args([
                "artifact",
                "--root",
                root.to_str().unwrap(),
                "synthesize",
                input_path.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(5),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("case_state=awaiting_approval"));
        let case_id = String::from_utf8_lossy(&output.stdout)
            .lines()
            .find_map(|line| line.strip_prefix("case_id="))
            .unwrap()
            .to_owned();
        assert_eq!(fs::read_dir(root.join("cases")).unwrap().count(), 1);
        let case_ledger = fs::read_dir(root.join("ledgers"))
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("case-case_"))
            })
            .unwrap();
        let entries = fs::read_to_string(case_ledger.join("entries.jsonl")).unwrap();
        let record_kinds = entries
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .map(|entry| entry["record_kind"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(
            record_kinds
                .iter()
                .filter(|kind| *kind == "pending_artifact_transition")
                .count(),
            1
        );
        assert_eq!(
            record_kinds
                .iter()
                .filter(|kind| *kind == "approval_request")
                .count(),
            1
        );
        let artifact_ledger =
            fs::read_to_string(root.join("ledgers/artifact-ip/entries.jsonl")).unwrap();
        assert!(!artifact_ledger.contains("artifact_transition"));
        assert!(!artifact_ledger.contains("settlement_declaration"));

        if gate.required_settlement_strength.as_deref() == Some("strong") {
            let approval_id = entries
                .lines()
                .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
                .find(|entry| entry["record_kind"] == "approval_request")
                .unwrap()["payload"]["approval_id"]
                .as_str()
                .unwrap()
                .to_owned();
            let approved = Command::new(&bin)
                .args([
                    "approve",
                    &case_id,
                    &approval_id,
                    "--root",
                    root.to_str().unwrap(),
                    "--policy",
                    policy_path.to_str().unwrap(),
                    "--actor",
                    "security_officer",
                ])
                .output()
                .unwrap();
            assert!(
                approved.status.success(),
                "{}",
                String::from_utf8_lossy(&approved.stderr)
            );
            let resume_args = [
                "resume",
                &case_id,
                "--root",
                root.to_str().unwrap(),
                "--policy",
                policy_path.to_str().unwrap(),
            ];
            // Case approved, settlement not yet approved: resume parks with exit 5 and makes no declaration.
            let awaiting = Command::new(&bin).args(resume_args).output().unwrap();
            assert_eq!(awaiting.status.code(), Some(5));
            assert!(String::from_utf8_lossy(&awaiting.stdout).contains("settlement_pending_id="));
            assert!(!fs::read_to_string(case_ledger.join("entries.jsonl"))
                .unwrap()
                .contains("\"record_kind\":\"settlement_declaration\""));
            // A distinct operator approves the settlement through the real resolution path.
            approve_pending_settlement(&root, &policy_path, SETTLEMENT_APPROVER);
            // The authority is unavailable because its command cannot be started, so it cannot have declared: the
            // attempt is released and parks with exit 5, declaring nothing. (A command that started and then failed
            // is ambiguous and keeps the lease instead; that is covered where the transport and the claim meet.)
            fs::remove_file(&authority_command).unwrap();
            let parked = Command::new(&bin).args(resume_args).output().unwrap();
            assert_eq!(
                parked.status.code(),
                Some(5),
                "{}",
                String::from_utf8_lossy(&parked.stderr)
            );
            let outage_case_entries =
                fs::read_to_string(case_ledger.join("entries.jsonl")).unwrap();
            assert!(!outage_case_entries.contains("\"record_kind\":\"settlement_declaration\""));
            assert!(
                !fs::read_to_string(root.join("ledgers/artifact-ip/entries.jsonl"))
                    .unwrap()
                    .contains("\"record_kind\":\"artifact_transition\"")
            );
            fs::copy(&bin, &authority_command).unwrap();
            let resumed = Command::new(&bin).args(resume_args).output().unwrap();
            assert!(
                resumed.status.success(),
                "{}",
                String::from_utf8_lossy(&resumed.stderr)
            );
            assert!(String::from_utf8_lossy(&resumed.stdout).contains("case_state=completed"));
            let replayed = Command::new(&bin).args(resume_args).output().unwrap();
            assert!(
                replayed.status.success(),
                "{}",
                String::from_utf8_lossy(&replayed.stderr)
            );
            let case_entries = fs::read_to_string(case_ledger.join("entries.jsonl")).unwrap();
            assert_eq!(
                case_entries
                    .matches("\"record_kind\":\"artifact_transition_claim_manifest\"")
                    .count(),
                1
            );
            assert_eq!(
                case_entries
                    .matches("\"record_kind\":\"settlement_declaration\"")
                    .count(),
                1
            );
            assert_eq!(
                case_entries
                    .matches("\"record_kind\":\"artifact_transition_terminal\"")
                    .count(),
                1
            );
            let artifact_entries =
                fs::read_to_string(root.join("ledgers/artifact-ip/entries.jsonl")).unwrap();
            assert_eq!(
                artifact_entries
                    .matches("\"record_kind\":\"artifact_transition\"")
                    .count(),
                1
            );
        } else {
            let approval_id = entries
                .lines()
                .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
                .find(|entry| entry["record_kind"] == "approval_request")
                .unwrap()["payload"]["approval_id"]
                .as_str()
                .unwrap()
                .to_owned();
            if expires {
                let mut resolution: sea_forge_core::types::ApprovalRequest = entries
                    .lines()
                    .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
                    .find(|entry| entry["record_kind"] == "approval_request")
                    .map(|entry| serde_json::from_value(entry["payload"].clone()).unwrap())
                    .unwrap();
                resolution.status = sea_forge_core::types::ApprovalStatus::Expired;
                resolution.resolved_at = Some(resolution.expires_at.clone());
                LedgerStream::open(&root, format!("case-{case_id}"), "security_officer")
                    .unwrap()
                    .commit_typed_once(
                        "approval_resolution",
                        &approval_id,
                        vec![case_id.clone(), approval_id.clone()],
                        &resolution,
                        vec![resolution.decision_id.clone()],
                    )
                    .unwrap();
            } else {
                let rejected = Command::new(&bin)
                    .args([
                        "reject",
                        &case_id,
                        &approval_id,
                        "--root",
                        root.to_str().unwrap(),
                        "--policy",
                        policy_path.to_str().unwrap(),
                        "--actor",
                        "security_officer",
                    ])
                    .output()
                    .unwrap();
                assert!(rejected.status.success());
            }
            let resumed = Command::new(&bin)
                .args([
                    "resume",
                    &case_id,
                    "--root",
                    root.to_str().unwrap(),
                    "--policy",
                    policy_path.to_str().unwrap(),
                ])
                .output()
                .unwrap();
            assert_eq!(resumed.status.code(), Some(4));
            let case_entries = fs::read_to_string(case_ledger.join("entries.jsonl")).unwrap();
            assert!(case_entries.contains(if expires {
                "approval_expired"
            } else {
                "approval_rejected"
            }));
            assert!(!case_entries.contains("\"record_kind\":\"settlement_declaration\""));
            assert!(
                !fs::read_to_string(root.join("ledgers/artifact-ip/entries.jsonl"))
                    .unwrap()
                    .contains("\"record_kind\":\"artifact_transition\"")
            );
        }
    }
}

/// A SWE_SEED command that starts and then fails (nonzero exit, or a timeout) may already have appended its
/// declaration, so `resume` keeps the claim open and exits 1 with `settlement_authority_call_failed`. A second
/// resume must not call the authority again: releasing the claim here would let it declare twice.
#[cfg(unix)]
#[test]
fn conformance_m8_resume_keeps_the_claim_when_a_started_authority_command_fails() {
    use std::os::unix::fs::PermissionsExt;
    for script_body in ["cat >/dev/null\nexit 1", "sleep 60"] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("state");
        let policy_path = temp.path().join("policy.yaml");
        policy(&policy_path);
        let bin = cli_bin();
        environment(&root, &bin, true);
        let registration = append_registration(
            &root,
            "operator_local",
            &commit_evidence(&root).clone(),
            VerifiedArtifactRegistrationInput {
                name: "model.sea".into(),
                version: "1".into(),
                rights_profile_ref: Some("rights@1".into()),
                case_id: "case_source".into(),
                derived_from: vec![],
                created_at: "now".into(),
            },
        )
        .unwrap();
        let mut gate = profile();
        gate.requires_approval = true;
        gate.required_settlement_strength = Some("strong".into());
        let hash = store_gate_profile(&root, &gate).unwrap();
        let authority_command = temp.path().join("swe-seed-authority");
        let marker = temp.path().join("authority-calls");
        let policy_text = fs::read_to_string(&policy_path)
            .unwrap()
            .replace("requires_approval: false", "requires_approval: true")
            .replace(
                "required_settlement_strength: local",
                "required_settlement_strength: strong",
            )
            .replace(
                &format!("\"{}\", \"internal-test-swe-seed\"", bin.display()),
                &format!(
                    "\"{}\", \"internal-test-swe-seed\"",
                    authority_command.display()
                ),
            );
        assert!(policy_text.contains(&authority_command.display().to_string()));
        fs::write(&policy_path, with_settlement_approval(&policy_text)).unwrap();
        // The command starts (it records one line per invocation) and then fails.
        fs::write(
            &authority_command,
            format!(
                "#!/bin/sh\necho call >> {}\n{script_body}\n",
                marker.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&authority_command, fs::Permissions::from_mode(0o755)).unwrap();
        let input_path = temp.path().join("input.json");
        fs::write(
            &input_path,
            serde_json::to_vec(&proposal(&registration, hash, TransitionKind::Synthesize)).unwrap(),
        )
        .unwrap();
        let _server = TestServer::start(&root, &policy_path);
        let output = Command::new(&bin)
            .args([
                "artifact",
                "--root",
                root.to_str().unwrap(),
                "synthesize",
                input_path.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(5));
        let case_id = String::from_utf8_lossy(&output.stdout)
            .lines()
            .find_map(|line| line.strip_prefix("case_id="))
            .unwrap()
            .to_owned();
        let case_ledger = fs::read_dir(root.join("ledgers"))
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("case-case_"))
            })
            .unwrap();
        let entries = fs::read_to_string(case_ledger.join("entries.jsonl")).unwrap();
        let approval_id = entries
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .find(|entry| entry["record_kind"] == "approval_request")
            .unwrap()["payload"]["approval_id"]
            .as_str()
            .unwrap()
            .to_owned();
        let approved = Command::new(&bin)
            .args([
                "approve",
                &case_id,
                &approval_id,
                "--root",
                root.to_str().unwrap(),
                "--policy",
                policy_path.to_str().unwrap(),
                "--actor",
                "security_officer",
            ])
            .output()
            .unwrap();
        assert!(approved.status.success());
        let resume_args = [
            "resume",
            &case_id,
            "--root",
            root.to_str().unwrap(),
            "--policy",
            policy_path.to_str().unwrap(),
        ];
        let awaiting = Command::new(&bin).args(resume_args).output().unwrap();
        assert_eq!(awaiting.status.code(), Some(5));
        approve_pending_settlement(&root, &policy_path, SETTLEMENT_APPROVER);
        let pending_id = settlement_pending_records(&root).unwrap()[0]
            .pending_id
            .clone();

        let calls = || fs::read_to_string(&marker).map_or(0, |text| text.lines().count());
        let failed = Command::new(&bin).args(resume_args).output().unwrap();
        let stderr = String::from_utf8_lossy(&failed.stderr);
        assert_eq!(failed.status.code(), Some(1), "{stderr}");
        assert!(
            stderr.contains("settlement_authority_call_failed"),
            "{stderr}"
        );
        assert_eq!(calls(), 1, "the command was started once");
        assert_eq!(
            sea_forge_authority::cep::settlement_status(&root, &pending_id).unwrap(),
            sea_forge_authority::cep::SettlementStatus::Resuming { attempt: 1 },
            "a started command that failed keeps the claim open"
        );
        // The claim is still held, so a second resume must not reach the authority again.
        let again = Command::new(&bin).args(resume_args).output().unwrap();
        assert_ne!(again.status.code(), Some(0));
        assert_eq!(calls(), 1, "a held claim must not call the authority twice");
        assert!(!fs::read_to_string(case_ledger.join("entries.jsonl"))
            .unwrap()
            .contains("\"record_kind\":\"settlement_declaration\""));
    }
}

#[test]
fn conformance_m8_resume_expired_pending_approval_terminalizes_once() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    let source_root = temp.path().join("source-state");
    let policy_path = temp.path().join("policy.yaml");
    policy(&policy_path);
    let bin = cli_bin();
    environment(&source_root, &bin, true);
    let registration = append_registration(
        &source_root,
        "operator_local",
        &commit_evidence(&source_root),
        VerifiedArtifactRegistrationInput {
            name: "model.sea".into(),
            version: "1".into(),
            rights_profile_ref: Some("rights@1".into()),
            case_id: "case_source".into(),
            derived_from: vec![],
            created_at: "now".into(),
        },
    )
    .unwrap();
    let mut gate = profile();
    gate.requires_approval = true;
    let hash = store_gate_profile(&source_root, &gate).unwrap();
    let input_path = temp.path().join("input.json");
    fs::write(
        &input_path,
        serde_json::to_vec(&proposal(&registration, hash, TransitionKind::Synthesize)).unwrap(),
    )
    .unwrap();
    let policy_text = fs::read_to_string(&policy_path)
        .unwrap()
        .replace("requires_approval: false", "requires_approval: true");
    fs::write(&policy_path, policy_text).unwrap();
    let _server = TestServer::start(&source_root, &policy_path);
    let parked = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            source_root.to_str().unwrap(),
            "synthesize",
            input_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(parked.status.code(), Some(5));
    let case_id = String::from_utf8(parked.stdout)
        .unwrap()
        .lines()
        .find_map(|line| line.strip_prefix("case_id="))
        .unwrap()
        .to_owned();
    let source_stream =
        LedgerStream::open(&source_root, format!("case-{case_id}"), "test").unwrap();
    let source_entries = source_stream.read_entries().unwrap();
    let mut pending: PendingArtifactTransition = serde_json::from_value(
        source_entries
            .iter()
            .find(|entry| entry.record_kind == "pending_artifact_transition")
            .unwrap()
            .payload
            .clone(),
    )
    .unwrap();
    let mut approval: ApprovalRequest = serde_json::from_value(
        source_entries
            .iter()
            .find(|entry| entry.record_kind == "approval_request")
            .unwrap()
            .payload
            .clone(),
    )
    .unwrap();
    approval.expires_at = "2026-01-01T00:00:00Z".into();
    pending.approval_ref = approval.approval_id.clone();
    seal_pending_transition(&mut pending).unwrap();

    let case_dir = root.join("cases").join(&case_id);
    fs::create_dir_all(&case_dir).unwrap();
    fs::copy(
        source_root.join("cases").join(&case_id).join("case.json"),
        case_dir.join("case.json"),
    )
    .unwrap();
    let stream = LedgerStream::open(&root, format!("case-{case_id}"), "operator_local").unwrap();
    stream
        .commit_typed("approval_request", vec![case_id.clone()], &approval, vec![])
        .unwrap();
    stream
        .commit_typed(
            "pending_artifact_transition",
            vec![case_id.clone(), pending.run_id.clone()],
            &pending,
            vec![pending.authority_decision_ref.clone()],
        )
        .unwrap();

    let resume_args = [
        "resume",
        &case_id,
        "--root",
        root.to_str().unwrap(),
        "--policy",
        policy_path.to_str().unwrap(),
    ];
    let resumed = Command::new(&bin).args(resume_args).output().unwrap();
    assert_eq!(resumed.status.code(), Some(4));
    assert!(String::from_utf8_lossy(&resumed.stdout).contains("case_state=terminated"));
    assert!(!String::from_utf8_lossy(&resumed.stdout).contains("transition_token_id="));
    let entries = fs::read_to_string(
        root.join("ledgers")
            .join(format!("case-{case_id}"))
            .join("entries.jsonl"),
    )
    .unwrap();
    assert_eq!(
        entries
            .matches("\"record_kind\":\"approval_resolution\"")
            .count(),
        1
    );
    assert_eq!(
        entries
            .matches("\"record_kind\":\"artifact_transition_terminal\"")
            .count(),
        1
    );
    assert!(entries.contains("\"status\":\"expired\""));
    let ledger_entries = entries
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    let resolution: ApprovalRequest = serde_json::from_value(
        ledger_entries
            .iter()
            .find(|entry| entry["record_kind"] == "approval_resolution")
            .unwrap()["payload"]
            .clone(),
    )
    .unwrap();
    assert_eq!(resolution.approval_id, approval.approval_id);
    assert_eq!(resolution.decision_id, approval.decision_id);
    assert_eq!(resolution.criteria_ref, approval.criteria_ref);
    assert_eq!(resolution.criteria_sha256, approval.criteria_sha256);
    assert_eq!(
        resolution.criteria_record_hash,
        approval.criteria_record_hash
    );
    let terminal = ledger_entries
        .iter()
        .find(|entry| entry["record_kind"] == "artifact_transition_terminal")
        .unwrap();
    assert!(terminal["payload"]["transition_token_ref"].is_null());
    assert!(terminal["payload"]["declaration_ref"].is_null());

    let replayed = Command::new(&bin).args(resume_args).output().unwrap();
    assert_eq!(replayed.status.code(), Some(4));
    let replayed_entries = fs::read_to_string(
        root.join("ledgers")
            .join(format!("case-{case_id}"))
            .join("entries.jsonl"),
    )
    .unwrap();
    assert_eq!(replayed_entries, entries);
}

#[test]
fn conformance_m8_sfwp_register_transition_demote_verify_and_attest_end_to_end() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    let policy_path = temp.path().join("policy.yaml");
    policy(&policy_path);
    // Add governed demote rule to cell policy.
    let demote_rule = r#"  - name: demote-intellectual-to-cognitive
    verdict: allow
    actor_role: operator
    operation_kind: transition_artifact_stage
    transition_kind: demote
    from_stage: intellectual
    to_stage: cognitive
    modes: [promote]
    gate_profile_ref: demote@1
    required_settlement_strength: local
    qualifying_value_evidence_kinds: []
    requires_approval: false
    license_allowlist: [internal]
"#;
    let mut policy_text = fs::read_to_string(&policy_path).unwrap();
    policy_text.push_str(demote_rule);
    fs::write(&policy_path, policy_text).unwrap();

    let bin = cli_bin();
    environment(&root, &bin, true);
    let evidence_id = commit_evidence(&root);
    let _server = TestServer::start(&root, &policy_path);

    // 1) Missing request_id on protected artifact_register is refused by durable_locator_required.
    let no_req_id = call_sfwp(
        &root,
        &serde_json::json!({
            "verb": "artifact_register",
            "actor": {"actor_id": "operator_local", "role": "operator"},
            "registration": {
                "evidence_id": evidence_id,
                "name": "model.sea",
                "version": "1",
                "rights_profile_ref": "rights@1",
                "case_id": "case_source",
                "derived_from": [],
                "created_at": "now"
            }
        }),
    );
    assert_eq!(no_req_id["error_class"], "durable_locator_required");

    // 2) Register without rights_profile_ref is refused (IP-6).
    let no_rights_path = temp.path().join("register-no-rights.json");
    fs::write(
        &no_rights_path,
        serde_json::json!({
            "evidence_id": evidence_id,
            "name": "model.sea",
            "version": "1",
            "case_id": "case_source",
            "derived_from": [],
            "created_at": "now"
        })
        .to_string(),
    )
    .unwrap();
    let denied_reg = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "register",
            no_rights_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!denied_reg.status.success());

    // 3) Register with rights_profile_ref succeeds via CLI -> SFWP artifact_register.
    let reg_path = temp.path().join("register.json");
    fs::write(
        &reg_path,
        serde_json::json!({
            "evidence_id": evidence_id,
            "name": "model.sea",
            "version": "1",
            "rights_profile_ref": "rights@1",
            "case_id": "case_source",
            "derived_from": [],
            "created_at": "now"
        })
        .to_string(),
    )
    .unwrap();
    let reg_out = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "register",
            reg_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        reg_out.status.success(),
        "register failed: {}",
        String::from_utf8_lossy(&reg_out.stderr)
    );
    let registration: sea_forge_artifact_ip::ArtifactRegistrationRecord =
        serde_json::from_slice(&reg_out.stdout).unwrap();
    assert_eq!(registration.artifact_id, "art_model");

    // 4) Verify via CLI -> SFWP artifact_verify confirms Cognitive stage.
    let verify_initial = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "verify",
            "--artifact-id",
            &registration.artifact_id,
        ])
        .output()
        .unwrap();
    assert!(
        verify_initial.status.success(),
        "verify failed: {}",
        String::from_utf8_lossy(&verify_initial.stderr)
    );
    let verified_json: serde_json::Value = serde_json::from_slice(&verify_initial.stdout).unwrap();
    assert_eq!(verified_json["valid"], true);
    assert_eq!(
        verified_json["artifact"]["state"]["recognized_stage"],
        "cognitive"
    );

    // 5) Synthesize (Cognitive -> Intellectual) via CLI -> SFWP artifact_transition.
    let synth_hash = store_gate_profile(&root, &profile()).unwrap();
    let synth_path = temp.path().join("synth.json");
    fs::write(
        &synth_path,
        serde_json::to_vec(&proposal(
            &registration,
            synth_hash,
            TransitionKind::Synthesize,
        ))
        .unwrap(),
    )
    .unwrap();
    run_governed_transition(&bin, &root, "synthesize", &synth_path);
    let (_, tokens_after_synth) =
        sea_forge_artifact_ip::load_ledger_records(&root, "operator_local").unwrap();
    let synth_token = tokens_after_synth.last().unwrap().clone();
    assert_eq!(synth_token.to_stage, ArtifactStage::Intellectual);

    // 6) Demote (Intellectual -> Cognitive) via CLI -> SFWP artifact_transition.
    let mut demote_gate = profile();
    demote_gate.profile_ref = "demote@1".into();
    demote_gate.transition_kind = TransitionKind::Demote;
    let demote_hash = store_gate_profile(&root, &demote_gate).unwrap();
    let mut demote_in = input(&registration, demote_hash, TransitionKind::Demote);
    demote_in.transition_token_id = "tok_demote_sfwp".into();
    demote_in.from_stage = ArtifactStage::Intellectual;
    demote_in.to_stage = ArtifactStage::Cognitive;
    demote_in.parent_transition_token_ids = vec![synth_token.transition_token_id.clone()];
    demote_in.gate_profile_ref = demote_gate.profile_ref.clone();
    let demote_path = temp.path().join("demote.json");
    fs::write(
        &demote_path,
        serde_json::to_vec(&TransitionProposal::from(&demote_in)).unwrap(),
    )
    .unwrap();
    run_governed_transition(&bin, &root, "demote", &demote_path);
    let (_, tokens_after_demote) =
        sea_forge_artifact_ip::load_ledger_records(&root, "operator_local").unwrap();
    let demote_token = tokens_after_demote.last().unwrap().clone();
    assert_eq!(demote_token.transition_kind, TransitionKind::Demote);
    assert_eq!(demote_token.to_stage, ArtifactStage::Cognitive);

    // 7) Verify confirms rebuilt Cognitive stage after Demote and lists 2 transitions.
    let verify_after = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "verify",
            "--artifact-id",
            &registration.artifact_id,
        ])
        .output()
        .unwrap();
    assert!(verify_after.status.success());
    let verified_after: serde_json::Value = serde_json::from_slice(&verify_after.stdout).unwrap();
    assert_eq!(verified_after["valid"], true);
    assert_eq!(verified_after["transition_count"], 2);
    assert_eq!(
        verified_after["artifact"]["state"]["recognized_stage"],
        "cognitive"
    );

    // 8) Attest via CLI -> SFWP artifact_attest succeeds.
    let attest_out = Command::new(&bin)
        .args([
            "artifact",
            "--root",
            root.to_str().unwrap(),
            "attest",
            &registration.artifact_id,
        ])
        .output()
        .unwrap();
    assert!(
        attest_out.status.success(),
        "attest failed: {}",
        String::from_utf8_lossy(&attest_out.stderr)
    );
}

#[test]
fn conformance_m8_sfwp_cas_pin_and_ip1_refuses_plain_receipt_registration() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    let policy_path = temp.path().join("policy.yaml");
    policy(&policy_path);
    let evidence_id = commit_evidence(&root);
    let _server = TestServer::start(&root, &policy_path);

    // Register the artifact over SFWP first.
    let reg_res = call_sfwp(
        &root,
        &serde_json::json!({
            "verb": "artifact_register",
            "actor": {"actor_id": "operator_local", "role": "operator"},
            "request_id": "req_cas_reg_1",
            "registration": {
                "evidence_id": evidence_id,
                "name": "model.sea",
                "version": "1",
                "rights_profile_ref": "rights@1",
                "case_id": "case_source",
                "derived_from": [],
                "created_at": "now"
            }
        }),
    );
    assert_eq!(reg_res["ok"], true, "register response: {reg_res}");
    let artifact_id = reg_res["registration"]["artifact_id"].as_str().unwrap();

    // X11: missing request_id on artifact_pin is refused.
    let no_req = call_sfwp(
        &root,
        &serde_json::json!({
            "verb": "artifact_pin",
            "actor": {"actor_id": "operator_local", "role": "operator"},
            "pin": {
                "artifact_id": artifact_id,
                "expected_digest": null,
                "new_digest": "sha256:rev1",
                "case_id": "case_source",
                "run_id": "run_pin_1",
                "operation_id": "op_pin_1"
            }
        }),
    );
    assert_eq!(no_req["error_class"], "durable_locator_required");

    // X11: initial CAS pin succeeds and artifact_pin_get reads it back.
    let pin1 = call_sfwp(
        &root,
        &serde_json::json!({
            "verb": "artifact_pin",
            "actor": {"actor_id": "operator_local", "role": "operator"},
            "request_id": "req_cas_pin_1",
            "pin": {
                "artifact_id": artifact_id,
                "expected_digest": null,
                "new_digest": "sha256:rev1",
                "case_id": "case_source",
                "run_id": "run_pin_1",
                "operation_id": "op_pin_1"
            }
        }),
    );
    assert_eq!(pin1["ok"], true, "pin1 response: {pin1}");
    assert_eq!(pin1["pin"]["active_digest"], "sha256:rev1");

    let got1 = call_sfwp(
        &root,
        &serde_json::json!({
            "verb": "artifact_pin_get",
            "artifact_id": artifact_id
        }),
    );
    assert_eq!(got1["ok"], true);
    assert_eq!(got1["pin"]["active_digest"], "sha256:rev1");

    // X11: stale expected_digest is refused and active pin stays at sha256:rev1.
    let stale = call_sfwp(
        &root,
        &serde_json::json!({
            "verb": "artifact_pin",
            "actor": {"actor_id": "operator_local", "role": "operator"},
            "request_id": "req_cas_pin_stale",
            "pin": {
                "artifact_id": artifact_id,
                "expected_digest": "sha256:wrong",
                "new_digest": "sha256:rev2",
                "case_id": "case_source",
                "run_id": "run_pin_2",
                "operation_id": "op_pin_2"
            }
        }),
    );
    assert_eq!(stale["error_class"], "artifact_pin_conflict");
    assert!(
        stale["error"].as_str().unwrap_or_default().contains("X11"),
        "got: {stale}"
    );
    let got_after_stale = call_sfwp(
        &root,
        &serde_json::json!({
            "verb": "artifact_pin_get",
            "artifact_id": artifact_id
        }),
    );
    assert_eq!(got_after_stale["pin"]["active_digest"], "sha256:rev1");

    // X11: advancing with matching expected_digest succeeds.
    let pin2 = call_sfwp(
        &root,
        &serde_json::json!({
            "verb": "artifact_pin",
            "actor": {"actor_id": "operator_local", "role": "operator"},
            "request_id": "req_cas_pin_2",
            "pin": {
                "artifact_id": artifact_id,
                "expected_digest": "sha256:rev1",
                "new_digest": "sha256:rev2",
                "case_id": "case_source",
                "run_id": "run_pin_2",
                "operation_id": "op_pin_2"
            }
        }),
    );
    assert_eq!(pin2["ok"], true, "pin2 response: {pin2}");
    assert_eq!(pin2["pin"]["active_digest"], "sha256:rev2");
}

fn candidates(root: &Path) -> Vec<serde_json::Value> {
    let reply = call_sfwp(root, &serde_json::json!({"verb": "artifact_candidates"}));
    assert_eq!(reply["ok"], true, "{reply}");
    reply["candidates"].as_array().unwrap().clone()
}

fn register_candidate(root: &Path, evidence_id: &str, request_id: &str) -> serde_json::Value {
    call_sfwp(
        root,
        &serde_json::json!({
            "verb": "artifact_register",
            "actor": {"actor_id": "operator_local", "role": "operator"},
            "request_id": request_id,
            "registration": {
                "evidence_id": evidence_id,
                "name": "model.sea",
                "version": "1",
                "rights_profile_ref": "rights@1"
            }
        }),
    )
}

/// Every other test in this file writes the evidence itself. This one lets a real run
/// produce it, because that is the only way an operator ever gets any.
#[test]
fn conformance_m8_the_work_product_of_every_real_run_can_be_registered() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    let policy_path = temp.path().join("policy.yaml");
    policy(&policy_path);
    let mut text = fs::read_to_string(&policy_path).unwrap();
    text.push_str("  - name: validate-output\n    verdict: allow\n    actor_role: operator\n    operation_kind: execute_command\n    argv0: sea-forge\n");
    fs::write(&policy_path, text).unwrap();
    let _server = TestServer::start(&root, &policy_path);
    assert!(candidates(&root).is_empty());

    let bin = cli_bin();
    let path = std::env::join_paths(
        std::iter::once(bin.parent().unwrap().to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    // Two runs: evidence IDs restart in each, and the second must not shadow the first.
    for _ in 0..2 {
        let run = Command::new(&bin)
            .env("PATH", &path)
            .args(["run", "--intent", "Generate a .sea model", "--policy"])
            .arg(&policy_path)
            .arg("--root")
            .arg(&root)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(
            said.contains("settlement=accepted"),
            "{said}{}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
    let found = candidates(&root);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_ne!(found[0]["evidence_id"], found[1]["evidence_id"]);
    for (n, candidate) in found.iter().enumerate() {
        assert_eq!(candidate["name"], "model.sea");
        let evidence_id = candidate["evidence_id"].as_str().unwrap();
        let done = register_candidate(&root, evidence_id, &format!("register-{n}"));
        assert_eq!(done["ok"], true, "{done}");
        assert_eq!(
            done["registration"]["content_sha256"],
            candidate["content_sha256"]
        );
        assert_eq!(
            done["registration"]["source_run_ids"][0],
            candidate["run_id"]
        );
    }
    for candidate in candidates(&root) {
        assert!(candidate["artifact_id"].is_string(), "{candidate}");
    }
}

#[test]
fn conformance_m8_operator_work_is_submitted_registered_and_advanced_under_policy() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    let policy_path = temp.path().join("policy.yaml");
    policy(&policy_path);
    let bin = cli_bin();
    environment(&root, &bin, true);
    let _server = TestServer::start(&root, &policy_path);
    let source = "Entity \"Workbench\"\nEntity \"SEA-Forge\"\nResource \"Request\"\nFlow \"Request\" from \"Workbench\" to \"SEA-Forge\"\n";
    let submit = |request_id: Option<&str>, name: &str, kind: &str, content: &str| {
        let mut request = serde_json::json!({
            "verb": "artifact_submit",
            "actor": {"actor_id": "operator_local", "role": "operator"},
            "submission": {
                "name": name,
                "artifact_type": kind,
                "content": content,
                "license": "internal",
                "source_refs": ["composition:desk/Settlement"]
            }
        });
        if let Some(id) = request_id {
            request["request_id"] = id.into();
        }
        call_sfwp(&root, &request)
    };
    assert_eq!(
        submit(None, "a.sea", "sea_model", source)["error_class"],
        "durable_locator_required"
    );
    // Refusals leave nothing behind.
    for (n, (name, kind, content)) in [
        ("../a.sea", "sea_model", source),
        (".hidden", "evidence_file", "x"),
        (
            "a.sea",
            "sea_model",
            "Flow \"R\" from \"Nobody\" to \"Nowhere\"",
        ),
        ("a.bin", "other", "x"),
        ("a.md", "evidence_file", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let refused = submit(Some(&format!("bad-{n}")), name, kind, content);
        assert!(refused["error"].is_string(), "{name}: {refused}");
    }
    assert!(candidates(&root).is_empty());
    assert!(!root.join("submissions").exists());

    let made = submit(Some("submit-1"), "workspace.sea", "sea_model", source);
    assert_eq!(made["ok"], true, "{made}");
    let candidate = &made["candidate"];
    assert_eq!(candidate["descriptor"]["review_status"], "draft");
    assert_eq!(candidate["descriptor"]["owner"], "operator_local");
    // The same work again is the same evidence.
    let again = submit(Some("submit-2"), "workspace.sea", "sea_model", source);
    assert_eq!(again["repeated"], true);
    assert_eq!(again["candidate"]["evidence_id"], candidate["evidence_id"]);
    assert_eq!(candidates(&root).len(), 1);
    // The exact bytes can be read back by digest, and no run appears for them.
    let bytes = call_sfwp(
        &root,
        &serde_json::json!({"verb": "artifact_get", "digest": candidate["content_sha256"]}),
    );
    assert_eq!(bytes["content"], source, "{bytes}");
    assert!(
        !root.join("runs").exists() || fs::read_dir(root.join("runs")).unwrap().next().is_none()
    );

    // A name in any script is stored under one this cell can read back.
    let other = "Entity \"B\"\n";
    let named = submit(Some("submit-3"), "mon modèle.sea", "sea_model", other);
    assert_eq!(named["candidate"]["name"], "mon-mod-le.sea", "{named}");
    let bytes = call_sfwp(
        &root,
        &serde_json::json!({"verb": "artifact_get", "digest": named["candidate"]["content_sha256"]}),
    );
    assert_eq!(bytes["content"], other, "{bytes}");
    let done = register_candidate(
        &root,
        candidate["evidence_id"].as_str().unwrap(),
        "register-1",
    );
    let registration: sea_forge_artifact_ip::ArtifactRegistrationRecord =
        serde_json::from_value(done["registration"].clone()).unwrap();
    let hash = store_gate_profile(&root, &profile()).unwrap();
    let offered = call_sfwp(&root, &serde_json::json!({"verb": "artifact_candidates"}));
    assert_eq!(offered["gates"][0]["hash"], hash.as_str(), "{offered}");
    assert_eq!(offered["rights_profiles"], serde_json::json!(["rights@1"]));
    let path = temp.path().join("synthesize.json");
    let next = proposal(&registration, hash, TransitionKind::Synthesize);
    fs::write(&path, serde_json::to_vec(&next).unwrap()).unwrap();
    run_governed_transition(&bin, &root, "synthesize", &path);
    // The gate's evaluator was given the registered bytes, not just its own command.
    let mut judged = Vec::new();
    for case in fs::read_dir(root.join(".run-workspaces")).unwrap() {
        for run in fs::read_dir(case.unwrap().path()).unwrap() {
            judged.push(fs::read_to_string(run.unwrap().path().join("artifact/1")).unwrap());
        }
    }
    assert_eq!(judged, [source]);
    let state = call_sfwp(
        &root,
        &serde_json::json!({"verb": "artifact_verify", "artifact_id": registration.artifact_id}),
    );
    assert_eq!(
        state["artifact"]["state"]["recognized_stage"], "intellectual",
        "{state}"
    );
}

#[test]
fn conformance_m8_submission_without_a_policy_rule_is_denied_and_records_no_work() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("state");
    let policy_path = temp.path().join("policy.yaml");
    policy(&policy_path);
    let text = fs::read_to_string(&policy_path).unwrap();
    let without = text.replace(
        "  - name: lifecycle\n    verdict: allow\n    actor_role: operator\n    operation_kind: artifact_lifecycle\n",
        "",
    );
    assert_ne!(text, without);
    fs::write(&policy_path, without).unwrap();
    let _server = TestServer::start(&root, &policy_path);
    let refused = call_sfwp(
        &root,
        &serde_json::json!({
            "verb": "artifact_submit",
            "actor": {"actor_id": "operator_local", "role": "operator"},
            "request_id": "submit-denied",
            "submission": {"name": "a.md", "artifact_type": "evidence_file", "content": "x", "license": "internal"}
        }),
    );
    assert!(refused["error"].is_string(), "{refused}");
    assert!(candidates(&root).is_empty());
    assert!(!root.join("submissions").exists());
}
