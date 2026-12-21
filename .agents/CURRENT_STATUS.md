# Current status

**Status revision:** 581

**Stage:** #166 step 2 (#271) review fixes: symlink-safe test restoration and pinned test visibility

**Summary:** Fixed both codex review findings on PR #279: (1) apply_commit_files validates every ancestor component inside the worktree root and unlinks symlinked ancestors before restoring or removing test files so an agent cannot redirect writes/deletes outside the worktree; (2) cmd_run pins tests_visible: true in run-config.json so legacy hidden-test runs cannot be mixed with visible-test runs on resume.

**Verified:**

- Workspaces + test_arm_run_once.py (11 tests) pass, including symlink-ancestor escape regression test
- Full Python suite (95 tests) ran on 78cae41d prior to this small targeted hardening

**Limits:**

- Contracts frozen before this change have no repeats field and are refused
- No billed run has been made under the new design

**Next:** Wait for PR #279 CI green, merge #279, update ~/projects/_wt/aa-run2 to main, and run #272.

**Evidence:**

- scripts/improvement/paired_runner.py
- scripts/tests/test_improvement_runner.py
