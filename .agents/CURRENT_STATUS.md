# Current status

**Status revision:** 553

**Stage:** #117 #253: CodeRabbit round on recovery, migration and relay

**Summary:** Crash recovery completes a pending rollback hold, uses only the authority profile recorded in the admission claim (withheld on a mismatch), and the migration attributes every retained correlation record through its own claim, including hex-shaped legacy ids. The relay accepts --operation for request ids that are not settle:<op>:<uuid>. The Go live harness reads the admitting actor's namespace.

**Verified:**

- Remote jobs: sea-forge-authority cep_m0_ordinary_case and request_status_audit, sea-forge-server --lib, conformance_cep_authority, conformance_sfwp, signing_surface, sea-forge-cli receipt_relay with test-seams: 354 passed, 0 failed
- go vet of livetest, adapters/sfwp and server

**Limits:**

- Postgres-gated tests not run (hosted CI)
- Go live tests verified by hosted CI only
- Joined relay-binary plus real-server qualification not run; the relay refuses a same-uid server by design
- The A/A run has not started and needs the lead's go-ahead
- Recovery withholds a receipt when the cell now runs a different authority profile than at admission, or the claim predates the profile field

**Next:** Hosted CI green, resolve CodeRabbit threads, wait for owner merge go.

**Evidence:**

- crates/sea-forge-authority/src/cep.rs
- crates/sea-forge-server/src/request_admission_claim.rs
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-cli/src/commands/receipt_relay.rs
- apps/godspeed-casework-go/internal/livetest/harness.go
