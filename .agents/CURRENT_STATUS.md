# Current status

**Status revision:** 544

**Stage:** #117 D1' receipt attestation (proof discloses no settlement content)

**Summary:** Hardening review 117b H1: a proof over the settlement entry carried its payload (evidence, criteria). settle_receipt now appends an idempotent settlement_receipt ledger entry whose payload is exactly the receipt projection (key settlement-receipt:<settlement entry>), and the proof is over that entry. prove_settlement(receipt, projection, ..) and prove_settlement_projection(projection, ..) create a missing attestation after a crash; ensure_settlement_receipt_entry(projection) does so without a key; none re-executes the settlement or appends an authority decision. The hosted workload-key-isolation job failed at setup (the unmapped workload cannot traverse the checkout to the helper binary), not on the isolation claim; the job now grants other-x on the checkout path like the socket-gate job. Adds the hosted job workload-key-isolation (linux) to kernel-security.yml: installs uidmap, ensures subuid/subgid ranges for the runner, and runs the ignored workload_key_isolation test with SEA_FORGE_REQUIRE_WORKLOAD_ISOLATION=1 so a skip fails. Settlement receipts now carry the same ledger proof a decision does: CepAuthorityService::prove_settlement proves the settlement's committed entry and refuses to vouch for a receipt whose ledger id, entry ulid, payload hash or envelope id do not match it; settle_receipt attaches `proof` or `proof_unavailable`, and the receipt relay accepts exactly those keys. When ledger_signing is configured the server refuses (workload_shares_signing_uid) any workload class that runs as the server uid (local, jail, unknown), at the case-dispatch and ACP delegation launch points; isolated and openshell stay allowed and no-signing dev is unchanged. A source-scan test pins the signing surface. The real-kernel key/socket isolation test is ignored and needs /etc/subuid and newuidmap.

**Verified:**

- TDD red: remote jobs 20261213-033830-dfa07c (4 of 7 relay unit tests failed), 20261213-040422-0127e9 (uid probe test failed on the old code); hosted run 49114771088 was the red for the concurrent-probe collision
- Green: remote job 20261213-035809-5fe008 (10 passed), 20261213-132137-e54d7e (7 relay unit passed, no clippy findings in receipt_relay.rs), 20261213-185046-5bc067 (12 passed: current_uid_probe incl. 16-thread test, case_templates_live, cell_security_profiles)
- Remote 20261213-194202-310f02 (19 passed: receipt proof and tamper tests, decision proof) and 20261213-194401-ba1f59 (56 passed, 6 suites: workload_uid_guard, signing_surface, conformance_cep_authority, cell_security_profiles, receipt_relay)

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
- Real-kernel isolated-workload key/socket test (workload_key_isolation.rs) is #[ignore]d and needs /etc/subuid + newuidmap; NOT_RUN until executed with --ignored

**Next:** Get the hosted job green; if it shows the isolated class can read the key or reach the socket, stop and report.

**Evidence:**

- crates/sea-forge-cli/src/commands/receipt_relay.rs
- crates/sea-forge-server/src/identity.rs
- crates/sea-forge-server/tests/current_uid_probe.rs
- .agents/reports/117-hardening-review.md
