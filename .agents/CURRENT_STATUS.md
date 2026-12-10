# Current status

**Status revision:** 506

**Stage:** Convergent governed execution: SEA-Forge pins anchor-seam RealityTrace revision (#215)

**Summary:** SEA-Forge pin bumped to RealityTrace cd39957a22702fa9794c64e57511164153290fa8 (evidence-anchor CLI merged via RealityTrace#29, incl. typed exit-classification fix). Cargo.lock changes only the sxr-core git source line. This aligns the pinned baseline with the anchor seam the Workbench #215 follow-up wires into recordMeasurement (anchor-then-signed-ingest); no SEA code changes (sxr-cli/sxr-observed are not compiled into SEA).

**Verified:**

- cargo update -p sxr-core changed only the sxr-core git source in Cargo.lock (390630df -> cd39957a); crates/sea-forge-realitytrace/Cargo.toml pin updated to match.

**Limits:**

- Pin alignment only; live qualified journey verification lands with the Workbench anchor-wiring follow-up and sxr release binaries.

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
