# Current status

**Status revision:** 651
**Stage:** Sync institution-conformance fixture with DomainForge PR #206 (#322 TWIN-1, #328 CONF-2)
**Summary:** Synced crates/sea-forge-server/tests/fixtures/institution-conformance/ and SUMS_DIGEST to DomainForge resealed conformance fixture (PIN da12b9934240467a7b288f2fe26530e4c030b6c985494b180ad2a35368a82b8a, world_ref world:conformance-organization@sha256:8ada913434a8cfdf0c473acb9fdfb6490ef86a0eb7d1aeb0e7a7eb39a1ac9a5f) covering all 12 TWIN-1 kinds and CONF-2 relations.
**Verified:**
- `cargo test -p sea-forge-server --test institution_conformance` (3 passed, 0 failed, 1 ignored)
- `just status-check`
**Limits:**
- Requires DomainForge PR #206 merge for cross-repo pin parity
- Federation closure requirements remain unsettled until fixes merge, release, and pass independent re-checks
**Next:** Merge DomainForge PR #206, this SEA-Forge conformance sync PR, and matching Cognate-Workbench/Horizon PRs for #328/#322.
**Evidence:**
- crates/sea-forge-server/tests/institution_conformance.rs
- crates/sea-forge-server/tests/fixtures/institution-conformance/SHA256SUMS
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/322
**Ledger:** .agents/OBSERVED_DEBT.md
