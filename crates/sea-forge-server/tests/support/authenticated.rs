#![cfg(unix)]
// Shared across several test binaries; each binary uses a subset of the driver.
#![allow(dead_code)]
//! One restartable driver for the evidence-path server suites.
//!
//! Only the trusted issuer holds the minting engine. A returned [`Client`]
//! holds one private endpoint and cannot mint grants; its actor claim is still
//! checked by production code. This proves capability authentication, not
//! isolated host workload identity.
//!
//! A [`Cell`] boots either the workload-facing server (protected verbs require
//! an authority-issued private connection) or the public server (the same
//! socket, identity resolved from the configured bindings). Both modes share
//! the run views, the CEP authority route when the config enables it, and a
//! restart on the same root, so a suite writes restart and duplicate-delivery
//! cases once.
use sea_forge_authority::{AuthorityEvaluation, AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::types::{Actor, ActorRole, Verdict};
use sea_forge_ledger::LedgerStream;
use sea_forge_server::workload_connection::{authentication_action, AuthenticatedConnection};
use sea_forge_server::ServerConfig;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{unix::OwnedReadHalf, unix::OwnedWriteHalf, UnixStream};

pub fn principal(actor_id: &str, role: ActorRole) -> Actor {
    Actor {
        actor_id: actor_id.into(),
        role,
    }
}

/// The state only a workload-facing cell carries: the trusted issuer that mints
/// private connections and the ledger it commits its decisions to.
struct Issuer {
    sender: tokio::sync::mpsc::Sender<AuthenticatedConnection>,
    engine: PolicyAuthorityEngine,
    bundle: AuthorityPolicyBundle,
    ledger: LedgerStream,
    sequence: usize,
}

/// How the cell authenticates protected requests, and the state that mode owns.
enum Backing {
    /// `run`: protected requests resolve their actor from the configured
    /// identity bindings (and gateway delegation) over the public socket.
    Public,
    /// `run_authenticated`: protected requests require a grant minted by the
    /// trusted issuer over a private connection; the public socket is
    /// inspect-only.
    Authenticated(Box<Issuer>),
}

pub struct Cell {
    pub socket: PathBuf,
    root: PathBuf,
    config: ServerConfig,
    backing: Backing,
    generation: u32,
    server: tokio::task::JoinHandle<()>,
}

impl Cell {
    /// Boot the workload-facing cell: protected verbs need a private
    /// authority-issued connection, and the public socket is inspect-only.
    pub async fn start(config: ServerConfig) -> Self {
        let socket = config.resolved_socket_path();
        let (server, backing) = boot_authenticated(&config);
        wait_for_socket(&socket).await;
        Self {
            socket,
            root: config.root.clone(),
            config,
            backing,
            generation: 0,
            server,
        }
    }

    /// Boot the public cell: protected verbs resolve their actor from the
    /// configured identity bindings. Run views and an enabled CEP authority
    /// route are served exactly as in the authenticated cell.
    pub async fn start_public(config: ServerConfig) -> Self {
        let socket = config.resolved_socket_path();
        let server = spawn_public(config.clone());
        wait_for_socket(&socket).await;
        Self {
            socket,
            root: config.root.clone(),
            config,
            backing: Backing::Public,
            generation: 0,
            server,
        }
    }

    /// Connect to the public socket. The returned client owns its stream, so
    /// the cell stays available for `connect_for`/`restart`/`shutdown`.
    pub async fn connect(&self) -> PublicClient {
        PublicClient::connect(&self.socket).await
    }

    /// How many times this cell has been restarted.
    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// Mint one private connection for `actor` and send `request` over it.
    /// Only an authenticated cell can issue private connections.
    pub async fn connect_for(&mut self, actor: &Actor, request: &Value) -> Client {
        let Backing::Authenticated(issuer) = &mut self.backing else {
            panic!("connect_for requires an authenticated cell; start_public cannot mint grants");
        };
        issuer.sequence += 1;
        let issuer_actor = principal("trusted-identity-issuer", ActorRole::SecurityOfficer);
        let workload = format!("workload-{}", actor.actor_id);
        let action = authentication_action(&workload, actor, request);
        let decision = issuer
            .engine
            .evaluate(AuthorityEvaluation {
                actor: &issuer_actor,
                binding: issuer
                    .bundle
                    .resolve_identity(&issuer_actor.actor_id, issuer_actor.role.clone()),
                run_id: "identity-issuance",
                case_id: "identity-issuance",
                plan_item_id: "private-connection",
                sequence: issuer.sequence,
                action: &action,
                workspace_root: &self.root,
                evidence_refs: vec![],
                artifacts_root: None,
                timeout_secs: Some(60),
                env_keys: Default::default(),
                opa_candidate: None,
                environment: None,
            })
            .unwrap();
        assert_eq!(decision.verdict, Verdict::Allow);
        let committed = issuer
            .ledger
            .commit_typed("authority_decision", vec![], &decision, vec![])
            .unwrap();
        let grant = issuer
            .engine
            .grant(&decision, &committed, &action, None)
            .unwrap();
        let (server, client) = UnixStream::pair().unwrap();
        let connection = AuthenticatedConnection::new(
            server,
            grant,
            &workload,
            actor.clone(),
            request,
            "identity-issuance",
            "private-connection",
            &self.root,
        )
        .unwrap();
        issuer
            .sender
            .send(connection)
            .await
            .unwrap_or_else(|_| panic!("trusted issuer disconnected"));
        let (reader, writer) = client.into_split();
        Client {
            reader: BufReader::new(reader),
            writer,
        }
    }

    pub async fn call_for(&mut self, actor: &Actor, request: Value) -> Value {
        self.connect_for(actor, &request).await.call(request).await
    }

    pub fn verify_authentication(&self) {
        let Backing::Authenticated(issuer) = &self.backing else {
            panic!("verify_authentication requires an authenticated cell");
        };
        issuer.ledger.verify().unwrap();
        let decisions = issuer.ledger.read_entries().unwrap();
        let evidence =
            LedgerStream::open(&self.root, "workload-authentication", "test-observer").unwrap();
        evidence.verify().unwrap();
        let records = evidence.read_entries().unwrap();
        assert!(!records.is_empty());
        for entry in records.iter() {
            assert_eq!(entry.record_kind, "workload_request_authenticated");
            let proof = &entry.payload;
            let decision = decisions
                .iter()
                .find(|decision| {
                    Some(decision.entry_ulid.as_str())
                        == proof["committed_decision"]["entry_ulid"].as_str()
                })
                .expect("authentication must reference its committed issuer decision");
            assert_eq!(entry.authority_refs, vec![decision.entry_ulid.clone()]);
            assert_eq!(
                proof["committed_decision"]["payload_hash"],
                decision.payload_hash
            );
            assert_eq!(
                proof["committed_decision"]["ledger_id"],
                "identity-issuance"
            );
            assert_eq!(
                proof["actor"],
                decision.payload["operation"]["parameters"]["actor"]
            );
            assert_eq!(
                proof["principal"],
                decision.payload["operation"]["parameters"]["principal"]
            );
            assert_eq!(
                proof["request_sha256"],
                decision.payload["operation"]["parameters"]["request_sha256"]
            );
        }
    }

    /// Stop the running server and start a new one on the same root and socket.
    /// The restarted server re-reads the recorded ledger from disk.
    pub async fn restart(&mut self) {
        self.stop().await;
        // The old socket file still exists; remove it so the wait below observes
        // the new bind rather than the stale name.
        let _ = std::fs::remove_file(&self.socket);
        let authenticated = matches!(self.backing, Backing::Authenticated(_));
        let (server, backing) = if authenticated {
            boot_authenticated(&self.config)
        } else {
            (spawn_public(self.config.clone()), Backing::Public)
        };
        self.server = server;
        self.backing = backing;
        self.generation += 1;
        wait_for_socket(&self.socket).await;
    }

    pub async fn shutdown(&mut self) {
        self.stop().await;
    }

    async fn stop(&mut self) {
        self.server.abort();
        assert!((&mut self.server).await.unwrap_err().is_cancelled());
    }
}

impl Drop for Cell {
    fn drop(&mut self) {
        self.server.abort();
    }
}

fn spawn_public(config: ServerConfig) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let _ = sea_forge_server::run(config).await;
    })
}

fn spawn_authenticated(
    config: ServerConfig,
    receiver: tokio::sync::mpsc::Receiver<AuthenticatedConnection>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        sea_forge_server::run_authenticated(config, receiver)
            .await
            .unwrap();
    })
}

/// Start a workload-facing server and the issuer state that mints its grants.
fn boot_authenticated(config: &ServerConfig) -> (tokio::task::JoinHandle<()>, Backing) {
    let (sender, receiver) = tokio::sync::mpsc::channel(8);
    let server = spawn_authenticated(config.clone(), receiver);
    let bundle: AuthorityPolicyBundle = sea_forge_core::yaml::from_str(
        "version: \"0.1\"\nrules:\n  - name: trusted-private-connection-issuer\n    verdict: allow\n    actor_role: R-SO\n    operation_kind: identity_minting\n"
    ).unwrap();
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    let ledger =
        LedgerStream::open(&config.root, "identity-issuance", "trusted-identity-issuer").unwrap();
    (
        server,
        Backing::Authenticated(Box::new(Issuer {
            sender,
            engine,
            bundle,
            ledger,
            sequence: 0,
        })),
    )
}

async fn wait_for_socket(socket: &Path) {
    for _ in 0..500 {
        if socket.exists() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("server socket never appeared: {}", socket.display());
}

/// Read one newline-delimited JSON response, failing loudly on a closed stream.
async fn read_response(reader: &mut BufReader<OwnedReadHalf>) -> Value {
    let mut line = String::new();
    let n = tokio::time::timeout(Duration::from_secs(30), reader.read_line(&mut line))
        .await
        .expect("read timed out")
        .unwrap();
    assert!(n > 0, "connection closed unexpectedly");
    serde_json::from_str(line.trim()).unwrap()
}

/// A plain public-socket client shared by the evidence-path suites.
pub struct PublicClient {
    writer: OwnedWriteHalf,
    reader: BufReader<OwnedReadHalf>,
}

impl PublicClient {
    pub async fn connect(socket: &Path) -> Self {
        let (reader, writer) = UnixStream::connect(socket).await.unwrap().into_split();
        Self {
            writer,
            reader: BufReader::new(reader),
        }
    }

    pub async fn call(&mut self, value: Value) -> Value {
        self.writer
            .write_all(format!("{value}\n").as_bytes())
            .await
            .unwrap();
        self.writer.flush().await.unwrap();
        read_response(&mut self.reader).await
    }
}

pub struct Client {
    writer: OwnedWriteHalf,
    reader: BufReader<OwnedReadHalf>,
}

impl Client {
    pub async fn call(&mut self, request: Value) -> Value {
        let write_result = self
            .writer
            .write_all(format!("{request}\n").as_bytes())
            .await;
        let broken_pipe = match write_result {
            Ok(()) => {
                self.writer.flush().await.unwrap();
                false
            }
            Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => true,
            Err(error) => panic!("private request write failed: {error}"),
        };
        let response = read_response(&mut self.reader).await;
        if broken_pipe {
            assert_eq!(response["outcome"], "refused");
            assert_eq!(response["code"], "PAYLOAD_TOO_LARGE");
            assert!(response["message"].as_str().is_some());
        }
        response
    }
}

/// A stand-in `realitytrace` binary that answers `repo list`, `ledger export`
/// and `ledger verify` from files, so a test can place synthetic rows for the
/// server to read.
pub struct RealityTrace {
    dir: tempfile::TempDir,
    rows: Vec<Value>,
}

impl RealityTrace {
    pub fn new() -> Self {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("repos.json"),
            json!({"repos": [{"repo_id": "r1"}]}).to_string(),
        )
        .unwrap();
        std::fs::write(
            dir.path().join("verify.json"),
            json!({"ok": true}).to_string(),
        )
        .unwrap();
        std::fs::write(dir.path().join("export.json"), "[]").unwrap();
        let bin = dir.path().join("realitytrace");
        let d = dir.path().display();
        std::fs::write(
            &bin,
            format!(
                "#!/bin/sh\n[ -n \"$XDG_DATA_HOME\" ] || exit 9\ncase \"$1 $2\" in\n  \"repo list\") cat {d}/repos.json;;\n  \"ledger export\") cat {d}/export.json;;\n  \"ledger verify\") cat {d}/verify.json;;\n  *) exit 2;;\nesac\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        Self {
            dir,
            rows: Vec::new(),
        }
    }

    /// The server config that points at this stand-in.
    pub fn config(&self) -> sea_forge_server::config::CepRealityTraceConfig {
        sea_forge_server::config::CepRealityTraceConfig {
            bin: self.dir.path().join("realitytrace").display().to_string(),
            data_home: self.dir.path().display().to_string(),
            state_home: self.dir.path().display().to_string(),
            require_corroboration: false,
        }
    }

    /// Append one synthetic row and republish the export the server reads.
    pub fn place_row(&mut self, row: Value) {
        self.rows.push(row);
        std::fs::write(
            self.dir.path().join("export.json"),
            json!(self.rows).to_string(),
        )
        .unwrap();
    }
}

impl Default for RealityTrace {
    fn default() -> Self {
        Self::new()
    }
}
