# Current status

**Status revision:** 560

**Stage:** Ledger reads parse only what was added

**Summary:** One governed decision read and parsed the whole authority ledger about eight times, so each decision cost as much as the history before it. A test cell reached 1 to 5 seconds per decision after 770 decisions, longer than the Workbench waits, and governed work failed closed. A read still takes the whole file from disk and compares it with the bytes parsed before, so it returns what the file holds now, an edit in place included; only lines not seen before are parsed. An append reads the last checkpoint row only. Verified snapshots still check every hash on every call.

**Verified:**

- Remote (aarch64) job 20261219-024857-1ff8c5: all tests of sea-forge-ledger, -authority, -settlement, -case-runner and -artifact-ip pass, with new tests for an edit in place, removed and added rows, a torn row and a list already handed out
- Remote (aarch64) jobs 20261218-234831-9c84b3 and 20261219-011716-8c2aca: cep_authority unit tests and the server conformance suites conformance_cep_authority and conformance_lifecycle pass (55 in the second job); hosted CI green on edad9062
- Remote (aarch64) job 20261215-053518-4e5a10: cargo test -p sea-forge-server --lib request_admission_claim:: sfwp::correlation:: 31 passed; --test conformance_sfwp 30 passed (incl. the pre-#117 upgrade journey); aarch64 clippy stops only on pre-existing platform-gated dead_code in sea-forge-sandbox socket_policy.rs (hosted x86_64 CI authoritative)

**Limits:**

- Postgres-gated tests not run (hosted CI)
- Go live tests verified by hosted CI only
- Joined relay-binary plus real-server qualification not run; the relay refuses a same-uid server by design
- Recovery withholds a receipt when the cell now runs a different authority profile than at admission, or the claim predates the profile field
- The 1b A/A is running unattended (supervise2.sh, probe-gated after two account usage-limit outages)
- request.get_status for a retired legacy id answers unknown; the record survives only in the archive

**Next:** Hosted CI green, measure decision time on the connected stack, merge, release 0.8.0, rebuild the gateway server.

**Evidence:**

- crates/sea-forge-ledger/src/parsed.rs
- crates/sea-forge-ledger/src/types.rs
