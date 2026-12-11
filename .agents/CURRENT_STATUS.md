# Current status

**Status revision:** 512

**Stage:** CEP export projection (#231): qualifying settlements through existing CEP profiles

**Summary:** Internal read-only projector sfwp::cep_projection (#231, R1-R8): final settlement packets (settled and rejected) re-emitted as-is after packet_receipt_fields revalidation (visibility widened to pub in sea-forge-authority, plus AllowedOperation.relies_on populated from the admission binding); Accepted criterion decisions and eligible Supported comparisons synthesized as godspeed.settlement_packet@1.0.0 envelopes only (R2: benchmark-result/reality-gap-answer never synthesized), scope/world joined from the committed ALLOW (comparisons via lineage rounds), deterministic envelope_id from the source entry payload_hash, created_at from committed_at (never now()). Q48 re-resolved at export over the union of run_views decision_dependencies, admission relies_on, lineage deps (comparisons) and Accepted-criterion deps (settled packets): disqualified items are excluded and named in the summary, never dropped silently; contradicted outcomes excluded (ledger-resident via run views); every examined record yields one envelope or one exclusion. External refs carried as recorded with the R4 limitation in every synthesized envelope (no RealityTrace bridge resolution this slice). No new SFWP verb/CLI/public schema (Q42 deferral), no CEP-core or FDE contract changes; gated CEP_REPO python conformance test added following cep_settlement.rs. Standards note at .agents/reports/2026-12-07-convergent-governed-execution/cep-standards-note.md records R6 section 8 leakage, branch-only RFC-0002, and parity limits.

**Verified:**

- TDD red first (remote): job 20261211-232907-db9bed cargo test -p sea-forge-server --test convergence_cep_export --locked: exit 101, 2 compiler errors (cep_projection module absent), 0 tests.
- Remote green unit: job 20261211-233659-08f9c0 cargo test -p sea-forge-server --lib cep_projection --locked: 6 passed / 0 failed (re-emit-as-is + nonfinal/contradicted exclusions, synthesized determinism, missing-scope exclusion, Q48 criterion+packet exclusion naming the loss, comparison synthesis + ineligible exclusion, validator rejections).
- Remote green integration: job 20261211-233809-2cafb5 cargo test -p sea-forge-server --test convergence_cep_export --locked: 2 passed / 0 failed on the t10 Cell harness (qualifying picked, contradicted/disqualified excluded with reasons, re-projection byte-identical, ledger byte-unchanged snapshot; gated CEP test present but skipped internally, CEP_REPO absent on worker).
- Remote green affected batch: job 20261211-233944-c2d4dd convergence_t10_criterion_settlement + convergence_experiment_comparisons + conformance_cep_authority + conformance_run_views --locked: 67 passed / 0 failed.
- Remote green authority: job 20261211-234109-14371c cargo test -p sea-forge-authority --test cep_settlement --test cep_authority --locked: 118 passed / 0 failed (visibility widening + relies_on population compile and behave identically).
- Remote green FDE scenarios: job 20261211-234246-9dfd9e conformance_fde_scenarios --locked: 57 passed / 0 failed (sfwp/mod.rs registration and run_views visibility-only change; no FDE contracts touched).
- CEP python validator shape check (local, no cargo): hand-built mirror of the synthesized criterion envelope validated clean (errors: []) via uv run --project ~/projects/cep validate_profile+verify_semantics for settlement_packet. This is a shape check on a mirror, NOT the gated projector-output run.
- cargo fmt --all applied locally; graft build completed (graph git-ignored); just status-check green (see Next).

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

**Next:** Local commit only on ticket/231-cep-export (no push/PR/merge in this lane). Coordinator review, then open the PR when authorized. Run the CEP_REPO-gated python conformance test where a CEP checkout is available before claiming full schema parity; add a public verb only when a named consumer establishes its workflow (Q42).

**Evidence:**

- crates/sea-forge-server/src/sfwp/cep_projection.rs
- crates/sea-forge-server/src/sfwp/cep_projection/tests.rs
- crates/sea-forge-server/src/sfwp/mod.rs
- crates/sea-forge-server/src/sfwp/run_views.rs
- crates/sea-forge-server/tests/convergence_cep_export.rs
- crates/sea-forge-authority/src/cep.rs
- .agents/reports/2026-12-07-convergent-governed-execution/cep-standards-note.md
- .agents/CURRENT_STATUS.yaml
- .agents/CURRENT_STATUS.md
