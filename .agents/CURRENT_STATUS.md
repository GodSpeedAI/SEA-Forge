# Current status

**Status revision:** 513

**Stage:** CEP export projection (#231): PR #242 CodeRabbit thread fixes

**Summary:** All six PR #242 CodeRabbit threads addressed on ticket/231-cep-export with TDD. (1) MAJOR profile: validate_export_envelope now applies the pinned settlement_packet profile's item-level required fields (evidence_id/evidence_type/question_ref+target[+direction enum], question_id/question_form, settlement id/status/transform/question+threshold, provenance_id; sections present must be non-empty) before emitting any packet; a final packet missing evidence_type is excluded profile_validation_failed instead of emitted. (2) MAJOR lineage: comparison_join resolves lineage refs by exact declared kind (record_kind) and identity, checks declared revision against the stored comparison revision where the record establishes one (criterion records establish no self-revision; none fabricated), dedupes by the full tuple, and excludes with missing_governing_scope instead of attaching a wrong-kind record's scope. (3) MAJOR nested Q48: traversal collects each visited comparison's lineage refs and declaration/criterion digest sources (not just the root's), so a loss on a nested round's frozen declaration source disqualifies parent and child alike. (4) Minor standards note: rejected-packet Q48 exemption now stated explicitly as skipping qualification regardless of nonempty relies_on. (5) Minor ledger open: new LedgerStream::open_existing (id validated, nothing created) used by the exporter; an empty root fails without creating ledger/quarantine dirs, strengthening the byte-unchanged guarantee. (6) Minor perf: Accepted criterion dependencies indexed once per snapshot by operation (ledger order preserved) instead of rescanning per settled packet. R1-R8 preserved; no verb/CLI/schema/CEP-core/FDE changes.

**Verified:**

- TDD red (remote): job 20261212-000828-0a4a13 cargo test -p sea-forge-server --lib cep_projection --locked: 6 passed / 6 failed (all six new behaviour tests failed on the PR-head code).
- Remote green unit: job 20261212-001141-623d90 same command: 12 passed / 0 failed (profile item rejection, validator item checks, wrong-kind lineage exclusion, nested qualified export + revision-mismatch exclusion, nested declaration-loss disqualifying parent+child, empty-root no-directory creation).
- Remote green integration + affected batch: job 20261212-001310-391012 convergence_cep_export + convergence_t10_criterion_settlement + convergence_experiment_comparisons + conformance_cep_authority + conformance_run_views --locked: 69 passed / 0 failed.
- Remote green ledger crate: job 20261212-001529-206555 cargo test -p sea-forge-ledger --locked: 82 passed / 0 failed (open_existing additive; open unchanged).
- cargo fmt --all applied; graft build completed; just status-check green; contracts/fde and DIGESTS untouched (git diff limited to cep_projection, ledger types, standards note, status).

**Limits:**

- Carried forward: with no RealityTrace source configured on a SEA cell, observation verification is skipped (pre-#213 path) and SEA judges the caller-presented chain (cep_authority.rs) — the RT-configured cell is the qualified path; config.rs states evidence packets are taken as stated when RealityTrace is absent.
- Carried forward: the observation's `run` reference is carried/readable but not matched against SEA-Forge state (the chain carries no run identity).
- Carried forward: WP-33 key custody and trust-root provisioning (Q53 residuals O5/O6) must be revisited before any production use; revocation is forward-only in sxr, retroactive unqualification is SEA-side reliance revalidation (#223).
- Record-only admission consumes no program-execution decision by design (nothing executes; R7 binds an execution) — its authority is the protected identity, the approved assignment and the freeze. The admitted run joins the settlement executor set under the delegate principal, exactly like a delegate run.
- L2 (Workbench delegate-first establishment) and L3 (Horizon admission call, verify gate, StartAssignedRun) are not in this slice; Horizon remains the first admission caller and the Go delegate producer is unchanged.
- The joined Cognate journey test stays opt-in (#[ignore], needs WP23_COGNATE_DIR, Bun and the real server binary): NOT_RUN end to end in this lane, as in rev 509.
- conformance_m16 SWE-seed tests (5) remain NOT_RUN under the remote-build snapshot harness (git rev-parse HEAD precondition at conformance_m16.rs:434; prebuilt CLI at :393), classified environmental in revision 508; slice-untouched.
- Not run: full-workspace just ci / just proof gates, clippy, other-platform tests. PR CI will run them.
- Restored from rev 509: the execution-episode-ref golden frame agent_run.delegate.fde.with_episode_ref (accepted, no assignment) remains schema-validated only and byte-identical, classified as a stale pre-WP-23 expectation — its frame test checks schema validity, not acceptance, and the Field Case gate requires an assignment approval; do not mistake it for current behavior.
- CEP export is internal-only (R5/Q42): no SFWP verb, CLI, or public schema; the public invocation interface waits for a named consumer. No FDE schema or DIGESTS changes.
- External references are carried as recorded (R4): no RealityTrace bridge resolution this slice; every synthesized envelope states the limitation, and AC2 resolvability holds fully only for SEA-Forge ledger references (entry ulid + payload_hash).
- benchmark-result and reality-gap-answer are never synthesized (R2); the profile gap and CEP-core leakage are recorded in cep-standards-note.md instead of being filled by invention.
- Contradicted criterion decisions are excluded from qualifying export (R1) and remain ledger-resident, readable via the existing run views; unsettled/incomplete records are never exported as settlements.
- The CEP_REPO-gated python conformance test is NOT_RUN on the remote-build worker (no CEP checkout there) and skips honestly when CEP_REPO is absent; full schema parity is not claimed until it runs where a CEP checkout exists.
- Not run: full-workspace just ci / just proof gates and clippy locally (PR CI), other-platform tests; pg0 n/a for this slice.
- PR #242 review-fix: profile enforcement in the export path is equivalent item-level validation of the pinned settlement_packet profile, not a vendored full-schema run; sections absent from a committed packet (obligation packets' evidence/questions) remain absent and re-emitted as committed (R1 precedence).
- Lineage resolution checks declared revision only where the stored record establishes one (comparison payload); criterion decision records establish no self-revision, so none is fabricated for them (kind+identity exact).

**Next:** Push the fix commit to ticket/231-cep-export, reply to and resolve the six PR #242 CodeRabbit threads with this evidence. Coordinator review/merge decision after that; public verb still deferred until a named consumer (Q42).

**Evidence:**

- crates/sea-forge-server/src/sfwp/cep_projection.rs
- crates/sea-forge-server/src/sfwp/cep_projection/tests.rs
- crates/sea-forge-ledger/src/types.rs
- .agents/reports/2026-12-07-convergent-governed-execution/cep-standards-note.md
- .agents/CURRENT_STATUS.yaml
- .agents/CURRENT_STATUS.md
