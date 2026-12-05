# Current status

**Status revision:** 456

**Stage:** #166: pilot support for the loop-1 runner

**Summary:** Current state: v0.6.0 is released; #180 (#168), #186 (owner decisions, ADR-018) and #188 (godspeed CLI) are open. This change gives the loop-1 runner a pilot mode and arm ceilings. A pilot subcommand runs the baseline once on N tasks outside the contract (matched by commit SHA) before any freeze and writes pilot.json, which is never an arm result, with ceilings of 180 or 90 times the highest per-run spend, rounded up to 100,000; capped runs count at the cap. --arm-max-tokens stops an arm unresolved (arm_token_ceiling) before a run could cross it. Missing usage is usage_unknown, never 0, and blocks the pilot's ceilings. .claude/settings.json is copied into arm worktrees. claude-agent.sh reports usage: input, output and cache-creation tokens count toward the cap; cache reads are recorded separately because an agentic session re-reads its cache every turn. Its permission mode defaults to auto.

**Verified:**

- python3 -m unittest scripts.tests.test_improvement_runner: 54 OK at d8ca5959; ClaudeWrapper 5 OK after the counting change

**Limits:**

- No pilot has run. The pinned model and agent command for loop 1 are not yet recorded in a run config.

**Next:** Merge, then run the 5-task pilot on cognate with claude-agent.sh.
