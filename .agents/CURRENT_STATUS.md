# Current status

**Status revision:** 549

**Stage:** #117 #253 on top of #252's settlement_receipt attestation

**Summary:** Recovery now uses #252's attestation path: status attaches the proof via attach_recovered_settlement_proof (attestation entry created idempotently, no authority decision appended), and the post-crash locator returns the receipt projection plus that proof. Tests updated: the recovered proof's entry is the settlement_receipt attestation whose payload equals the receipt.

**Verified:**

- Remote job: sea-forge-authority cep_m0_ordinary_case and request_status_audit; sea-forge-server --lib, conformance_cep_authority, conformance_sfwp, signing_surface; sea-forge-cli receipt_relay (test-seams); 351 passed, 0 failed

**Limits:**

- Branch is stacked on #252's head e5bee405; rebase onto main after #252 merges
- Postgres-gated tests not run (hosted CI)

**Next:** Rebase onto main when #252 merges, retarget #253, watch hosted CI and CodeRabbit.

**Evidence:**

- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/tests/conformance_cep_authority.rs
