# Current status

**Status revision:** 582

**Stage:** human_task_complete accepts optional preconditions / expected_digest (#268)

**Summary:** Request::HumanTaskComplete now accepts optional preconditions (same {records: [{ref, expected_digest}]} shape as approve/reject/case_commit/case_add_item) and optional expected_digest shorthand pinned to case:<case_id>. Evaluated under the per-case lock before recheck_human_completion and complete_human_task_with; returns structured rejected_as_stale with zero side effects when stale.

**Verified:**

- Remote build worker 20261221-125610-8edca6: all 14 sfwp_case_mutations tests pass (incl. human_task_complete_refuses_stale_expected_digest_and_preconditions_without_side_effect) and cargo clippy -p sea-forge-server --tests --no-deps -- -D warnings exits 0

**Limits:**

- Contracts frozen before this change have no repeats field and are refused
- No billed run has been made under the new design

**Next:** Merge #268 PR once CI and review are green, then wire Horizon to send preconditions/expected_digest on human_task_complete alongside Horizon #105/#108/#106.

**Evidence:**

- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/src/sfwp/case_mutations.rs
- crates/sea-forge-server/tests/sfwp_case_mutations.rs
