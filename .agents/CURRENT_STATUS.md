# Current status

**Status revision:** 557

**Stage:** #117 D4 upgrade path: retire terminal correlation records that predate admission claims

**Summary:** A live pre-#117 gateway (installed 2026-12-07) refused to start on the 7e7a6e4d server: its 23 correlation records are keyed by the raw request id (ids with ':' and 64-hex client ids among them) and carry no admission claim, so the one-shot D4 migration failed closed. The migration now retires a terminal unclaimed record instead: archived byte for byte to migrated/request-correlation/ under its file-safe name, and admission refuses that id for every actor (reason_code legacy_retired, no side effect), checked under both the raw id and the actor-scoped key so a 64-hex name stays refused under either reading. A pending unclaimed record still keeps the server from starting. Owner approved the rule 2026-12-15.

**Verified:**

- Remote (aarch64) job 20261215-053518-4e5a10: cargo test -p sea-forge-server --lib request_admission_claim:: sfwp::correlation:: 31 passed; --test conformance_sfwp 30 passed (incl. the pre-#117 upgrade journey); aarch64 clippy stops only on pre-existing platform-gated dead_code in sea-forge-sandbox socket_policy.rs (hosted x86_64 CI authoritative)
- cargo test -p sea-forge-settlement all pass; cargo clippy -p sea-forge-settlement -p sea-forge-cli --all-targets -D warnings clean; cargo fmt --all
- 1a A/A evidence (12 runs) verifies with the pre-change and the #256 binary

**Limits:**

- Postgres-gated tests not run (hosted CI)
- Go live tests verified by hosted CI only
- Joined relay-binary plus real-server qualification not run; the relay refuses a same-uid server by design
- Recovery withholds a receipt when the cell now runs a different authority profile than at admission, or the claim predates the profile field
- The 1b A/A is running unattended (supervise2.sh, probe-gated after two account usage-limit outages)
- request.get_status for a retired legacy id answers unknown; the record survives only in the archive

**Next:** Hosted CI green, merge, rebuild the gateway server, owner reinstalls with the printed command.

**Evidence:**

- crates/sea-forge-server/src/request_admission_claim.rs
- crates/sea-forge-server/src/sfwp/correlation.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/tests/conformance_sfwp.rs
