# Current status

**Status revision:** 475

**Stage:** #166: pilot support for the loop-1 runner (second review round)

**Summary:** Current state: v0.6.0 is released; #188 and #189 are merged; #180 (#168) and #186 (owner decisions, ADR-018) are open. This change gives the loop-1 runner a pilot mode and arm ceilings. A pilot subcommand runs the baseline once on N tasks outside the contract (matched by commit SHA) before any freeze and writes pilot.json, which is never an arm result, with ceilings of 180 or 90 times the highest per-run spend, rounded up to 100,000; capped runs count at the cap. --arm-max-tokens stops an arm unresolved (arm_token_ceiling) before a run could cross it. Review fixes rest on two rules: state a run reads is produced for that run, and unknown usage stays unknown. claude-agent.sh sums modelUsage over all models, sub-agents included (input, output, cache creation count; cache reads are recorded separately), and writes nothing without modelUsage. The usage file is deleted before each launch, every config path (file or directory) is removed before the arm's config is copied, totals are null with an unknown_usage_runs count when any usage is unknown, and a resumed run keeps each started arm's commit and ceiling. .claude/settings.json is copied into arm worktrees. The test command receives the task's test files in IMPROVEMENT_TEST_FILES; build-tasks has --until. A resumed run also pins --max-tokens and --max-seconds per started arm (arm_run_limits_changed). The agent now runs in its own process group and a timeout ends the whole tree; a config path that is, or sits under, a symlink is refused (config_path_symlink); each run records its overshoot past --max-tokens, and outcome.json and the report carry overshoot_tokens_by_arm, because the CLI cannot enforce the cap mid-run (an arm can pass its ceiling by at most one run's overshoot). The authority crate's improve settle refuses a report with unknown token usage (usage_unknown) instead of counting it as 0.

**Verified:**

- python3 -m unittest scripts.tests.test_improvement_runner: 71 OK
- remote cargo test -p sea-forge-authority --test improvement_loop: 18 passed, 0 failed

**Limits:**

- REL-01 open until 1.0.0 ships under ADR-018
- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.
- No pilot run yet; the pinned model and agent command are not yet in a run config.
- Worker-environment server-test failures on the remote worker (no Postgres): conformance_m16 (5), file_effect_observation (1), security_acceptance_v1 (1); CI covers them.

**Next:** In order: (1) merge #187; (2) #166: draft the 30-task contract and run the 5-task pilot, record ceilings, then the owner freezes the contract; (3) #137: the owner publishes @godspeedai/cognate-identity, then align Horizon and Workbench and add the exact-version gate; (4) #141: single Horizon ingress, device UV gate and bootstrap; (5) #142: CaseContext handoff and trace correlation; (6) #117: owner decision on a host-managed SEA service principal, then the joined receipt proof; (7) #176: split into tickets.
