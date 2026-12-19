# Current status

**Status revision:** 561

**Stage:** Ledger reads parse and check only what was added

**Summary:** One governed decision read, parsed and hashed the whole authority ledger several times, so each decision cost as much as the history before it. A test cell exceeded the 5 seconds the Workbench waits, and governed work failed closed. A read still takes the whole file from disk and compares it with the bytes seen before, so it returns what the file holds now, an edit in place included; the first byte that differs makes every line new again. Only lines not seen before are parsed, and verified snapshots check the hashes, links and MMR of those lines only. The kept MMR and imported files are compared on every call as before.

**Verified:**

- Worker (aarch64): all tests of sea-forge-ledger, -authority, -settlement, -case-runner, -artifact-ip and -server pass with parsed rows kept (revision 560)
- Worker: ledger unit tests pass with checked rows kept, new ones for an early row edited in place after it was checked, a bad row after checked ones, and a changed kept MMR; clippy is clean for the whole workspace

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
