# Current status

**Status revision:** 558

**Stage:** Server start-up: governed worlds load before the socket opens

**Summary:** The first governed request after a start compiled every configured world (seconds), longer than Horizon waits, so it was reported as lost while the server still handled it; concurrent first requests each compiled the worlds again. The server now compiles them once, single-flight, before it publishes the socket. A world that does not load only warns at start; governed requests are still refused with the reason.

**Verified:**

- Remote (aarch64) job 20261218-234831-9c84b3: sea-forge-server unit test for single-flight loading 1 passed, two server conformance suites 39 and 11 passed; aarch64 clippy stops only on pre-existing platform-gated lints in sea-forge-sandbox (hosted x86_64 CI authoritative)
- Remote (aarch64) job 20261215-053518-4e5a10: cargo test -p sea-forge-server --lib request_admission_claim:: sfwp::correlation:: 31 passed; --test conformance_sfwp 30 passed (incl. the pre-#117 upgrade journey); aarch64 clippy stops only on pre-existing platform-gated dead_code in sea-forge-sandbox socket_policy.rs (hosted x86_64 CI authoritative)
- cargo test -p sea-forge-settlement all pass; cargo clippy -p sea-forge-settlement -p sea-forge-cli --all-targets -D warnings clean; cargo fmt --all

**Limits:**

- Postgres-gated tests not run (hosted CI)
- Go live tests verified by hosted CI only
- Joined relay-binary plus real-server qualification not run; the relay refuses a same-uid server by design
- Recovery withholds a receipt when the cell now runs a different authority profile than at admission, or the claim predates the profile field
- The 1b A/A is running unattended (supervise2.sh, probe-gated after two account usage-limit outages)
- request.get_status for a retired legacy id answers unknown; the record survives only in the archive

**Next:** Hosted CI green, merge, release 0.7.1, rebuild the gateway server.

**Evidence:**

- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/tests/conformance_lifecycle.rs
