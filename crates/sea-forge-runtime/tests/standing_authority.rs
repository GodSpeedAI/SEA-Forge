#![cfg(target_os = "linux")]

//! Authority that is withdrawn ends what it started. A command is granted by a
//! policy file and runs; the file changes; the command is ended, or goes on when
//! the file still grants it on the same terms.

use sea_forge_authority::{
    ActionGrant, AuthorityEvaluation, AuthorityPolicyBundle, PolicyAuthorityEngine,
};
use sea_forge_core::{
    errors::ForgeError,
    types::{Actor, ActorRole, AuthorityAction, ExecutionRequest, ExecutionStatus, Operation},
};
use sea_forge_ledger::LedgerStream;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const SECONDS: &str = "STANDING_FIXTURE_SECONDS";
const NOTHING: &str = "version: \"0.1\"\nrules: []\n";

fn policy(more: &str) -> String {
    format!(
        "version: \"0.1\"\nrules:\n  - name: allow-self\n    verdict: allow\n    \
         actor_role: operator\n    operation_kind: execute_command\n    sandbox_class: jail\n{more}"
    )
}

/// The command: this test binary again, which beats until its time is up.
#[test]
fn standing_fixture() {
    let Ok(seconds) = std::env::var(SECONDS) else {
        return;
    };
    let until = Instant::now() + Duration::from_secs(seconds.parse().unwrap());
    while Instant::now() < until {
        fs::write("beat.txt", format!("{:?}", Instant::now())).unwrap();
        std::thread::sleep(Duration::from_millis(50));
    }
    fs::write("finished.txt", "yes").unwrap();
}

/// What happens to the policy file while the command runs.
type Change = fn(&Path);

struct Cell {
    _dir: tempfile::TempDir,
    policy: PathBuf,
    workspace: PathBuf,
    artifacts: PathBuf,
    ledger: PathBuf,
    engine: PolicyAuthorityEngine,
}

fn cell() -> Cell {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    for name in ["workspace", "artifacts", "ledger"] {
        fs::create_dir_all(at(name)).unwrap();
    }
    fs::write(at("policy.yaml"), policy("")).unwrap();
    let bundle = AuthorityPolicyBundle::load(&at("policy.yaml")).unwrap();
    Cell {
        policy: at("policy.yaml"),
        workspace: at("workspace"),
        artifacts: at("artifacts"),
        ledger: at("ledger"),
        engine: PolicyAuthorityEngine::new(bundle).unwrap(),
        _dir: dir,
    }
}

fn operation() -> Operation {
    Operation::ExecuteCommand {
        argv: vec![
            std::env::current_exe().unwrap().display().to_string(),
            "--exact".into(),
            "standing_fixture".into(),
        ],
        cwd: ".".into(),
    }
}

impl Cell {
    /// Decide now; `meanwhile` happens between the decision and its grant.
    fn grant(&self, meanwhile: impl FnOnce(&Path)) -> Result<ActionGrant, ForgeError> {
        let action = AuthorityAction::from(&operation());
        let actor = Actor {
            actor_id: "operator_local".into(),
            role: ActorRole::Operator,
        };
        let binding = AuthorityPolicyBundle::load(&self.policy)
            .unwrap()
            .resolve_identity(&actor.actor_id, actor.role.clone());
        let decision = self.engine.evaluate(AuthorityEvaluation {
            actor: &actor,
            binding,
            run_id: "run_standing",
            case_id: "case_standing",
            plan_item_id: "item",
            sequence: 1,
            action: &action,
            workspace_root: &self.workspace,
            evidence_refs: vec!["intent:standing".into()],
            artifacts_root: Some(&self.artifacts),
            timeout_secs: Some(30),
            env_keys: BTreeSet::from([SECONDS.to_string()]),
            opa_candidate: None,
            environment: None,
        })?;
        let committed = LedgerStream::open(&self.ledger, "standing", "test")?.commit_typed(
            "authority_decision",
            vec![],
            &decision,
            vec![],
        )?;
        meanwhile(&self.policy);
        self.engine.grant(&decision, &committed, &action, None)
    }

    /// Run the command for `seconds` and change the policy once it beats.
    fn run(&self, seconds: u64, change: impl FnOnce(&Path) + Send) -> ExecutionStatus {
        let grant = self.grant(|_| {}).unwrap();
        let beat = self.workspace.join("beat.txt");
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let started = Instant::now();
                while !beat.exists() {
                    // The command never began: its own failure is the one to see.
                    if started.elapsed() > Duration::from_secs(20) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                change(&self.policy);
            });
            sea_forge_runtime::execute(
                grant,
                &ExecutionRequest {
                    plan_item_id: "item".into(),
                    operation: operation(),
                    env: BTreeMap::from([(SECONDS.to_string(), seconds.to_string())]),
                    timeout_secs: 30,
                    compensating_controls: Vec::new(),
                },
                "run_standing",
                &self.workspace,
                &self.artifacts,
            )
            .unwrap()
            .status
        })
    }

    fn finished(&self) -> bool {
        self.workspace.join("finished.txt").exists()
    }
}

#[test]
fn a_running_command_ends_when_its_policy_no_longer_grants_it() {
    let changes: [(&str, Change); 4] = [
        ("the rule is removed", |policy| {
            fs::write(policy, NOTHING).unwrap()
        }),
        ("another sandbox is required", |path| {
            fs::write(path, policy("").replace("jail", "isolated")).unwrap()
        }),
        ("the file is gone", |policy| {
            fs::remove_file(policy).unwrap()
        }),
        ("the file is unreadable", |policy| {
            fs::write(policy, "rules: [").unwrap()
        }),
    ];
    std::thread::scope(|scope| {
        for (name, change) in changes {
            scope.spawn(move || {
                let cell = cell();
                assert_eq!(cell.run(25, change), ExecutionStatus::Withdrawn, "{name}");
                // The process itself is gone, not only our wait for it.
                let beat = || fs::read_to_string(cell.workspace.join("beat.txt")).unwrap();
                let last = beat();
                std::thread::sleep(Duration::from_millis(300));
                assert_eq!(beat(), last, "{name}");
                assert!(!cell.finished(), "{name}");
            });
        }
    });
}

#[test]
fn a_running_command_goes_on_when_the_policy_still_grants_it() {
    let cell = cell();
    let status = cell.run(3, |path| {
        let other = "  - name: other\n    verdict: deny\n    actor_role: agent\n    \
                     operation_kind: write_file\n";
        // Saved as some editors do: emptied, then written.
        for _ in 0..8 {
            fs::write(path, "").unwrap();
            std::thread::sleep(Duration::from_millis(60));
            fs::write(path, policy(other)).unwrap();
            std::thread::sleep(Duration::from_millis(200));
        }
    });
    assert_eq!(status, ExecutionStatus::Completed);
    assert!(cell.finished());
}

#[test]
fn a_decision_whose_authority_is_gone_yields_no_grant() {
    let refused = cell()
        .grant(|policy| fs::write(policy, NOTHING).unwrap())
        .err()
        .expect("the grant is refused")
        .to_string();
    assert!(refused.contains("authority_withdrawn"), "{refused}");
}
