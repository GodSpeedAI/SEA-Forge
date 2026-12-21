# Current status

**Status revision:** 579

**Stage:** PR #269 third review fixes: canonical comparison state and isolated read-only sandbox (#166)

**Summary:** Fixed all 6 findings from the independent codex review of PR #269 under two shared mechanisms: (1) comparison-level invariants validated from canonical ledger state (pin arm commits on resume, forbid task interleaving into an unfinished pair, canonicalize arm order before pair coin, parse repeats strictly as a positive integer); (2) read-only host toolchains/config and isolated per-attempt mutable Claude state and transcript directories in claude-agent.sh.

**Verified:**

- 94 Python tests pass locally (85 in test_improvement_rules/runner + 9 in test_arm_run_once), including read-only host mount and per-attempt transcript isolation tests
- Remote build worker 20261221-043953-d358aa: 132 sea-forge-settlement tests pass (incl. 44 experiment_task tests) and sea-forge-cli --tests compiles cleanly
- Remote build worker 20261221-044104-8b06a2: cargo clippy -p sea-forge-settlement -p sea-forge-cli --tests --no-deps -- -D warnings exits 0

**Limits:**

- Contracts frozen before this change have no repeats field and are refused
- No billed run has been made under the new design

**Next:** Wait for PR #269 CI green, merge #269, close #270, and implement #271 (visible tests in runner).

**Evidence:**

- crates/sea-forge-settlement/src/experiment_task.rs
- crates/sea-forge-settlement/tests/experiment_task.rs
- crates/sea-forge-cli/src/commands/experiment.rs
- scripts/improvement/claude-agent.sh
- scripts/tests/test_improvement_runner.py
