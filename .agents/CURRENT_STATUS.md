# Current status

**Status revision:** 509

**Stage:** WP-23 verified-assignment substrate: PR #240 review fixes (#120)

**Summary:** All nine CodeRabbit threads on PR #240 are addressed on ticket/120-wp23-sea-slice. MAJOR (ADR-015): the assignment-binding read now joins the LATEST assignment row's link and the run recorded for that link for both the membership check and the returned pair, refusing when either record is missing; the recorded binding stays immutable (a resume still copies it verbatim and its digest recomputes over the original pair), so partial appends after a resume fail closed instead of serving the previous transition's link and run. The binding read is excluded from mutation deduplication alongside request_get_status (its handler records no outcome, so a deduped retry previously answered status pending forever). Harness proofs strengthened: a resume must append exactly one resumed row carrying the seeded binding verbatim on the new transition's link/run; assignment-approval refusals must leave the protected stores byte-identical with no execution reached; the joined Cognate subprocess wait is deadline-bounded (kill and reap on timeout, diagnostics kept), store comparison is byte-exact across all three stores, and the RealServer guard removes the socket after reaping. README now documents the missing-adoptable-problem refusal under FREEZE_INCOMPLETE, matching episode_gate. This revision also restores the three carried limits revision 508 dropped (no-source verification skip, run-reference non-matching, WP-33 production prerequisite). R1-R4/R8 deferrals from revision 508 are preserved: no verified_assignment producer synthesis in this SEA slice.

**Verified:**

- TDD red first (remote): job 20261211-031906-a9a1c7 assignment_binding lib 6 passed / 3 failed (new resume tests returned the binding's old link-0001/run-0001 pair); job 20261211-032134-6d9e51 conformance_fde_scenarios 49 passed / 1 failed (assignment_binding_get_serves_the_delegator_and_fails_closed: identical request_id retry answered pending).

- Remote green on fixed code: job 20261211-032754-d6545c cargo test -p sea-forge-server --lib assignment_binding --locked: 9 passed / 0 failed (resume joins current pair; resume without new run and without new link fail closed; entitlement follows the current link, previous-link-only delegate hidden).

- Remote green: job 20261211-032834-7c3e69 cargo test -p sea-forge-server --test conformance_fde_scenarios --locked: 50 passed / 0 failed / 1 ignored (joined journey remains opt-in ignored; resume-row and refusal-no-effects proofs pass inside every_scenario_is_driven_and_matches_or_is_listed_pending).

- Remote green, affected batch: job 20261211-032948-585178 cargo test -p sea-forge-server --test conformance_case_authoring --test conformance_cep_authority --test conformance_m13 --test conformance_sfwp --locked: 107 passed / 0 failed across 4 suites (includes the dedupe/restart outcome test).

- scripts/check-fde-contract-digests.sh: ok, 13 contract digests match (README is not a digested contract file). cargo fmt --all -- --check: no diff after formatting the touched package.

- Carried-limit restoration verified against code: crates/sea-forge-server/src/config.rs (CepConfig.realitytrace doc) states evidence packets are taken as stated when RealityTrace is absent, so the no-source verification skip limit still applies.

**Limits:**

- Carried forward: with no RealityTrace source configured on a SEA cell, observation verification is skipped (pre-#213 path) and SEA judges the caller-presented chain (cep_authority.rs) — the RT-configured cell is the qualified path; config.rs states evidence packets are taken as stated when RealityTrace is absent.

- Carried forward: the observation's `run` reference is carried/readable but not matched against SEA-Forge state (the chain carries no run identity).

- Carried forward: WP-33 key custody and trust-root provisioning (Q53 residuals O5/O6) must be revisited before any production use; revocation is forward-only in sxr, retroactive unqualification is SEA-side reliance revalidation (#223).

- PR #240 is open from ticket/120-wp23-sea-slice and not merged. The Cognate cherry-pick, Cognate 0.20.0 release, Workbench pin bump and verified_assignment producer (rulings R1-R4), and the joined live journey at pinned refs (AC1) remain; #226 stays blocked until then. No production HandoffSource or seaAssignmentAdmission constructor exists yet (R8).

- The joined Cognate journey test stays opt-in (#[ignore], needs WP23_COGNATE_DIR, Bun and the real server binary): its subprocess-bound, byte-compare and socket-guard changes are compile-verified by the conformance suite build but NOT_RUN end to end in this lane.

- conformance_m16 SWE-seed tests (5) remain NOT_RUN under the remote-build snapshot harness (git rev-parse HEAD precondition at conformance_m16.rs:434; prebuilt CLI at :393), classified environmental in revision 508; slice-untouched.

- The execution-episode-ref golden frame agent_run.delegate.fde.with_episode_ref (accepted, no assignment) remains schema-validated only and byte-identical, classified as a stale pre-WP-23 expectation (revision 508).

- Not run: full-workspace just ci / just proof gates, clippy, other-platform tests.

**Next:** Merge PR #240 when authorized. Then Cognate cherry-pick gated on rulings R1-R4, release 0.20.0, Workbench pin bump + verified_assignment producer, and the joined SEA-Cognate live journey at selected refs to close #120.

**Evidence:**

- crates/sea-forge-server/src/sfwp/assignment_binding.rs

- crates/sea-forge-server/src/lib.rs

- crates/sea-forge-server/tests/conformance_fde_scenarios.rs

- contracts/fde/README.md

- .agents/CURRENT_STATUS.yaml

- .agents/CURRENT_STATUS.md
