# Current status

**Status revision:** 500

**Stage:** SLP slice 9-11: producer table transcribed (Workbench #52), the workbench projection gated, run.started stamped (Cognate #113)

**Summary:** The owner resolved the plan-family gap: agent.coding may establish the four plan types directly, enumerated, scoped to planning context, and proven not to leak into task contracts or approvals. ESTABLISHING_PRODUCERS now maps each event type to the agents that may establish it and the policy compares against the run agent the runtime recorded. Three of my classifications were wrong and each was caught by a refused event, not by review: the plan types come from agent.coding, harness.session.recorded from agent.harness, and the capability-lifecycle and grant families from the recording run. The workbench projection, 64 types, is now gated; the lifecycle recorder - the one store.commit outside the append seam - stamps enforcement so the system recorder has an authority context; and run.started is stamped in Cognate so the last pending projection can be wrapped after a release. Logged one observed debt: J-CAP-suspend's resume-while-draining case asserts a race it never awaits, which is why it fails intermittently in CI and passed on every local run; a retry would hide a real regression, so the fixture needs a deterministic in-flight signal instead. Workbench #52 was re-cut to re-run the shard.

**Verified:**

- Workbench: tsc clean; 13 tests in test/slp-authority.test.ts including three conformance tests
- J-WB-steering: 2 pass, including an adversarial steer that spoofs an agent origin and is stamped operator
- J-TASK-session-scope: 5 pass — the binding still establishes end to end with the wrapped projection
- the operator-only finding reproduced: before the fix authorize returned the permissive default for an agent principal invoking session.task.bind
- E2E-case-assignment-handoff fails identically on a clean origin/main worktree (exit 1, 65s, waitFor timeout) — environmental, not caused by this work
- Workbench full suite: 157 pass, 1 fail (that test)
- default 22: containsDataHome unit-verified in both the refused and the deliberately-allowed layouts, including the fixture layout the containment job rejected
- test/slp-authority.test.ts: 17 pass, including the rule-version guard
- J-CONTEXT-BUDGET-billing: 3 pass after the fixture correction
- containment (linux) green on the commit that narrowed the guard
- Workbench #50 merged ec7f0100 with every check green, containment included
- G1: 19 tests in slp-authority plus an end-to-end assertion in J-WB-protected-evidence that a read is decided under read.scope; J-WB-steering and J-TASK-session-scope 7 pass
- Workbench #51 merged 586d815f (G1 read gate) with all checks green; one shard flaked on a scheduler-expiry timing test and passed on re-run, and passes 7/7 locally twice
- emitter verification: plan.mode.changed at agentCoding.ts:580,587; plan.todos.updated at :773; plan.review.requested at :785
- slp-authority 24 pass with the producer table, the plan-scope proofs and the accounted-for conformance rule
- J-CAP-suspend and J-CAP-mcp 34 pass with the workbench projection gated
- eight-suite sweep 27 pass / 6,345 assertions: J-WB-protected-evidence, J-WB-review-gate, J-WB-task-contract, J-E-plan, J-TASK-session-scope, J-CAP-reload, J-CAP-prerequisite, J-CAP-safemode
- Cognate event-authority 12 pass with the run.started standing assertion

**Limits:**

- REL-01 open until 1.0.0 ships under ADR-018
- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.
- Worker-environment server-test failures on the remote worker (no Postgres, no git repo): conformance_m16 (5), file_effect_observation (1), security_acceptance_v1 (1); CI covers them.
- The proof reaches the MMR peak, so a verifier also needs proof.mmr (peaks, leaf_count) to bind it to the signed checkpoint root; ledger inclusion alone does not reach mmr_root.
- Horizon publication (slice 3 of #190) is what flips sea_forge.authority_decision to published; until then a governed Horizon runtime still refuses to start.
- Without ledger_signing, authority_request answers proof_unavailable and Horizon refuses; the released 0.7.0 binary needs the installer to set it (slice 3).
- #166: A/A attempt 2 stopped fail-closed (outcome=unresolved basis=usage_unknown) at 55 of 120 runs on the 5-hour limit; another run needs owner go-ahead.
- Cognate#102 carries a byte-identical copy of the golden vector; it is unchanged through round 2.
- #166 contract is frozen as contract:7572d5e1... (2026-12-06).
- Horizon's governed start stays refused until slice 3 of #190: sea_forge.authority_decision is still specified_not_published at contracts/identity/v1/external-interfaces.json:36.
- The stager does not render ledger_signing (scripts/gateway-setup.ts:386), so the 0.7.0 reinstall needs the manual server.yaml step in OWNER-STEPS-gateway-0.7.0.md.
- Cognate does not allow GitHub auto-merge: #103 and #104 must be merged by hand once green.
- Dependabot rebases for #132/#131/#126/#125 were requested; a rebased bump that needs code changes must not be merged blind.
- cargo-deny resolves advisories at run time, so a newly published advisory turns main red without any code change; the gate is only as current as the advisory database at the moment it runs.
- #131 and #126 are auto-merge armed but BEHIND/BLOCKED until this lands and they are updated again; #132 (compatible-minor) is still DIRTY with 9 failing checks and was never regenerated by dependabot.
- Five defaults await the owner's ruling (rows 8, 12, 22, 23, 24); the design is not settled until they are ruled on.
- The six settlement conditions in the design have not been run; each is a gate, and the security claim is unproven until they pass under effective containment.
- This revision records a design only. No mechanism, guard, projection change or containment admission is implemented by it.
- SLP implementation: no settlement condition is satisfied. The standing mechanism exists but no projection uses it, so an emitted claim can still establish state.
- Nothing in this workstream is verified under effective containment; a passing unit test must not be read as the security property.
- Cognate-Workbench #41 is DIRTY and touches operatorGuard.ts, safeMode.ts, types.ts and server.ts, the files later slices need. Reconcile with it, never overwrite it.
- SLP slice 2: optionality is not yet an enforcement guarantee. Without the admission check the next slice adds, a governed host could run unenforced by silence.
- The append-path bypass test does not exist yet, so coverage is asserted by one guard rather than proven structurally.
- SLP: the structural append-path bypass test is still not written; coverage rests on one guarded chokepoint plus a fail-closed default, which is not the same as a test that detects a new bypass path.
- SLP: no projection refuses a claim yet, so a persisted claim can still establish state. The vertical proof through sessionTaskBindings is blocked on a Cognate release, not on design.
- SLP settlement: no condition is satisfied and nothing is verified under effective containment.
- The Workbench vertical is implemented but not yet verified: it cannot typecheck or run until the Cognate pin moves to 0.14.0, which requires the publish to finish.
- cognate-store-memory@0.14.0 does not exist on npm, so the Workbench pin cannot install and the vertical cannot be verified.
- The Workbench vertical branch feat/slp-standing is unpushed, unmerged and unverified by design: merging unverified authority code would be worse than leaving it clearly parked.
- Workbench #49 is a draft for review; the vertical is verified at the projection and policy seam but not end to end through a governed server boot, and not under effective containment.
- Cognate #112 is awaiting CI; auto-merge is disabled in that repository so it must be merged manually.
- Two authority-critical projections remain pending with stated reasons: session-assignment-bindings (folds run.started, a runtime-owned write outside append with no standing) and workbench (surface not yet enumerated).
- Default 12 records provenance but the presentation half — never showing an agent steer as operator instruction in the UI — is not implemented.
- Default 22 verifies the predicate, not the end-to-end refusal under a contained world; that belongs with the containment battery.
- read.scope and default 23 need a Cognate ActionPolicy/ProjectionRunner change and therefore a release and a pin bump.
- Producer-aware establishment is NOT implemented: it would refuse the agent-emitted plan family, which the mapping table does not cover.
- session-assignment-bindings is still unwrapped: it needs Cognate #113 released and the pin bumped.
- A literal grep is not an emitter census: loop-driven emissions and test helpers were missed and only an actual refused event found them.
- J-CAP-suspend:113 is intermittently red in CI for a fixture race, recorded in OBSERVED_DEBT; it is not caused by the authority work and passed on re-run.

**Next:** Merge Workbench #52 and Cognate #113, release Cognate, bump the Workbench pin, wrap session-assignment-bindings (which empties PENDING_AUTHORITY), then default 23 in the same release train, then the security-conformance battery under effective containment.
