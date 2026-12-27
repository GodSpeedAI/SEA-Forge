# Current status

**Status revision:** 633
**Stage:** A policy rule can cover a family of resources by prefix
**Summary:** PolicyRule gains resource_prefix, so an owner can name the few resources allowed and refuse the rest of that family ahead of a broader allow. Workbench uses it to say which model providers may get anything at all.
**Verified:**
- cargo fmt: clean; the tests run on the Jetson and in CI, results on the pull request
**Limits:**
- The remote build worker is out of disk space, so nothing was compiled there.
**Next:** SEA-Forge decides about work between cells; see the acceptance contract.
**Evidence:**
- crates/sea-forge-authority/tests/cep_authority.rs
**Spec:** .agents/reports/2026-12-27-federation-closure/requirements.json
**Ledger:** .agents/OBSERVED_DEBT.md
