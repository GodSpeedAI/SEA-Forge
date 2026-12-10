# Current status

**Status revision:** 504

**Stage:** Convergent governed execution: SEA-Forge pins WP-33 RealityTrace revision (#215)

**Summary:** SEA-Forge pin bumped to RealityTrace 390630dfedea671e6a1343eb1a76e2e95c5fb9e4 (WP-33 authenticated-references verifier merged via RealityTrace#27, incl. weak-key strict-verification fix). Cargo.toml rev updated; Cargo.lock changes only the sxr-core git source line. This PR also carries the Round 10/11 decision records (Q50-Q53) and status revisions 502-503 committed locally: breaking execution-contract epoch cutover, event-standing classification, WP-23 preservation, and the adopted WP-33 alternating design. Remote ARM64 verification of the pinned tree (job 20261210-152621-4a1ef0): cargo test -p sea-forge-server --test convergence_t10_criterion_settlement -p sea-forge-realitytrace --locked succeeded, exit 0, convergence suite 10 passed.

**Verified:**

- cargo update -p sxr-core changed only the sxr-core git source in Cargo.lock (54df5503 -> 390630df); crates/sea-forge-realitytrace/Cargo.toml pin updated to match.
- Remote ARM64 verification (job 20261210-152621-4a1ef0): cargo test -p sea-forge-server --test convergence_t10_criterion_settlement -p sea-forge-realitytrace --locked succeeded, exit 0; convergence suite 10 passed.
- RealityTrace PR #27 (WP-33) merged at 390630df incl. weak-key verify_strict fix b0a8027; its CI green (workspace tests, clippy).

**Limits:**

- No SEA-Forge code changed by the pin: sxr-observed (WP-33) is not compiled into SEA; the bump aligns the pinned baseline so the Workbench #215 producer can mint qualified observations SEA accepts.
- Cognate 0.19.0 release (epoch cutover + #215 prerequisites) and the Workbench pin/#215 slice follow; live qualified journey verification lands with #215.

**Next:** Workbench #215 slice: criterion-selected verifier, contained read-only launch with showing, signed measurement ingest (WP-33 golden vectors), criterion presentation through Cognate 0.19 settle, settled/unsettled surfacing.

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
