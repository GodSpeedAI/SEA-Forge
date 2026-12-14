# Current status

**Status revision:** 548

**Stage:** #117 hardening fixes on #253: post-commit-crash receipt recovery

**Summary:** Status for the admitting actor of a settle_receipt whose server died after the settlement committed and before the outcome was stored now rebuilds the receipt from the ledger: CepAuthorityService::recover_settlement_receipt requires exactly one final settlement for the claim's operation and that the settlement-declaration ALLOW committed just before it names the caller; otherwise it fails closed (withheld). Another actor's request for the same operation is refused. It appends nothing.

**Verified:**

- Remote job (this commit): sea-forge-authority cep_m0_ordinary_case and request_status_audit, sea-forge-server conformance_cep_authority and conformance_sfwp; 79 passed, 0 failed

**Limits:**

- Recovery proof still targets the settlement entry; it moves to the settlement_receipt attestation when #252 lands it
- The settler is identified from the preceding settlement_declaration ALLOW decision, so a concurrent same-operation race by another actor fails closed rather than recovering
- Postgres-gated tests not run (hosted CI)

**Next:** Switch to the #252 attestation function, rebase onto main after #252 merges, retarget #253 to main.

**Evidence:**

- crates/sea-forge-authority/src/cep.rs
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-authority/tests/cep_m0_ordinary_case.rs
- crates/sea-forge-server/tests/conformance_cep_authority.rs
