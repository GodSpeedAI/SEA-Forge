# Current status

**Status revision:** 584

**Stage:** PR #280 review fixes: stale-first answer, enforced policy digest, one case lock over check and write (#268)

**Summary:** human_task_complete answers rejected_as_stale before episode admission; a policy_bundle_digest pin is evaluated against the active bundle's content hash (verbs that name no policy fail it closed); case_add_item holds the cross-process CaseLock from precondition check to commit, and a test now proves the same for human_task_complete.

**Verified:**

- Remote build worker 20261222-022512-cffc7b: sea-forge-server --lib and 7 case/sfwp test targets, 377 passed, 0 failed
- Remote build worker 20261222-021819-3a56cc: the four new behaviour tests pass as written and fail with their behaviour mutated out
- Remote build worker 20261222-023147-890398: cargo clippy -p sea-forge-server --all-targets --all-features exits 0 with no sea-forge-server warnings

**Limits:**

- The worker is ARM: clippy -D warnings stops on dead code in sea-forge-sandbox there, so the denied-warnings gate is left to CI

**Next:** Wait for PR #280 CI and review, then merge.

**Evidence:**

- crates/sea-forge-server/tests/sfwp_case_mutations.rs
