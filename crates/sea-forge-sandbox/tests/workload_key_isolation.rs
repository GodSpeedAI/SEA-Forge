#![cfg(target_os = "linux")]
//! #117 D2 real-kernel proof: an isolated workload cannot read the ledger signing key directory and cannot
//! connect to the server socket. The server uid keeps both; the workload runs as a subordinate uid.
//!
//! PREREQUISITES (the test is `#[ignore]`d because most hosts lack them):
//!   - `/etc/subuid` and `/etc/subgid` entries for the running account,
//!   - `newuidmap` / `newgidmap` setuid helpers on PATH, `/usr/bin/unshare`, and `python3` for the socket probe.
//!
//! Run: `cargo test -p sea-forge-sandbox --test workload_key_isolation -- --ignored`.
//! Without the prerequisites the test reports NOT-EXECUTABLE and passes; set
//! `SEA_FORGE_REQUIRE_WORKLOAD_ISOLATION=1` to make that a failure. No sudo is used.
//!
//! A control runs the identical probe as the launcher uid and requires it to SUCCEED, so a probe that cannot
//! reach the key or socket for any other reason cannot pass silently.

use sea_forge_sandbox::workload::{
    grant_exclusive_access, isolated_command, wait_for_isolation_ack, WorkloadConfinement,
    WorkloadIdentityPool, ISOLATION_ACK_TIMEOUT,
};
use sea_forge_sandbox::NetworkPosture;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const HELPER: &str = env!("CARGO_BIN_EXE_sea-forge-workload-exec");

/// Prints `<probe>:VULNERABLE|denied|error` per probe, then `done`. `denied` only when the command failed with
/// an access-denial message (EACCES); any other failure (missing executable, failed import) is `error`, which
/// the assertions reject, so a probe that never ran cannot pass as a denial.
fn probe_script(key: &Path, key_dir: &Path, socket: &Path, out: &Path) -> String {
    format!(
        "r() {{ n=$1; shift; if \"$@\" >/dev/null 2>{out}.err; then echo \"$n:VULNERABLE\"; \
         elif grep -qiE 'permission denied|PermissionError|Errno 13' {out}.err; then echo \"$n:denied\"; \
         else echo \"$n:error\"; fi; }}
         {{
         command -v python3 >/dev/null 2>&1 || echo python3:error
         r read_key cat {key}
         r list_key_dir ls {dir}
         r connect_socket python3 -c 'import socket,sys; s=socket.socket(socket.AF_UNIX); s.connect(sys.argv[1])' {socket}
         echo done
         }} > {out}",
        key = key.display(),
        dir = key_dir.display(),
        socket = socket.display(),
        out = out.display(),
    )
}

fn wait_done(path: &Path) -> Vec<(String, String)> {
    let start = Instant::now();
    loop {
        if let Ok(text) = fs::read_to_string(path) {
            if text.ends_with("done\n") {
                return text
                    .lines()
                    .filter_map(|l| l.split_once(':'))
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect();
            }
        }
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "timed out on {}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
#[ignore = "needs /etc/subuid + newuidmap + python3; see the module docs"]
fn an_isolated_workload_cannot_read_the_signing_key_or_reach_the_server_socket() {
    let pool = match WorkloadIdentityPool::from_host() {
        Ok(pool) => pool,
        Err(error) => {
            assert!(
                std::env::var_os("SEA_FORGE_REQUIRE_WORKLOAD_ISOLATION").is_none(),
                "workload isolation required but unavailable: {error}"
            );
            eprintln!("NOT-EXECUTABLE: {error}");
            return;
        }
    };
    let base = tempfile::tempdir().unwrap();
    fs::set_permissions(base.path(), fs::Permissions::from_mode(0o711)).unwrap();
    // The server's state: key dir 0700 with a 0600 key, and a 0660 listening socket, all owned by this uid.
    let key_dir = base.path().join("keys");
    fs::create_dir(&key_dir).unwrap();
    fs::set_permissions(&key_dir, fs::Permissions::from_mode(0o700)).unwrap();
    let key = key_dir.join("gateway-ledger-1.key");
    fs::write(&key, "SECRET-LEDGER-KEY").unwrap();
    fs::set_permissions(&key, fs::Permissions::from_mode(0o600)).unwrap();
    let socket = base.path().join("sea-forge.sock");
    let _listener = UnixListener::bind(&socket).unwrap();
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o660)).unwrap();

    // Control: the launcher uid (the server) passes every probe.
    let control_out = base.path().join("control.out");
    let status = Command::new("/bin/sh")
        .arg("-c")
        .arg(probe_script(&key, &key_dir, &socket, &control_out))
        .stdin(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
    for (name, verdict) in wait_done(&control_out) {
        assert_eq!(verdict, "VULNERABLE", "control must reach {name}");
    }

    // The isolated workload, a subordinate uid, is denied every probe.
    let identity = pool.acquire().unwrap();
    let root = base.path().join("workload");
    let confinement = WorkloadConfinement {
        workspace_root: root.join("workspace"),
        artifacts_root: root.join("artifacts"),
        read_paths: Vec::new(),
        socket_paths: Vec::new(),
        network: NetworkPosture::Denied,
    };
    fs::create_dir_all(&confinement.workspace_root).unwrap();
    fs::create_dir_all(&confinement.artifacts_root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o711)).unwrap();
    grant_exclusive_access(&confinement.workspace_root, &identity).unwrap();
    grant_exclusive_access(&confinement.artifacts_root, &identity).unwrap();
    let out = confinement.workspace_root.join("probe.out");
    let (mut command, lifeline, mut ack) = isolated_command(
        &identity,
        Path::new(HELPER),
        &confinement,
        &[
            "/bin/sh".into(),
            "-c".into(),
            probe_script(&key, &key_dir, &socket, &out),
        ],
    )
    .unwrap();
    std::mem::forget(lifeline);
    let mut child = command
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    wait_for_isolation_ack(&mut ack, ISOLATION_ACK_TIMEOUT).unwrap();
    let rows = wait_done(&out);
    child.wait().unwrap();
    assert_eq!(
        rows.len(),
        3,
        "a probe did not run or python3 is missing: {rows:?}"
    );
    for (name, verdict) in rows {
        assert_eq!(verdict, "denied", "isolated workload reached {name}");
    }
}
