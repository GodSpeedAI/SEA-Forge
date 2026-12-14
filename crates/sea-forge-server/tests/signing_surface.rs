//! #117 D2: signing authority is reachable only through governed paths over committed entries. No request
//! verb carries bytes that get signed. The signing key is loaded in exactly one module, and the only
//! callers of the proving functions are the decision and settlement paths, which take a committed entry
//! reference, never caller-supplied bytes.

use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn source_lines_matching(needles: &[&str]) -> Vec<(String, usize, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut hits = Vec::new();
    for file in files {
        let rel = file.strip_prefix(&src).unwrap().display().to_string();
        let text = std::fs::read_to_string(&file).unwrap();
        for (i, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") {
                continue;
            }
            if needles.iter().any(|n| line.contains(n)) {
                hits.push((rel.clone(), i + 1, line.trim().to_string()));
            }
        }
    }
    hits
}

#[test]
fn the_signing_key_is_loaded_only_by_the_authority_module() {
    let hits = source_lines_matching(&[
        "load_or_create_signing_key",
        "checkpoint_and_prove(",
        ".checkpoint(",
    ]);
    for (file, line, text) in &hits {
        assert_eq!(
            file, "cep_authority.rs",
            "signing key used outside cep_authority.rs: {file}:{line}: {text}"
        );
    }
    assert!(!hits.is_empty(), "the scan found no signing site at all");
}

#[test]
fn only_the_decision_and_settlement_paths_sign_and_only_over_committed_entries() {
    let hits = source_lines_matching(&[
        ".prove_decision(",
        ".prove_settlement(",
        ".prove_settlement_projection(",
        ".prove_entry(",
    ]);
    let mut callers: Vec<String> = hits
        .iter()
        .map(|(file, _, text)| {
            assert_eq!(file, "cep_authority.rs", "{text}");
            text.clone()
        })
        .collect();
    callers.sort();
    // Each is invoked with a CepDecision / SettlementReceipt the authority service itself returned.
    assert_eq!(
        callers,
        [
            "service.prove_decision(decision, key, key_id)",
            "service.prove_settlement(receipt, projection, key, key_id)",
            "service.prove_settlement_projection(projection, key, key_id)",
        ],
        "a new signing path appeared; it must be reviewed against #117 D2"
    );
}

#[test]
fn no_request_verb_carries_bytes_that_are_signed() {
    // The verbs that can lead to a signature, and what each signs: a ledger checkpoint over the committed
    // ledger state, proving an entry the service just committed. Every other verb signs nothing.
    let src =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs")).unwrap();
    let start = src.find("pub enum Request {").expect("Request enum");
    let body = &src[start..];
    let end = body.find("\n}\n").expect("end of Request");
    let body = &body[..end];
    // No variant has a field that names signature material or a key.
    for forbidden in [
        "signing_key",
        "key_dir",
        "key_id",
        "sign_bytes",
        "signature",
        "checkpoint",
        "private_key",
    ] {
        assert!(
            !body.contains(forbidden),
            "a Request variant exposes signing material: {forbidden}"
        );
    }
}
