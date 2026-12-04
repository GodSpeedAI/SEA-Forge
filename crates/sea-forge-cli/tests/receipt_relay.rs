#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::process::{Command, Stdio};
use std::time::Duration;

#[test]
fn untrusted_peer_receives_no_request_and_no_receipt_is_printed() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("server.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let uid = rustix::process::geteuid().as_raw();
    let other = if uid == 0 { 1 } else { 0 };
    let mut child = Command::new(env!("CARGO_BIN_EXE_sea-forge"))
        .args([
            "receipt-relay",
            "--socket",
            socket.to_str().unwrap(),
            "--server-uid",
            &other.to_string(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"{\"verb\":\"authority_settle_receipt\",\"operation_id\":\"op\",\"request_id\":\"req\",\"actor\":{\"actor_id\":\"caller\",\"role\":\"service\"}}\n").unwrap();
    let (mut stream, _) = listener.accept().unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    assert!(bytes.is_empty());
    assert!(output.stdout.is_empty());
}

#[test]
fn configured_own_uid_is_rejected() {
    let uid = rustix::process::geteuid().as_raw();
    let output = Command::new(env!("CARGO_BIN_EXE_sea-forge"))
        .args([
            "receipt-relay",
            "--socket",
            "/nonexistent",
            "--server-uid",
            &uid.to_string(),
        ])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("distinct"));
}
