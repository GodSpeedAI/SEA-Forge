# Current status

**Status revision:** 556

**Stage:** #166: per-run cap hit as a failed run when the contract declares it

**Summary:** prediction.md field per_run_cap_behaviour (stop | failed_run, leading keyword; absent means stop) is parsed into the arm plan and ceilings and enters the declaration conditions when failed_run, so the digest changes. Under failed_run a time/token cap run (or over-cap ok) is a failed repeat charged max(observed or 0, per-run cap) and does not stop the arm; unknown usage and infrastructure handling are unchanged. Owner ruling 2026-12-14. One pass rule (run_passed: ok, oracle exit 0, no recorded overshoot past the per-run cap, and usage known and within the cap when the contract is given, so evidence-only verification applies the cap from the recorded overshoot_tokens) now builds the stored passed, verify-evidence derived pass (verify_evidence takes the cap) and decide trusts passed. Under failed_run decide also never counts a cap hit toward min_pass, whatever passed says.

**Verified:**

- cargo test -p sea-forge-settlement all pass; cargo clippy -p sea-forge-settlement -p sea-forge-cli --all-targets -D warnings clean; cargo fmt --all
- 1a A/A evidence (12 runs) verifies with the pre-change and the #256 binary

**Limits:**

- Postgres-gated tests not run (hosted CI)
- Go live tests verified by hosted CI only
- Joined relay-binary plus real-server qualification not run; the relay refuses a same-uid server by design
- Recovery withholds a receipt when the cell now runs a different authority profile than at admission, or the claim predates the profile field
- The A/A under 1b has not started

**Next:** Hosted CI green, merge, owner freezes contract cognate-toolprune-1b, then the 1b A/A.

**Evidence:**

- crates/sea-forge-settlement/src/experiment_task.rs
- crates/sea-forge-settlement/tests/experiment_task.rs
