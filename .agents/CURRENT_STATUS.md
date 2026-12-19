# Current status

**Status revision:** 565

**Stage:** Case actions do not read every request admission ledger

**Summary:** Each case action looked through every ledger for opaque constraints, and there is one admission ledger for every request ever made. With 2,756 of them one added step opened about 15,000 files, and the walk pushed the authority ledger out of the parsed streams, so the next request read all of it again. The lookup and the mirror rebuild now leave admission ledgers out: each holds one claim and its reader refuses anything else.

**Verified:**

- Worker: all sea-forge-case-runner tests pass, with a new one that finds a constraint beside an unreadable admission ledger and still refuses a damaged stream that can hold decisions
- Before the change, on a copy of a connected cell: a dry run of one added step took 1.0 to 1.9 s and the step itself 2.0 to 3.6 s

**Limits:**

- Time after the change is not measured yet
- Clippy for the whole workspace runs in hosted CI only

**Next:** Hosted CI, the x86 package in the connected stack, then release 0.8.1

**Evidence:**

- crates/sea-forge-ledger/src/parsed.rs
- crates/sea-forge-ledger/src/types.rs
