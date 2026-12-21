# Current status

**Status revision:** 583

**Stage:** PR #280 review fixes: cross-process CaseLock + FDE schema (#268)

**Summary:** Fixed both codex review findings on PR #280: (1) human_task_complete now holds the cross-process CaseLock continuously across precondition evaluation, episode-gate recheck, and complete_human_task_with on the same blocking thread; (2) added optional expected_digest and bounded preconditions (maxItems: 16) to HumanTaskCompleteRequest in contracts/fde/execution-episode-ref.v1.json and updated contracts/fde/DIGESTS.

**Verified:**

- Remote build worker 20261221-130656-ae8f0b: all 14 sfwp_case_mutations tests pass with cross-process CaseLock
- Remote build worker 20261221-131438-489eb3: all 34 fde_contracts tests pass and cargo clippy -p sea-forge-server --tests --no-deps -- -D warnings exits 0

**Limits:**

- Contracts frozen before this change have no repeats field and are refused
- No billed run has been made under the new design

**Next:** Wait for PR #280 CI green, merge #280, then update Horizon to send preconditions on human_task_complete.

**Evidence:**

- crates/sea-forge-server/src/sfwp/case_mutations.rs
- contracts/fde/execution-episode-ref.v1.json
- contracts/fde/DIGESTS
