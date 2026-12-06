# Current status

**Status revision:** 468

**Stage:** #166: pilot support for the loop-1 runner (review fixes)

**Summary:** Current state: v0.6.0 is released; #188 and #189 are merged; #180 (#168) and #186 (owner decisions, ADR-018) are open. This change gives the loop-1 runner a pilot mode and arm ceilings. A pilot subcommand runs the baseline once on N tasks outside the contract (matched by commit SHA) before any freeze and writes pilot.json, which is never an arm result, with ceilings of 180 or 90 times the highest per-run spend, rounded up to 100,000; capped runs count at the cap. --arm-max-tokens stops an arm unresolved (arm_token_ceiling) before a run could cross it. Review fixes rest on two rules: state a run reads is produced for that run, and unknown usage stays unknown. claude-agent.sh sums modelUsage over all models, sub-agents included (input, output, cache creation count; cache reads are recorded separately), and writes nothing without modelUsage. The usage file is deleted before each launch, every config path (file or directory) is removed before the arm's config is copied, totals are null with an unknown_usage_runs count when any usage is unknown, and a resumed run keeps each started arm's commit and ceiling. .claude/settings.json is copied into arm worktrees. The test command receives the task's test files in IMPROVEMENT_TEST_FILES; build-tasks has --until.

**Verified:**

- python3 -m unittest scripts.tests.test_improvement_runner: 66 OK
- scratch build-tasks on a cognate clone: since 2026-10-01, 29 qualifying (138 rejected); 2026-09-01 to 2026-10-01, 40 qualifying (77 rejected); 69 in total

**Limits:**

- REL-01 open until 1.0.0 ships under ADR-018
- No pilot run yet; the pinned model and agent command are not yet in a run config.

**Next:** Merge; draft the 30-task contract from the 69 tasks; run the 5-task pilot; record ceilings on #166; owner freezes the contract.
