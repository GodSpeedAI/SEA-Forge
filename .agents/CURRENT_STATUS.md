# Current status

**Status revision:** 498

**Stage:** SLP blocked on one owner decision: the mapping table has no row for the agent-emitted plan family

**Summary:** Cognate #112 (closure completeness as a release invariant) and Workbench #49 (the first vertical) merged. The standing rule moved out of session-task-bindings into one shared seam applied per projection at registration, with nine projections declaring their authority-critical event types beside it and three conformance tests that fail when a registered projection is neither wrapped nor explicitly excused. Following the design, a legacy event now keeps its rows so an upgraded app keeps its bindings and workspaces while qualifying as nothing; claim and absent standing establish nothing and are counted. Two projections stay pending with their reasons in code. The finding worth carrying: OPERATOR_ONLY_POLICY_IDS was not denying agents anything, because the permissive default at the end of the policy chain answered instead, so an agent run could rebind its own Task; the refusal now happens where it denies. Default 12 stamps steering with the caller principal and discards a spoofed one. G3 verified by reading: task.contract.update already refuses while RUNNING and an existing test asserts it. Corrected and narrowed the same day: the operator-only refusal covers only the three governing-context capabilities, because the first version preempted the per-handler operator guard that buildPolicy documents as the fine-grained gate. The E2E test that prompted the look is environmental: it fails identically on pristine origin/main in a clean worktree and references none of the guarded capabilities. Full suite 157 pass, 1 fail (that test, pre-existing). Default 22 landed: workspace.select refuses a root that is or contains the data home. CI caught an over-broad first attempt of mine that refused overlap in both directions; the converse is not a hole because a contained world binds only the workspace, and the real-bubblewrap suite selects exactly that layout. The guard is one-directional now. 16 tests pass. Then two more defects the shards found once containment went green: a wrapped projection kept its inner version, so a checkpoint written before the rule would have been reused (the wrapper now composes a rule version, one line for all ten, with a conformance test); and J-CONTEXT-BUDGET selected the app home itself as its workspace, the layout default 22 forbids, so the fixture now selects a workspace beneath the home. The frontier is now reduced to release boundaries and one product decision, itemised in the record. Workbench #50 merged after containment went green. Then G1: reads fell through authority.check as not-applicable, so the filesystem.read grant the contract declares was never applied; decideRead now decides it under read.scope with a separate read.outside for escaping paths. No Cognate change was needed - tool.read is a capability the agent loop already routes through authority.check - which corrects the earlier note that G1 needed a release. Recorded the architectural finding that shapes the next slice: a type-only establishment declaration cannot express the design mapping table, because the same event type may come from a recording run or an agent run, and event.establish is decided with the caller in hand - so the producer-aware table belongs in the policy, where the wrapper needs no change. That is what lets the workbench and session-assignment-bindings projections leave PENDING_AUTHORITY, and it must precede the security-conformance battery. G1 landed (Workbench #51 merged 586d815f) after one flaky CI re-run. Then, verifying emitters before writing the producer-aware establishment rule, I found plan.mode.changed, plan.todos.updated and plan.review.requested are emitted by agent.coding - an agent run - while the settled mapping table has no row for the plan family and would deny it. Implementing the rule would therefore have refused every plan event and broken plan mode, so it was not implemented and nothing is broken. This needs an owner decision: add the row, or rework plan mode to record through the recording agent.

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

**Next:** Owner decision required: does the mapping table gain a row permitting agent runs to establish the plan family (recommended, on the evidence), or does plan mode record through the recording agent? Until then the producer-aware policy, the two pending projections and the containment battery cannot proceed.
