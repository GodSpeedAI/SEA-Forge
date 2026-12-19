# Current status

**Status revision:** 562

**Stage:** Ledger entries are shared, not copied

**Summary:** On the connected stack one governed decision still cost about 0.9 s of processor time. When a reader held the list of entries, as concurrent decisions do, the next append copied and later freed every entry of the stream: 160 ms for 2,400 entries on the worker. Each read also filled a fresh buffer as large as the stream. An entry is now a shared handle to its row, copied only when changed, and a read compares the file with the bytes seen before through a 64 KiB buffer. What a read returns and what a verified snapshot proves are unchanged.

**Verified:**

- Worker: clippy is clean for the whole workspace, all targets and features
- Revision 561 passed all hosted checks except the live ladder, which had not finished

**Limits:**

- Postgres-gated tests not run (hosted CI)
- Go live tests verified by hosted CI only
- Joined relay-binary plus real-server qualification not run; the relay refuses a same-uid server by design
- Recovery withholds a receipt when the cell now runs a different authority profile than at admission, or the claim predates the profile field
- The 1b A/A is running unattended (supervise2.sh, probe-gated after two account usage-limit outages)
- request.get_status for a retired legacy id answers unknown; the record survives only in the archive

**Next:** Run the tests of the affected crates, measure decision time on the connected stack, merge, release 0.8.0, rebuild the gateway server.

**Evidence:**

- crates/sea-forge-ledger/src/parsed.rs
- crates/sea-forge-ledger/src/types.rs
