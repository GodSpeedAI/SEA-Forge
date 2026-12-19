# Current status

**Status revision:** 566

**Stage:** Plain ledger reads do not read an unchanged file again

**Summary:** An idle connected desk kept SEA-Forge at a third of a core: the desk and the Workbench ask for open approvals every two seconds, and each answer read the whole 25 MB authority ledger to compare it with what was already parsed. Plain reads now skip that comparison while the file's identity, size and change times are the same, for at most 10 s, and an append by this process adds its own line. Checked reads (verify, snapshots, checkpoints) still compare the whole file every time.

**Verified:**

- Worker: all sea-forge-ledger and sea-forge-authority tests pass, with a new one for when plain and checked reads compare the file

**Limits:**

- Where the system has no change time (Windows), every read compares as before
- Time after the change is not measured yet

**Next:** Hosted CI, measure the x86 package in the connected stack, release 0.8.2

**Evidence:**

- crates/sea-forge-ledger/src/parsed.rs
- crates/sea-forge-ledger/src/types.rs
