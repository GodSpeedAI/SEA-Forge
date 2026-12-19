# Current status

**Status revision:** 569

**Stage:** One key index in the ledger cache replaces searches of the whole history

**Summary:** Each question about one operation or approval searched the whole ledger, in about fifteen hand-written places, so listing approvals cost the square of the history. The cache of parsed entries now also knows where each idempotency key is, and every such lookup uses it. Plain reads still skip an unchanged file for up to 10 s, and checked reads still compare the whole file. An append now takes the last line from the file itself before it builds on it, and no write copies the history while a caller holds it.

**Verified:**

- Worker: all sea-forge-ledger and sea-forge-authority tests pass, and their lints
- Connected stack with the first two changes: idle SEA-Forge fell from 35 to 4.4 percent of a core and from 50 to 3.9 MB read per second

**Limits:**

- Where the system has no change time (Windows), every read compares as before

**Next:** Hosted CI, merge, release 0.8.2

**Evidence:**

- crates/sea-forge-ledger/src/parsed.rs
- crates/sea-forge-authority/src/cep.rs
