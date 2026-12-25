//! M8 artifact-IP CLI commands routed exclusively through `sea-forge-server`
//! SFWP verbs (`artifact_register`, `artifact_transition`, `artifact_verify`,
//! `artifact_attest`). No direct-ledger CLI fallback path exists (IP-2).

use sea_forge_artifact_ip::{TransitionKind, TransitionProposal};
use sea_forge_core::{errors::ForgeError, ids::random_id};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn request_id() -> Result<String, ForgeError> {
    let a = random_id("req")?;
    let b = random_id("x")?;
    let c = random_id("x")?;
    Ok(format!(
        "{a}{}{}",
        b.trim_start_matches("x_"),
        c.trim_start_matches("x_"),
    ))
}

fn check_server_error(response: &Value) -> Result<(), ForgeError> {
    if let Some(error) = response.get("error").and_then(Value::as_str) {
        let class = response
            .get("error_class")
            .and_then(Value::as_str)
            .unwrap_or("server_error");
        return Err(ForgeError::Input(format!("{class}: {error}")));
    }
    Ok(())
}

fn transition_kind_str(kind: &TransitionKind) -> &'static str {
    match kind {
        TransitionKind::Synthesize => "synthesize",
        TransitionKind::Productize => "productize",
        TransitionKind::Capitalize => "capitalize",
        TransitionKind::Demote => "demote",
    }
}

pub fn register_command(root: &Path, actor: &str, input_path: &Path) -> Result<u8, ForgeError> {
    let registration: Value = serde_json::from_slice(
        &fs::read(input_path).map_err(|error| ForgeError::io("read registration input", error))?,
    )?;
    let response = super::agent::request(
        root,
        json!({
            "verb": "artifact_register",
            "entity": actor,
            "request_id": request_id()?,
            "registration": registration,
        }),
    )?;
    check_server_error(&response)?;
    let record = response.get("registration").unwrap_or(&response);
    println!("{}", serde_json::to_string_pretty(record)?);
    Ok(0)
}

pub fn transition_command(
    root: &Path,
    actor: &str,
    kind: TransitionKind,
    input_path: &Path,
) -> Result<u8, ForgeError> {
    let proposal: TransitionProposal = serde_json::from_slice(
        &fs::read(input_path).map_err(|error| ForgeError::io("read transition input", error))?,
    )?;
    let response = super::agent::request(
        root,
        json!({
            "verb": "artifact_transition",
            "entity": actor,
            "request_id": request_id()?,
            "kind": transition_kind_str(&kind),
            "proposal": serde_json::to_value(&proposal)?,
        }),
    )?;
    check_server_error(&response)?;
    if response.get("pending").and_then(Value::as_bool) == Some(true) {
        let case_id = response
            .get("case_id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let case_state = response
            .get("case_state")
            .and_then(Value::as_str)
            .unwrap_or("awaiting_approval");
        let exit_code = response
            .get("exit_code")
            .and_then(Value::as_u64)
            .and_then(|code| u8::try_from(code).ok())
            .unwrap_or(5);
        println!("case_id={case_id}");
        println!("case_state={case_state}");
        return Ok(exit_code);
    }
    let token = response.get("token").unwrap_or(&response);
    println!("{}", serde_json::to_string_pretty(token)?);
    Ok(0)
}

pub fn verify_command(root: &Path, artifact_id: Option<&str>) -> Result<u8, ForgeError> {
    let mut payload = json!({
        "verb": "artifact_verify",
    });
    if let Some(id) = artifact_id {
        payload["artifact_id"] = json!(id);
    }
    let response = super::agent::request(root, payload)?;
    check_server_error(&response)?;
    println!("{}", serde_json::to_string_pretty(&response)?);
    Ok(0)
}

pub struct AttestOptions<'a> {
    pub root: &'a Path,
    pub actor: &'a str,
    pub artifact_id: &'a str,
    pub ledger: &'a str,
    pub degraded_mode: &'a str,
    pub requester_role: &'a str,
    pub approver_role: &'a str,
    pub degraded_controls: Vec<String>,
}

pub fn attest_command(options: AttestOptions<'_>) -> Result<u8, ForgeError> {
    let response = super::agent::request(
        options.root,
        json!({
            "verb": "artifact_attest",
            "entity": options.actor,
            "request_id": request_id()?,
            "artifact_id": options.artifact_id,
            "ledger": options.ledger,
            "degraded_mode": options.degraded_mode,
            "requester_role": options.requester_role,
            "approver_role": options.approver_role,
            "degraded_controls": options.degraded_controls,
        }),
    )?;
    check_server_error(&response)?;
    let attestation = response.get("attestation").unwrap_or(&response);
    println!("{}", serde_json::to_string_pretty(attestation)?);
    Ok(0)
}
