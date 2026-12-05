# Current status

**Status revision:** 463

**Stage:** #166: pilot support for the loop-1 runner

**Summary:** Current state: v0.6.0 is released; #188 (godspeed CLI) and #189 (#117 receipt tests) are merged; #180 (#168) and #186 (owner decisions, ADR-018) are open. This change gives the loop-1 runner a pilot mode and arm ceilings. A pilot subcommand runs the baseline once on N tasks outside the contract (matched by commit SHA) before any freeze and writes pilot.json, which is never an arm result, with ceilings of 180 or 90 times the highest per-run spend, rounded up to 100,000; capped runs count at the cap. --arm-max-tokens stops an arm unresolved (arm_token_ceiling) before a run could cross it. Missing usage is usage_unknown, never 0, and blocks the pilot's ceilings. .claude/settings.json is copied into arm worktrees. claude-agent.sh reports usage: input, output and cache-creation tokens count toward the cap; cache reads are recorded separately; its permission mode defaults to auto. File handles are closed (CodeQL). The test command receives the task's test files in IMPROVEMENT_TEST_FILES, because {package} resolved to the repository root for most cognate commits; build-tasks has --until.

**Verified:**

- python3 -m unittest scripts.tests.test_improvement_runner: 57 OK
- scratch build-tasks on a cognate clone: since 2026-10-01, 29 qualifying (138 rejected); 2026-09-01 to 2026-10-01, 40 qualifying (77 rejected); 69 in total

**Limits:**

- No pilot run yet; the pinned model and agent command are not yet in a run config.

**Next:** Merge; draft the 30-task contract from the 69 tasks; run the 5-task pilot; record ceilings on #166; owner freezes the contract.
