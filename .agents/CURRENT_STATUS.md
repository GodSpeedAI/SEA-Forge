# Current status

**Status revision:** 593

**Stage:** PR #284: a CLI run no longer replaces the cell's active policy

**Summary:** sea-forge run wrote its --policy bundle over authority/active-policy.json, so later approvals and unattended passes in the cell were decided by it. The CLI and the server now share one rule (sea-forge-authority active_policy): a run fills the file in only while the cell has none, and `sea-forge policy install` replaces it.

**Verified:**

- Remote build worker 20261223-190353-3a0131: sea-forge-cli and sea-forge-authority all targets, 660 passed; the 2 failures were in the new test file and are fixed
- Remote build worker 20261223-192507-27ecc4: sea-forge-authority and sea-forge-cli lib, active_policy_cli and conformance_m3, 77 passed, after the independent review's two findings (relative policy sources, a copy left by a failed install)

**Limits:**

- The server's own tests of the shared rule run in CI, not yet locally
- A cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another

**Next:** CI and review of the pull request, then merge.

**Evidence:**

- crates/sea-forge-cli/tests/active_policy_cli.rs
- crates/sea-forge-authority/src/active_policy.rs
