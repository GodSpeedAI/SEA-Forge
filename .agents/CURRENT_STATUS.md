# Current status

**Status revision:** 550

**Stage:** #117 #253 rebased on #252 cca497c4; relay recovery test follows the strict proof shape

**Summary:** Rebased onto #252's review-fixed head. The relay recovery test now builds a proof of the shape #252's strict relay validation accepts and removes proof_unavailable from the fixture. Recovery calls attach_recovered_settlement_proof (prove_settlement_projection); the dead_code allow is gone.

**Verified:**

- Remote jobs 20261214-0847 series: sea-forge-authority cep_m0_ordinary_case, request_status_audit; sea-forge-server --lib, conformance_cep_authority, conformance_sfwp, signing_surface (350 passed) and sea-forge-cli receipt_relay with test-seams (15 passed after the fixture fix)

**Limits:**

- Branch stacked on #252 cca497c4 until #252 merges
- Second hardening pass on the fix commits pending
- Postgres-gated tests not run (hosted CI)

**Next:** Wait for the second hardening pass, rebase onto main after #252 merges.

**Evidence:**

- crates/sea-forge-cli/src/commands/receipt_relay.rs
