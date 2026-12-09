# Current status

**Status revision:** 497

**Stage:** Convergent governed execution: record capability improvement from settled varied comparisons (#230)

**Summary:** Only `sea-forge-capability` now records capability improvement, and only from settled experiment Tasks under declared meaningful variation (Q30/Q37/Q40). A new module `crates/sea-forge-capability/src/improvement.rs` turns a campaign's authoritative comparison settlements (#228) into the recorded `cge.capability-improvement.v1` (additive under ADR-018, carried on `CapabilityRecord` as an optional `improvement` field). The accounting is Q37's: `account_comparisons` counts each eligible comparison once in the denominator (refused, failed, incomplete and inconclusive comparisons stay in it) and only a supportive outcome enters the numerator; a retry (the same comparison identity) and a repeated execution of one opportunity are one comparison and one unit. Promotion requires BOTH Q30 conditions — at least three supporting settlements from separate declared independent units, each contributing at most one, and a rate of at least 0.70 — and the record quotes its contributing settlements and the frozen rule so each is traceable. An exclusion leaves the denominator only with a recorded reason under the frozen rules; an ineligible comparison with no recorded reason cannot be silently dropped, so it stays in the denominator and blocks promotion. Uncertainty names the declared independent sampling unit and adds no promotion gate: a binomial (normal-approximation, 0.95, fixed-point) interval appears only for comparisons justified as independent with a common rate, shared tasks or conditions are kept as whole groups with the group count reported, and an uninformative sample shows the counts and the limitation. A linked loss of qualification (#223) removes the affected comparison, so current standing is recomputed from the remaining evidence; the assessment is a pure function, so history is not rewritten and a rebuild is byte-identical modulo `rebuilt_at`. A present-but-not-promoted improvement keeps a `CapabilityRecord` out of `proven`/`metabolized`, and producer authority holds: a self-declared or local claim cannot promote. The governing spec gains section 7.2.5 and the §7.3 record description.

**Verified:**

- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo test -p sea-forge-capability -p sea-forge-settlement --locked: exit 0, 0 failed across every test binary. crates/sea-forge-capability/tests/conformance_improvement.rs is 16/16 (fewer than three separate supporting units does not promote; three units at 0.75 promote; a repeated success and a repeated unit add no coverage or unit; refused/failed/incomplete/inconclusive stay in the denominator and only supportive settlements enter the numerator; a rate below 0.70 does not promote; an ineligible comparison is excluded only with a recorded reason and otherwise stays in the denominator and blocks promotion; the record quotes its contributing settlements and rule; a binomial interval for independent comparisons, whole groups with the group count for shared conditions, and counts with a limitation for an uninformative sample; uncertainty adds no promotion gate; a linked loss recomputes standing from the remaining evidence while the prior record is unchanged; two builds with the same inputs and rebuild time are byte-identical while a different rebuild time changes only that field; a local and a self-declared claim cannot promote even with a promoted improvement). The existing capability binaries are unchanged and green: conformance_m4a 22, conformance_m4b 15, lib 5.
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo clippy -p sea-forge-capability -p sea-forge-settlement --all-targets --locked -- -D warnings: exit 0 (only pre-existing manifest license warnings).
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target just no-async-kernel: ok, no async runtime or HTTP client in the 20 kernel crates on the host and x86_64-pc-windows-msvc graphs (the new `sea-forge-capability` -> `sea-forge-settlement` edge is synchronous).
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo fmt --all: no diff.

**Limits:**

- The integration branch is a draft PR (#236), not yet on main.
- The improvement is assessed from the comparison settlements a campaign supplies; the campaign-to-capability association is the server/CLI caller's, so the assessment is proven at the crate-public seam with constructed authoritative settlements and at the capability-record seam.
- `rebuild_capability` is unchanged and does not read comparison settlements from the ledger: the settlement records no per-capability association, so the record takes its improvement through `build_capability_record_with_improvement`. Wiring the campaign link is a caller/Workbench-side concern.
- The uncertainty uses a normal-approximation (Wald) binomial interval at the 0.95 level in six-decimal fixed-point arithmetic so a rebuild stays deterministic; it is reported and never gates promotion.
- The Workbench vertical is implemented but not verified; pin Cognate to 0.14.0 and run the vertical tests.
- Nothing is verified under effective containment and no SLP settlement condition is satisfied.
- REL-01 stays open until 1.0.0 ships under ADR-018.

**Next:** Interpret a cited SEA-Forge capability record in GodSpeed-Agent and the growth canon (#232), which consumes this record; then export qualifying settlements through the existing CEP profiles and show the improvement counts and uncertainty in Workbench. Continue the #201 convergent governed execution program.

**Evidence:**

- crates/sea-forge-capability/src/improvement.rs
- crates/sea-forge-capability/src/promotion.rs
- crates/sea-forge-capability/src/lib.rs
- crates/sea-forge-capability/Cargo.toml
- crates/sea-forge-capability/tests/conformance_improvement.rs
- crates/sea-forge-core/src/types.rs
- .agents/specs/spec-full.md
