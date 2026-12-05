# Current status

**Status revision:** 462

**Stage:** #166: pilot support for the loop-1 runner

**Summary:** Current state: v0.6.0 is released; #188 (godspeed CLI) is merged; #180 (#168), #186 (owner decisions, ADR-018) and #189 (#117 receipt tests) are open. This change gives the loop-1 runner a pilot mode and arm ceilings. A pilot subcommand runs the baseline once on N tasks outside the contract (matched by commit SHA) before any freeze and writes pilot.json, which is never an arm result, with ceilings of 180 or 90 times the highest per-run spend, rounded up to 100,000; capped runs count at the cap. --arm-max-tokens stops an arm unresolved (arm_token_ceiling) before a run could cross it. Missing usage is usage_unknown, never 0, and blocks the pilot's ceilings. .claude/settings.json is copied into arm worktrees. claude-agent.sh reports usage: input, output and cache-creation tokens count toward the cap; cache reads are recorded separately. Its permission mode defaults to auto. File handles in the runner and its tests are closed (CodeQL). The test command now receives the task's test files in IMPROVEMENT_TEST_FILES, because on cognate most commits also touch non-test files and {package} resolved to the repository root, which ran the whole Postgres-dependent suite; build-tasks gains --until.

**Verified:**

- python3 -m unittest scripts.tests.test_improvement_runner: 57 OK
- a scratch build-tasks run on a clone of cognate since 2026-10-01 with the test-files fix: 29 qualifying, 138 rejected (91 no test changes, 34 tests fail at commit, 11 test-only, 2 pass at parent), 55m44s

**Limits:**

- 29 qualifying tasks since 2026-10-01 is below the 35 the contract (30) plus pilot (5) need; a build of 2026-09 is running. No pilot run yet.

**Next:** Merge; finish the task build; run the 5-task pilot; record ceilings on #166; owner freezes the contract.
