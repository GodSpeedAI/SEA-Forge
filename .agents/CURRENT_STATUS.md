# Current status

**Status revision:** 495

**Stage:** Convergent governed execution: settle an experiment comparison and account per eligible comparison (#228)

**Summary:** SEA-Forge now settles an experiment comparison and accounts per eligible comparison. A new sea-forge-settlement module (crates/sea-forge-settlement/src/comparison.rs) freezes an experiment declaration (cge.experiment-declaration.v1: baseline, intervention, scoring command, repeats, allocation, eligibility, the fixed rule and its parameters, observable property, comparison conditions, budget and the declared independent unit) with the existing canonical jcs-nfc-v1 digest and idempotent append-once ledger checks: an invalid rule, threshold, bound or link is refused at freeze, re-freezing identical content is idempotent, a substitution at the same revision is refused and a substitution is a new approved revision (a new declaration key). When the rounds are settled the server presents the frozen declaration, its pinned digest and the criterion digest bound at allow over authority_settle's new comparison_evidence; SEA-Forge validates the declaration, refuses a presented declaration that does not match its digest (declaration_digest_mismatch) and a criterion digest that is not the one bound at allow (criterion_digest_mismatch), evaluates the frozen rule ONCE over the linked inputs (the six rules are #208's, never reimplemented) and emits one authoritative comparison settlement cge.comparison-settlement.v1 (record kind comparison_settlement) with the rule decision, basis, report-only metrics, lineage, exclusions with their reasons (refused, failed, incomplete, inconclusive, missing_pair, budget_exhausted, ineligible) and the declared independent unit. A missing pair, a refused round and a budget interruption affect the comparison exactly as the frozen rule says and are recorded with their reason. The settlement is keyed per comparison identity, so each eligible comparison yields exactly one settlement (the one denominator entry) with its outcome, retries stay within their original comparison, and late evidence or a duplicate delivery cannot produce a second settlement. account_comparisons counts each eligible comparison once and reports the outcome breakdown and independent units per Q37. The frozen rule set now derives serde, the cross-language golden vector contracts/convergent-governed-execution/experiment-declaration.v1.vectors.json pins the frozen declaration digest, and the governing spec gains section 7.2.4.

**Verified:**

- cargo test -p sea-forge-settlement -p sea-forge-server --locked --no-fail-fast: 828 passed, 0 failed, 3 ignored. The new crates/sea-forge-settlement/tests/experiment_comparison.rs is 9/9 (an invalid rule/threshold refused at freeze, idempotent re-freeze, a substitution refused at the same revision and accepted at a new revision; evaluated once with lineage and the declared unit; a mismatched criterion digest refused; a presented declaration that does not match its digest refused; a missing pair, a refused round and a budget interruption follow the frozen rule and are recorded; one denominator entry per eligible comparison with retries within it; a duplicate delivery and late evidence write no second settlement; all six rules pinned to frozen contracts and settled through the evaluator; the golden vector reproduces byte-for-byte) and crates/sea-forge-server/tests/convergence_experiment_comparisons.rs is 3/3 at the real socket seam (evaluated once over the linked rounds with the lineage and the declared unit and exactly one comparison_settlement ledger record; a mismatched criterion digest refused with comparison_settlement_refused and nothing written; late evidence refused and no second settlement).
- cargo test -p sea-forge-server --test conformance_cep_authority --locked: 34/34 unchanged, and convergence_t10_criterion_settlement 5/5 (the #210/#212 criterion route is unchanged).
- The frozen experiment declaration golden vector reproduces byte-for-byte from an independent encoder (JSON key sort plus NFC) in crates/sea-forge-settlement/tests/experiment_comparison.rs.
- cargo clippy -p sea-forge-settlement -p sea-forge-server --all-targets --locked -- -D warnings: clean (only pre-existing manifest license warnings).
- cargo fmt --all: no diff.

**Limits:**

- The integration branch is a draft PR (#236), not yet on main.
- The comparison evidence (the frozen declaration, the linked rule inputs, the exclusions and the lineage) is supplied on the settle request as a contract fixture under comparison_evidence; wiring Workbench's declared rounds and scheduling them, and RealityTrace's qualified references into it, is Workbench's side.
- The through-route case exercises fields_present; all six rules are pinned to frozen contracts and driven through the comparison evaluator in the settlement crate.
- The shared build target (/home/sprime01/projects/sea-rs/target) is written by other lanes; cargo intermittently linked a stale sea-forge-settlement rlib, which a touch-and-rebuild cleared. No source change depends on it.
- The Workbench vertical is implemented but not verified; pin Cognate to 0.14.0 and run the vertical tests.
- Nothing is verified under effective containment and no SLP settlement condition is satisfied.
- REL-01 stays open until 1.0.0 ships under ADR-018.

**Next:** Record capability improvement from qualifying varied comparisons through sea-forge-capability and project the comparison settlement through the run view (#216), on top of this record.

**Evidence:**

- crates/sea-forge-settlement/src/comparison.rs
- crates/sea-forge-settlement/src/lib.rs
- crates/sea-forge-settlement/src/experiment_rules.rs
- crates/sea-forge-settlement/tests/experiment_comparison.rs
- crates/sea-forge-server/src/cep_authority.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/tests/convergence_experiment_comparisons.rs
- contracts/convergent-governed-execution/experiment-declaration.v1.vectors.json
- .agents/specs/spec-full.md
