# Current status

**Status revision:** 585

**Stage:** PR #280: preconditions evaluated once inside the case lock against the one loaded policy (#268)

**Summary:** human_task_complete has no earlier precondition check or admission: inside one CaseLock it loads the policy once, answers stale, then admits and authorizes with that value, then writes. case_add_item uses one loaded policy for the pin and authorization. expected_digest is outside the 16-record cap. Table-driven model tests cover request, case state and a policy file rewritten between load and check.

**Verified:**

- Remote build worker 20261222-065052-c47864: sea-forge-server --lib and 8 case/sfwp/fde test targets, 436 passed, 0 failed
- Remote build worker 20261222-065813-f4a3c9: sea-forge-case-runner tests, 109 passed, 0 failed
- Remote build worker 20261222-070920-3fb874: fde_contracts 35 passed, clippy on the four touched crates exits 0 with no warnings in them, cargo fmt --check clean

**Limits:**

- Committed locally, not pushed; CI and review have not seen it
- The full workspace test suite and clippy -D warnings were not run on the ARM worker
- No mutation run was made against the new model tests

**Next:** Push to PR #280, answer the two open review threads, and wait for CI and review.

**Evidence:**

- crates/sea-forge-server/tests/sfwp_case_mutations.rs
- crates/sea-forge-realitytrace/tests/fde_contracts.rs
