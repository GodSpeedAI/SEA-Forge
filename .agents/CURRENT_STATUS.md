# Current status

**Status revision:** 567

**Stage:** Listing approvals no longer costs the square of the ledger

**Summary:** The desk and the Workbench ask for open approvals every two seconds. Each answer took every decision ever made and searched the whole ledger for each, which kept an idle SEA-Forge at 35% of a core with 2,800 ledgers. It now looks decisions up by key and considers escalations only. Plain ledger reads also skip reading an unchanged file again for up to 10 s; checked reads still compare the whole file every time.

**Verified:**

- Worker: all sea-forge-ledger and sea-forge-authority tests pass
- Packaged build of the first change alone: idle reads fell from 50 to 3.7 MB per second, processor use stayed at 35%

**Limits:**

- Where the system has no change time (Windows), every read compares as before
- Processor use after the second change is not measured yet

**Next:** Hosted CI, measure the x86 package in the connected stack, release 0.8.2

**Evidence:**

- crates/sea-forge-ledger/src/parsed.rs
- crates/sea-forge-authority/src/cep.rs
