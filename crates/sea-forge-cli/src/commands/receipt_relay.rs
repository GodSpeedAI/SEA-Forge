//! One receipt-only exchange with an independently authenticated server peer.
use sea_forge_core::errors::ForgeError;
use std::path::Path;

#[cfg(target_os = "linux")]
pub fn run(socket: &Path, server_uid: u32) -> Result<(), ForgeError> {
    use std::io::{BufRead, Read, Write};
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
    let stream = UnixStream::connect(socket)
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
    let line = canonical_request(object)?;
    let output = exchange_over(stream, &line, operation_id)?;
    std::io::stdout()
        .lock()
        .write_all(&output)
        .map_err(|_| ambiguous())?;
    Ok(())
}

/// The request line sent to the server, rebuilt from the validated fields only: nothing the caller
/// added (extra top-level keys, extra `actor` fields) reaches the server.
#[cfg(target_os = "linux")]
fn canonical_request(
    object: &serde_json::Map<String, serde_json::Value>,
) -> Result<String, ForgeError> {
    let text = |value: &serde_json::Value, key: &str| {
        value
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .ok_or_else(|| ForgeError::Input("invalid receipt request".into()))
    };
    let actor = &object["actor"];
    let rebuilt = serde_json::json!({
        "verb": "authority_settle_receipt",
        "operation_id": text(&serde_json::Value::Object(object.clone()), "operation_id")?,
        "request_id": text(&serde_json::Value::Object(object.clone()), "request_id")?,
        "actor": {"actor_id": text(actor, "actor_id")?, "role": text(actor, "role")?},
    });
    Ok(format!("{}\n", serde_json::to_string(&rebuilt)?))
}

/// Send the one request over an already peer-verified stream and return the one allowlisted output line.
#[cfg(target_os = "linux")]
fn exchange_over(
    mut stream: std::os::unix::net::UnixStream,
    input: &str,
    operation_id: &str,
) -> Result<Vec<u8>, ForgeError> {
    use std::io::{BufRead, BufReader, Read, Write};
    const LIMIT: u64 = 1024 * 1024;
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
    let relayed = if valid_projection(&response_value, operation_id) {
        response_value
    } else {
        refusal(&response_value).ok_or_else(ambiguous)?
    };
    let mut output = serde_json::to_vec(&relayed).map_err(|_| ambiguous())?;
    output.push(b'\n');
    Ok(output)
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

/// A server refusal carries a stable class and a truthful `no_side_effect`. Only those (and the reason code)
/// cross; the server's own sentence and any other field are dropped. Without a boolean `no_side_effect`
/// the outcome stays ambiguous.
#[cfg(target_os = "linux")]
fn refusal(response: &serde_json::Value) -> Option<serde_json::Value> {
    let object = response.as_object()?;
    let code = |key: &str| {
        object.get(key).and_then(|v| v.as_str()).filter(|s| {
            !s.is_empty()
                && s.len() <= 64
                && s.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        })
    };
    let class = code("error_class")?;
    let reason = code("reason_code").unwrap_or(class);
    let no_side_effect = object.get("no_side_effect")?.as_bool()?;
    if object.contains_key("ok") || object.contains_key("receipt") {
        return None;
    }
    Some(
        serde_json::json!({"ok": false, "error_class": class, "reason_code": reason, "no_side_effect": no_side_effect}),
    )
}

// Match the server's receipt-only projection, never relay extra payload fields.
#[cfg(target_os = "linux")]
fn valid_projection(response: &serde_json::Value, operation_id: &str) -> bool {
    use serde_json::Value;
    let Some(outer) = response.as_object() else {
        return false;
    };
    if outer.get("ok") != Some(&Value::Bool(true)) || !outer.contains_key("receipt") {
        return false;
    }
    // The only other key: the ledger proof over the receipt attestation (#117 D1'), or why there is none.
    // Exactly one of the two, always. The proof carries exactly its four members, each limited to the
    // fields of the ledger's own proof types, so nothing else the server might add crosses the relay.
    match (outer.get("proof"), outer.get("proof_unavailable")) {
        (Some(Value::Object(proof)), None) if outer.len() == 3 => {
            if !valid_proof(proof) {
                return false;
            }
        }
        (None, Some(Value::String(why))) if outer.len() == 3 => {
            if why.is_empty()
                || why.len() > 64
                || !why
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
            {
                return false;
            }
        }
        _ => return false,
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
    // An improvement settlement adds exactly one key, the residue digest.
    let residue = receipt.contains_key("residue_sha256");
    if receipt.len() != KEYS.len() + usize::from(residue)
        || !KEYS.iter().all(|key| receipt.contains_key(*key))
    {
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
            // `env-settlement_packet-<operation_id>-<12 hex set hash | "obligation">`, as the server builds it.
            s.strip_prefix(&packet_prefix).is_some_and(|tail| {
                tail == "obligation"
                    || (tail.len() == 12
                        && tail
                            .bytes()
                            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)))
            })
        })
        && (!residue
            || receipt
                .get("residue_sha256")
                .and_then(Value::as_str)
                .is_some_and(hash))
        && field("issuer") == Some("sea-forge-authority")
        && matches!(field("status"), Some("settled" | "rejected"))
        && receipt.get("final") == Some(&Value::Bool(true))
        && field("ledger_id") == Some("cognate-authority")
        && field("ledger_entry").is_some()
}

/// The proof's four members, each an object restricted to the fields the ledger serializes for it.
#[cfg(target_os = "linux")]
fn valid_proof(proof: &serde_json::Map<String, serde_json::Value>) -> bool {
    const ENTRY: [&str; 18] = [
        "version",
        "ledger_id",
        "entry_ulid",
        "record_ulid",
        "append_ordinal",
        "record_kind",
        "idempotency_key",
        "subject_refs",
        "canonicalization",
        "hash_algorithm",
        "payload_hash",
        "payload",
        "previous_entry_hash",
        "entry_hash",
        "mmr_leaf_index",
        "committed_at",
        "writer_identity_ref",
        "authority_refs",
    ];
    const CHECKPOINT: [&str; 13] = [
        "version",
        "checkpoint_ulid",
        "ledger_id",
        "first_ordinal",
        "last_ordinal",
        "entry_count",
        "mmr_root",
        "previous_checkpoint_hash",
        "checkpoint_hash",
        "signing_algorithm",
        "signing_key_id",
        "signature",
        "created_at",
    ];
    let members: [(&str, &[&str]); 4] = [
        ("entry", &ENTRY),
        ("checkpoint", &CHECKPOINT),
        ("inclusion", &["leaf_index", "proof_hashes"]),
        ("mmr", &["peaks", "leaf_count"]),
    ];
    proof.len() == members.len()
        && members.iter().all(|(name, allowed)| {
            proof
                .get(*name)
                .and_then(serde_json::Value::as_object)
                .is_some_and(|member| member.keys().all(|key| allowed.contains(&key.as_str())))
        })
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::valid_projection;
    use serde_json::json;

    #[test]
    fn accepts_only_final_correlated_allowlisted_receipts() {
        let valid = json!({"ok": true, "receipt": {"representation":"verified_projection", "operation_id":"op", "subject_refs":["cognate","op"], "world_ref":format!("world:demo@sha256:{}", "a".repeat(64)), "authority_decision_ref":"env-authority_decision-op", "issuer":"sea-forge-authority", "status":"settled", "final":true, "ledger_id":"cognate-authority", "ledger_entry":"01ENTRY", "payload_hash":format!("sha256:{}", "b".repeat(64)), "envelope_id":"env-settlement_packet-op-0123456789ab"}, "proof_unavailable": "ledger_signing_not_configured"});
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

    fn valid_receipt() -> serde_json::Value {
        json!({"ok": true, "receipt": {"representation":"verified_projection", "operation_id":"op", "subject_refs":["cognate","op"], "world_ref":format!("world:demo@sha256:{}", "a".repeat(64)), "authority_decision_ref":"env-authority_decision-op", "issuer":"sea-forge-authority", "status":"settled", "final":true, "ledger_id":"cognate-authority", "ledger_entry":"01ENTRY", "payload_hash":format!("sha256:{}", "b".repeat(64)), "envelope_id":"env-settlement_packet-op-0123456789ab"}, "proof_unavailable": "ledger_signing_not_configured"})
    }

    /// Serve one canned line on the far end of a socketpair; return what the relay sent.
    fn serve(
        reply: &str,
    ) -> (
        std::os::unix::net::UnixStream,
        std::thread::JoinHandle<String>,
    ) {
        use std::io::{BufRead, BufReader, Write};
        let (near, far) = std::os::unix::net::UnixStream::pair().unwrap();
        let reply = format!("{reply}\n");
        let handle = std::thread::spawn(move || {
            let mut line = String::new();
            let mut reader = BufReader::new(far.try_clone().unwrap());
            reader.read_line(&mut line).unwrap();
            (&far).write_all(reply.as_bytes()).unwrap();
            line
        });
        (near, handle)
    }

    #[test]
    fn residue_digest_of_an_improvement_receipt_is_relayed() {
        let mut receipt = valid_receipt();
        receipt["receipt"]["residue_sha256"] = json!("c".repeat(64));
        assert!(valid_projection(&receipt, "op"));
        receipt["receipt"]["residue_sha256"] = json!("not-a-digest");
        assert!(!valid_projection(&receipt, "op"));
    }

    #[test]
    fn envelope_of_a_longer_operation_id_is_not_accepted() {
        let mut bad = valid_receipt();
        bad["receipt"]["envelope_id"] = json!("env-settlement_packet-op-extra-0123456789ab");
        assert!(!valid_projection(&bad, "op"));
        bad["receipt"]["envelope_id"] = json!("env-settlement_packet-op-obligation");
        assert!(valid_projection(&bad, "op"));
    }

    #[test]
    fn exactly_one_proof_form_is_required_and_nothing_else_new() {
        let proof = json!({"entry":{"entry_ulid":"x","payload":{}}, "checkpoint":{"signature":"s"}, "inclusion":{"leaf_index":0,"proof_hashes":[]}, "mmr":{"peaks":[],"leaf_count":1}});
        let mut with_proof = valid_receipt();
        with_proof
            .as_object_mut()
            .unwrap()
            .remove("proof_unavailable");
        with_proof["proof"] = proof.clone();
        assert!(valid_projection(&with_proof, "op"));
        assert!(valid_projection(&valid_receipt(), "op"));
        // Neither form is an ambiguous success.
        let mut neither = valid_receipt();
        neither.as_object_mut().unwrap().remove("proof_unavailable");
        assert!(!valid_projection(&neither, "op"));
        // Not both, no extra or missing proof member, no extra nested field, no free text, no unknown key.
        let mut both = with_proof.clone();
        both["proof_unavailable"] = json!("ledger_proof_failed");
        assert!(!valid_projection(&both, "op"));
        let mut extra = with_proof.clone();
        extra["proof"]["secret"] = json!({});
        assert!(!valid_projection(&extra, "op"));
        for member in ["entry", "checkpoint", "inclusion", "mmr"] {
            let mut nested = with_proof.clone();
            nested["proof"][member]["leaked"] = json!("settlement content");
            assert!(!valid_projection(&nested, "op"), "{member}");
        }
        let mut missing = with_proof.clone();
        missing["proof"].as_object_mut().unwrap().remove("mmr");
        assert!(!valid_projection(&missing, "op"));
        let mut text = valid_receipt();
        text["proof_unavailable"] = json!("Some Free Text");
        assert!(!valid_projection(&text, "op"));
        let mut unknown = valid_receipt();
        unknown["other"] = json!(1);
        assert!(!valid_projection(&unknown, "op"));
        let mut bad_proof = valid_receipt();
        bad_proof
            .as_object_mut()
            .unwrap()
            .remove("proof_unavailable");
        bad_proof["proof"] = json!("not an object");
        assert!(!valid_projection(&bad_proof, "op"));
    }

    #[test]
    fn success_path_returns_the_validated_projection_and_sends_only_the_request() {
        let (near, server) = serve(&valid_receipt().to_string());
        let out =
            super::exchange_over(near, "{\"verb\":\"authority_settle_receipt\"}\n", "op").unwrap();
        assert_eq!(
            server.join().unwrap(),
            "{\"verb\":\"authority_settle_receipt\"}\n"
        );
        let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(parsed, valid_receipt());
    }

    #[test]
    fn server_refusal_is_relayed_as_an_allowlisted_refusal_not_as_ambiguous() {
        let reply = json!({"error":"stored payload text must not cross","error_class":"cep_evidence_refused","reason_code":"cep_evidence_refused","no_side_effect":true,"detail":"secret"});
        let (near, server) = serve(&reply.to_string());
        let out = super::exchange_over(near, "{}\n", "op").unwrap();
        server.join().unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(
            parsed,
            json!({"ok":false,"error_class":"cep_evidence_refused","reason_code":"cep_evidence_refused","no_side_effect":true})
        );
    }

    #[test]
    fn refusal_without_a_boolean_no_side_effect_stays_ambiguous() {
        let reply = json!({"error_class":"cep_evidence_refused"});
        let (near, server) = serve(&reply.to_string());
        assert!(super::exchange_over(near, "{}\n", "op").is_err());
        server.join().unwrap();
    }

    #[test]
    fn request_is_reserialized_from_the_validated_fields_only() {
        let raw = r#"{"verb":"authority_settle_receipt","operation_id":"op","request_id":"r","actor":{"actor_id":"a","role":"service","extra":"x"}}"#;
        let v: serde_json::Value = serde_json::from_str(raw).unwrap();
        let line = super::canonical_request(v.as_object().unwrap()).unwrap();
        let back: serde_json::Value = serde_json::from_str(line.trim_end()).unwrap();
        assert_eq!(
            back,
            json!({"verb":"authority_settle_receipt","operation_id":"op","request_id":"r","actor":{"actor_id":"a","role":"service"}})
        );
        assert!(line.ends_with('\n'));
    }
}
