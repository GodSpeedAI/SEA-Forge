# Current status

**Status revision:** 514

**Stage:** Trace correlation (#142 S6, SEA half): spans on, trace_id through the authority decision, R3 scoped case derivation, dispatch log fields

**Summary:** SEA-Forge#142 S6 (trace correlation, SEA half) on ticket/142-sea-spans, base 01bdf733, TDD. (1) AC2 verbatim: sea-forge-server main.rs no longer disables current-span or span-list reporting (subscriber extracted to init_tracing; no server path opens a span today, so at default info level enabling spans adds no lines — proven by the bin subscriber test). (2) Optional trace_id (32-hex trace-id part, R2) parsed from the godspeed.authority_request extension beside operation_type: stored in decision parameters beside world_ref/scope and echoed additively in the decision envelope extension when present; malformed values are ignored as absent and never fail the request; uppercase normalized to lowercase; replay with the same trace_id returns the recorded decision. (3) R3 scoped: the equality-evaluation case_id derives from a validated admission binding when present (verified-assignment case segment first, then case_or_plan_item); without a usable binding case the legacy "cognate" record is byte-identical (other cognate evaluation sites and [cognate, operation] subject refs untouched). (4) Dispatch logs in lib.rs (dedup replay/pending/reused, correlation unwritable/unreadable, delegated-audit refusal, admission queue full, request admitted, admission timeouts) carry trace_id/case_id/assignment_id/world_ref via Option<&str> fields — present only when the request carries them, never fabricated; existing request_id fields kept. Round 13 entry added to the convergent-execution DECISION-LOG summarising coordinator rulings 142-R1..R8. No SFWP verb/CLI/schema changes; correlation grammars unchanged (R8).

**Verified:**

- TDD red (remote): job 20261212-145438-90007f cargo test -p sea-forge-authority --test cep_trace_correlation --locked on base 01bdf733: 4 passed / 6 failed (exactly the six new-behaviour tests).
- Remote green authority: job 20261212-145806-617128 cep_trace_correlation + cep_authority + cep_criterion_binding: 56 passed / 0 failed (decision-parameter trace_id + envelope echo, uppercase normalization, malformed ignored incl. number/object/null, replay identity, verified-assignment precedence, case_or_plan_item derivation, no-case-links legacy, stale-assignment legacy+deny). Narrow rerun job 20261212-145823-cb950c: 10 passed / 0 failed.
- Remote green server conformance: job 20261212-145837-f09b07 conformance_cep_authority + conformance_run_views + conformance_fde_scenarios: 111 passed / 0 failed / 1 ignored (the #[ignore]d WP23 joined journey, unchanged).
- Remote green server unit: job 20261212-145913-16fab0 --lib request_correlation: 5 passed (extractor all-four-fields, malformed-trace omission, plain-verb fields, empty/absent lines, Option-field omission idiom with request_id kept). Job 20261212-150554-8b6fc4 --bin subscriber_keeps: 1 passed (span propagation enabled; one event stays one JSON line). First bin attempt 20261212-145935-257f1b failed on the test's own include_str literals; fixed with split needles + comment rewording, no product change.
- cargo fmt --all applied; graft build completed (14828 nodes, 31655 edges); just status-check green; remote compiler warnings unchanged at 48 (the base count in every job) with 0 compiler errors in all green jobs.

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
- S6 is the SEA half only: Cognate S2/S3 (traceparent header + authority trace_id producer), Horizon S1, WB S5 and sxr S4 are separate lanes; end-to-end trace correlation is not claimed until they land together and the live leg runs.
- Live gateway leg NOT_RUN: owner sudo install of the restaged gateway pending; m16 env class and the #[ignore]d joined Cognate journey (WP23_COGNATE_DIR, Bun, real binary) remain NOT_RUN in this lane, as in rev 513.
- Not run: full-workspace just ci / just proof gates and clippy locally (PR CI), other-platform tests; pg0 n/a for this slice.
- R3 derivation is scoped to the equality-evaluation record (cep.rs evaluate()) only; the other case_id:"cognate" sites (evaluate_gate, approval resolution) and the ["cognate", operation] subject-refs are unchanged by design.
- Span enablement is config-only at the server today (no server path opens a span; 14828-node graft/native grep shows no tracing span macros in server dispatch), so span_list adds no lines at info level — correlation rides explicit event fields instead.
- The cep_authority.rs proof-failure log site carries no correlation fields (it has no request context); all lib.rs dispatch sites above carry them.

**Next:** Coordinator review of the local ticket/142-sea-spans commit (no push/PR/merge per lane brief). Parallel lanes: sxr S4, Cognate S2+S3, then Horizon S1 and WB S5+S7; live joined leg after the owner sudo gateway install (NOT_RUN until then).

**Evidence:**

- crates/sea-forge-authority/src/cep.rs
- crates/sea-forge-authority/tests/cep_trace_correlation.rs
- crates/sea-forge-server/src/main.rs
- crates/sea-forge-server/src/lib.rs
- .agents/reports/2026-12-07-convergent-governed-execution/DECISION-LOG.md
- .agents/CURRENT_STATUS.yaml
- .agents/CURRENT_STATUS.md
