# Current Status

**Status revision:** 665
**Recorded At:** 2026-12-31T20:05:00Z
**Stage:** Use minimum DomainForge 0.25.x semver and gate slow cross-platform PR lanes
**Summary:** Switched sea-forge-domainforge from exact =0.25.1 to >=0.25.1,<0.26.0 with is_supported_domainforge_version() and unit tests, gated ci.yml macos lane on non-platform PRs via scope.platform_changed (keeping main and platform PRs full), and scoped portability.yml pull_request trigger to platform/sandbox/packaging paths (keeping push to main full).
**Verified:**
- scripts/check-agent-context.sh (passed)
- just no-async-kernel (passed)
- cargo test -p sea-forge-domainforge (passed)
- cargo clippy -p sea-forge-domainforge --all-targets -- -D warnings (passed)
- cargo fmt --check -p sea-forge-domainforge (passed)
**Limits:**
- Federation closure remains incomplete (never call complete until matrix.py check passes at 123/123 with 0 open material defects)
- 3 open material defects remain in .agents/reports/2026-12-27-federation-closure/defects.json: DEF-RELEASE-PINS, DEF-LIVE-PROOFS, DEF-INDEPENDENT-RECHECKS
- 2 host-network CLOSED_PORT=1 tests in sea-forge-server timed out locally because this host drops port 1; CI verifies them on Linux runners
**Next:** Merge this PR once CI is green, wait for main push CI, publish v0.14.3, then open Cognate-Workbench combined optimization + v0.14.3 lockstep PR.
**Evidence:**
- `crates/sea-forge-domainforge/Cargo.toml`
- `crates/sea-forge-domainforge/src/lib.rs`
- `crates/sea-forge-domainforge/tests/conformance_m0_domainforge.rs`
- `.github/workflows/ci.yml`
- `.github/workflows/portability.yml`
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/318
**Ledger:** `.agents/OBSERVED_DEBT.md`
