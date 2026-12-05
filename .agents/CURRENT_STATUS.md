# Current status

**Status revision:** 457

**Stage:** #166: pilot support for the loop-1 runner

**Summary:** Current state: v0.6.0 is released; #188 (godspeed CLI) is merged; #180 (#168), #186 (owner decisions, ADR-018) and #189 (#117 receipt tests) are open. This change gives the loop-1 runner a pilot mode and arm ceilings. A pilot subcommand runs the baseline once on N tasks outside the contract (matched by commit SHA) before any freeze and writes pilot.json, which is never an arm result, with ceilings of 180 or 90 times the highest per-run spend, rounded up to 100,000; capped runs count at the cap. --arm-max-tokens stops an arm unresolved (arm_token_ceiling) before a run could cross it. Missing usage is usage_unknown, never 0, and blocks the pilot's ceilings. .claude/settings.json is copied into arm worktrees. claude-agent.sh reports usage: input, output and cache-creation tokens count toward the cap; cache reads are recorded separately. Its permission mode defaults to auto. File reads and writes in the runner and its tests now close their handles (pathlib), per CodeQL.

**Verified:**

- python3 -m unittest scripts.tests.test_improvement_runner: 55 OK

**Limits:**

- The pilot itself is running separately on a scratch clone of cognate; its results are not recorded here. The pinned model and agent command for loop 1 are not yet in a run config.

**Next:** Merge; record the pilot's ceilings on #166; owner freezes the contract.
