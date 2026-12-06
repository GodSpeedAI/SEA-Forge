# Current status

**Status revision:** 476

**Stage:** #166: pilot support for the loop-1 runner (review round 3)

**Summary:** Current state: v0.6.0 is released; #188 and #189 are merged; #180 (#168) and #186 (owner decisions, ADR-018) are open. This change gives the loop-1 runner a pilot mode and arm ceilings. A pilot subcommand runs the baseline once on N tasks outside the contract (matched by commit SHA) before any freeze and writes pilot.json, which is never an arm result, with ceilings of 180 or 90 times the highest per-run spend, rounded up to 100,000; capped runs count at the cap. --arm-max-tokens stops an arm unresolved (arm_token_ceiling) before a run could cross it. Review fixes rest on two rules: state a run reads is produced for that run, and unknown usage stays unknown. claude-agent.sh sums modelUsage over all models, sub-agents included (input, output, cache creation count; cache reads are recorded separately), and writes nothing without modelUsage. The usage file is deleted before each launch, every config path (file or directory) is removed before the arm's config is copied, totals are null with an unknown_usage_runs count when any usage is unknown, and a resumed run keeps each started arm's commit and ceiling. .claude/settings.json is copied into arm worktrees. The test command receives the task's test files in IMPROVEMENT_TEST_FILES; build-tasks has --until. A resumed run also pins --max-tokens and --max-seconds per started arm (arm_run_limits_changed). The agent now runs in its own process group and a timeout ends the whole tree; a config path that is, or sits under, a symlink is refused (config_path_symlink); each run records its overshoot past --max-tokens, and outcome.json and the report carry overshoot_tokens_by_arm, because the CLI cannot enforce the cap mid-run (an arm can pass its ceiling by at most one run's overshoot). The authority crate's improve settle refuses a report with unknown token usage (usage_unknown) instead of counting it as 0. The two intentional empty except blocks in run_agent now say why they are empty (CodeQL). The corrected pilot ran on 2026-12-06 with runner 505b5bc9: T031 to T035 counted 90,890, 140,482, 62,665, 69,382 and 134,364 tokens, none capped; the draft ceilings are A/A 25,300,000 and candidate 12,700,000 (posted on #166). Cognate 0.12.0 is being released (Cognate #101 and the release PR #92 are merged).

**Verified:**

- python3 -m py_compile scripts/improvement/paired_runner.py: ok (comment-only change)
- python3 -m unittest scripts.tests.test_improvement_runner at 34be26f6: 71 tests OK
- remote cargo test -p sea-forge-authority --test improvement_loop at 34be26f6: 18 passed

**Limits:**

- REL-01 open until 1.0.0 ships under ADR-018
- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.
- The contract is not frozen yet; the owner runs the freeze (sudo).
- Worker-environment server-test failures on the remote worker (no Postgres): conformance_m16 (5), file_effect_observation (1), security_acceptance_v1 (1); CI covers them.

**Next:** In order: (1) merge #187; (2) #166: the owner freezes cognate-toolprune-1a, then the A/A arm runs (180 runs, ceiling 25,300,000); (3) #137: pin Horizon and Workbench to Cognate 0.12.0 exactly and drop the Workbench's last vendored tarballs; (4) #117: install the receipt relay in Horizon's runtime, then the joined receipt proof after the owner re-installs the gateway; (5) #141: single Horizon ingress, device UV gate and bootstrap; (6) #142: CaseContext handoff and trace correlation; (7) #176: split into tickets.
