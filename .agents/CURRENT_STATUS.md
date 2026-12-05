# Current status

**Status revision:** 455

**Stage:** #166: pilot support for the loop-1 runner

**Summary:** paired_runner.py gains a pilot subcommand (baseline arm on the first N tasks not in the contract tasks.md by commit SHA, no contract, evidence in pilot-<UTC date>/pilot.json, ceilings 180x/90x highest per-run spend rounded up to 100k, capped runs counted at the cap), run --arm-max-tokens (stops arm unresolved/arm_token_ceiling before a run that could pass it, recorded in run-config.json), fail-closed usage_unknown instead of a false 0, .claude/settings.json in the default config paths, and scripts/improvement/claude-agent.sh which writes claude -p usage tokens. #166 still needs the pilot to be run for real, the ceilings recorded in the frozen prediction, the freeze, and the A/A and candidate arms.

**Verified:**

- python3 -m unittest scripts/tests/test_improvement_runner.py: 54 tests OK

**Limits:**

- No real model run and no real claude call; wrapper tested only with a fake claude; the pilot has not been run

**Next:** Run the pilot on 5 cognate tasks outside the contract's 30, put the ceilings in the prediction, then freeze
