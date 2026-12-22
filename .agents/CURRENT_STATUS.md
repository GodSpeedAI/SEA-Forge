# Current status

**Status revision:** 590

**Stage:** PR #280: nested holds of a ledger stream keep its append lock until the last one drops

**Summary:** Holds of one stream on a thread share the lock file, so dropping the first no longer releases the lock under the second. Independent review of c7795d3d..bf7e1896 found all six earlier findings closed. The CLI policy overwrite is filed as #283.

**Verified:**

- Remote build worker (started 2026-12-22T19:07:16Z): sea-forge-ledger lib, sfwp_case_mutations and conformance_approvals, 85 passed, 0 failed; ledger clippy with -D warnings clean

**Limits:**

- Someone who can write the cell root can still redirect authority/ or stream.lock with links; that person already controls the policy and the ledger
- macOS and Windows not run; CI not run for this revision

**Next:** CI and review on the pushed head, then merge (#268, #282).

**Evidence:**

- job started 2026-12-22T19:07:16Z
