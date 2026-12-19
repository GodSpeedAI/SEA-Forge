# Current status

**Status revision:** 564

**Stage:** Ledger entries are shared, not copied; every checkpoint row is read again before a new one

**Summary:** On the connected stack a governed decision cost about 0.9 s of processor time, because an append copied every entry of the stream when another reader held the list. An entry is now a shared handle to its row, copied only when changed, and a read compares the file with the bytes seen before through a 64 KiB buffer. The same stack now spends about 0.07 s for each decision. What a read returns and what a verified snapshot proves are unchanged. Review found that an earlier revision of this change parsed only the last checkpoint row, so a stream with a malformed older row could be extended and signed. The full read is back, and such a stream is refused as before.

**Verified:**

- Worker: all 623 tests of the ledger and authority crates pass; clippy is clean for the ledger crate, and was for the whole workspace at revision 562
- Revision 562 passed every hosted check
- Hosted CI at revision 563 failed one new test that read through the shared streams, where another test could push its stream out. It now reads through its own instance and passed six times in a row on the worker
- Connected stack with the revision 562 package: 33 decisions in one page load and five workspace selections, 2.4 s of processor time, answers 40 to 100 ms apart

**Limits:**

- Postgres-gated tests not run (hosted CI)
- Go live tests verified by hosted CI only
- Joined relay-binary plus real-server qualification not run; the relay refuses a same-uid server by design
- Recovery withholds a receipt when the cell now runs a different authority profile than at admission, or the claim predates the profile field
- The 1b A/A is running unattended (supervise2.sh, probe-gated after two account usage-limit outages)
- request.get_status for a retired legacy id answers unknown; the record survives only in the archive

**Next:** Hosted CI green, merge, release 0.8.0, rebuild the gateway server.

**Evidence:**

- crates/sea-forge-ledger/src/parsed.rs
- crates/sea-forge-ledger/src/types.rs
