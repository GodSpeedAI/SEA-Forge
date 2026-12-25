use sea_forge_core::errors::ForgeError;
use std::{fs, path::Path};

/// Config-free model validator (minimum §11.1).
///
/// A JSON object is the stub contract and has its domain/entities shape checked.
/// Anything else is DomainForge text, and DomainForge must accept it; with `domainforge`
/// every file is, so a gate cannot be passed by the stub. Prints exact
/// success/failure lines and exits 0/1. Creates no state under `.sea-forge` and
/// requires no policy or root.
pub fn execute(path: &Path, domainforge: bool) -> Result<u8, ForgeError> {
    match fs::read(path)
        .map_err(|e| e.to_string())
        .and_then(|bytes| String::from_utf8(bytes).map_err(|e| e.to_string()))
        .and_then(|text| {
            if !domainforge && text.trim_start().starts_with(['{', '[']) {
                validate(serde_json::from_str(&text).map_err(|e| e.to_string())?)
            } else {
                validate_source(text)
            }
        }) {
        Ok(()) => {
            println!("sea-forge: model valid");
            Ok(0)
        }
        Err(reason) => {
            eprintln!("sea-forge: model invalid: {reason}");
            Ok(1)
        }
    }
}

/// Config-free M5 stage acceptance gate (spec-audit-remediation Task 10B):
/// reads `path`, verifies its SHA-256 equals `expected_sha256`, and exits
/// 0/1. Creates no `.sea-forge` state, requires no policy or root — the
/// same minimum-kernel shape as `execute` above.
pub fn execute_stage_check(path: &Path, expected_sha256: &str) -> Result<u8, ForgeError> {
    match fs::read(path) {
        Ok(bytes) => {
            let actual = sea_forge_evidence::sha256_bytes(&bytes);
            let expected = expected_sha256
                .strip_prefix("sha256:")
                .unwrap_or(expected_sha256);
            if actual == expected {
                println!("sea-forge: stage valid");
                Ok(0)
            } else {
                eprintln!("sea-forge: stage invalid: sha256 mismatch");
                Ok(1)
            }
        }
        Err(error) => {
            eprintln!("sea-forge: stage invalid: {error}");
            Ok(1)
        }
    }
}

fn validate_source(content: String) -> Result<(), String> {
    if content.trim().is_empty() {
        return Err("the file is empty".into());
    }
    let uri = "model.sea".to_string();
    let model = sea_forge_domainforge::load_validate(&sea_forge_domainforge::SeaSourceSet {
        entry_uri: uri.clone(),
        files: vec![sea_forge_domainforge::SourceFile {
            uri,
            sha256: sea_forge_evidence::sha256_bytes(content.as_bytes()),
            content,
        }],
    })
    .map_err(|e| e.to_string())?;
    // Comments alone parse, but they describe nothing.
    let graph = &model.graph;
    if graph.all_entities().is_empty()
        && graph.all_resources().is_empty()
        && graph.all_roles().is_empty()
        && graph.all_policies().is_empty()
        && graph.all_metrics().is_empty()
        && graph.all_patterns().is_empty()
    {
        return Err("the model declares nothing".into());
    }
    Ok(())
}

fn validate(value: serde_json::Value) -> Result<(), String> {
    let domain = value
        .get("domain")
        .and_then(|v| v.as_str())
        .filter(|v| !v.is_empty())
        .ok_or("domain must be a non-empty string")?;
    let _ = domain;
    let entities = value
        .get("entities")
        .and_then(|v| v.as_array())
        .filter(|v| !v.is_empty())
        .ok_or("entities must be a non-empty array")?;
    if entities.iter().all(|e| {
        e.get("name")
            .and_then(|v| v.as_str())
            .is_some_and(|v| !v.is_empty())
    }) {
        Ok(())
    } else {
        Err("every entity must have a non-empty name".into())
    }
}
