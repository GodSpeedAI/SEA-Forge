//! One receipt-only exchange with an independently authenticated server peer.
use sea_forge_core::errors::ForgeError;
use std::path::Path;

#[cfg(target_os = "linux")]
pub fn run(socket: &Path, server_uid: u32) -> Result<(), ForgeError> {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    const LIMIT: u64 = 1024 * 1024;
    if server_uid == rustix::process::geteuid().as_raw() {
        return Err(ForgeError::Input(
            "server UID must be distinct from the relay UID".into(),
        ));
    }
    let mut input = String::new();
    std::io::stdin()
        .lock()
        .take(LIMIT)
        .read_line(&mut input)
        .map_err(|e| ForgeError::io("read receipt request", e))?;
    if !input.ends_with('\n') {
        return Err(ForgeError::Input(
            "invalid or oversized receipt request".into(),
        ));
    }
    let request: serde_json::Value = serde_json::from_str(&input)?;
    let object = request
        .as_object()
        .ok_or_else(|| ForgeError::Input("invalid receipt request".into()))?;
    if object.get("verb").and_then(|v| v.as_str()) != Some("authority_settle_receipt")
        || !["operation_id", "request_id"].iter().all(|key| {
            object
                .get(*key)
                .and_then(|v| v.as_str())
                .is_some_and(|s| !s.is_empty())
        })
        || !object.get("actor").is_some_and(|v| v.is_object())
        || object
            .keys()
            .any(|key| !["verb", "operation_id", "request_id", "actor"].contains(&key.as_str()))
    {
        return Err(ForgeError::Input("invalid receipt request".into()));
    }
    let operation_id = object["operation_id"]
        .as_str()
        .expect("validated operation id");
    let mut stream = UnixStream::connect(socket)
        .map_err(|e| ForgeError::io("connect to sea-forge-server", e))?;
    let peer = rustix::net::sockopt::socket_peercred(&stream)
        .map_err(|e| ForgeError::io("read server peer identity", e.into()))?;
    if peer.uid.as_raw() != server_uid {
        return Err(ForgeError::Input(
            "server peer UID does not match configured UID".into(),
        ));
    }
    stream
        .set_read_timeout(Some(Duration::from_secs(120)))
        .map_err(|e| ForgeError::io("configure server timeout", e))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(120)))
        .map_err(|e| ForgeError::io("configure server timeout", e))?;
    stream
        .write_all(input.as_bytes())
        .map_err(|_| ambiguous())?;
    stream
        .shutdown(std::net::Shutdown::Write)
        .map_err(|_| ambiguous())?;
    let mut response = String::new();
    BufReader::new(stream)
        .take(LIMIT)
        .read_line(&mut response)
        .map_err(|_| ambiguous())?;
    if !response.ends_with('\n') {
        return Err(ambiguous());
    }
    let response_value: serde_json::Value =
        serde_json::from_str(&response).map_err(|_| ambiguous())?;
    if !valid_projection(&response_value, operation_id) {
        return Err(ambiguous());
    }
    let mut output = serde_json::to_vec(&response_value).map_err(|_| ambiguous())?;
    output.push(b'\n');
    std::io::stdout()
        .lock()
        .write_all(&output)
        .map_err(|_| ambiguous())?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn run(_socket: &Path, _server_uid: u32) -> Result<(), ForgeError> {
    Err(ForgeError::Input(
        "receipt relay requires Linux peer credentials".into(),
    ))
}

#[cfg(target_os = "linux")]
fn ambiguous() -> ForgeError {
    ForgeError::Input("receipt exchange failed; settlement outcome may be committed and must not be retried automatically".into())
}

// Match the server's receipt-only projection, never relay extra payload fields.
#[cfg(target_os = "linux")]
fn valid_projection(response: &serde_json::Value, operation_id: &str) -> bool {
    use serde_json::Value;
    let Some(outer) = response.as_object() else {
        return false;
    };
    if outer.len() != 2 || outer.get("ok") != Some(&Value::Bool(true)) {
        return false;
    }
    let Some(receipt) = outer.get("receipt").and_then(Value::as_object) else {
        return false;
    };
    const KEYS: [&str; 12] = [
        "representation",
        "operation_id",
        "subject_refs",
        "world_ref",
        "authority_decision_ref",
        "issuer",
        "status",
        "final",
        "ledger_id",
        "ledger_entry",
        "payload_hash",
        "envelope_id",
    ];
    if receipt.get("authority_profile").and_then(Value::as_str) == Some("rootless_dev") {
        return false;
    }
    if receipt.len() != KEYS.len() || !KEYS.iter().all(|key| receipt.contains_key(*key)) {
        return false;
    }
    let field = |key: &str| {
        receipt
            .get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty() && s.len() <= 256 && !s.chars().any(char::is_control))
    };
    let hash = |s: &str| {
        s.len() == 64
            && s.bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    };
    let world_ok = field("world_ref")
        .and_then(|s| s.strip_prefix("world:"))
        .and_then(|s| s.rsplit_once("@sha256:"))
        .is_some_and(|(name, digest)| {
            !name.is_empty()
                && name.len() <= 128
                && name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
                && hash(digest)
        });
    let payload_ok = field("payload_hash")
        .and_then(|s| s.strip_prefix("sha256:"))
        .is_some_and(hash);
    let decision = format!("env-authority_decision-{operation_id}");
    let packet_prefix = format!("env-settlement_packet-{operation_id}-");
    field("representation") == Some("verified_projection")
        && field("operation_id") == Some(operation_id)
        && receipt.get("subject_refs") == Some(&serde_json::json!(["cognate", operation_id]))
        && world_ok
        && payload_ok
        && field("authority_decision_ref") == Some(decision.as_str())
        && field("envelope_id").is_some_and(|s| {
            s.starts_with(&packet_prefix)
                && s.len() > packet_prefix.len()
                && s.bytes().all(|c| c.is_ascii_graphic())
        })
        && field("issuer") == Some("sea-forge-authority")
        && matches!(field("status"), Some("settled" | "rejected"))
        && receipt.get("final") == Some(&Value::Bool(true))
        && field("ledger_id") == Some("cognate-authority")
        && field("ledger_entry").is_some()
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::valid_projection;
    use serde_json::json;

    #[test]
    fn accepts_only_final_correlated_allowlisted_receipts() {
        let valid = json!({"ok": true, "receipt": {"representation":"verified_projection", "operation_id":"op", "subject_refs":["cognate","op"], "world_ref":format!("world:demo@sha256:{}", "a".repeat(64)), "authority_decision_ref":"env-authority_decision-op", "issuer":"sea-forge-authority", "status":"settled", "final":true, "ledger_id":"cognate-authority", "ledger_entry":"01ENTRY", "payload_hash":format!("sha256:{}", "b".repeat(64)), "envelope_id":"env-settlement_packet-op-1"}});
        assert!(valid_projection(&valid, "op"));
        let mut rejected = valid.clone();
        rejected["receipt"]["status"] = json!("rejected");
        assert!(valid_projection(&rejected, "op"));
        assert!(!valid_projection(&valid, "other"));
        for (field, value) in [
            ("final", json!(false)),
            ("status", json!("unsettled")),
            ("issuer", json!("other")),
            ("payload_hash", json!("")),
            ("subject_refs", json!(["cognate", "other"])),
        ] {
            let mut bad = valid.clone();
            bad["receipt"][field] = value;
            assert!(!valid_projection(&bad, "op"), "{field}");
        }
        let mut extra = valid.clone();
        extra["receipt"]["evidence"] = json!("secret");
        assert!(!valid_projection(&extra, "op"));
        let mut rootless = valid.clone();
        rootless["receipt"]["authority_profile"] = json!("rootless_dev");
        assert!(!valid_projection(&rootless, "op"));
        let mut missing = valid.clone();
        missing["receipt"]
            .as_object_mut()
            .unwrap()
            .remove("ledger_entry");
        assert!(!valid_projection(&missing, "op"));
        assert!(!valid_projection(&json!({"error":"refused"}), "op"));
    }
}
