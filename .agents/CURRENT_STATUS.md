# Current status

**Status revision:** 515

**Stage:** Trace correlation (#142 S6 amendment): vendored interaction-event schema accepts optional correlation.trace_id (sxr PR #31 parity)

**Summary:** SEA-Forge#142 S6 amendment (vendored schema parity with sxr PR #31) on ticket/142-sea-spans: crates/sea-forge-server/contracts/cep/godspeed.interaction_event.v1.json copied byte-identically from the sxr-142 lane source (single optional correlation.trace_id property, pattern ^[0-9a-f]{32}$, R4); contracts/cep/DIGESTS repinned b0824472403d4e3b88db59e4983a3d46436db382f580fc00df927f2bfb7c9af3 -> 3a5893f89c0b7f55a5a74a77aa738cb7c7b53a2d546d5672d59c0323a6949a35, the only digest change vs origin/main; conformance_interaction_events gains the_extension_schema_accepts_an_optional_correlation_trace_id (historical events without trace_id stay valid; valid 32-lowercase-hex accepts; uppercase/short/non-hex/non-string/null reject). No emitter changes: SEA validates against the amended schema, emission remains the Cognate/WB lanes' work. Behaviour change is schema acceptance only.

**Verified:**

- TDD red (remote): job 20261212-151221-c0fc92 cargo test -p sea-forge-server --test conformance_interaction_events --locked the_extension_schema_accepts: 1 failed on the old schema (a valid 32-hex trace_id rejected by additionalProperties).
- Schema parity: cmp byte-identical vs ~/projects/_cge-lanes/sxr-142/sxr-observed/schemas/godspeed.interaction_event.v1.json (sha256 3a5893f89c0b7f55a5a74a77aa738cb7c7b53a2d546d5672d59c0323a6949a35); git diff vs origin/main in contracts/cep/DIGESTS is the single godspeed.interaction_event.v1 line only; contracts/fde (13 digests) untouched.
- Local digest gate: scripts/check-fde-contract-digests.sh reports ok for the cep dir (FDE_CONTRACTS_DIR=crates/sea-forge-server/contracts/cep: 1 digest matches) and for the default contracts/fde dir (13 digests match). Script-structure note: --update on the cep dir writes the correct manifest but exits 1 because oracle-codes.json does not exist there (the update path assumes the contracts/fde layout); check mode is green on both dirs.
- Remote green: job 20261212-151313-35fc16 conformance_interaction_events full suite: 11 passed / 0 failed (new trace acceptance/rejection test + vendored_extension_schema_matches_the_cep_digest parity). Job 20261212-151326-b4e9da conformance_field_case contract_gate_vendored_schemas_match_contract_digests: 1 passed / 0 failed. Compiler warnings unchanged at 48, 0 errors.
- grep: the old pin b0824472 no longer appears anywhere under crates/sea-forge-server/contracts, tests or src; no root contracts/fde copy of this schema exists (single vendored copy, included via EXTENSION_SCHEMA in sfwp/interaction_events.rs).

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
- Vendored-schema amendment only: SEA emitters do not yet emit correlation.trace_id (emission is the Cognate/WB lanes' S3/S5 work); this revision claims schema-acceptance parity with sxr, not end-to-end emission.
- scripts/check-fde-contract-digests.sh --update assumes the contracts/fde layout (oracle-codes.json present); regenerating contracts/cep/DIGESTS through it writes the correct manifest but exits 1 on the missing oracle file. Check mode (ok on both dirs) and the vendored_extension_schema_matches_the_cep_digest parity test are the gates.

**Next:** Push the amendment to ticket/142-sea-spans (PR #243) for coordinator review/merge; do not merge from the lane. Live joined leg remains NOT_RUN pending the owner sudo gateway install.

**Evidence:**

- crates/sea-forge-server/contracts/cep/godspeed.interaction_event.v1.json
- crates/sea-forge-server/contracts/cep/DIGESTS
- crates/sea-forge-server/tests/conformance_interaction_events.rs
- .agents/CURRENT_STATUS.yaml
- .agents/CURRENT_STATUS.md
