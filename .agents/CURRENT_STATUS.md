# Current status

**Status revision:** 511

**Stage:** Record-only delegate admission (#226 L1): PR #241 review fixes

**Summary:** PR #241 review fixes for L1 of #226 Route A (record-only delegate admission): admission refuses a delegate_principal equal (canonicalised) to the delegator before writing, since settlement would refuse that link; re-admission now matches the delegate principal verbatim (a case variant is ASSIGNMENT_APPROVAL_MISMATCH, R3), is gated on the recorded delegator (AUTHORITY_DENIED otherwise, no binding disclosed), and verifies the complete assignment/link/run join before reporting reused — a partial publication is FREEZE_INCOMPLETE, never a success the binding read contradicts. A matching re-admission with a new request_id writes no new link, run or assignment row (its correlation outcome is still persisted), except that an interrupted assignment whose link expired is refused ASSIGNMENT_LINK_EXPIRED and needs a new k. AdmissionRequest now requires request_id in assignment-binding.v1 (DIGESTS regenerated; assignment.v1 and frozen-reference.v1 digests unchanged). The exact-retry conformance proof now compares the retried response to the original byte-for-byte value.

**Verified:**

- TDD red first (remote): job 20261211-130825-e1c96e cargo test -p sea-forge-server --test conformance_fde_scenarios assignment_delegate_admit --locked: 3 passed / 4 failed (new same-principal, delegator-gated reuse, incomplete-publication and verbatim-principal tests failed; the strengthened exact-retry equality already passed).
- Remote green on fixed code: job 20261211-131210-be4417 admission tests 7 passed / 0 failed; job 20261211-131321-343b11 full conformance_fde_scenarios 57 passed / 0 failed / 1 ignored (joined journey opt-in); job 20261211-131401-88cf6e assignment_binding lib 9 passed / 0 failed; job 20261211-131439-f9d317 conformance_case_authoring+cep_authority+m13 81 passed / 0 failed; job 20261211-131554-e50914 fde_contracts 34 passed / 0 failed. scripts/check-fde-contract-digests.sh ok (13 digests; only assignment-binding.v1.json changed this round, frozen assignment.v1/frozen-reference.v1 digests unchanged). cargo fmt clean; just status-check green.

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

**Next:** Push the fix commit to ticket/226-sea-admission and resolve the PR #241 threads with evidence replies. Then L2 WB delegate-first establishment, then L3 Horizon (pin 0.20.0, admission call, verify gate, StartAssignedRun, evidence keys).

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
