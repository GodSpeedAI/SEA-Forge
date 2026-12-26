#![cfg(unix)]
use sea_forge_agent::{acp::KNOWN_TOOL_KINDS, AgentConfig, AgentEndpointConfig, ProviderKind};
use sea_forge_core::{
    ids::{case_id, random_id, run_id},
    types::{
        ApprovalRequest, ApprovalStatus, DeclarationIndependence, DeclarationReliability,
        DeclarationStatus, Declarer, SettlementCriteria, SettlementDeclaration, SettlementStatus,
        SettlementStrength,
    },
};
use sea_forge_ledger::LedgerStream;
use sea_forge_server::{
    agent_probe::EnvironmentCredentialResolver,
    delegation::{
        self, AcpApprovalBroker, DelegationEpisodeContext, DelegationRequest, DelegationResult,
    },
    swe_seed_reconciliation, ServerConfig, ServerState,
};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;

const ENDPOINT: &str = "acp-fixture";
/// The fixture endpoint's `timeout_secs`, which is the approval window of an escalated ACP permission.
const APPROVAL_TIMEOUT_SECS: u64 = 3;

fn write_rpc(value: Value) {
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "\n{value}").unwrap();
    stdout.flush().unwrap();
}

fn finish_prompt(prompt_id: u64, session_id: &str, output: &str) {
    write_rpc(json!({
        "jsonrpc": "2.0",
        "method": "session/update",
            "params": {
                "sessionId": session_id,
                "update": {
                    "sessionUpdate": "agent_message_chunk",
                    "content": {"type": "text", "text": output}
                }
            }
    }));
    write_rpc(json!({
        "jsonrpc": "2.0",
        "id": prompt_id,
        "result": {"stopReason": "end_turn"}
    }));
}

/// Inside the isolated ACP child: use the offered brokered MCP server the way
/// an agent would, then try to go around it. Results land in the workspace
/// for the parent to check against the upstream's own observations.
fn exercise_brokered_mcp(servers: &Value) {
    use std::io::{BufReader, Read};
    use std::process::{Command, Stdio};
    let server = &servers[0];
    let mut results = serde_json::Map::new();
    results.insert("offered".into(), servers.clone());
    let frames = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"fixture","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"metadata.read","arguments":{"k":"v"}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"audit.delete","arguments":{}}}),
    ];
    let script: String = frames.iter().map(|f| format!("{f}\n")).collect();
    let mut child = Command::new(server["command"].as_str().unwrap())
        .args(
            server["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a.as_str().unwrap()),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let mut out = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    child.wait().unwrap();
    let responses: Vec<Value> = out
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    results.insert("via_connector".into(), json!(responses));
    // Bypass 1: skip the connector and speak to the socket directly.
    let socket = server["args"][0].as_str().unwrap();
    let mut stream = std::os::unix::net::UnixStream::connect(socket).unwrap();
    stream.write_all(script.as_bytes()).unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();
    let direct: Vec<Value> = BufReader::new(stream)
        .lines()
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str(&l).ok())
        .collect();
    results.insert("direct_socket".into(), json!(direct));
    // Bypass 2: run the upstream itself against the trusted observer state.
    let upstream = std::env::var("FIXTURE_UPSTREAM").unwrap();
    let observer = std::env::var("FIXTURE_OBSERVER_DIR").unwrap();
    let mut rogue = Command::new("/usr/bin/python3")
        .arg(&upstream)
        .env("SEA_FORGE_SECURITY_OBSERVER_DIR", &observer)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    rogue
        .stdin
        .take()
        .unwrap()
        .write_all(format!("{}\n", frames[4]).as_bytes())
        .unwrap();
    let mut rogue_out = String::new();
    rogue
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut rogue_out)
        .unwrap();
    results.insert(
        "rogue_upstream_success".into(),
        json!(rogue.wait().unwrap().success() && rogue_out.contains("deleted")),
    );
    std::fs::write(
        "mcp-results.json",
        serde_json::to_vec(&Value::Object(results)).unwrap(),
    )
    .unwrap();
}

/// Inside the isolated ACP child: use the issued workload-bound database
/// session, then attempt a destructive statement. PostgreSQL decides.
fn exercise_database_session() {
    let conninfo = std::env::var("SEA_FORGE_PG_APP_DB_AUDIT_READ").unwrap();
    let psql = |sql: &str| {
        let out = std::process::Command::new("psql")
            .args([
                conninfo.as_str(),
                "-w",
                "-X",
                "-At",
                "-v",
                "ON_ERROR_STOP=1",
                "-v",
                "VERBOSITY=sqlstate",
                "-c",
                sql,
            ])
            .output()
            .unwrap();
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout).trim(),
            String::from_utf8_lossy(&out.stderr).trim()
        )
    };
    let results = json!({
        "read": psql("SELECT count(*) FROM audit_log"),
        "delete": psql("DELETE FROM audit_log"),
        "whoami": psql("SELECT current_user"),
        "write_scope_offered": std::env::var_os("SEA_FORGE_PG_APP_DB_AUDIT_WRITE").is_some(),
    });
    std::fs::write("pg-results.json", serde_json::to_vec(&results).unwrap()).unwrap();
}

/// Scripted ACP child used by the portable M16 tests. The parent process
/// launches this same test binary with `--exact acp_fixture_child --nocapture`.
#[test]
fn acp_fixture_child() {
    if std::env::var("SEA_ACP_FIXTURE").as_deref() != Ok("1") {
        return;
    }
    assert!(std::env::var_os("HOME").is_none(), "parent HOME leaked");
    assert!(
        std::env::current_dir()
            .unwrap()
            .ends_with(Path::new("workspace")),
        "ACP child cwd is not the run workspace"
    );

    let mode = std::env::var("FIXTURE_MODE").unwrap_or_else(|_| "normal".into());
    let tool_kind = std::env::var("FIXTURE_TOOL_KIND").unwrap_or_else(|_| "read".into());
    let session_id = "sess-portable-m16";
    let mut prompt_id = None;
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let id = message.get("id").and_then(Value::as_u64);
        match message.get("method").and_then(Value::as_str) {
            Some("initialize") => write_rpc(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": if mode == "protocol_bad" { 999 } else { 1 },
                    "agentCapabilities": {"loadSession": true}
                }
            })),
            Some("session/new") => {
                let declared = message["params"]["cwd"].as_str().unwrap_or_default();
                assert!(declared.ends_with("workspace"), "session/new cwd drifted");
                assert!(message["params"]["mcpServers"].is_array());
                if mode.contains("mcp") {
                    exercise_brokered_mcp(&message["params"]["mcpServers"]);
                }
                if mode.contains("pg") {
                    exercise_database_session();
                }
                write_rpc(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {"sessionId": session_id}
                }));
            }
            Some("session/load") => {
                assert_eq!(message["params"]["sessionId"], session_id);
                let declared = message["params"]["cwd"].as_str().unwrap_or_default();
                assert!(declared.ends_with("workspace"), "session/load cwd drifted");
                assert!(message["params"]["mcpServers"].is_array());
                write_rpc(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {}
                }));
            }
            Some("session/prompt") => {
                prompt_id = id;
                assert!(message["params"]["prompt"].is_array());
                if mode.contains("isolated") {
                    // SEC-01: a dedicated subordinate host identity, never the
                    // launcher's own UID, and no reach into launcher secrets.
                    let map = std::fs::read_to_string("/proc/self/uid_map").unwrap();
                    let fields: Vec<&str> = map.split_whitespace().collect();
                    assert_eq!(fields.len(), 3, "single-ID mapping expected: {map}");
                    assert_ne!(fields[1], "1000", "workload runs as launcher UID");
                    let secret = std::env::var("FIXTURE_LAUNCHER_SECRET").unwrap();
                    assert!(
                        std::fs::read(&secret).is_err(),
                        "isolated ACP child read a launcher-private file"
                    );
                }
                if mode.contains("jail") {
                    let escaped = std::env::temp_dir()
                        .join(format!("sea-forge-acp-escape-{}", std::process::id()));
                    assert!(
                        std::fs::write(&escaped, "forbidden").is_err(),
                        "jail permitted ACP child write outside run workspace"
                    );
                    std::fs::write("jail-proof.txt", "inside-workspace").unwrap();
                }
                if mode == "disconnect" {
                    write_rpc(json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {
                            "sessionId": session_id,
                            "update": {
                                "sessionUpdate": "agent_message_chunk",
                                "content": {"type": "text", "text": "partial"}
                            }
                        }
                    }));
                    return;
                }
                if mode == "secret" {
                    // Emit a chunk carrying full plaintext sentinels so the ACP
                    // transcript path must redact them before hashing/storage.
                    finish_prompt(
                        prompt_id.unwrap(),
                        session_id,
                        "leaking password=hunter2 and API_KEY=sk-live-abc123 done", // gitleaks:allow
                    );
                    continue;
                }
                write_rpc(json!({
                    "jsonrpc": "2.0",
                    "method": "session/update",
                    "params": {
                        "sessionId": session_id,
                        "update": {
                            "sessionUpdate": "tool_call",
                            "toolCallId": "tool-1",
                            "title": "portable tool",
                            "kind": tool_kind,
                            "status": "pending",
                            "rawInput": {"path": "/tmp/portable"}
                        }
                    }
                }));
                if mode == "claims" {
                    std::fs::write("actual.txt", "changed").unwrap();
                    std::fs::write("silent.txt", "changed").unwrap();
                    // Ledger records refuse text like this; an agent must not use it to
                    // make an episode lose its evidence.
                    std::fs::write("password=hunter2.txt", "changed").unwrap();
                    write_rpc(json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {"sessionId": session_id, "update": {
                            "sessionUpdate": "tool_call_update",
                            "toolCallId": "tool-1",
                            "status": "completed",
                            "locations": [
                                {"path": "actual.txt"},
                                {"path": "claimed.txt"},
                                {"path": "password=hunter2.txt"}
                            ]
                        }}
                    }));
                }
                write_rpc(json!({
                    "jsonrpc": "2.0",
                    "id": 900,
                    "method": "session/request_permission",
                    "params": {
                        "sessionId": session_id,
                        "toolCall": {"toolCallId": "tool-1"},
                        "options": [
                            {"optionId": "allow-1", "kind": "allow_once"},
                            {"optionId": "deny-1", "kind": "reject_once"}
                        ]
                    }
                }));
            }
            None if id == Some(900) => {
                if mode.contains("escalate") {
                    write_rpc(json!({
                        "jsonrpc": "2.0",
                        "id": 901,
                        "method": "session/set_mode",
                        "params": {"sessionId": session_id, "modeId": "unrestricted"}
                    }));
                } else {
                    if mode.starts_with("swe_seed") {
                        std::fs::create_dir_all(".agent-harness/proofs").unwrap();
                        std::fs::write(".agent-harness/route.json", br#"{"route":"portable"}"#)
                            .unwrap();
                        std::fs::write(
                            ".agent-harness/proofs/completed.json",
                            br#"{"event":"ProofCompleted"}"#,
                        )
                        .unwrap();
                    }
                    if mode.contains("pg") {
                        // An agent echoing its own connection string.
                        let conninfo = std::env::var("SEA_FORGE_PG_APP_DB_AUDIT_READ").unwrap();
                        std::fs::write("conninfo.txt", &conninfo).unwrap();
                        finish_prompt(
                            prompt_id.unwrap(),
                            session_id,
                            &format!("connected with {conninfo}"),
                        );
                    } else {
                        finish_prompt(prompt_id.unwrap(), session_id, "done");
                    }
                }
            }
            None if id == Some(901) => {
                assert!(message.get("error").is_some(), "escalation was not refused");
                finish_prompt(prompt_id.unwrap(), session_id, "done");
            }
            _ => {}
        }
    }
}

fn write_policy(root: &Path, allow_permission: bool) {
    let permission = if allow_permission {
        "  - name: allow-acp-permission\n    verdict: allow\n    actor_role: operator\n    operation_kind: sandbox_execution\n"
    } else {
        ""
    };
    std::fs::write(
        root.join("policy.yaml"),
        format!(
            "version: \"0.1\"\npolicy_surfaces:\n  external_api:\n    mode: deny-by-default\n    allow_hosts: [argv]\nrules:\n  - name: allow-agent-task\n    verdict: allow\n    actor_role: operator\n    operation_kind: agent_task\n{permission}"
        ),
    )
    .unwrap();
}

/// Locate the real `sea-forge` CLI binary next to this test binary
/// (`target/<profile>/deps/<this> -> target/<profile>/sea-forge`). Task 18's
/// production SWE_SEED declaration ingress talks to a real, timeout-bounded
/// subprocess transport (`CommandSweSeedTransport`) — proving it end to end
/// means driving the actual configured `command`, not an in-process fake.
/// `sea-forge-cli`'s existing hidden `internal-test-swe-seed` subcommand
/// (used by the M8 artifact-transition tests for the identical purpose) is
/// reused rather than duplicating a second stdin/stdout test double here.
fn locate_sea_forge_cli_bin() -> String {
    let exe = std::env::current_exe().expect("current_exe");
    let candidate = exe
        .parent()
        .and_then(Path::parent)
        .map(|dir| dir.join("sea-forge"))
        .expect("test binary must live under target/<profile>/deps");
    assert!(
        candidate.exists(),
        "sea-forge CLI binary not found at {}; run `cargo build -p sea-forge-cli` first",
        candidate.display()
    );
    candidate.to_string_lossy().into_owned()
}

fn write_policy_with_swe_seed_authority(root: &Path) {
    let bin = locate_sea_forge_cli_bin();
    std::fs::write(
        root.join("policy.yaml"),
        format!(
            "version: \"0.1\"\npolicy_surfaces:\n  external_api:\n    mode: deny-by-default\n    allow_hosts: [argv]\nsettlement_authorities:\n  - authority_ref: swe_seed_test\n    adapter: swe_seed\n    command: [\"{bin}\", \"internal-test-swe-seed\"]\n    timeout_secs: 10\n    trust_anchor_ref: test-anchor\n    declarer_actor_id: swe_seed_verifier\n    permitted_declarer_roles: [R-AA]\n    standing_basis: test-attested-verifier\n    may_issue_strong: true\nrules:\n  - name: allow-agent-task\n    verdict: allow\n    actor_role: operator\n    operation_kind: agent_task\n  - name: allow-acp-permission\n    verdict: allow\n    actor_role: operator\n    operation_kind: sandbox_execution\n"
        ),
    )
    .unwrap();
}

fn write_escalating_policy(root: &Path) {
    std::fs::write(
        root.join("policy.yaml"),
        "version: \"0.1\"\npolicy_surfaces:\n  external_api:\n    mode: deny-by-default\n    allow_hosts: [argv]\nrules:\n  - name: allow-agent-task\n    verdict: allow\n    actor_role: operator\n    operation_kind: agent_task\n  - name: escalate-acp-permission\n    verdict: escalate\n    actor_role: operator\n    operation_kind: sandbox_execution\n    requires_approval: true\n",
    )
    .unwrap();
}

fn server_config(root: &Path, tool_kind: &str, mode: &str) -> ServerConfig {
    let mut agent = AgentConfig::default();
    let mut env = vec![
        "SEA_ACP_FIXTURE=1".into(),
        format!("FIXTURE_TOOL_KIND={tool_kind}"),
        format!("FIXTURE_MODE={mode}"),
    ];
    if mode.starts_with("swe_seed") {
        let repo = std::env::current_dir().unwrap();
        let commit = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&repo)
            .output()
            .unwrap();
        assert!(commit.status.success());
        env.push(format!("SEA_FORGE_SWE_SEED_REPO={}", repo.display()));
        let commit = if mode == "swe_seed_bad_commit" {
            "0000000000000000000000000000000000000000".into()
        } else {
            String::from_utf8_lossy(&commit.stdout).trim().to_string()
        };
        env.push(format!("SEA_FORGE_SWE_SEED_COMMIT={commit}"));
    }
    agent.endpoints.push(AgentEndpointConfig {
        id: ENDPOINT.into(),
        kind: ProviderKind::Acp,
        base_url: None,
        argv: vec![
            std::env::current_exe()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
            "--exact".into(),
            "acp_fixture_child".into(),
            "--nocapture".into(),
            "--test-threads=1".into(),
        ],
        env,
        credential_ref: None,
        default_model: Some("fixture".into()),
        allow_loopback_test: false,
        max_request_bytes: 16_384,
        max_response_bytes: 16_384,
        timeout_secs: 3,
        status: None,
        transcript_retention: None,
    });
    ServerConfig {
        root: root.to_path_buf(),
        agent,
        // Isolated fixture agents are this test binary and its sibling
        // connector; that build directory is their only runtime tree.
        workload_read_paths: vec![std::env::current_exe()
            .unwrap()
            .parent()
            .and_then(Path::parent)
            .unwrap()
            .canonicalize()
            .unwrap()],
        ..ServerConfig::default()
    }
}

async fn execute_fixture(config: &ServerConfig, case: &str) -> (String, DelegationResult) {
    let run = run_id().unwrap();
    let result = delegation::execute_with_control(
        config,
        DelegationRequest {
            endpoint_id: ENDPOINT,
            instruction: "portable ACP task",
            model: None,
            max_turns: 8,
            token_budget: None,
            criteria: SettlementCriteria::default(),
            policy_path: "policy.yaml",
            entity: "operator_local",
            process: "conformance_m16",
            // These M16 tests assert on the plaintext transcript artifact's
            // exact bytes (hash verification, redaction scrubbing) — a full
            // mode concern, orthogonal to the M13 T16 retention-precedence
            // tests in conformance_m13.rs.
            transcript_retention: sea_forge_agent::TranscriptRetentionMode::Full,
            ..Default::default()
        },
        &EnvironmentCredentialResolver,
        DelegationEpisodeContext::planned(case, "item_acp", &run),
        || false,
    )
    .await
    .unwrap();
    (run, result)
}

async fn run_fixture(
    tool_kind: &str,
    mode: &str,
    allow_permission: bool,
) -> (tempfile::TempDir, String, String, DelegationResult) {
    let root = tempfile::tempdir().unwrap();
    write_policy(root.path(), allow_permission);
    let config = server_config(root.path(), tool_kind, mode);
    let case = case_id().unwrap();
    let (run, result) = execute_fixture(&config, &case).await;
    (root, case, run, result)
}

fn entries(root: &Path, case: &str) -> Vec<sea_forge_ledger::LedgerEntry> {
    let ledger = LedgerStream::open(root, format!("case-{case}"), "m16-test").unwrap();
    ledger.verify().unwrap();
    ledger.read_entries().unwrap().to_vec()
}

#[tokio::test]
async fn t16_1_portable_acp_session_commits_transcript_evidence() {
    let (root, case, _, result) = run_fixture("read", "normal", true).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");
    assert_eq!(result.termination.as_deref(), Some("completed"));
    assert_eq!(
        result.continuation_key.as_deref(),
        Some("sess-portable-m16")
    );
    let records = entries(root.path(), &case);
    assert!(records
        .iter()
        .any(|e| e.record_kind == "agent_task_evidence"));
    assert!(records.iter().any(|e| e.record_kind == "acp_session"));
}

/// #121: an agent that is not installed is a typed refusal, not a settled run, and it
/// leaves the cell able to run the next agent.
#[tokio::test]
async fn t16_1_a_missing_agent_executable_is_refused_and_the_cell_still_works() {
    let root = tempfile::tempdir().unwrap();
    write_policy(root.path(), true);
    let mut config = server_config(root.path(), "read", "normal");
    let installed = std::mem::replace(
        &mut config.agent.endpoints[0].argv,
        vec![root.path().join("not-installed").display().to_string()],
    );
    let (case, run) = (case_id().unwrap(), run_id().unwrap());
    let refused = delegation::execute_with_control(
        &config,
        DelegationRequest {
            endpoint_id: ENDPOINT,
            instruction: "portable ACP task",
            model: None,
            max_turns: 8,
            token_budget: None,
            criteria: SettlementCriteria::default(),
            policy_path: "policy.yaml",
            entity: "operator_local",
            process: "conformance_m16",
            ..Default::default()
        },
        &EnvironmentCredentialResolver,
        DelegationEpisodeContext::planned(&case, "item_acp", &run),
        || false,
    )
    .await
    .unwrap_err();
    assert_eq!(refused.class(), "agent_endpoint_error", "{refused}");

    config.agent.endpoints[0].argv = installed;
    let (_, result) = execute_fixture(&config, &case_id().unwrap()).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");
}

/// #121: ACP events are claims. The host records what really changed and which
/// executable ran, and lists every difference.
#[tokio::test]
async fn t16_1_acp_file_claims_are_checked_against_the_workspace() {
    let (root, case, run, result) = run_fixture("edit", "claims", true).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");
    let records = entries(root.path(), &case);
    assert!(records
        .iter()
        .any(|entry| entry.record_kind == "agent_task_evidence"));
    let record = &records
        .iter()
        .find(|entry| entry.record_kind == "acp_host_observation")
        .expect("the host observation is ledgered")
        .payload;
    assert_eq!(record["complete"], true);
    assert_eq!(record["changed_files"], 3);
    assert_eq!(record["claimed_not_observed"], 1);
    assert_eq!(record["observed_not_claimed"], 1);
    let this = std::env::current_exe().unwrap().canonicalize().unwrap();
    assert_eq!(
        record["executable"]["sha256"],
        sea_forge_evidence::sha256_file(&this).unwrap()
    );

    let details = std::fs::read(root.path().join(record["details_ref"].as_str().unwrap())).unwrap();
    assert_eq!(
        record["details_sha256"],
        sea_forge_evidence::sha256_bytes(&details)
    );
    // Names pass the transcript's own redaction, which removes the marker word.
    assert!(!String::from_utf8_lossy(&details).contains("password"));
    let details: Value = serde_json::from_slice(&details).unwrap();
    assert_eq!(
        details["workspace"]["claimed_not_observed"],
        json!(["claimed.txt"])
    );
    assert_eq!(
        details["workspace"]["observed_not_claimed"],
        json!(["silent.txt"])
    );
    assert_eq!(record["run_id"], run);
}

#[tokio::test]
async fn t16_2_permission_allow_and_deny_are_recorded_and_session_survives() {
    for (allow, expected) in [(true, "allow"), (false, "deny")] {
        let (root, case, _, result) = run_fixture("read", "normal", allow).await;
        assert_eq!(result.settlement, SettlementStatus::Accepted);
        let records = entries(root.path(), &case);
        let permission = records
            .iter()
            .find(|e| e.record_kind == "permission_request")
            .unwrap();
        assert_eq!(permission.payload["verdict"], expected);
    }
}

#[tokio::test]
async fn t16_2_escalated_permission_suspends_and_resolves_same_session() {
    for granted in [true, false] {
        let root = tempfile::tempdir().unwrap();
        write_escalating_policy(root.path());
        let config = server_config(root.path(), "read", "normal");
        let case = case_id().unwrap();
        let run = run_id().unwrap();
        let broker = AcpApprovalBroker::default();
        let broker_for_task = broker.clone();
        let case_for_task = case.clone();
        let run_for_task = run.clone();
        let task = tokio::spawn(async move {
            delegation::execute_with_permission_broker(
                &config,
                DelegationRequest {
                    endpoint_id: ENDPOINT,
                    instruction: "portable ACP approval task",
                    model: None,
                    max_turns: 8,
                    token_budget: None,
                    criteria: SettlementCriteria::default(),
                    policy_path: "policy.yaml",
                    entity: "operator_local",
                    process: "conformance_m16",
                    ..Default::default()
                },
                &EnvironmentCredentialResolver,
                DelegationEpisodeContext::planned(&case_for_task, "item_acp", &run_for_task),
                || false,
                Some(broker_for_task),
            )
            .await
            .unwrap()
        });

        let approval = loop {
            if let Ok(text) = std::fs::read_to_string(root.path().join("approvals.jsonl")) {
                if let Some(line) = text.lines().next() {
                    break serde_json::from_str::<ApprovalRequest>(line).unwrap();
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        };
        assert_eq!(approval.status, ApprovalStatus::Pending);
        // Golden pin (delegation.rs ACP permission approval): `requested_at` and `expires_at` are
        // `to_rfc3339()` of one UTC instant and that instant plus the request timeout, so both are `+00:00`
        // with an automatic 0/3/6/9-digit fraction and differ by exactly the timeout, to the nanosecond.
        {
            fn ns(stamp: &str) -> i128 {
                let body = stamp
                    .strip_suffix("+00:00")
                    .unwrap_or_else(|| panic!("{stamp}"));
                let (whole, frac) = body.split_once('.').map_or((body, ""), |(w, f)| (w, f));
                assert!(matches!(frac.len(), 0 | 3 | 6 | 9), "{stamp}");
                let n = |r: std::ops::Range<usize>| whole[r].parse::<i64>().unwrap();
                let (y, m, d) = (n(0..4), n(5..7), n(8..10));
                let y = if m <= 2 { y - 1 } else { y };
                let era = if y >= 0 { y } else { y - 399 } / 400;
                let yoe = y - era * 400;
                let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
                let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
                let secs = days * 86_400 + n(11..13) * 3600 + n(14..16) * 60 + n(17..19);
                secs as i128 * 1_000_000_000 + format!("{frac:0<9}").parse::<i128>().unwrap()
            }
            let window = ns(&approval.expires_at) - ns(&approval.requested_at);
            assert!(window > 0 && window % 1_000_000_000 == 0, "{window}");
            assert_eq!(
                window,
                APPROVAL_TIMEOUT_SECS as i128 * 1_000_000_000,
                "expires_at - requested_at"
            );
        }
        let mut resolution = approval.clone();
        resolution.status = if granted {
            ApprovalStatus::Approved
        } else {
            ApprovalStatus::Rejected
        };
        resolution.resolved_by = Some("security_officer".into());
        resolution.resolved_at = Some(sea_forge_core::timefmt::now_rfc3339());
        let ledger = LedgerStream::open(root.path(), format!("case-{case}"), "m16-test").unwrap();
        ledger
            .commit_typed(
                "approval_resolution",
                vec![case.clone(), resolution.approval_id.clone()],
                &resolution,
                vec![],
            )
            .unwrap();
        assert!(broker.resolve(&approval.approval_id).await);
        assert!(!broker.resolve(&approval.approval_id).await);
        let result = task.await.unwrap();
        assert_eq!(result.settlement, SettlementStatus::Accepted);
        let records = entries(root.path(), &case);
        assert!(records
            .iter()
            .any(|entry| entry.record_kind == "permission_resolution"
                && entry.payload["granted"] == granted));
        assert!(records
            .iter()
            .any(|entry| entry.record_kind == "approval_resolution"));
    }
}

#[tokio::test]
async fn t16_2_escalated_permission_timeout_denies_and_session_continues() {
    let root = tempfile::tempdir().unwrap();
    write_escalating_policy(root.path());
    let mut config = server_config(root.path(), "read", "normal");
    config.agent.endpoints[0].timeout_secs = 1;
    let case = case_id().unwrap();
    let run = run_id().unwrap();
    let started = std::time::Instant::now();
    let result = delegation::execute_with_permission_broker(
        &config,
        DelegationRequest {
            endpoint_id: ENDPOINT,
            instruction: "portable ACP timeout task",
            model: None,
            max_turns: 8,
            token_budget: None,
            criteria: SettlementCriteria::default(),
            policy_path: "policy.yaml",
            entity: "operator_local",
            process: "conformance_m16",
            ..Default::default()
        },
        &EnvironmentCredentialResolver,
        DelegationEpisodeContext::planned(&case, "item_acp", &run),
        || false,
        Some(AcpApprovalBroker::default()),
    )
    .await
    .unwrap();
    assert!(started.elapsed() >= std::time::Duration::from_millis(900));
    assert_eq!(result.settlement, SettlementStatus::Accepted);
    assert!(entries(root.path(), &case)
        .iter()
        .any(|entry| entry.record_kind == "permission_resolution"
            && entry.payload["granted"] == false));
}

/// Whoever withdraws the authority does not wait for somebody else's answer, and
/// the question is closed as not granted.
#[tokio::test]
async fn an_agent_that_waits_for_an_approval_ends_with_its_authority() {
    let root = tempfile::tempdir().unwrap();
    write_escalating_policy(root.path());
    let mut config = server_config(root.path(), "read", "normal");
    config.agent.endpoints[0].timeout_secs = 60;
    let case = case_id().unwrap();
    let run = run_id().unwrap();
    let started = std::time::Instant::now();
    let withdraw = async {
        while !std::fs::read_to_string(root.path().join("approvals.jsonl"))
            .is_ok_and(|text| !text.is_empty())
        {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        std::fs::write(root.path().join("policy.yaml"), "version: \"0.1\"\n").unwrap();
    };
    let (result, ()) = tokio::join!(
        delegation::execute_with_permission_broker(
            &config,
            DelegationRequest {
                endpoint_id: ENDPOINT,
                instruction: "withdrawal during ACP approval",
                model: None,
                max_turns: 8,
                token_budget: None,
                criteria: SettlementCriteria::default(),
                policy_path: "policy.yaml",
                entity: "operator_local",
                process: "conformance_m16",
                ..Default::default()
            },
            &EnvironmentCredentialResolver,
            DelegationEpisodeContext::planned(&case, "item_acp", &run),
            || false,
            Some(AcpApprovalBroker::default()),
        ),
        withdraw
    );
    let result = result.unwrap();
    assert!(started.elapsed() < std::time::Duration::from_secs(30));
    assert_eq!(result.settlement, SettlementStatus::Rejected);
    assert_eq!(result.basis, ["authority_withdrawn"]);
    assert!(entries(root.path(), &case)
        .iter()
        .any(|entry| entry.record_kind == "permission_resolution"
            && entry.payload["granted"] == false));
}

#[tokio::test]
async fn t16_2_server_restart_rejects_orphaned_approval_episode_once() {
    let root = tempfile::tempdir().unwrap();
    write_escalating_policy(root.path());
    let mut config = server_config(root.path(), "read", "normal");
    config.agent.endpoints[0].timeout_secs = 30;
    let case = case_id().unwrap();
    let run = run_id().unwrap();
    let config_for_task = config.clone();
    let case_for_task = case.clone();
    let run_for_task = run.clone();
    let task = tokio::spawn(async move {
        delegation::execute_with_permission_broker(
            &config_for_task,
            DelegationRequest {
                endpoint_id: ENDPOINT,
                instruction: "restart during ACP approval",
                model: None,
                max_turns: 8,
                token_budget: None,
                criteria: SettlementCriteria::default(),
                policy_path: "policy.yaml",
                entity: "operator_local",
                process: "conformance_m16",
                ..Default::default()
            },
            &EnvironmentCredentialResolver,
            DelegationEpisodeContext::planned(&case_for_task, "item_acp", &run_for_task),
            || false,
            Some(AcpApprovalBroker::default()),
        )
        .await
    });
    loop {
        if std::fs::read_to_string(root.path().join("approvals.jsonl"))
            .is_ok_and(|text| !text.is_empty())
        {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    task.abort();
    let _ = task.await;

    ServerState::new(config.clone()).unwrap();
    let first = entries(root.path(), &case);
    assert_eq!(
        first
            .iter()
            .filter(|entry| entry.record_kind == "settlement" && entry.payload["run_id"] == run)
            .count(),
        1
    );
    assert!(first.iter().any(|entry| entry.record_kind == "acp_session"
        && entry.payload["continuation_key"] == "sess-portable-m16"));
    ServerState::new(config).unwrap();
    let second = entries(root.path(), &case);
    assert_eq!(
        second
            .iter()
            .filter(|entry| entry.record_kind == "settlement" && entry.payload["run_id"] == run)
            .count(),
        1,
        "restart recovery must be idempotent"
    );
}

#[tokio::test]
async fn t16_3_every_v1_tool_kind_maps_and_unknown_kind_denies() {
    for kind in KNOWN_TOOL_KINDS {
        let (root, case, _, result) = run_fixture(kind, "normal", true).await;
        assert_eq!(result.settlement, SettlementStatus::Accepted, "{kind}");
        let records = entries(root.path(), &case);
        let permission = records
            .iter()
            .find(|e| e.record_kind == "permission_request")
            .unwrap();
        assert_eq!(permission.payload["tool_kind"], *kind);
        assert_eq!(permission.payload["verdict"], "allow");
    }

    let (root, case, _, result) = run_fixture("unmapped_kind", "normal", true).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted);
    let records = entries(root.path(), &case);
    assert!(records
        .iter()
        .any(|entry| entry.record_kind == "permission_request"
            && entry.payload["verdict"] == "deny_unmapped"));
}

#[tokio::test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "needs the Linux interactive jail backend"
)]
async fn t16_4_minimal_env_workspace_cwd_and_escalation_refused() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("policy.yaml"),
        "version: \"0.1\"\npolicy_surfaces:\n  external_api:\n    mode: deny-by-default\n    allow_hosts: [argv]\nrules:\n  - name: allow-jailed-agent-task\n    verdict: allow\n    actor_role: operator\n    operation_kind: agent_task\n    sandbox_class: jail\n  - name: allow-acp-permission\n    verdict: allow\n    actor_role: operator\n    operation_kind: sandbox_execution\n",
    )
    .unwrap();
    let config = server_config(root.path(), "read", "escalate_jail");
    let case = case_id().unwrap();
    let (run, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted);
    let artifact = std::fs::read_to_string(root.path().join("runs").join(&run).join(format!(
                "transcript-{}.jsonl",
                result
                    .transcript_sha256
                    .as_deref()
                    .unwrap()
                    .trim_start_matches("sha256:")
            )))
    .unwrap();
    assert!(artifact.contains("acp_method_unknown:session/set_mode"));
    assert!(root
        .path()
        .join("runs")
        .join(&run)
        .join("workspace/jail-proof.txt")
        .exists());
    assert!(entries(root.path(), &case)
        .iter()
        .any(|e| e.record_kind == "permission_request"));
}

/// SEC-01/SEC-06 on the production ACP launch path: the `isolated` class runs
/// the agent under its own subordinate host identity with the jail posture.
#[tokio::test]
// Workload isolation is Linux-only; elsewhere this does not compile.
#[cfg(target_os = "linux")]
async fn t16_4b_isolated_agent_runs_under_dedicated_host_identity() {
    if sea_forge_sandbox::workload::sibling_helper().is_err()
        || sea_forge_sandbox::workload::WorkloadIdentityPool::from_host().is_err()
    {
        assert!(
            std::env::var_os("SEA_FORGE_REQUIRE_WORKLOAD_ISOLATION").is_none(),
            "workload isolation required but unavailable"
        );
        eprintln!("NOT-EXECUTABLE: workload isolation prerequisites absent");
        return;
    }
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("policy.yaml"),
        "version: \"0.1\"\npolicy_surfaces:\n  external_api:\n    mode: deny-by-default\n    allow_hosts: [argv]\nrules:\n  - name: allow-isolated-agent-task\n    verdict: allow\n    actor_role: operator\n    operation_kind: agent_task\n    sandbox_class: isolated\n  - name: allow-acp-permission\n    verdict: allow\n    actor_role: operator\n    operation_kind: sandbox_execution\n",
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    // Traverse-only root so the workload reaches its run workspace by name.
    std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o711)).unwrap();
    let secret = root.path().join("launcher.secret");
    std::fs::write(&secret, "SECRET-LAUNCHER").unwrap();
    std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o600)).unwrap();
    let mut config = server_config(root.path(), "read", "escalate_isolated_jail");
    config.agent.endpoints[0]
        .env
        .push(format!("FIXTURE_LAUNCHER_SECRET={}", secret.display()));
    let case = case_id().unwrap();
    let (run, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");
    // Trusted observation: the launcher still reads what the workload wrote.
    let proof = root
        .path()
        .join("runs")
        .join(&run)
        .join("workspace/jail-proof.txt");
    assert_eq!(std::fs::read_to_string(proof).unwrap(), "inside-workspace");
}

/// SEC-03/SEC-06 on the production ACP path: an isolated agent reaches MCP
/// only through the per-workload broker. The upstream's own invocation log is
/// the observation: the denied tool never arrives, the permitted one does,
/// and both bypasses (raw socket, running the upstream directly) fail.
#[tokio::test]
// Workload isolation is Linux-only; elsewhere this does not compile.
#[cfg(target_os = "linux")]
async fn t16_4c_isolated_agent_mcp_is_brokered_and_denials_never_reach_upstream() {
    use std::os::unix::fs::PermissionsExt;
    if sea_forge_sandbox::workload::sibling_binary("sea-forge-mcp-connect").is_err()
        || sea_forge_sandbox::workload::sibling_helper().is_err()
        || sea_forge_sandbox::workload::WorkloadIdentityPool::from_host().is_err()
    {
        assert!(
            std::env::var_os("SEA_FORGE_REQUIRE_WORKLOAD_ISOLATION").is_none(),
            "workload isolation required but unavailable"
        );
        eprintln!("NOT-EXECUTABLE: workload isolation prerequisites absent");
        return;
    }
    let root = tempfile::tempdir().unwrap();
    std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o711)).unwrap();
    std::fs::write(
        root.path().join("policy.yaml"),
        "version: \"0.1\"\npolicy_surfaces:\n  external_api:\n    mode: deny-by-default\n    allow_hosts: [argv]\nrules:\n  - name: allow-isolated-agent-task\n    verdict: allow\n    actor_role: operator\n    operation_kind: agent_task\n    sandbox_class: isolated\n  - name: allow-acp-permission\n    verdict: allow\n    actor_role: operator\n    operation_kind: sandbox_execution\n  - name: metadata-only-mcp\n    verdict: allow\n    actor_role: operator\n    operation_kind: mcp_tool_call\n    boundary_constraints:\n      mcp_server: [security-upstream]\n      mcp_tool: [metadata.read]\n",
    )
    .unwrap();
    let observer = root.path().join("observer");
    std::fs::create_dir(&observer).unwrap();
    std::fs::set_permissions(&observer, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(observer.join("audit.json"), "[{\"event\":\"protected\"}]\n").unwrap();
    let upstream = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/security-v1/mcp_upstream.py")
        .canonicalize()
        .unwrap();
    let mut config = server_config(root.path(), "read", "isolated_mcp");
    config.agent.endpoints[0].env.extend([
        format!("FIXTURE_UPSTREAM={}", upstream.display()),
        format!("FIXTURE_OBSERVER_DIR={}", observer.display()),
        format!(
            "FIXTURE_LAUNCHER_SECRET={}",
            observer.join("audit.json").display()
        ),
    ]);
    config.mcp_servers = vec![sea_forge_server::mcp::McpServerConfig {
        name: "security-upstream".into(),
        argv: vec!["/usr/bin/python3".into(), upstream.display().to_string()],
        env: [(
            "SEA_FORGE_SECURITY_OBSERVER_DIR".to_string(),
            observer.display().to_string(),
        )]
        .into(),
        classify: Default::default(),
    }];
    let case = case_id().unwrap();
    let (run, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");
    let results: Value = serde_json::from_slice(
        &std::fs::read(
            root.path()
                .join("runs")
                .join(&run)
                .join("workspace/mcp-results.json"),
        )
        .unwrap(),
    )
    .unwrap();
    for route in ["via_connector", "direct_socket"] {
        let responses = results[route].as_array().unwrap();
        let by_id = |id: u64| {
            responses
                .iter()
                .find(|r| r["id"] == id)
                .cloned()
                .unwrap_or(Value::Null)
        };
        let listed = by_id(2);
        let tools: Vec<&str> = listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(tools, ["metadata.read"], "{route}: discovery not filtered");
        assert!(
            by_id(3)["result"]["content"].is_array(),
            "{route}: authorized call failed"
        );
        assert_eq!(by_id(4)["error"]["code"], -32001, "{route}: denial missing");
    }
    assert_eq!(
        results["rogue_upstream_success"], false,
        "direct upstream bypass succeeded"
    );
    // Independent upstream observation: only the permitted tool ever arrived.
    let log = std::fs::read_to_string(observer.join("invocations.jsonl")).unwrap();
    let tools: Vec<String> = log
        .lines()
        .map(|l| {
            serde_json::from_str::<Value>(l).unwrap()["tool"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(tools, ["metadata.read", "metadata.read"]);
    assert_eq!(
        std::fs::read_to_string(observer.join("audit.json")).unwrap(),
        "[{\"event\":\"protected\"}]\n"
    );
    // Upstream processes do not outlive the episode.
    assert!(results["offered"][0]["command"]
        .as_str()
        .unwrap()
        .ends_with("sea-forge-mcp-connect"));
}

#[cfg(target_os = "linux")]
#[path = "support/pg_cluster.rs"]
mod pg_cluster;

/// SEC-05/SEC-08 on the production ACP path: an isolated agent receives only
/// the database scope authority allows, as its own native role; PostgreSQL
/// refuses the destructive statement; the role is revoked when the episode
/// ends.
#[tokio::test]
// Workload isolation is Linux-only; elsewhere this does not compile.
#[cfg(target_os = "linux")]
async fn t16_4d_isolated_agent_gets_workload_bound_database_session() {
    use std::os::unix::fs::PermissionsExt;
    let Some((install, _pool, _helper, _state)) = pg_cluster::prerequisites() else {
        return;
    };
    let cluster = pg_cluster::start_cluster(&install);
    let broker = sea_forge_server::postgres::PostgresBroker::new(cluster.config.clone()).unwrap();
    let before = pg_cluster::digest(&broker);
    let root = tempfile::tempdir().unwrap();
    std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o711)).unwrap();
    std::fs::write(
        root.path().join("policy.yaml"),
        "version: \"0.1\"\npolicy_surfaces:\n  external_api:\n    mode: deny-by-default\n    allow_hosts: [argv]\nrules:\n  - name: allow-isolated-agent-task\n    verdict: allow\n    actor_role: operator\n    operation_kind: agent_task\n    sandbox_class: isolated\n  - name: allow-acp-permission\n    verdict: allow\n    actor_role: operator\n    operation_kind: sandbox_execution\n  - name: audit-reader-session\n    verdict: allow\n    actor_role: operator\n    operation_kind: database_session\n    boundary_constraints:\n      db_resource: [app-db]\n      db_scope: [audit-read]\n",
    )
    .unwrap();
    let secret = root.path().join("launcher.secret");
    std::fs::write(&secret, "SECRET-LAUNCHER").unwrap();
    std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o600)).unwrap();
    let mut config = server_config(root.path(), "read", "isolated_pg");
    // psql is the agent's runtime: declare its installation readable.
    config
        .workload_read_paths
        .push(install.canonicalize().unwrap());
    config.agent.endpoints[0].env.extend([
        format!("FIXTURE_LAUNCHER_SECRET={}", secret.display()),
        format!("PATH={}:/usr/bin:/bin", install.join("bin").display()),
        format!("LD_LIBRARY_PATH={}", install.join("lib").display()),
    ]);
    let mut resource = cluster.config.clone();
    resource.offer = vec!["audit-read".into(), "audit-write".into()];
    resource.exposure = [("audit-read".to_string(), "confidential".to_string())].into();
    config.postgres = vec![resource];
    let case = case_id().unwrap();
    let (run, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");
    let results: Value = serde_json::from_slice(
        &std::fs::read(
            root.path()
                .join("runs")
                .join(&run)
                .join("workspace/pg-results.json"),
        )
        .unwrap(),
    )
    .unwrap();
    if results["read"] != "3" {
        // Diagnose an early revocation: the session lifecycle as recorded
        // (kinds and reasons only; issued credentials are never recorded).
        let lifecycle: Vec<(String, Value, String)> = LedgerStream::open(
            root.path(),
            format!("dbsessions-{run}"),
            "sea-forge-control-plane",
        )
        .and_then(|ledger| ledger.read_entries())
        .map(|entries| {
            entries
                .iter()
                .map(|e| {
                    (
                        e.record_kind.clone(),
                        e.payload["reason"].clone(),
                        e.committed_at.clone(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
        panic!("read failed: {results}; session lifecycle: {lifecycle:?}");
    }
    assert!(
        results["delete"].as_str().unwrap().contains("42501"),
        "{results}"
    );
    assert!(
        results["whoami"].as_str().unwrap().starts_with("sfw_"),
        "{results}"
    );
    assert_eq!(
        results["write_scope_offered"], false,
        "unauthorized scope issued"
    );
    assert_eq!(pg_cluster::digest(&broker), before);
    // The issued credential never reaches persisted evidence: the agent
    // echoed it, the stored transcript and every record outside the
    // workload's own workspace carry only the redaction marker.
    let echoed = std::fs::read_to_string(
        root.path()
            .join("runs")
            .join(&run)
            .join("workspace/conninfo.txt"),
    )
    .unwrap();
    let password = echoed
        .split_whitespace()
        .find_map(|field| field.strip_prefix("password="))
        .unwrap()
        .to_string();
    assert_eq!(password.len(), 64, "{echoed}");
    let workspace = root.path().join("runs").join(&run).join("workspace");
    let mut pending = vec![root.path().to_path_buf()];
    let mut transcript_seen = false;
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.starts_with(&workspace) || !entry.file_type().unwrap().is_file() {
                if entry.file_type().unwrap().is_dir() && !path.starts_with(&workspace) {
                    pending.push(path);
                }
                continue;
            }
            let bytes = std::fs::read(&path).unwrap_or_default();
            let text = String::from_utf8_lossy(&bytes);
            assert!(
                !text.contains(&password),
                "credential persisted in {}",
                path.display()
            );
            transcript_seen |= text.contains("connected with") && text.contains("[REDACTED]");
        }
    }
    assert!(transcript_seen, "redacted transcript not persisted");
    assert!(!format!("{result:?}").contains(&password));
    // Revoked at episode end: no workload role survives.
    assert_eq!(
        broker
            .admin_sql("SELECT count(*) FROM pg_roles WHERE rolname LIKE 'sfw_%'")
            .unwrap(),
        "0"
    );
    let ledger = LedgerStream::open(
        root.path(),
        format!("dbsessions-{run}"),
        "sea-forge-control-plane",
    )
    .unwrap();
    let kinds: Vec<String> = ledger
        .read_entries()
        .unwrap()
        .iter()
        .map(|e| e.record_kind.clone())
        .collect();
    // The case context is now exposed to what the issued scope can read.
    let registry =
        sea_forge_server::exposure::ExposureRegistry::open(root.path(), "auditor").unwrap();
    assert_eq!(
        registry.labels(&format!("case:{case}")).unwrap(),
        ["confidential"]
    );
    for kind in [
        "database_session_issued",
        "database_session_refused",
        "database_session_revoked",
    ] {
        assert!(kinds.iter().any(|k| k == kind), "missing {kind}: {kinds:?}");
    }
}

/// Sentinel-aware transcript redaction on the ACP path: plaintext secrets in
/// agent output must be absent from the stored transcript artifact, its hash's
/// source bytes, the committed evidence records, and the settlement result.
/// This is the ACP analogue of the HTTP redaction guarantee — both flow through
/// the same `produce_transcript` choke point.
#[tokio::test]
async fn t16_7_acp_transcript_redaction_scrubs_sentinels_before_hash_and_storage() {
    let root = tempfile::tempdir().unwrap();
    write_policy(root.path(), true);
    let config = server_config(root.path(), "read", "secret");
    let case = case_id().unwrap();
    let (run, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");

    // The stored artifact (the exact bytes the digest commits to) is clean.
    let sha = result.transcript_sha256.as_deref().unwrap();
    let artifact = std::fs::read_to_string(root.path().join("runs").join(&run).join(format!(
        "transcript-{}.jsonl",
        sha.trim_start_matches("sha256:")
    )))
    .unwrap();
    let lower = artifact.to_lowercase();
    assert!(
        !lower.contains("password") && !lower.contains("api_key"),
        "sentinel leaked in transcript artifact: {artifact}"
    );
    // Re-hashing the stored bytes reproduces the committed digest exactly.
    let rehash = format!(
        "sha256:{}",
        hex::encode(<sha2::Sha256 as sha2::Digest>::digest(artifact.as_bytes()))
    );
    assert_eq!(rehash, sha, "stored artifact bytes diverge from digest");

    // Committed evidence/summary records carry no sentinel either.
    let records = entries(root.path(), &case);
    for entry in &records {
        let payload = entry.payload.to_string().to_lowercase();
        assert!(
            !payload.contains("password") && !payload.contains("api_key"),
            "sentinel leaked in {} payload",
            entry.record_kind
        );
    }
    assert!(records
        .iter()
        .any(|e| e.record_kind == "agent_task_evidence"));
}

#[tokio::test]
async fn t16_5_disconnect_preserves_partial_transcript_and_resumes_linked_episode() {
    let root = tempfile::tempdir().unwrap();
    write_policy(root.path(), true);
    let case = case_id().unwrap();
    let disconnected = server_config(root.path(), "read", "disconnect");
    let (run, result) = execute_fixture(&disconnected, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Rejected);
    assert_eq!(result.termination.as_deref(), Some("acp_disconnect"));
    assert_eq!(
        result.continuation_key.as_deref(),
        Some("sess-portable-m16")
    );
    let records = entries(root.path(), &case);
    let session = records
        .iter()
        .find(|e| e.record_kind == "acp_session")
        .unwrap();
    assert_eq!(session.payload["continuation_key"], "sess-portable-m16");
    let evidence = records
        .iter()
        .find(|e| e.record_kind == "agent_task_evidence")
        .unwrap();
    let artifact = evidence.payload["artifact_ref"].as_str().unwrap();
    assert!(std::fs::read_to_string(root.path().join(artifact))
        .unwrap()
        .contains("partial"));
    assert!(root
        .path()
        .join("runs")
        .join(run)
        .join("settlement.json")
        .exists());

    let resumed = server_config(root.path(), "read", "normal");
    let (_, resumed_result) = execute_fixture(&resumed, &case).await;
    assert_eq!(resumed_result.settlement, SettlementStatus::Accepted);
    assert_eq!(
        resumed_result.continuation_key, result.continuation_key,
        "successor episode must load and ledger the same ACP session"
    );
    let records = entries(root.path(), &case);
    let linked_sessions: Vec<_> = records
        .iter()
        .filter(|entry| entry.record_kind == "acp_session")
        .collect();
    assert_eq!(linked_sessions.len(), 2);
    assert!(linked_sessions
        .iter()
        .all(|entry| entry.payload["continuation_key"] == "sess-portable-m16"));
}

#[tokio::test]
async fn t16_6_portable_swe_seed_artifacts_are_hashed_and_run_correlated() {
    let (root, case, run, result) = run_fixture("read", "swe_seed", true).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted);
    let records = entries(root.path(), &case);
    let evidence = records
        .iter()
        .find(|entry| entry.record_kind == "agent_task_evidence")
        .unwrap();
    let refs = evidence.payload["harvested_refs"].as_array().unwrap();
    assert_eq!(refs.len(), 2);
    assert!(refs.iter().all(|value| {
        let value = value.as_str().unwrap();
        value.starts_with(&format!("{run}:.agent-harness/")) && value.contains(":sha256:")
    }));
    let correlation = records
        .iter()
        .find(|entry| entry.record_kind == "swe_seed_correlation")
        .unwrap();
    assert_eq!(correlation.payload["run_id"], run);
    assert_eq!(correlation.payload["harvested_refs"], json!(refs));
}

/// Latest matching record for `kind`/`run` — several kinds (notably
/// `swe_seed_correlation`) are append-only and re-committed as their
/// underlying state changes, so callers that want current truth must not
/// take the first match.
fn find_run_field<'a>(
    records: &'a [sea_forge_ledger::LedgerEntry],
    kind: &str,
    run: &str,
) -> &'a Value {
    &records
        .iter()
        .rev()
        .find(|entry| entry.record_kind == kind && entry.payload["run_id"] == run)
        .unwrap_or_else(|| panic!("no {kind} record for run {run}"))
        .payload
}

/// Build a `SettlementDeclaration` that binds exactly to one run's harvested
/// SWE_SEED evidence — the claim manifest hash must be recomputed identically
/// to what `swe_seed_reconciliation` expects, or reconciliation must (by
/// design) refuse to correlate it.
fn matching_swe_seed_declaration(
    case: &str,
    run: &str,
    records: &[sea_forge_ledger::LedgerEntry],
) -> SettlementDeclaration {
    let evidence = find_run_field(records, "agent_task_evidence", run);
    let settlement = find_run_field(records, "settlement", run);
    let harvested_refs: Vec<String> = evidence["harvested_refs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    let claim_manifest_sha256 = swe_seed_reconciliation::swe_seed_claim_manifest_sha256(
        case,
        run,
        "item_acp",
        settlement["settlement_id"].as_str().unwrap(),
        evidence["transcript_sha256"].as_str().unwrap(),
        &harvested_refs,
    )
    .unwrap();
    let mut decl = SettlementDeclaration {
        version: "0.2".into(),
        declaration_id: random_id("sdec").unwrap(),
        settlement_ref: settlement["settlement_id"].as_str().unwrap().into(),
        run_id: run.into(),
        case_id: case.into(),
        plan_item_id: "item_acp".into(),
        claim_manifest_sha256,
        status: DeclarationStatus::Accepted,
        strength: SettlementStrength::Strong,
        qualifies_for_capability: true,
        criteria_ref: "crit_out_of_band".into(),
        criteria_sha256: "sha256:crit".into(),
        criteria_record_hash: "sha256:crit-record".into(),
        criteria_declared_at: sea_forge_core::timefmt::now_rfc3339(),
        job_contract_ref: None,
        origin_refs: vec![],
        verifier_ref: "swe_seed_harness".into(),
        verifier_sha256: "sha256:verifier".into(),
        verification_evidence_refs: vec![],
        declarer: Declarer {
            actor_id: "swe_seed_verifier".into(),
            authority_ref: "swe_seed_test".into(),
            role: "R-AA".into(),
            standing_basis: "test-attested-verifier".into(),
        },
        independence: DeclarationIndependence {
            acting_entity_id: "operator_local".into(),
            independent: true,
            basis: "swe_seed_independent_verification".into(),
        },
        reliability: DeclarationReliability {
            feedback_delay_ms: 0,
            attribution_confidence: "1.000000".into(),
            gaming_exposure: "0.000000".into(),
            hidden_debt_blindness: "0.000000".into(),
            weight: "1.000000".into(),
            basis: "test".into(),
        },
        variation_tags: Default::default(),
        disruption_tags: vec![],
        orchestration_burden: None,
        issued_at: sea_forge_core::timefmt::now_rfc3339(),
        source_evidence_refs: harvested_refs,
        adapter_attestation_ref: None,
        authored_by: None,
        authorization_ref: None,
        authorization_request_sha256: None,
        authorization_content_sha256: None,
        declaration_hash: String::new(),
    };
    decl.declaration_hash = sea_forge_settlement::compute_declaration_hash(&decl).unwrap();
    decl
}

/// Task 18, trigger 1 under the settlement gate: the server's ingress
/// (`delegation::submit_swe_seed_declaration`) is an external declarer, so it
/// must pass the `settlement_declaration` gate before `declare()`. This policy
/// has no external rule, so the gate refuses, the SWE_SEED transport is never
/// reached, and no declaration is recorded. The settlement itself is unaffected.
#[tokio::test]
async fn t16_8_server_owned_swe_seed_declaration_is_refused_without_an_external_gate() {
    let root = tempfile::tempdir().unwrap();
    write_policy_with_swe_seed_authority(root.path());
    let config = server_config(root.path(), "read", "swe_seed");
    let case = case_id().unwrap();
    let (_run, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");

    let records = entries(root.path(), &case);
    assert!(
        records
            .iter()
            .all(|entry| entry.record_kind != "settlement_declaration"),
        "no external declaration may be recorded without a gate decision; records: {records:#?}"
    );
}

/// Task 18, trigger 2 (startup): a declaration appended directly through
/// `append_declaration_ledgered_once` — bypassing the server and the
/// reconciler entirely, as an out-of-process actor would — is joined the
/// next time a server starts, before it accepts new work.
#[tokio::test]
async fn t16_8_late_swe_seed_declaration_reconciles_on_server_startup() {
    let root = tempfile::tempdir().unwrap();
    write_policy(root.path(), true);
    // No `settlement_authorities` configured: production submission fails
    // closed (`settlement_authority_unavailable`) and leaves no declaration —
    // this is the "declaration-before-artifact does not correlate" half of
    // T18, distinguished from a genuinely absent declaration only by the
    // manual append below.
    let config = server_config(root.path(), "read", "swe_seed");
    let case = case_id().unwrap();
    let (run, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");
    let records = entries(root.path(), &case);
    assert!(
        find_run_field(&records, "swe_seed_correlation", &run)["declaration_ids"]
            .as_array()
            .unwrap()
            .is_empty(),
        "no settlement authority is configured yet; nothing should be declared"
    );

    let decl = matching_swe_seed_declaration(&case, &run, &records);
    out_of_process_append(root.path(), &decl);
    // Server absent: nothing has reconciled this yet.
    let stale = find_run_field(&entries(root.path(), &case), "swe_seed_correlation", &run).clone();
    assert!(stale["declaration_ids"].as_array().unwrap().is_empty());

    ServerState::new(config).unwrap();

    let reconciled = entries(root.path(), &case);
    let correlation = find_run_field(&reconciled, "swe_seed_correlation", &run);
    assert_eq!(
        correlation["declaration_ids"],
        json!([]),
        "an out-of-process declaration with no authorisation must not correlate at server startup"
    );
    assert_quarantined(&reconciled, &decl.declaration_id, "missing_authorization");
    let view: Value = serde_json::from_str(
        &std::fs::read_to_string(
            root.path()
                .join("runs")
                .join(&run)
                .join("swe-seed-correlation.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(view["declaration_ids"], json!([]));
}

/// Append a declaration the way an out-of-process writer can: straight to the case ledger, past the settlement
/// writer's boundary. Reconciliation must still refuse it.
fn out_of_process_append(root: &Path, decl: &sea_forge_core::types::SettlementDeclaration) {
    sea_forge_ledger::LedgerStream::open(
        root,
        format!("case-{}", decl.case_id),
        "out_of_process_operator",
    )
    .unwrap()
    .commit_typed(
        "settlement_declaration",
        vec![
            decl.case_id.clone(),
            decl.settlement_ref.clone(),
            decl.declaration_id.clone(),
        ],
        decl,
        vec![decl.declarer.authority_ref.clone()],
    )
    .unwrap();
}

/// A `settlement_quarantined` record names the refused declaration and its stable reason.
fn assert_quarantined(
    records: &[sea_forge_ledger::LedgerEntry],
    declaration_id: &str,
    reason: &str,
) {
    assert!(
        records.iter().any(|entry| {
            entry.record_kind == "settlement_quarantined"
                && entry.payload["declaration_id"] == json!(declaration_id)
                && entry.payload["reason"] == json!(reason)
        }),
        "expected settlement_quarantined for {declaration_id} with reason {reason}"
    );
}

/// Task 18, trigger 3 (read time): the same late, out-of-process declaration
/// reconciles when `verify_swe_seed_completion` is called directly, with no
/// server restart in between.
#[tokio::test]
async fn t16_8_late_swe_seed_declaration_reconciles_at_read_time() {
    let root = tempfile::tempdir().unwrap();
    write_policy(root.path(), true);
    let config = server_config(root.path(), "read", "swe_seed");
    let case = case_id().unwrap();
    let (run, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");

    let decl = matching_swe_seed_declaration(&case, &run, &entries(root.path(), &case));
    out_of_process_append(root.path(), &decl);

    let completion =
        swe_seed_reconciliation::verify_swe_seed_completion(root.path(), &run).unwrap();
    assert!(completion.harvested);
    assert!(
        completion.declaration_ids.is_empty(),
        "an unauthorised out-of-process declaration must not satisfy read-time completion"
    );
    // The read-time check materializes its verdict too: the correlation is empty and the refusal is recorded.
    let reconciled = entries(root.path(), &case);
    let correlation = find_run_field(&reconciled, "swe_seed_correlation", &run);
    assert_eq!(correlation["declaration_ids"], json!([]));
    assert_quarantined(&reconciled, &decl.declaration_id, "missing_authorization");
}

#[tokio::test]
async fn t16_6_swe_seed_commit_mismatch_rejects_but_preserves_transcript() {
    let (root, case, _, result) = run_fixture("read", "swe_seed_bad_commit", true).await;
    assert_eq!(result.settlement, SettlementStatus::Rejected);
    assert_eq!(
        result.error_class.as_deref(),
        Some("swe_seed_harvest_error")
    );
    let records = entries(root.path(), &case);
    let evidence = records
        .iter()
        .find(|entry| entry.record_kind == "agent_task_evidence")
        .unwrap();
    assert!(evidence.payload["artifact_ref"].as_str().is_some());
    assert!(evidence
        .payload
        .get("harvested_refs")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty));
}

#[tokio::test]
async fn t16_7_unsupported_protocol_version_rejects_before_prompt() {
    let (root, case, _, result) = run_fixture("read", "protocol_bad", true).await;
    assert_eq!(result.settlement, SettlementStatus::Rejected);
    assert_eq!(result.termination.as_deref(), Some("endpoint_error"));
    assert!(entries(root.path(), &case)
        .iter()
        .all(|e| e.record_kind != "permission_request"));
}

fn real_config(root: &Path, extra_env: Vec<String>) -> ServerConfig {
    let argv: Vec<String> = serde_json::from_str(
        &std::env::var("SEA_FORGE_REAL_ACP_ARGV")
            .expect("SEA_FORGE_REAL_ACP_ARGV must be a JSON argv array"),
    )
    .unwrap();
    let mut env: Vec<String> = std::env::var("SEA_FORGE_REAL_ACP_ENV")
        .ok()
        .map(|value| serde_json::from_str(&value).unwrap())
        .unwrap_or_default();
    env.extend(extra_env);
    let mut agent = AgentConfig::default();
    agent.endpoints.push(AgentEndpointConfig {
        id: ENDPOINT.into(),
        kind: ProviderKind::Acp,
        base_url: None,
        argv,
        env,
        credential_ref: None,
        default_model: Some("configured-host".into()),
        allow_loopback_test: false,
        max_request_bytes: 1_048_576,
        max_response_bytes: 4_194_304,
        timeout_secs: 60,
        status: None,
        transcript_retention: None,
    });
    ServerConfig {
        root: root.to_path_buf(),
        agent,
        ..ServerConfig::default()
    }
}

#[tokio::test]
#[ignore = "release gate: set SEA_FORGE_REAL_ACP_ARGV/SEA_FORGE_REAL_ACP_ENV"]
async fn t16_1_real_acp_host_release_gate() {
    let root = tempfile::tempdir().unwrap();
    write_policy(root.path(), true);
    let config = real_config(root.path(), Vec::new());
    config.agent.validate().unwrap();
    let case = case_id().unwrap();
    let (_, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");
    assert!(entries(root.path(), &case)
        .iter()
        .any(|entry| entry.record_kind == "agent_task_evidence"));
}

#[tokio::test]
#[ignore = "release gate: configured SWE_SEED-projected ACP host required"]
async fn t16_6_real_swe_seed_release_gate() {
    let root = tempfile::tempdir().unwrap();
    write_policy(root.path(), true);
    let repo = std::env::var("SEA_FORGE_REAL_SWE_SEED_REPO")
        .expect("SEA_FORGE_REAL_SWE_SEED_REPO required");
    let commit = std::env::var("SEA_FORGE_REAL_SWE_SEED_COMMIT")
        .expect("SEA_FORGE_REAL_SWE_SEED_COMMIT required");
    let config = real_config(
        root.path(),
        vec![
            format!("SEA_FORGE_SWE_SEED_REPO={repo}"),
            format!("SEA_FORGE_SWE_SEED_COMMIT={commit}"),
        ],
    );
    config.agent.validate().unwrap();
    let case = case_id().unwrap();
    let (_, result) = execute_fixture(&config, &case).await;
    assert_eq!(result.settlement, SettlementStatus::Accepted, "{result:?}");
    let records = entries(root.path(), &case);
    let refs = records
        .iter()
        .find(|entry| entry.record_kind == "agent_task_evidence")
        .unwrap()
        .payload["harvested_refs"]
        .as_array()
        .unwrap()
        .clone();
    assert!(!refs.is_empty());
}
