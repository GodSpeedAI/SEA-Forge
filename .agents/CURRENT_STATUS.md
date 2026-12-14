# Current status

**Status revision:** 545

**Stage:** #117 receipt attestation, workload-uid guard scope, relay and test hardening (PR #252)

**Summary:** PR #252 (#117 D1' and D2). settle_receipt appends an idempotent settlement_receipt ledger entry whose payload is exactly the receipt projection and the proof is over that entry, so it carries no settlement content; attestation creation reads the settlement through the verified ledger snapshot. prove_settlement_projection and ensure_settlement_receipt_entry recover a missing attestation after a crash without re-executing the settlement or appending an authority decision. With ledger_signing configured, workload processes that run as the server uid are refused with workload_shares_signing_uid: process execution in case dispatch, and ACP delegation as a durable rejected outcome; HTTP providers and governed file writes are not workloads and are unaffected. The relay requires exactly one of proof or proof_unavailable and limits each proof member to the ledger's own fields. The hosted job workload-key-isolation (linux) runs the real-kernel key and socket isolation test with REQUIRE=1 and classifies only access-denial failures as denied. Carried forward: Every arm run now records run id, arm, task, repeat, both commits, oracle exit, workspace head and the sha256 of the stored oracle log (<evidence>/<run_id>/{run.json,oracle.log}); `sea-forge experiment verify-evidence <dir>` re-derives pass/fail from the stored log and matches the ledger. Known-pass and known-fail controls run through the same recording path at the start of every run_arm call. Runner stops: more than 3 consecutive infrastructure failures, invalid control, experiment ceiling using the max observed per-run tokens. T003 qualification: both controls recorded correctly and one billed T003 run recorded a genuine pass (98,723 tokens). Infrastructure failures (agent process exit nonzero, oracle_error, workspace_failed) no longer finish their slot: run-arm retries them as a new attempt, a resume re-runs them, decide and verify-evidence exclude them from pass/fail, unknown usage is charged the per-run cap, and the repeated-failure stop is resumable. A per-run cap hit stays a recorded unresolved stop.

**Verified:**

- Remote cargo test -p sea-forge-settlement --test experiment_task: 24 passed, 0 failed (10 new: infrastructure stop, reset, restart, invalid controls, control validation, max-observed ceiling, verify-evidence rederive/tamper/ledger match)
- Remote clippy -p sea-forge-cli -p sea-forge-settlement --all-targets: 0 errors
- python3 -m unittest scripts/tests/test_arm_run_once.py: 7 passed; scripts/tests/test_improvement_runner.py: 71 passed
- T003 controls (unbilled): known-pass at dcc12854 recorded pass (exit 0, 9 tests); known-fail at 81b3e1ea with the commit tests applied recorded fail (exit 1, missing module @cognate/cognitive-api/conformance)
- One billed T003 run (arm A, repeat 1): recorded pass, oracle exit 0, 98,723 tokens, verify-evidence ok on 3 runs including the ledger match
- Hosted CI lint (-D warnings) flagged clippy::large_enum_variant on ExperimentCommand; fixed with a scoped allow (remote -D clippy cannot reach the CLI crate because sea-forge-sandbox has pre-existing dead-code errors on aarch64); test-file clippy lints (too_many_arguments, slice::from_ref) fixed
- Remote cargo test -p sea-forge-settlement --test experiment_task: 30 passed; remote clippy on cli+settlement: 0 errors; scripts/tests/test_arm_run_once.py: 9 passed
- Red: remote 20261214-013543-6aa1bb (signed receipt proof leaked settlement content); green on the attestation: cep_m0_ordinary_case 10 passed, conformance_cep_authority 37 passed, signing_surface 3 passed (remote 20261214-014050-9cd621)
- Hosted CI on the #252 head earlier passed all checks including workload-key-isolation (linux)

**Limits:**

- The A/A has not been run; it needs the lead's go and stays under the 25.3M ceiling
- The known-fail control fails on a missing module the solution commit introduces, not on a behavioural assertion
- Controls run once per run_arm call on the first task about to run, not per task
- decide() still uses evaluate_comparison, not settle_comparison (lineage needs criterion decisions, #229)
- Candidate arm commit does not exist yet
- Remote clippy for the sandbox crate fails on pre-existing dead-code in socket_policy.rs on the worker; hosted lint is the clippy arbiter for #252

**Next:** Start the A/A with `sea-forge experiment ... run-arm` (controls run first, stops are recorded); run verify-evidence with --contract and --kind on the evidence dir before decide. #252: hosted CI and CodeRabbit re-review after this push; Lane B (#253) calls prove_settlement_projection for recovery.

**Evidence:**

- crates/sea-forge-cli/src/commands/receipt_relay.rs
- crates/sea-forge-server/src/identity.rs
- crates/sea-forge-server/tests/current_uid_probe.rs
- .agents/reports/117-hardening-review.md
