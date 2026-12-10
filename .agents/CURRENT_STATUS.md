# Current status

**Status revision:** 507

**Stage:** Convergent governed execution: anchor pin handoff corrected, carried limits restored (#215)

**Summary:** SEA-Forge pin bumped to RealityTrace cd39957a (evidence-anchor CLI via RealityTrace#29). The Workbench #215 slice itself merged earlier (Cognate-Workbench#64 e61703e: criterion-selected verifier, contained read-only launch with showing, WP-33-signed measurement ingest, criterion presentation via Cognate 0.19 settle, settled/unsettled surfacing with dual-mode tests); the remaining #215 work is the anchor-wiring follow-up (evidence anchor before signed ingest in recordMeasurement, then live-gated journey assertions) after which #215 closes. Carried-forward limits from rev505 apply unchanged (below).

**Verified:**

- Same pin change as rev506 (Cargo.toml rev 390630df -> cd39957a; lock source line only), remotely verified job 20261210-181942-92e585 exit 0.

**Limits:**

- Carried forward: with no RealityTrace source configured on a SEA cell, observation verification is skipped (pre-#213 path) and SEA judges the caller-presented chain (cep_authority.rs) — the RT-configured cell is the qualified path.
- Carried forward: the observation's `run` reference is carried/readable but not matched against SEA-Forge state (the chain carries no run identity).
- Carried forward: WP-33 key custody and trust-root provisioning (Q53 residuals O5/O6) must be revisited before any production use; revocation is forward-only in sxr, retroactive unqualification is SEA-side reliance revalidation (#223).
- Open #215 work at this writing: sxr anchor seam is merged (RealityTrace#29) and pinned here; Workbench anchor wiring + live journey assertions are the follow-up lane; do not close #215 until they land.

**Next:** Workbench #215 follow-up: evidence anchor before signed ingest in recordMeasurement; live-gated test asserts accepted/qualified; then close #215.

**Evidence:**

- crates/sea-forge-realitytrace/Cargo.toml
- Cargo.lock
- crates/sea-forge-server/src/realitytrace_source.rs
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/tests/convergence_t10_criterion_settlement.rs
- RealityTrace sxr-observed/src/qualification.rs
- RealityTrace sxr-observed/src/derive.rs
- RealityTrace sxr-observed/src/lib.rs
- RealityTrace sxr-cli/src/observed.rs
- RealityTrace sxr-cli/tests/observed.rs
