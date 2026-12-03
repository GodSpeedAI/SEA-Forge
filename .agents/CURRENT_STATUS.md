# Current status

**Status revision:** 419

**Stage:** T1a (#136): integrated SEA-Forge, Cognate, and Workbench lanes onto integration/cognitiveos-108

**Summary:** Merged T1a (#136) SEA-Forge, Cognate, and Cognate Workbench branches into integration/cognitiveos-108 worktrees, merged PR #127 into main, and applied docs/agents/ and convergence records to sea-int.

**Verified:**

- Merged `GodSpeedAI/SEA-Forge#127` (`ea048ff0`) into `main` (`034b0d55`) after `pin-project-lite` `0.2.19` and shallow `gitleaks` SHA allowlist fixes.
- Merged `feat/t1a-sea-receipt-relay` (`0d7bbb01`) into `sea-int` `integration/cognitiveos-108` (carrying `#116`, `#117`, `#133`, `#127`, and `receipt-relay`).
- Merged `feat/t1a-cognate-review-closure` (`a2316c5f`) into `cognate-int` `integration/cognitiveos-108` (PRs `#94`/`#96`/`#97`, `H1`–`H8`, `M9`–`M10`, `store-postgres` `40P01` deadlock fix `49/49`, and `buildSettleReceiptRelayRequest`).
- Merged `feat/t1a-workbench-egress-receipt` (`0b9c572`) into `cwb-int` `integration/cognitiveos-108` (PR `#46`, `H1`–`H3`, `M1`–`M9`, `receiptRelay`, `DomainForge 0.23.0` pin).
- Applied `AGENTS.md` `## Agent skills`, `docs/agents/{issue-tracker,triage-labels,domain}.md`, and `.agents/reports/2026-12-02-godspeed-environment-convergence/` onto `sea-int`.

**Limits:**

- `just crate-test sea-forge-cli` exited 101 due to `lifecycle::post_start_internal_error_is_run_correlated_and_traced` host cgroup-warning stderr ordering.
- `cwb-int` still pins `@godspeedai/cognate-*` `0.11.0` until `T1b` (`#137`) bumps the Cognate SDK (`3` `SeaForgeAuthority` `ledgerEntry` tests and `boundary-sfwp` `receiptRelay` verb await `T1b` SDK bump).
- Cross-repo `#108` joined proof against live `sea-forge-server` + `receipt-relay` + `sxr 0.5.0` + `DomainForge 0.23.0` is next to finish `T1a` (`#136`).

**Next:** Build updated `sea-forge`/`sea-forge-server`/`realitytrace` binaries and run the `#108` joined proof + `T1b` (`#137`) Cognate SDK alignment.
