# Current status

**Status revision:** 546

**Stage:** #117 actor-scoped request identity, audit allowlist and receipt recovery (D3, D4, D6)

**Summary:** Request admission and correlation are keyed by sha256(actor_id || 0x00 || request_id), so two actors may reuse a request id independently; startup re-keys older ledgers and records from the recorded actor (legacy ledgers archived under migrated/request-admission) and refuses to start on an unattributable one. A non-owner audit grant now receives only the disclosure allowlist (request_id, verb, actor_id, payload_hash, disposition, final, committed_at, ledger_id, ledger_entry, integrity), never outcome bodies; audit lookups name owner_actor_id. The admitting actor's status of a committed settle_receipt returns the stored receipt with a fresh settlement proof and executes nothing (a second settle is still a replay); `sea-forge receipt-relay --recover <request-id>` carries it and never sends authority_settle_receipt.

**Verified:**

- Remote job 20261214-002952-833e95 (succeeded): sea-forge-cli receipt_relay (test-seams), sea-forge-server --lib, conformance_sfwp, conformance_cep_authority, timestamp_golden, signing_surface; 339 passed, 0 failed

**Limits:**

- Postgres-gated tests not run (worker has no pg0); hosted CI covers them
- Joined relay-binary plus real-server qualification not run: the relay refuses a same-uid server by design, so recovery is covered by a server-level test (commit, lost reply, status returns the identical receipt and a verifying proof, one settlement entry, second settle is a replay) plus relay-level socketpair tests
- The relay delivery-loss fault hook SEA_FORGE_RELAY_TEST_FAULT exists only with the sea-forge-cli test-seams feature
- Correlation records with no admission claim stop startup (fail closed) rather than being migrated

**Next:** Hosted CI and CodeRabbit threads; not merged.

**Evidence:**

- crates/sea-forge-server/src/request_admission_claim.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-cli/src/commands/receipt_relay.rs
- crates/sea-forge-server/tests/conformance_cep_authority.rs
- crates/sea-forge-server/tests/conformance_sfwp.rs
