# Current status

**Status revision:** 571

**Stage:** A start follows the open work, not every request ever taken

**Summary:** The cell keeps one admission ledger for each request it ever took, and a start opened, locked and verified every one of them twice. On a test cell with 6,300 requests a start took 10 to 14 s, and it pushed the main ledger out of the cache, so the first list of approvals took up to 2.5 s more. A start now repairs only the ledgers of requests that have no outcome yet; the one-time migration looks at names. A damaged claim of a finished request is refused when it is read, as before, instead of stopping the cell. A derived mmr.json that a power cut left unreadable is rebuilt, also for a finished request; it stopped every later start. Only a folder named by a real request key counts as a claim.

**Verified:**

- Worker: all sea-forge-ledger and sea-forge-server tests pass
- Private copy of the test cell: start 4 to 7 s in place of 10 to 14 s (one outlier each way on a busy machine), first approvals list 12 to 31 ms in place of 0.8 to 2.5 s

**Limits:**

- A start still checks the permissions of every file, and the cell still keeps four files for each request
- Where the system has no change time (Windows), every read compares as before

**Next:** Hosted CI, merge, release 0.8.3

**Evidence:**

- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/src/request_admission_claim.rs
- crates/sea-forge-ledger/src/types.rs
