# Current status

**Status revision:** 534

**Stage:** #111 SEA slice: read-only authority_preview verb

**Summary:** Added the read-only SFWP verb authority_preview: the read phase of CepAuthorityService::decide is extracted and shared with a fail-closed preview that uses a fresh engine, an open_existing ledger and read-only decision holds, so it records nothing and never creates directories. Response is {authority_preview:{outcome,reasons,authority_claim:false,committed:false}}; same identity gate as authority_request; approval_id requests are indeterminate.

**Verified:**
- Remote job 20261213-035430-c665bd: server conformance_authority_preview 7/7, authority cep_preview 6/6 and cep_authority 33/33 pass
- Remote job 20261213-035805-34921a: cargo clippy -p sea-forge-authority -p sea-forge-server --all-targets succeeded with no warnings in touched files

**Limits:**
- clippy with -D warnings is blocked by pre-existing dead-code errors in sea-forge-sandbox/src/socket_policy.rs on the worker
- Live engine issued_decisions is not observable from outside the crate; covered structurally (fresh engine) and by a does-not-alter-next-decide test
- pg0-gated tests not run

**Next:** Cognate client lane 111c adds previewAuthority against this verb; Workbench lane 111w wires affordances.

**Evidence:**
- crates/sea-forge-authority/src/cep.rs (read_phase, preview)
- crates/sea-forge-authority/tests/cep_preview.rs
- crates/sea-forge-server/tests/conformance_authority_preview.rs
- remote-build jobs 20261213-035430-c665bd, 20261213-035805-34921a
