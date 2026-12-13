# Current status

**Status revision:** 525

**Stage:** Loop 1 as an experiment Task on the converged path (#166): entry point, contract mapping, fail-closed arm ceilings, pilot

**Summary:** Added sea_forge_settlement::experiment_task (legacy cognate-toolprune-1a to cge.experiment-declaration.v1 keeping contract:7572d5e1..., ArmLedger with per-run/arm/experiment fail-closed ceilings and sticky recorded stop, run_arm with ledger resume, decide over the six-rule evaluator), `sea-forge experiment freeze|run-arm|decide`, and scripts/improvement/arm_run_once.py reusing the legacy one_run usage accounting. 2-run pilot executed on a throwaway cell root.

**Verified:**

- Remote cargo test -p sea-forge-settlement --locked: 102 passed, 0 failed (14 new in tests/experiment_task.rs: mapping, round trip, tamper/short/missing refusals, ceilings, restart-sticky stop, unknown usage, decision, freeze immutability)
- Remote clippy (no -D warnings; sea-forge-sandbox has pre-existing dead-code errors under -D on the aarch64 worker): no warnings in the new files
- Local debug build of sea-forge-cli; `experiment freeze` against the real /var/lib/godspeed contract printed contract:7572d5e1c5b98d30b306e56f416da056023842e93978d09d983dbd08fa6fb6e0
- Pilot: 2 runs (arm A and B, task T001 repeat 1, status ok), 50,732 + 39,562 = 90,294 counted tokens under a 300,000 cap

**Limits:**

- The full A/A (about 12.5 h, about 17.9M tokens) was not started
- Both pilot oracle runs recorded passed=false in about 40 s: the oracle (testcmd.sh bun install + bun test) outcome needs inspection before the full run
- Cognate Workbench rounds scheduler (#229) is a separate repo and was not wired; decide() uses evaluate_comparison with arm-run lineage, not settle_comparison (which needs criterion_decision lineage)
- Candidate arm commit does not exist yet; the candidate comparison needs the toolprune-applied branch

**Next:** Inspect the pilot oracle failure, then run the full A/A per the PR description; owner go-ahead needed for the billed batch.

**Evidence:**

- crates/sea-forge-settlement/src/experiment_task.rs
- crates/sea-forge-settlement/tests/experiment_task.rs
- crates/sea-forge-cli/src/commands/experiment.rs
- scripts/improvement/arm_run_once.py

**Spec:** GodSpeedAI/SEA-Forge#166

**Ledger:** .agents/OBSERVED_DEBT.md
