# Current status

**Status revision:** 580

**Stage:** #166 step 2 (#271): give the agent the finished tests, restore them before grading

**Summary:** paired_runner.one_run now applies the task finished test files (removing any test files deleted by the task commit) before sealing the workspace in both arms alike, names the test files in the prompt (removing the hidden-tests wording and stating they are restored before grading), and still restores them from the task commit right before grading.

**Verified:**

- 95 Python tests pass (test_improvement_rules.py, test_improvement_runner.py, test_arm_run_once.py), including test_finished_tests_are_visible_sealed_deleted_removed_and_restored_before_grading
- Known-pass and known-fail controls in test_arm_run_once.py remain green

**Limits:**

- Contracts frozen before this change have no repeats field and are refused
- No billed run has been made under the new design

**Next:** Merge #271 PR once CI and review are green, update ~/projects/_wt/aa-run2 to main, and run #272 (10-task Haiku trial).

**Evidence:**

- scripts/improvement/paired_runner.py
- scripts/improvement/README.md
- scripts/tests/test_improvement_runner.py
