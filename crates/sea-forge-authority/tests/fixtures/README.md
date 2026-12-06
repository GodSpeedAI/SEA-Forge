# authority-decision-proof-v1 (golden vector)

`authority-decision-proof-v1.json` is one full `authority_request` answer for an allowed operation: the request
envelope, the committed decision envelope, the envelope's ledger entry, a signed checkpoint, the inclusion proof,
and the verifying key (`trust`). It is signed with the deterministic test key `SigningKey::from_bytes([7; 32])`,
key id `golden-key-v1`. A verifier in another language must accept it unchanged and refuse every tampered copy.
The Rust verifier is `verify_bundle` in `../authority_decision_proof.rs`; regenerate with
`UPDATE_GOLDEN=1 cargo test -p sea-forge-authority --test authority_decision_proof` (timestamps and ULIDs change).

## Canonicalization: `jcs-nfc-v1`

`sea_forge_core::canonical::canonical_json` (`crates/sea-forge-core/src/canonical.rs`), re-exported by
`sea_forge_ledger::canonical_json`. Object keys sorted by UTF-8 bytes (not NFC-normalized), string values
NFC-normalized at every depth, arrays keep order, then compact `serde_json` output. **Not RFC 8785 JCS**: key
order is not UTF-16 and numbers are not ECMAScript-canonical.

## Hash preimages (`crates/sea-forge-ledger/src/types.rs`)

All hashes are `"sha256:" + lowercase hex`. `sha256_domain(domain, bytes)` = SHA-256 over
`domain bytes, 0x00, bytes`.

- `payload_hash(payload)` = `sha256_domain("sea-forge/payload/v1", canonical_json(payload))`. Must equal
  `entry.payload_hash`, with `entry.payload` equal to the response `envelope`.
- `entry_hash(entry)` = `sha256_domain("sea-forge/ledger-entry/v1", canonical_json(entry without "entry_hash"))`.
  The entry JSON includes `previous_entry_hash`, so the chain link is covered. Entries omit `idempotency_key`
  only when absent (`skip_serializing_if`); the fixture entry carries it, and it is part of the preimage.
- Checkpoint (`create_checkpoint`, `checkpoint_canonical_bytes`): `bytes = canonical_json(checkpoint without
  "signature" and "checkpoint_hash")`; `checkpoint_hash = sha256_domain("sea-forge/checkpoint/v1", bytes)`;
  `signature = "ed25519:" + base64(Ed25519 sign(bytes))` (`signing::sign_bytes`), note the signature is over the
  raw canonical bytes, not over the domain-prefixed preimage. `signing_key_id` must equal `trust.key_id`.
- Inclusion (`verify_proof`, `prove_entry`): `current = entry.entry_hash`; for each sibling in `inclusion.proof_hashes`
  with `index = inclusion.leaf_index`: if index is even `current = node(current, sibling)` else
  `node(sibling, current)`, then `index /= 2`. `node(l, r)` = `"sha256:" + hex(SHA-256("sea-forge/mmr-node/v1"
  0x00 l r))` where `l` and `r` are the hash strings as UTF-8 text. The ledger's proof reaches the MMR *peak* that
  holds the entry, not `checkpoint.mmr_root`: the result must equal one of `proof.mmr.peaks`.
- Root binding (`stream_root`, `MmrState`): `proof.mmr` is `{peaks, leaf_count}`;
  `checkpoint.mmr_root = sha256_domain("sea-forge/mmr-root/v1", canonical_json(proof.mmr))`.

## Trust

`trust.public_key` is the lowercase hex of the 32-byte Ed25519 public key, as the gateway publishes it in
`ledger-trust.json` (`{key_id, algorithm, public_key}`).

## Envelope facts bound by the entry

`extensions["godspeed.authority_decision"]` carries `action_request_hash` (`"sha256:" + hex(SHA-256(
canonical_json(request envelope)))`, no domain prefix: `sea_forge_ledger::types::hash_canonical`),
`identity_binding_hash` (null when the policy bundle resolves no binding for the caller), `policy_bundle_hash`,
and `compensating_controls` for degraded decisions.
