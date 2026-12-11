# Current status

**Status revision:** 510

**Stage:** Record-only delegate admission (#226 L1, Route A)

**Summary:** L1 of #226 Route A (owner ruling 2026-12-11, DECISION-LOG Round 12): the new protected write verb `assignment_delegate_admit` records a delegate admission without executing — same gate validation and freeze as `delegate` (approval validity, five-currency uniqueness, episode world/kind, adoptable_problem from the frozen reference), one guarded batch writing the link (delegate = caller-supplied `delegate_principal` in provisionable actorId form, delegator = canonical admission caller, 8h TTL), the admitted run record (verb `assignment_delegate_admit`, no program-execution decision consumed, no interaction event) and the binding with the identical digest composition, so `assignment_binding_get` answers identically for admitted and delegated bindings. Re-admission with the identical approval and principal returns the recorded binding writing nothing; mismatch, legacy-row and invalid-principal refusals reuse existing codes (SCHEMA_INVALID for the principal form and non-Field-Case admissions) with no side effects. R6 producer note: the Go `delegate` producer is unchanged — Horizon is the first admission caller (L3); no typed Go helper added in this slice (scope).

**Verified:**

- TDD red first (remote): job 20261211-122052-1ee1ab cargo test -p sea-forge-server --test conformance_fde_scenarios assignment_delegate_admit --locked: 0 passed / 3 failed on the unimplemented verb.
- Remote green, new tests: job 20261211-123126-79bde4 same filter: 3 passed / 0 failed (admit happy path with binding_get serving the admitted link/run and digest recomputing; refusal no-side-effect snapshots; legacy-row refusal; idempotent re-admission byte-identical; request_id dedupe returns the recorded outcome).
- Remote green, full FDE scenarios: job 20261211-123236-42d706 cargo test -p sea-forge-server --test conformance_fde_scenarios --locked: 53 passed / 0 failed / 1 ignored (joined Cognate journey remains opt-in ignored; existing delegate and binding scenarios unchanged and green).
- Remote green: job 20261211-123323-dec049 cargo test -p sea-forge-server --lib assignment_binding --locked: 9 passed / 0 failed.
- Remote green, affected batch: job 20261211-123406-31c469 conformance_case_authoring + conformance_cep_authority + conformance_m13 + conformance_sfwp --locked: 107 passed / 0 failed across 4 suites.
- Remote green: job 20261211-124138-58cb27 cargo test -p sea-forge-realitytrace --test fde_contracts --locked: 34 passed / 0 failed (after adding maxLength to the delegate_principal def; first two runs failed only that bounded-string check, then a stale worker tree — generation bumped via rb-gen — reproduced the same stale-schema failure, fresh tree green).
- scripts/check-fde-contract-digests.sh: ok, 13 contract digests match; only assignment-binding.v1.json and delegation-link.v1.json digests changed — assignment.v1.json and frozen-reference.v1.json digests byte-identical. cargo fmt --all applied; just status-check green (see Next).

**Limits:**

- Carried forward: with no RealityTrace source configured on a SEA cell, observation verification is skipped (pre-#213 path) and SEA judges the caller-presented chain (cep_authority.rs) — the RT-configured cell is the qualified path; config.rs states evidence packets are taken as stated when RealityTrace is absent.
- Carried forward: the observation's `run` reference is carried/readable but not matched against SEA-Forge state (the chain carries no run identity).
- Carried forward: WP-33 key custody and trust-root provisioning (Q53 residuals O5/O6) must be revisited before any production use; revocation is forward-only in sxr, retroactive unqualification is SEA-side reliance revalidation (#223).
- Record-only admission consumes no program-execution decision by design (nothing executes; R7 binds an execution) — its authority is the protected identity, the approved assignment and the freeze. The admitted run joins the settlement executor set under the delegate principal, exactly like a delegate run.
- L2 (Workbench delegate-first establishment) and L3 (Horizon admission call, verify gate, StartAssignedRun) are not in this slice; Horizon remains the first admission caller and the Go delegate producer is unchanged.
- The joined Cognate journey test stays opt-in (#[ignore], needs WP23_COGNATE_DIR, Bun and the real server binary): NOT_RUN end to end in this lane, as in rev 509.
- conformance_m16 SWE-seed tests (5) remain NOT_RUN under the remote-build snapshot harness (git rev-parse HEAD precondition at conformance_m16.rs:434; prebuilt CLI at :393), classified environmental in revision 508; slice-untouched.
- Not run: full-workspace just ci / just proof gates, clippy, other-platform tests. PR CI will run them.

**Next:** Local commit only on ticket/226-sea-admission (no push/PR/merge in this lane). Then L2 WB delegate-first establishment gate, then L3 Horizon: pin Cognate 0.20.0, admission call at handoff commit, verify gate (expires_at margin 300s), StartAssignedRun, evidence keys (R7).

**Evidence:**

- crates/sea-forge-server/src/sfwp/episode_gate.rs
- crates/sea-forge-server/src/sfwp/assignment_binding.rs
- crates/sea-forge-server/src/lib.rs
- crates/sea-forge-server/src/identity.rs
- crates/sea-forge-server/tests/conformance_fde_scenarios.rs
- contracts/fde/assignment-binding.v1.json
- contracts/fde/delegation-link.v1.json
- contracts/fde/DIGESTS
- contracts/fde/README.md
- .agents/reports/2026-12-07-convergent-governed-execution/DECISION-LOG.md
- .agents/reports/2026-12-07-convergent-governed-execution/TICKETS.md
- .agents/CURRENT_STATUS.yaml
- .agents/CURRENT_STATUS.md
