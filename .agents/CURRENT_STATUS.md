# Current status

**Status revision:** 529

**Stage:** #117 hardening PR #249: receipt relay and uid probe fixes

**Summary:** Independent hardening review (pass 1, fresh Claude opus session; codex hit its usage limit) of the merged #117 identity boundary found 2 high, 7 medium, 10 low. This branch fixes the relay findings: improvement receipts carrying residue_sha256 are accepted, the envelope suffix check is exact, server refusals cross as an allowlisted refusal with truthful no_side_effect, the relay request is rebuilt from validated fields, the success path is tested over a socketpair, and the uid probe no longer adopts a planted file. Follow-up: the first uid-probe fix used one probe path per pid, so concurrent current_uid calls in one process collided and hosted tests (case_templates_live, cell_security_profiles) failed with 'invoking uid must be readable'. The probe name is now unique per call (pid, counter, nanos), still created exclusively.

**Verified:**

- TDD red: remote jobs 20261213-033830-dfa07c (4 of 7 relay unit tests failed), 20261213-040422-0127e9 (uid probe test failed on the old code); hosted run 49114771088 was the red for the concurrent-probe collision
- Green: remote job 20261213-035809-5fe008 (10 passed), 20261213-132137-e54d7e (7 relay unit passed, no clippy findings in receipt_relay.rs), 20261213-185046-5bc067 (12 passed: current_uid_probe incl. 16-thread test, case_templates_live, cell_security_profiles)

**Limits:**

- The full A/A (about 12.5 h, about 17.9M tokens) was not started
- Both pilot oracle runs recorded passed=false in about 40 s: the oracle (testcmd.sh bun install + bun test) outcome needs inspection before the full run
- Cognate Workbench rounds scheduler (#229) is a separate repo and was not wired; decide() uses evaluate_comparison with arm-run lineage, not settle_comparison (which needs criterion_decision lineage)
- Candidate arm commit does not exist yet; the candidate comparison needs the toolprune-applied branch
- With no RealityTrace source configured on a SEA cell, observation verification is skipped (pre-#213 path) and SEA judges the caller-presented chain (cep_authority.rs); the RealityTrace-configured cell is the qualified path.
- Open, not fixed here: H2 uid 997 also runs server-spawned workloads (a receipt signature or a separate workload uid needs an owner decision); M3 Horizon installer does not verify COGNATE_SEA_FORGE_SERVER_UID against id -u of the gateway account; M4 request-id namespace is global (claim is recorded before authorization); M5 audit-granted actors read stored settlement packets by design
- H1 residual: a receipt is first-call only by owner-approved design; Cognate now waits 125 s instead of 5 s so a slow settlement is not cut off, but a crash after send still loses the receipt
- Full workspace gates not run
- Hosted-CI-only gates not run locally; the owner has since ruled on the open findings and another lane implements them

**Next:** Review pass 2 and owner decisions on the open items; no PR opened.

**Evidence:**

- crates/sea-forge-cli/src/commands/receipt_relay.rs
- crates/sea-forge-server/src/identity.rs
- crates/sea-forge-server/tests/current_uid_probe.rs
- .agents/reports/117-hardening-review.md
