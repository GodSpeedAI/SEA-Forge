use sea_forge_ledger::signing::{load_or_create_signing_key, SigningKey};
use sea_forge_ledger::types::{verify_proof, LedgerStream, MerkleProof, MmrState};
use sea_forge_ledger::{AssuranceLevel, LedgerManager};
use sha2::Digest;
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::{Arc, Barrier};
use tempfile::tempdir;

fn append_mixed_records(
    stream: &LedgerStream,
    count: usize,
) -> Vec<sea_forge_ledger::types::LedgerEntry> {
    let mut entries = Vec::with_capacity(count);
    for i in 0..count {
        let kind = if i % 3 == 0 {
            "case_event"
        } else if i % 3 == 1 {
            "authority_decision"
        } else {
            "trace_event"
        };
        let payload = serde_json::json!({
            "index": i,
            "note": "mixed record",
            "nested": { "value": i % 7 }
        });
        let entry = stream
            .append(
                kind,
                vec![format!("subject_{i}")],
                payload,
                vec![format!("auth_{i}")],
            )
            .unwrap();
        entries.push(entry);
    }
    entries
}

fn prove_and_verify(
    stream: &LedgerStream,
    entry: &sea_forge_ledger::types::LedgerEntry,
) -> (MerkleProof, String) {
    let proof = stream.prove_entry(&entry.entry_ulid).unwrap();
    let mmr = stream.load_mmr().unwrap();

    // Find the peak containing the entry and verify the proof against it.
    let mut start = 0u64;
    let mut peak_root = None;
    let sizes = peak_sizes(mmr.leaf_count);
    for size in &sizes {
        if entry.mmr_leaf_index >= start && entry.mmr_leaf_index < start + size {
            let leaves: Vec<String> = stream
                .read_entries()
                .unwrap()
                .iter()
                .cloned()
                .skip(start as usize)
                .take(*size as usize)
                .map(|e| e.entry_hash)
                .collect();
            let tree = build_tree(&leaves);
            peak_root = tree.last().and_then(|level| level.first()).cloned();
            break;
        }
        start += size;
    }
    let peak_root = peak_root.expect("peak containing entry");
    assert!(verify_proof(&entry.entry_hash, &peak_root, &proof));
    assert!(mmr.peaks.contains(&peak_root));
    (proof, peak_root)
}

fn peak_sizes(leaf_count: u64) -> Vec<u64> {
    let mut sizes = Vec::new();
    let mut remaining = leaf_count;
    let mut size = 1u64 << (63 - remaining.leading_zeros());
    while remaining > 0 {
        if size <= remaining {
            sizes.push(size);
            remaining -= size;
        }
        size >>= 1;
    }
    sizes
}

fn build_tree(leaves: &[String]) -> Vec<Vec<String>> {
    let mut levels = vec![leaves.to_vec()];
    while levels.last().unwrap().len() > 1 {
        let level = levels.last().unwrap();
        let mut next = Vec::with_capacity(level.len() / 2);
        for pair in level.chunks(2) {
            let mut hasher = sha2::Sha256::new();
            hasher.update(b"sea-forge/mmr-node/v1\0");
            hasher.update(pair[0].as_bytes());
            hasher.update(pair[1].as_bytes());
            next.push(format!("sha256:{}", hex::encode(hasher.finalize())));
        }
        levels.push(next);
    }
    levels
}

#[test]
fn commit_typed_once_returns_existing_record_for_same_payload() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "once_same", "writer_01").unwrap();
    let payload = serde_json::json!({"case_id": "case_01", "state": "pending"});

    let first = stream
        .commit_typed_once(
            "pending_transition",
            "transition_01",
            vec!["case_01".into()],
            &payload,
            vec!["decision_01".into()],
        )
        .unwrap();
    let second = stream
        .commit_typed_once(
            "pending_transition",
            "transition_01",
            vec!["case_01".into()],
            &payload,
            vec!["decision_01".into()],
        )
        .unwrap();

    assert_eq!(first, second);
    let entries = stream.read_entries().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].idempotency_key.as_deref(), Some("transition_01"));
}

#[test]
fn commit_typed_once_rejects_conflicting_payload() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "once_conflict", "writer_01").unwrap();
    stream
        .commit_typed_once(
            "pending_transition",
            "transition_01",
            vec!["case_01".into()],
            &serde_json::json!({"state": "pending"}),
            vec![],
        )
        .unwrap();

    let error = stream
        .commit_typed_once(
            "pending_transition",
            "transition_01",
            vec!["case_01".into()],
            &serde_json::json!({"state": "accepted"}),
            vec![],
        )
        .unwrap_err();

    assert!(error.to_string().contains("ledger_integrity_error"));
    assert_eq!(stream.read_entries().unwrap().len(), 1);
}

#[test]
fn concurrent_commit_typed_once_appends_one_entry() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().to_path_buf();
    let barrier = Arc::new(Barrier::new(8));
    let mut callers = Vec::new();
    for _ in 0..8 {
        let root = root.clone();
        let barrier = Arc::clone(&barrier);
        callers.push(std::thread::spawn(move || {
            let stream = LedgerStream::open(&root, "once_concurrent", "writer_01").unwrap();
            barrier.wait();
            stream
                .commit_typed_once(
                    "pending_transition",
                    "transition_01",
                    vec!["case_01".into()],
                    &serde_json::json!({"state": "pending"}),
                    vec!["decision_01".into()],
                )
                .unwrap()
        }));
    }

    let committed: Vec<_> = callers
        .into_iter()
        .map(|caller| caller.join().unwrap())
        .collect();
    assert!(committed.iter().all(|item| item == &committed[0]));
    let stream = LedgerStream::open(&root, "once_concurrent", "writer_01").unwrap();
    assert_eq!(stream.read_entries().unwrap().len(), 1);
    stream.verify().unwrap();
}

#[test]
fn concurrent_processes_commit_typed_once_append_one_entry() {
    const CHILD_ROOT: &str = "SEA_FORGE_LEDGER_ONCE_CHILD_ROOT";
    if let Some(root) = std::env::var_os(CHILD_ROOT) {
        let mut start = [0];
        std::io::stdin().read_exact(&mut start).unwrap();
        LedgerStream::open(std::path::Path::new(&root), "once_process", "writer_01")
            .unwrap()
            .commit_typed_once(
                "pending_transition",
                "transition_01",
                vec!["case_01".into()],
                &serde_json::json!({"state": "pending"}),
                vec!["decision_01".into()],
            )
            .unwrap();
        return;
    }

    let tmp = tempdir().unwrap();
    let executable = std::env::current_exe().unwrap();
    let mut children: Vec<_> = (0..4)
        .map(|_| {
            Command::new(&executable)
                .args([
                    "--exact",
                    "concurrent_processes_commit_typed_once_append_one_entry",
                ])
                .env(CHILD_ROOT, tmp.path())
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();
    for child in &mut children {
        child.stdin.take().unwrap().write_all(&[1]).unwrap();
    }
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }

    let stream = LedgerStream::open(tmp.path(), "once_process", "writer_01").unwrap();
    assert_eq!(stream.read_entries().unwrap().len(), 1);
    stream.verify().unwrap();
}

#[test]
fn m0_append_1000_mixed_records_and_verify_integrity() {
    let tmp = tempdir().unwrap();

    let case_a = LedgerStream::open(tmp.path(), "case_a", "writer_01").unwrap();
    let case_b = LedgerStream::open(tmp.path(), "case_b", "writer_02").unwrap();
    let global = LedgerStream::open(tmp.path(), "global", "writer_03").unwrap();

    let entries_a = append_mixed_records(&case_a, 500);
    let entries_b = append_mixed_records(&case_b, 300);
    let entries_g = append_mixed_records(&global, 200);

    case_a.verify().unwrap();
    case_b.verify().unwrap();
    global.verify().unwrap();

    for (name, entries) in [
        ("case_a", &entries_a),
        ("case_b", &entries_b),
        ("global", &entries_g),
    ] {
        let mut ulids = HashSet::new();
        let mut prev_hash: Option<String> = None;
        for (i, entry) in entries.iter().enumerate() {
            assert_eq!(entry.append_ordinal, i as u64, "{name} ordinal gap at {i}");
            assert_eq!(
                entry.previous_entry_hash.as_ref(),
                prev_hash.as_ref(),
                "{name} predecessor link at {i}"
            );
            assert!(
                ulids.insert(entry.entry_ulid.clone()),
                "{name} duplicate ULID: {}",
                entry.entry_ulid
            );
            assert_eq!(entry.entry_ulid.len(), 26, "{name} ULID length at {i}");
            prev_hash = Some(entry.entry_hash.clone());
        }
    }

    // Inclusion proofs for first, middle, and last entries across streams.
    let first = &entries_a[0];
    let middle = &entries_a[entries_a.len() / 2];
    let last = entries_a.last().unwrap();
    prove_and_verify(&case_a, first);
    prove_and_verify(&case_a, middle);
    prove_and_verify(&case_a, last);
}

#[test]
fn m0_alter_one_byte_fails_verification() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "case_tamper", "writer_01").unwrap();
    stream
        .append(
            "case_event",
            vec!["case_abc".into()],
            serde_json::json!({"state": "active"}),
            vec![],
        )
        .unwrap();
    stream
        .append(
            "case_event",
            vec!["case_abc".into()],
            serde_json::json!({"state": "pending"}),
            vec![],
        )
        .unwrap();

    let path = stream.entries_path();
    let mut content = fs::read_to_string(&path).unwrap();
    content = content.replace("pending", "PENDING");
    fs::write(&path, content).unwrap();

    let result = stream.verify();
    assert!(
        result.is_err(),
        "expected verification failure after one-byte-equivalent alteration"
    );
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("ledger_integrity_error"),
        "expected typed integrity error: {err}"
    );
}

#[test]
fn m0_create_and_verify_signed_checkpoint() {
    let tmp = tempdir().unwrap();
    let key_dir = tmp.path().join("keys");
    let stream = LedgerStream::open(tmp.path(), "case_checkpoint", "writer_01").unwrap();

    append_mixed_records(&stream, 10);

    let signing_key = load_or_create_signing_key(&key_dir, "integrity_01").unwrap();
    let checkpoint = stream
        .create_checkpoint(&signing_key, "integrity_01")
        .unwrap();

    assert_eq!(checkpoint.ledger_id, "case_checkpoint");
    assert_eq!(checkpoint.first_ordinal, 0);
    assert_eq!(checkpoint.last_ordinal, 9);
    assert_eq!(checkpoint.entry_count, 10);
    assert!(checkpoint.mmr_root.starts_with("sha256:"));
    assert_eq!(checkpoint.signing_algorithm, "ed25519");
    assert_eq!(checkpoint.signing_key_id, "integrity_01");
    assert!(checkpoint.signature.starts_with("ed25519:"));
    assert!(checkpoint.checkpoint_hash.starts_with("sha256:"));

    let verifying_key = signing_key.verifying_key();
    stream.verify_checkpoints(&verifying_key).unwrap();
}

#[test]
fn m0_checkpoint_signature_verifies_under_public_key() {
    let tmp = tempdir().unwrap();
    let key_dir = tmp.path().join("keys");
    let stream = LedgerStream::open(tmp.path(), "case_sign", "writer_01").unwrap();

    append_mixed_records(&stream, 5);

    let signing_key = load_or_create_signing_key(&key_dir, "integrity_01").unwrap();
    let checkpoint = stream
        .create_checkpoint(&signing_key, "integrity_01")
        .unwrap();

    let wrong_key = SigningKey::from_bytes(&rand::random());
    let result = stream.verify_checkpoints(&wrong_key.verifying_key());
    assert!(
        result.is_err(),
        "checkpoint must not verify with unrelated key"
    );

    let verifying_key = signing_key.verifying_key();
    stream.verify_checkpoints(&verifying_key).unwrap();

    // Corrupting the checkpoint hash breaks verification.
    let mut corrupted = checkpoint.clone();
    corrupted.checkpoint_hash = corrupted.checkpoint_hash.replace("a", "b");
    let path = stream.checkpoints_path();
    let mut content = String::new();
    content.push_str(&serde_json::to_string(&corrupted).unwrap());
    content.push('\n');
    fs::write(&path, content).unwrap();
    let result = stream.verify_checkpoints(&verifying_key);
    assert!(result.is_err(), "checkpoint with corrupted hash must fail");
}

#[test]
fn m0_truncate_middle_entry_fails_verification() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "case_truncate", "writer_01").unwrap();
    let entries = append_mixed_records(&stream, 10);

    let path = stream.entries_path();
    let lines: Vec<String> = fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    // Remove the middle entry (index 5) from the file.
    let mut truncated = lines.clone();
    truncated.remove(5);
    fs::write(&path, truncated.join("\n")).unwrap();

    let result = stream.verify();
    assert!(result.is_err(), "truncation should break verification");
    let err = result.unwrap_err().to_string();
    assert!(err.contains("ledger_integrity_error"), "typed error: {err}");

    // Restore and verify reordering fails.
    fs::write(&path, lines.join("\n")).unwrap();
    stream.verify().unwrap();

    let mut reordered = lines.clone();
    reordered.swap(4, 6);
    fs::write(&path, reordered.join("\n")).unwrap();
    let result = stream.verify();
    assert!(result.is_err(), "reordering should break verification");

    // Restore and verify duplication fails.
    fs::write(&path, lines.join("\n")).unwrap();
    stream.verify().unwrap();

    let entry5 = &entries[5];
    let mut file = fs::OpenOptions::new().append(true).open(&path).unwrap();
    let mut bytes = serde_json::to_vec(entry5).unwrap();
    bytes.push(b'\n');
    file.write_all(&bytes).unwrap();
    drop(file);
    let result = stream.verify();
    assert!(result.is_err(), "duplication should break verification");
}

#[test]
fn m0_global_stream_checkpoint_chain() {
    let tmp = tempdir().unwrap();
    let key_dir = tmp.path().join("keys");
    let global = LedgerStream::open(tmp.path(), "global", "writer_01").unwrap();

    append_mixed_records(&global, 50);
    let signing_key = load_or_create_signing_key(&key_dir, "integrity_global").unwrap();
    let cp1 = global
        .create_checkpoint(&signing_key, "integrity_global")
        .unwrap();

    append_mixed_records(&global, 50);
    let cp2 = global
        .create_checkpoint(&signing_key, "integrity_global")
        .unwrap();

    assert_eq!(cp2.first_ordinal, cp1.last_ordinal + 1);
    assert_eq!(cp2.previous_checkpoint_hash, Some(cp1.checkpoint_hash));

    global
        .verify_checkpoints(&signing_key.verifying_key())
        .unwrap();
}

#[test]
fn m0_mmr_root_matches_recomputed_root() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "case_root", "writer_01").unwrap();
    let entries = append_mixed_records(&stream, 100);

    let mut mmr = MmrState::empty();
    for entry in &entries {
        mmr = mmr.append(&entry.entry_hash).unwrap();
    }
    let stored = stream.load_mmr().unwrap();
    assert_eq!(stored, mmr);
    assert_eq!(stored.root().unwrap(), mmr.root().unwrap());
}

// ---- Witness receipts ----

#[test]
fn m0_witness_receipt_detects_fork_substitution() {
    let tmp = tempdir().unwrap();
    let key_dir = tmp.path().join("keys");

    // Create a ledger with entries and a global checkpoint.
    let mgr = LedgerManager::new(tmp.path()).unwrap();
    let stream = mgr.open_stream("case_a", "operator_01").unwrap();
    append_mixed_records(&stream, 10);

    let signing_key = load_or_create_signing_key(&key_dir, "integrity_01").unwrap();
    let gcp = mgr
        .create_global_checkpoint(&signing_key, "integrity_01")
        .unwrap();

    // An independent witness signs the global checkpoint.
    let witness_key = load_or_create_signing_key(&key_dir, "witness_alpha").unwrap();
    let _receipt = mgr
        .witness_global_checkpoint(&gcp, "witness_alpha", &witness_key)
        .unwrap();

    // Verify: one independent witness → externally_verified.
    let assurance = mgr
        .verify_witness_receipts(
            &gcp.global_checkpoint_hash,
            &[("witness_alpha".into(), witness_key.verifying_key())],
            "operator_01",
            1,
        )
        .unwrap();
    assert_eq!(assurance, AssuranceLevel::ExternallyVerified);

    // Fork substitution: create a completely new root with different entries.
    let tmp2 = tempdir().unwrap();
    let mgr2 = LedgerManager::new(tmp2.path()).unwrap();
    let stream2 = mgr2.open_stream("case_a", "operator_01").unwrap();
    append_mixed_records(&stream2, 5); // fewer entries → different root

    // The witness receipt from the original does not match the fork's hash.
    let fork_gcp = mgr2
        .create_global_checkpoint(&signing_key, "integrity_01")
        .unwrap();
    let fork_assurance = mgr
        .verify_witness_receipts(
            &fork_gcp.global_checkpoint_hash,
            &[("witness_alpha".into(), witness_key.verifying_key())],
            "operator_01",
            1,
        )
        .unwrap();
    assert_eq!(fork_assurance, AssuranceLevel::LocalTamperEvident);
}

#[test]
fn m0_witness_must_be_independent_from_acting_entity() {
    let tmp = tempdir().unwrap();
    let key_dir = tmp.path().join("keys");
    let mgr = LedgerManager::new(tmp.path()).unwrap();
    let stream = mgr.open_stream("case_b", "operator_01").unwrap();
    append_mixed_records(&stream, 5);

    let signing_key = load_or_create_signing_key(&key_dir, "integrity_01").unwrap();
    let gcp = mgr
        .create_global_checkpoint(&signing_key, "integrity_01")
        .unwrap();

    // The acting entity witnesses its own checkpoint — not independent.
    mgr.witness_global_checkpoint(&gcp, "operator_01", &signing_key)
        .unwrap();

    let assurance = mgr
        .verify_witness_receipts(
            &gcp.global_checkpoint_hash,
            &[("operator_01".into(), signing_key.verifying_key())],
            "operator_01",
            1,
        )
        .unwrap();
    assert_eq!(
        assurance,
        AssuranceLevel::LocalTamperEvident,
        "self-witnessing must not be externally verified"
    );
}

// ---- Global checkpoints ----

#[test]
fn m0_global_checkpoint_covers_all_streams() {
    let tmp = tempdir().unwrap();
    let key_dir = tmp.path().join("keys");
    let mgr = LedgerManager::new(tmp.path()).unwrap();

    let s1 = mgr.open_stream("case_a", "w1").unwrap();
    let s2 = mgr.open_stream("case_b", "w2").unwrap();
    let s3 = mgr.open_stream("global", "w3").unwrap();
    append_mixed_records(&s1, 10);
    append_mixed_records(&s2, 20);
    append_mixed_records(&s3, 5);

    let signing_key = load_or_create_signing_key(&key_dir, "integrity_01").unwrap();
    let gcp = mgr
        .create_global_checkpoint(&signing_key, "integrity_01")
        .unwrap();

    assert!(gcp.stream_roots.len() >= 3);
    assert!(gcp.global_root.starts_with("sha256:"));
    assert!(gcp.global_checkpoint_hash.starts_with("sha256:"));

    mgr.verify_global_checkpoints(&signing_key.verifying_key())
        .unwrap();
}

#[test]
fn m0_global_checkpoint_chain() {
    let tmp = tempdir().unwrap();
    let key_dir = tmp.path().join("keys");
    let mgr = LedgerManager::new(tmp.path()).unwrap();
    let stream = mgr.open_stream("global", "w1").unwrap();

    append_mixed_records(&stream, 10);
    let signing_key = load_or_create_signing_key(&key_dir, "integrity_01").unwrap();
    let gcp1 = mgr
        .create_global_checkpoint(&signing_key, "integrity_01")
        .unwrap();

    append_mixed_records(&stream, 10);
    let gcp2 = mgr
        .create_global_checkpoint(&signing_key, "integrity_01")
        .unwrap();

    assert_eq!(
        gcp2.previous_global_checkpoint_hash,
        Some(gcp1.global_checkpoint_hash.clone())
    );
    mgr.verify_global_checkpoints(&signing_key.verifying_key())
        .unwrap();
}

// ---- Redaction ----

#[test]
fn m0_secret_sentinel_rejected_in_payload() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "case_redact", "w1").unwrap();
    let result = stream.append(
        "secret_attempt",
        vec![],
        serde_json::json!({"api_key": "sk-1234567890abcdef"}), // gitleaks:allow
        vec![],
    );
    assert!(result.is_err(), "secret sentinel must be rejected");
    let err = result.unwrap_err().to_string();
    assert!(err.contains("ledger_integrity_error"));
}

#[test]
fn m0_private_key_block_rejected() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "case_key", "w1").unwrap();
    let result = stream.append(
        "key_attempt",
        vec![],
        serde_json::json!({
            "data": "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANB\n-----END PRIVATE KEY-----"
        }),
        vec![],
    );
    assert!(result.is_err());
}

#[test]
fn m0_approved_ciphertext_commitment_accepted() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "case_cipher", "w1").unwrap();
    let result = stream.append(
        "ciphertext",
        vec![],
        serde_json::json!({
            "redacted_commitment": "sha256:abcdef1234567890",
            "ciphertext": "base64-encoded-encrypted-data"
        }),
        vec![],
    );
    assert!(result.is_ok(), "approved ciphertext commitment should pass");
}

// ---- Key rotation ----

#[test]
fn m0_key_rotation_old_checkpoints_verify_under_old_key() {
    let tmp = tempdir().unwrap();
    let key_dir = tmp.path().join("keys");
    let stream = LedgerStream::open(tmp.path(), "case_rotate", "w1").unwrap();
    append_mixed_records(&stream, 10);

    // Checkpoint under key_01.
    let key_01 = load_or_create_signing_key(&key_dir, "key_01").unwrap();
    let cp1 = stream.create_checkpoint(&key_01, "key_01").unwrap();

    append_mixed_records(&stream, 10);
    // Rotate to key_02.
    let key_02 = load_or_create_signing_key(&key_dir, "key_02").unwrap();
    let cp2 = stream.create_checkpoint(&key_02, "key_02").unwrap();

    assert_eq!(cp1.signing_key_id, "key_01");
    assert_eq!(cp2.signing_key_id, "key_02");

    // Verify with both keys present.
    stream
        .verify_checkpoints_with_keys(&[
            ("key_01".into(), key_01.verifying_key()),
            ("key_02".into(), key_02.verifying_key()),
        ])
        .unwrap();

    // Verify with only the new key → old checkpoint fails.
    let result = stream.verify_checkpoints_with_keys(&[("key_02".into(), key_02.verifying_key())]);
    assert!(
        result.is_err(),
        "old checkpoint must not verify when its key is removed"
    );
}

// ---- Crash recovery ----

#[test]
fn m0_crash_recovery_quarantines_incomplete_tail() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "case_crash", "w1").unwrap();
    append_mixed_records(&stream, 5);

    // Simulate crash: an append writes the entry and its newline in one call, so an interrupted
    // append leaves an unterminated prefix.
    let path = stream.entries_path();
    let mut file = fs::OpenOptions::new().append(true).open(&path).unwrap();
    file.write_all(b"{\"version\":\"0.2\",\"incomplete\":")
        .unwrap();
    drop(file);

    // Before recovery, verify fails.
    assert!(stream.verify().is_err());

    // Quarantine the incomplete tail.
    let quarantined = stream.quarantine_incomplete_tail().unwrap();
    assert_eq!(quarantined, 1, "one incomplete line should be quarantined");

    // After recovery, verify passes.
    stream.verify().unwrap();

    // Quarantine file exists.
    let q_dir = tmp.path().join("ledgers").join("quarantine");
    let q_files: Vec<_> = fs::read_dir(&q_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert!(!q_files.is_empty(), "quarantine file should exist");
}

#[test]
fn m0_crash_recovery_rebuilds_mmr_ahead_of_entries() {
    // F-04 regression: simulate the crash window where `mmr.json` holds more
    // leaves than `entries.jsonl` has records (the pre-fix commit order). The
    // repair must rebuild the derived MMR cache from entries so `verify()` is
    // Ok, rather than failing forever.
    let tmp = tempdir().unwrap();
    let a = LedgerStream::open(tmp.path(), "aaa", "w1").unwrap();
    for i in 0..3 {
        a.append("test", vec![], serde_json::json!({"n": i}), vec![])
            .unwrap();
    }
    let b = LedgerStream::open(tmp.path(), "bbb", "w1").unwrap();
    for i in 0..2 {
        b.append("test", vec![], serde_json::json!({"n": i}), vec![])
            .unwrap();
    }
    // Crash-window state for stream b: mmr from the 3-entry stream, 2 entries.
    fs::copy(
        tmp.path().join("ledgers/aaa/mmr.json"),
        tmp.path().join("ledgers/bbb/mmr.json"),
    )
    .unwrap();

    assert!(b.verify().is_err(), "desynced mmr must be detected");

    let quarantined = b.quarantine_incomplete_tail().unwrap();
    assert_eq!(quarantined, 0, "no torn entries lines to quarantine");

    b.verify().unwrap();
}

#[test]
fn m0_prove_entry_under_desync_is_typed_error_not_panic() {
    // F-05 regression: a desynced mmr/entries state must yield a typed error
    // from `prove_entry`, never a slice-out-of-range panic.
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "audit", "w1").unwrap();
    let e2 = stream
        .append("test", vec![], serde_json::json!({"n": 2}), vec![])
        .unwrap();
    let mmr_path = tmp.path().join("ledgers/audit/mmr.json");
    let mut mmr: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&mmr_path).unwrap()).unwrap();
    mmr["leaf_count"] = serde_json::json!(7);
    mmr["peaks"] = serde_json::json!(["sha256:aa", "sha256:bb", "sha256:cc"]);
    fs::write(&mmr_path, serde_json::to_string(&mmr).unwrap()).unwrap();

    let result = stream.prove_entry(&e2.entry_ulid);
    assert!(result.is_err(), "desynced state must be a typed error");
    assert!(
        result.unwrap_err().to_string().contains("desynced"),
        "error must describe the desync"
    );
}

// ── F-25.q: append refuses to chain onto an unverified predecessor ──

#[test]
fn appending_onto_a_forged_tail_is_refused() {
    let tmp = tempdir().unwrap();
    let stream = LedgerStream::open(tmp.path(), "forged-tail", "writer_01").unwrap();
    stream
        .commit_typed(
            "case_plan",
            vec!["case_q".into()],
            &serde_json::json!({"n": 1}),
            vec![],
        )
        .unwrap();
    stream
        .commit_typed(
            "settlement_event",
            vec!["case_q".into()],
            &serde_json::json!({"n": 2}),
            vec![],
        )
        .unwrap();

    // Tamper with the stored tail's `entry_hash` (variant A).
    let entries_path = tmp
        .path()
        .join("ledgers")
        .join("forged-tail")
        .join("entries.jsonl");
    let text = fs::read_to_string(&entries_path).unwrap();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let last = lines.last_mut().unwrap();
    *last = last.replace(r#""entry_hash":"#, r#""entry_hash_x":"#);
    // Restore the field so the line still parses but carries a wrong hash.
    *last = last
        .replacen(r#""entry_hash_x":"#, r#""entry_hash":"#, 1)
        .replacen("sha256:", "sha256:0", 1);
    fs::write(&entries_path, lines.join("\n") + "\n").unwrap();

    let error = stream
        .commit_typed(
            "note",
            vec!["case_q".into()],
            &serde_json::json!({"n": 3}),
            vec![],
        )
        .expect_err("append must refuse a forged predecessor");
    assert!(
        error
            .to_string()
            .contains("predecessor entry hash mismatch"),
        "{error}"
    );

    // Variant B: rewrite the payload, leaving the stale stored hash.
    let stream2 = LedgerStream::open(tmp.path(), "forged-payload", "writer_01").unwrap();
    stream2
        .commit_typed(
            "case_plan",
            vec!["case_q".into()],
            &serde_json::json!({"n": 1}),
            vec![],
        )
        .unwrap();
    let entries_path2 = tmp
        .path()
        .join("ledgers")
        .join("forged-payload")
        .join("entries.jsonl");
    let text2 = fs::read_to_string(&entries_path2)
        .unwrap()
        .replace(r#""n":1"#, r#""n":999"#);
    fs::write(&entries_path2, text2).unwrap();
    let error2 = stream2
        .commit_typed(
            "note",
            vec!["case_q".into()],
            &serde_json::json!({"n": 4}),
            vec![],
        )
        .expect_err("append must refuse a rewritten payload tail");
    assert!(
        error2
            .to_string()
            .contains("predecessor entry hash mismatch"),
        "{error2}"
    );

    // Control: an honest append on a clean stream still works.
    let clean = LedgerStream::open(tmp.path(), "clean-tail", "writer_01").unwrap();
    clean
        .commit_typed(
            "case_plan",
            vec!["case_q".into()],
            &serde_json::json!({"n": 1}),
            vec![],
        )
        .unwrap();
    clean
        .commit_typed(
            "note",
            vec!["case_q".into()],
            &serde_json::json!({"n": 2}),
            vec![],
        )
        .unwrap();
}
