# Current status

**Status revision:** 494

**Stage:** Convergent governed execution: project the criterion decision through the run view (#216)

**Summary:** SEA-Forge's run view (run.get / run.list) now projects the authoritative criterion decision (cge.criterion-decision.v1, #212) for a run's attempt, additively under ADR-018. A new optional RunRecord field criterion_decision carries the decision's scope (approved Task, contract and criterion revisions, attempt, measured material), the qualifying observation and its matching containment showing, and the decision's own outcome with its reasons and exclusions; RunSummary gains criterion_outcome. The projection is shape-only: it re-judges nothing and cannot drift into a second settlement engine, and execution, termination and settlement stay separate facts. A missing, malformed or oversized criterion-decision record (criterion-decision.json, read through the same record cap) degrades to explicit no-decision/unsettled, never an error or a fabricated outcome; a legacy run without the record still reads its execution, settlement and criteria. Accepted, failed and unqualified (inconclusive with a reason) outcomes read differently, proven for both new records and legacy ones. The record joins the per-run record inventory and the canonical schema set; the Workbench contracts were regenerated.

**Verified:**

- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo test -p sea-forge-server --locked --test conformance_run_views: 17 passed, 0 failed, including the 5 new cases (a run view shows the declared criterion, evidence and criterion decision; failed/unqualified/accepted read differently; a legacy run without a decision still reads its settlement; a missing or oversized criterion-decision degrades to no decision; run.list surfaces the criterion outcome).
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo test -p sea-forge-server --locked --test conformance_sfwp: 26 passed, 0 failed; generated_schemas_are_committed_and_current and get_schema_paths_exist_on_disk agree with the generator (68 schemas) and sfwp::SCHEMA_TYPES.
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target just workbench-contracts-generate: generated 68 SFWP types, including the 4 new contract types CriterionDecisionView, RecordRefProjection, DigestProjection and MeasuredMaterialProjection. just workbench-contracts-gate passes once the regenerated files are committed (the gate diffs the working tree against HEAD).
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo clippy -p sea-forge-server --all-targets --locked -- -D warnings: clean (only pre-existing manifest license warnings).
- CARGO_TARGET_DIR=/home/sprime01/projects/sea-rs/target cargo fmt --all: no diff.

**Limits:**

- The integration branch is a draft PR (#236), not yet on main.
- The run view reads a run-local criterion-decision.json projection of the authoritative record; writing that record from the settlement path (reconcile the contained verifier and the criterion decision into the run directory) is #215. Until then the field is proven at the run-view seam with fixtures.
- Additive only: an existing reader that ignores the new fields is unaffected, and an absent field is omitted from the wire.
- The run-view projection of the criterion decision builds on the #212 settlement-ledger record; the experiment comparison (#228) also builds on it.
- The Workbench vertical is implemented but not verified; pin Cognate to 0.14.0 and run the vertical tests.
- Nothing is verified under effective containment and no SLP settlement condition is satisfied.
- REL-01 stays open until 1.0.0 ships under ADR-018.

**Next:** Revalidate qualification at reliance (#223) and show the same settlement and pinned evidence in Horizon (#225) consume this run-view projection; continue the #201 convergent governed execution program.

**Evidence:**

- crates/sea-forge-server/src/sfwp/run_views.rs
- crates/sea-forge-server/src/sfwp/mod.rs
- crates/sea-forge-server/src/bin/gen_sfwp_schema.rs
- crates/sea-forge-server/tests/conformance_run_views.rs
- contracts/schema/CriterionDecisionView.schema.json
- contracts/schema/RecordRefProjection.schema.json
- contracts/schema/DigestProjection.schema.json
- contracts/schema/MeasuredMaterialProjection.schema.json
- workbench/packages/contracts/generated/CriterionDecisionView.ts
