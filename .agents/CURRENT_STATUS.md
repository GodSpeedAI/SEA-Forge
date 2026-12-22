# Current status

**Status revision:** 586

**Stage:** PR #280: the direct case verbs load the policy under the case lock, and an unsafe case id never reaches it (#268)

**Summary:** An independent review of revision 585 found two defects, both fixed. complete_human_task and propose_item loaded the policy before waiting for the case lock, so a policy replaced meanwhile did not decide. A case.add_item dry run with an unsafe case id could create a lock file outside the case store. Both now go through lock_case, which checks the id and takes the lock.

**Verified:**

- Remote build worker 20261222-074739-999c8e: sea-forge-case-runner 110 passed; sea-forge-server --lib and 4 case/sfwp/fde test targets 398 passed; 0 failed; cargo fmt --check clean
- Remote build worker 20261222-074329-130753: both new tests fail on the previous order

**Limits:**

- The full workspace suite and clippy -D warnings are left to CI
- approve/reject still check preconditions before the case lock (#282)

**Next:** Answer the two open review threads on PR #280, wait for CI and review, then merge.

**Evidence:**

- crates/sea-forge-case-runner/tests/review2_field_guard.rs
- crates/sea-forge-server/tests/conformance_case_authoring.rs
