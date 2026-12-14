# Current status

**Status revision:** 547

**Stage:** #117 hardening review fixes on #253: owner-scoped audit grant, append-free receipt retrieval

**Summary:** The request_status_audit grant resource is now <owner actor id>:<request id>, so a grant for one actor's request does not reach another actor's request with the same id. Receipt retrieval re-checks settlement authority without recording an ALLOW, so status polling appends no authority_decision. The admission claim records the operation id the request named, as the key for locating a settlement committed before a crash. Crash-recovery of an unstored receipt is not yet implemented (waits on the settlement_receipt attestation function from #252).

**Verified:**

- Remote job (this commit): sea-forge-authority request_status_audit plus sea-forge-server conformance_sfwp and conformance_cep_authority, 68 passed, 0 failed

**Limits:**

- Post-commit-crash recovery of a stored receipt not yet implemented
- Postgres-gated tests not run (hosted CI)

**Next:** Implement crash recovery once the #252 attestation function is named; rebase onto main after #252 merges.

**Evidence:**

- crates/sea-forge-server/src/request_admission_claim.rs
- crates/sea-forge-authority/src/lib.rs
- crates/sea-forge-authority/tests/request_status_audit.rs
- crates/sea-forge-server/tests/conformance_sfwp.rs
