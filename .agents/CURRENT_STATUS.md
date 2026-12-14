# Current status

**Status revision:** 554

**Stage:** #166: per-run cap hit as a failed run when the contract declares it

**Summary:** prediction.md field per_run_cap_behaviour (stop | failed_run, leading keyword; absent means stop) is parsed into the arm plan and ceilings and enters the declaration conditions when failed_run, so the digest changes. Under failed_run a time/token cap run (or over-cap ok) is a failed repeat charged max(observed or 0, per-run cap) and does not stop the arm; unknown usage and infrastructure handling are unchanged. Owner ruling 2026-12-14.

**Verified:**

- cargo test -p sea-forge-settlement: all pass (experiment_task suite 38 passed incl. 7 new); cargo clippy -p sea-forge-settlement -p sea-forge-cli --all-targets -D warnings clean; cargo fmt --all

**Limits:**

- Postgres-gated tests not run (hosted CI)
- Go live tests verified by hosted CI only
- Joined relay-binary plus real-server qualification not run; the relay refuses a same-uid server by design
- The A/A run has not started and needs the lead's go-ahead
- Recovery withholds a receipt when the cell now runs a different authority profile than at admission, or the claim predates the profile field
- An over-cap ok run whose stored run.json says passed=true is treated as a fail only in decide, not re-derived by verify-evidence (the bridge reports token_ceiling for overruns)
- The A/A under 1b has not started

**Next:** Hosted CI green, then owner merge go; then the 1b A/A on the lead's go-ahead.

**Evidence:**

- crates/sea-forge-settlement/src/experiment_task.rs
- crates/sea-forge-settlement/tests/experiment_task.rs
