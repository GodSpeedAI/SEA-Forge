# R6 recon: Gauntlet, Cognate, Cognate Workbench, Horizon, NeatCode for verifiable recursive improvement

Date (UTC): 2026-12-04 15:50. Read-only. No checkout, edits, builds or tests. Reads, `git log`, `git branch -a` only.
Classification: Declared / Implemented / Integrated / Empirically demonstrated / Inferred / Unknown.
Paths are absolute. Repo HEADs observed: gauntlet (main, `task 23` P9 commit 4b8433d in history), cognate-workbench main `eab0dc2`, cognate `86fb45d1`, Horizon `cdf8066`, NeatCode `de9a0b9`.

## 0. Prior recon: verified and updated

- Prior recon (2026-11-19 gauntlet-prime-integration, 2026-12-03 agent-contextkernel-gauntlet-cep) still holds on the points checked: Gauntlet exposes a 5-rung ladder with `ModelJudgment` as last rung; `gauntlet improve` is a proposal-only optimizer with a gate; Cognate Workbench has a frozen criterion and a bounded search.
- New in this pass: the Cognate Workbench search is a real `experiment.round` capability (baseline vs candidate directory copy, retain/discard), not only a type. Prior recon did not list it.
- Correction: the `case.escalate -> gauntlet run` path (ticket `#122`, not `#145`) exists only on unmerged branch `ticket/122-gauntlet-escalate` (commit `f26636d`, "add optional operator Gauntlet escalation capability (#122)"). `cognitiveos/122-drop-gauntlet` removes it, and `52ee3fd` "drop unqualified Gauntlet escalation" is in that history. Main has no escalate module. Classification: Declared (docs) / Implemented only on unmerged branch.
- Ticket `#145`: grep for `#145` and `case.escalate` across `/home/sprime01/projects/sea-rs/{.agents,docs,crates}` finds no `#145` reference. The only escalation references are in `/home/sprime01/projects/sea-rs/.agents/reports/2026-12-02-godspeed-environment-convergence/design.md:27,55,162,210,223` and `recon-findings.md:36`, which cite `#122`. Classification: Unknown whether `#145` exists in SEA-Forge; not located here.
- Repo note: `/home/sprime01/projects/godspeed-growth/GLOSSARY-MAP.md` assigns Gauntlet to `GLOSSARY.md` and `.agents/specs/Core-spec.md`, Cognate to `GLOSSARY.md`, Workbench to `docs/glossary.md`, Horizon to `docs/glossary.md`. Glossaries were consulted through the map, not re-read in full.

## 1. Gauntlet (`/home/sprime01/projects/gauntlet`)

Role: contained execution with a verification ladder, run records, budgets and recovery. Not an authorization authority.

| Finding | Evidence | Class |
|---|---|---|
| Authority is an operator decision, not Gauntlet's. Only operators can raise blast radius or authority; agent roles cannot. | `/home/sprime01/projects/gauntlet/.agents/specs/Core-spec.md:1724` ("An agent role cannot lower a Unit's blast radius or authority; only an operator can raise it") | Declared |
| A Controlled Run Settlement is scoped to its Frozen Reference; "another authority may use it as evidence, then decide". | `/home/sprime01/projects/gauntlet/GLOSSARY.md:44` | Declared |
| Critic cannot authorize cross-cutting or irreversible tiers. | `/home/sprime01/projects/gauntlet/.agents/specs/Core-spec.md:1447`; `/home/sprime01/projects/gauntlet/docs/reference/error-catalog.md:42` (`CriticCannotAuthorizeTier`) | Declared, Inferred enforced (tests not run) |
| Verification ladder: 5 implemented rungs, positions mirror the spec's §14.2; `ModelJudgment` = position 10, "rung of last resort". | `/home/sprime01/projects/gauntlet/crates/gauntlet-app/src/verify/ladder.rs:19` (table), `:70-82` (`RungKind`), `:94` (`ModelJudgment => 10`), `:101` (`!matches!(self, ModelJudgment)` = non-deterministic) | Implemented |
| ModelRung is an AgentRunner-backed verifier role invocation (read-only permission set `perm-verify-readonly`, prompt `VERIFIER_PROMPT`), not a self-grading loop. | `ladder.rs:421-431` (`ModelRung`), `:478` (`LadderRung::new(RungKind::ModelJudgment, ...)`), `:482-500` (`impl Verifier for ModelRung`) | Implemented; Integrated via `p12_missing_is_not_passing.rs:1127` |
| Ladder refuses mis-labeled rungs at construction, and a rung failure is never silently escalated to a dearer rung. | `ladder.rs:166-230` (`LadderError`: `Empty`, duplicate position, mislabel, `RungFailed`) | Implemented |
| Run records, settlement, budgets, recovery exist as typed modules. | `gauntlet-app/src/settle/mod.rs:296` (`SettlementOutcome`), `control/controller.rs:178` (`BudgetShape`), `delegation/reconcile.rs:123` (`RecoveryAction`), `:148` (`RecoveryReport`), `gauntlet-domain/src/budget.rs:41` | Implemented |
| Optimizer produces proposals only; a candidate is a PENDING durable revision; no other write path. | `/home/sprime01/projects/gauntlet/crates/gauntlet-cli/src/improve_cmd.rs:4-10` | Declared + Implemented |
| `improve evaluate`: per task set, CONTROL (current config) and TREATMENT (candidate delta applied, `parent_run` set) through the real composed loop, same frozen reference; evaluation record written to the revision ledger. | `improve_cmd.rs:12-19`, `:597` (candidate delta as config overrides), `crates/gauntlet-app/src/promote/evaluate.rs:44-66` | Implemented (code path); end-to-end with a real model NOT verified in this pass |
| Candidate delta is a CONFIG DELTA only: `[{"key":"<§8.2 path>","value":...}]`, declared keys only, fail-closed on unknown keys. A skill body, prompt text or tool implementation is not a delta key. | `crates/gauntlet-app/src/promote/delta.rs:1-20`, `:56` (unknown key refusal) | Implemented |
| `improve promote` gate: eight §19.4 conditions (governance preserved, reference integrity, settlement access, rollback valid, regression suite, protected capabilities non-inferior, target metric improves by declared margin, payment acceptable). Failed => Rejected with reasons; missing evidence => Provisional, never promoted. | `crates/gauntlet-app/src/promote/gate.rs:1-55` (condition list), `:229` (`adjudicate`), `:210` (margin ≤ 10 000 bps); `improve_cmd.rs:20-22` | Implemented |
| Target metrics are LOWER-IS-BETTER economics: iterations per settlement, payment per settlement. No quality/accuracy metric in the typed vocabulary. | `crates/gauntlet-app/src/promote/metrics.rs:15-25` | Implemented |
| Honest recorded finding: no inert candidate config key can improve per-settlement economics on the current loop; the positive promotion path is not demonstrated on the real loop. | `docs/SELF-IMPROVEMENT.md` (section "The optimizer and the gate"); `crates/gauntlet-cli/tests/p9_self_improvement_containment.rs:1-12` (COR-1 composition note) | Empirically demonstrated (per the test's own note; not re-run) |
| Baselines A/B/C/D measurement exists with posture disclosure: fixture-scripted children, real port/composed loop; "NOT a frontier-model claim". | `/home/sprime01/projects/gauntlet/.agents/reports/baselines.json` (`_meta.posture_disclosure`); `crates/gauntlet-app/src/baseline/harness.rs:57-346`; `improve_cmd.rs:25` | Implemented; Empirically demonstrated for the fixture only |
| Could `gauntlet improve evaluate` run baseline vs candidate today? Code path exists; a candidate must be a §8.2 config key and must improve economics. A skill or prompt candidate cannot be expressed as a delta. | items above | Inferred from code (not run) |

Gauntlet cannot be the verifier for a skill or prompt change without a new delta type: its candidate surface is config keys, not skill/prompt artifacts.

## 2. Cognate SDK (`/home/sprime01/projects/cognate`) and Cognate Workbench (`/home/sprime01/projects/cognate-workbench`)

### 2a. Capability extension, versioning, activation, rollback

| Finding | Evidence | Class |
|---|---|---|
| Capability bundles: validate, register, materialize immutable version directory, prune beyond retention; activation is a separate tranche. | `/home/sprime01/projects/cognate-workbench/src/capabilities/capabilityBundles.ts:1-10` (scope header), `:211` (`materializeVersion`), `:255` export of `versionHashFor` | Implemented |
| Versioned activation and deactivation are recorded with `version: bundle.versionHash`. | `src/capabilities/capabilityRuntime.ts:505` (`capability.activated` with `version`), `:554` (`capability.deactivated`) | Implemented |
| GC rule: prune only versions unreferenced by activations, in-flight calls or running spawn-ledger processes. | `capabilityBundles.ts:87-91` | Declared + Implemented |
| Authority grants: operator root grant and sweep of expired grants. | `src/capabilities/authorityGrants.ts:19-20` (`OPERATOR_ROOT_GRANT_ID`), `:145` (`seedOperatorRootGrant`), `:157` (`sweepExpiredGrants`) | Implemented |
| Rollback of a capability version: there is no explicit "rollback to prior version" action found. Reactivation of a prior `versionHash` is possible only if the caller re-activates it. | grep of `src/capabilities/*.ts` for `rollback` finds none | Unknown whether a rollback surface exists; Inferred absent |
| Safe mode: boot-attempt counter and cleared event in the reducer only. No restore or rollback action is tied to it in the files read. | `src/workbench/reducer.ts:495-500` (`workbench.safemode.boot_attempted`, `workbench.safemode.cleared`) | Implemented (counter only) |

### 2b. Evaluation, critic and experiment

| Finding | Evidence | Class |
|---|---|---|
| Frozen criterion: once frozen, deep-frozen and hash-bound; revision needs a human authority. `executor != evaluator authority`. | `src/cognitive/criterion.ts:1-3`; `:30` (`freezeCriterion`), `:36` (`criterionIntact`), `:41` (`reviseCriterion(prior, next, authority)`) | Implemented |
| Bounded candidate search `experiment.round`: parent must equal the settled head; frozen criterion required; round budget enforced; candidate runs in a directory copy under an isolated local execution world; `applyArgv`, `scoreArgv` and `invariantArgv` are caller-supplied commands. | `src/capabilities/cognitive.ts:328-345` (handler), `:333` (no criterion => error), `:334` (parent not settled => error), `:335` (budget), `:340-342` (fork, register isolated world) | Implemented |
| Round decision: improved => retain; regressed or neutral => discard; invalid => escalate. The search never settles. | `src/cognitive/experiment.ts:46-51` (`judgeRound`), `:1-5` (header) | Implemented |
| Search eligibility: refuses unless criterion frozen, baseline settled, isolated candidate execution, a protected observer that can discriminate, disposable failures, budget ≥ 1, bounded scope. | `experiment.ts:28-44` (`searchEligibility`) | Implemented |
| Experiment status and rounds are facts in the case event log (`experiment.round.completed`). | `cognitive.ts:315` (`roundsOf`), `:319-325` (`experiment.status`) | Implemented |
| Test coverage for the search: `J-COG-search` test names "bounded rounds, discard/retain, no auto-settlement, recommendation without promotion". Not run in this pass. | `/home/sprime01/projects/cognate-workbench/test/J-COG-search.test.ts:20-21` | Declared by test name; Empirically demonstrated status unknown |
| The search's "observer" is a caller-supplied `scoreArgv` command. The protected observer is not a separate evaluator identity. | `cognitive.ts:328` (input shape) | Inferred |
| Critic / Verifier / Reviewer expert roles, with reviewer not inheriting the author's memory. | `src/experts/state.ts:52-54`; `src/experts/service.ts:143` | Implemented |
| Cognate SDK RLM contract mirrors Gauntlet's agent-runner port literal vocabularies (`rlm.providers|invoke|inspect|cancel`); no vendor names in the contract. | `/home/sprime01/projects/cognate/packages/runtime-api/src/rlm.ts:1-15` | Implemented (vocabulary mirror) |
| Child runs (`rlm.invoke`) bounded by spending ceilings; fail closed when missing. | `/home/sprime01/projects/sea-rs/.agents/reports/2026-12-02-godspeed-environment-convergence/design.md:223` | Declared (design) |

### 2c. `case.escalate -> gauntlet run`

- Only on unmerged `ticket/122-gauntlet-escalate` (see section 0). Main has no escalate capability. Classification: Declared; not Integrated.

## 3. Horizon (`/home/sprime01/projects/Horizon`)

| Finding | Evidence | Class |
|---|---|---|
| Identity classes P0, P1, P2, P3 are operation classes in a closed catalog; any unknown operation is PX and fails closed. P0 read; P1 reversible local work by Cognate local policy; P2 human session with A3-UV evidence; P3 externally binding, separation of duty among requester/approver/executor. | `/home/sprime01/projects/Horizon/contracts/identity/v1/operations.yaml` (`class_defaults` at lines ~60, 72, 87, 104); `src/contracts/identity/manifest.ts:1-20`, `:18` (`IDENTITY_CLASSES`), `:35` (`GOVERNED_CLASSES = P2,P3`) | Declared + Implemented |
| The approval inbox is a pure presentation of SEA-Forge's `authority_approvals`; Horizon never approves or infers an approval. | `src/domain/approval-inbox.ts:1-12`; `src/adapters/sea-forge-case.ts:201-203` (`DecisionChoice`, `decide`) | Implemented |
| Panel answers: an answer waits until the agent routes it, or the person stops waiting; state is stored once. | `src/capabilities/panel-answers.ts:1-8`, `:26` (`PanelAnswer`), `:251` (`AskShape`) | Implemented |
| Panel primitives: `Panel`, `PanelBlock` with question items; decision cards with preview. | `src/ui/desk/panels-model.ts:16-22`; `src/ui/surface2/panel-blocks.ts:18-77`; `src/ui/desk/model.ts:93-116` | Implemented |
| Discrimination and evidence frame for RealityTrace verifier runs: a run is `known_0`, `known_nonzero` or `undefined`; admissible only if started after execution and inside the window; "expected outcome already holds before acting" refusal. | `src/domain/expectation.ts:245-259` (`VerifierEvidence`), `:260-265` (`DiscriminationDecision`), `:273-279` (`EvidenceFrame`), `classify` below it | Implemented (three-valued evidence model) |

Horizon can present an unresolved claim plus evidence and a decision today through the panel/ask primitives and the approval inbox. It has no native experiment-candidate or promote/reject object: a candidate would be a panel block plus a SEA-Forge authority decision. Classification of "present an experimental candidate and a promote/reject decision": Inferred feasible; no code path for a candidate type found.

## 4. NeatCode (`/home/sprime01/projects/NeatCode`)

| Finding | Evidence | Class |
|---|---|---|
| What it is: a software-engineering skill (judgment) for coding agents, published as npm `@godspeedai/neatcode` v1.2.0. Verbs: review, audit, restructure, study, harden. Not a tool that executes candidates. | `package.json` (`description`); `skills/neatcode/SKILL.md`; `skills/neatcode/references/verbs/*.md` | Implemented |
| Evidence discipline: "A claim about the code is only as good as the thing that supports it"; three claim states (verified/unverified/assumed style). | `skills/neatcode/references/evidence.md` (lines 1-12) | Declared |
| Verification capture: runs checks, records exit status (passed/failed/timeout/not-run), condenses output. Records "ran / did not run" as fact. | `lib/verify.mjs:1-5` (purpose), `:23` (`runCheck`), `:41-42` (status `passed`/`failed`), `:48` (`runChecks`), `:56` (`discoverChecks`) | Implemented |
| Change envelope with scope modes and validation. | `lib/envelope.mjs:18-35` (`buildEnvelope`), `:150` (`validateEnvelope`) | Implemented |
| Whether it can serve as a verifier: it encodes review judgment, with deterministic check capture. It is not an independent evaluator with a frozen criterion, and it does not compare a baseline with a candidate. | items above | Inferred: usable as a rubric and check capture, not as an authority |

## 5. Minimal end-to-end "baseline vs candidate skill" experiment, existing mechanisms only

Closest existing pattern: Cognate Workbench `experiment.round` (2b) for a source-tree candidate, with Gauntlet `improve evaluate` for config candidates.

Steps that exist:
1. Bounded objective and frozen criterion: `criterion.freeze` (Cognate, `cognitive/criterion.ts:30`).
2. Baseline: settled head (`world.settle`), or Gauntlet `improve baseline` for fixture legs.
3. Candidate in isolation: `experiment.round` copies the source into a directory and applies `applyArgv`.
4. Independent scoring: caller-supplied `scoreArgv` under an isolated world (`cognitive.ts:340-342`).
5. Accept/reject: `judgeRound` retain/discard (`experiment.ts:46`).
6. Authority: no automatic promotion; `reviseCriterion` needs a human authority; Horizon P2/P3 approval via SEA-Forge.
7. Rollback: reactivation of prior bundle version (`capabilityRuntime.ts:505`), no named rollback action.

Missing pieces, precisely:
- M1. A skill/prompt/tool artifact type as a candidate target. Workbench `experiment.round` takes a source tree (any change is possible, so a skill file works if it is a file in `sourceRoot`), but there is no skill-version identity bound into the round or criterion. Gauntlet candidates are config keys only (`delta.rs:1-20`).
- M2. Regression check against a protected set. Workbench `invariantArgv` is optional (`cognitive.ts:328`); Gauntlet's regression arm requires `--regression` tasks. Neither is wired to a skill-change experiment by default.
- M3. Independent evaluator distinct from the executor for an LLM-judged criterion. Gauntlet ModelRung exists (`ladder.rs:421-500`), but no Workbench call path to it was found on main. Gauntlet's own baseline posture is scripted children.
- M4. Repeated-trial statistics (paired comparison, McNemar-style, abstention accounting). Not present in Workbench or Gauntlet gate code; the `decisions.yml` evidence shows it was done by hand in the godspeed-bounded-judgment experiment (see section 7).
- M5. Rollback by name. Bundle versions exist; a rollback action that re-points activation to a prior version and records it was not found.
- M6. Gauntlet evidence-to-Workbench link. `case.escalate` is only on the unmerged `#122` branch (section 0).

## 6. Redundancies (with evidence)

- R1. Two candidate/experiment models: Gauntlet `improve` (CandidateRevision, config delta, 8-condition gate) and Cognate Workbench `experiment.round` (ExperimentRound, retain/discard). Both have baseline, candidate, and a decision. Gauntlet `crates/gauntlet-domain/src/capability.rs:316` (`CandidateRevision`) vs Workbench `src/cognitive/experiment.ts:9` (`ExperimentRound`).
- R2. Two capability-version records: Gauntlet `capability.rs` (`CapabilityStatus` Provisional/Promoted/Revoked, `:~280-310`) and Workbench `capabilityRuntime.ts:505` (`capability.activated` with `version`). Different state machines for the same concept (promoted capability).
- R3. Two run/evidence formats: Gauntlet settlement and run records (`settle/mod.rs:296`) vs Workbench case events (`experiment.round.completed`) vs Horizon `VerifierEvidence` (`expectation.ts:245`). Same facts (exit code, argv, timing, ledger position) in three shapes.
- R4. Two grant/authority mechanisms: Workbench `authorityGrants.ts` (operator root grant, expiring grants) vs Horizon identity classes P0-P3 with SEA-Forge approvals (`approval-inbox.ts:1-12`). The Workbench design commit `328e851` states its per-agent grants are "a local enforcement layer, no second identity or consequential-delegation authority" (commit message, cognate-workbench git history), so the overlap is declared as intentional, not reconciled in code.
- R5. Two "critic" concepts: Gauntlet `ModelRung`/critic role (`ladder.rs`, `critic_deny_set` in `compose.rs:788`) and Workbench critic expert (`experts/state.ts:52`). Overlapping; no shared definition found.
- R6. NeatCode verification capture (`lib/verify.mjs`) vs Gauntlet check runner: two check runners with the same passed/failed semantics.

## 7. Gauntlet self-improvement history (added scope)

### 7.1 Gauntlet's own self-improvement loops

- Gauntlet self-improvement is governed by spec §19 and §23.3. Declared: `docs/SELF-IMPROVEMENT.md:1-40` (two stores: developmental memory append-only; capability ledger promoted only by governed promotion). Declared: `docs/explanations/governed-self-improvement.md:1-30` (I7: "the active system never moves its own ruler and then claims improvement").
- Git history: the self-improvement work is the P9 unit, `4b8433d task 23: process optimizer + self-improvement gate (P9) — candidate revisions only, earned promotion`. Dogfooding is disclosed as partial: "this repository's own tasks were orchestrated by the Prime-Agent harness, not by `gauntlet run`" (`docs/SELF-IMPROVEMENT.md`, Dogfooding section). Implemented; Integrated only partially.
- The `ALL-EIGHT` promotion gate and the COR-1 composition note mean no positive promotion has been demonstrated on the real loop (`p9_self_improvement_containment.rs:1-12`). Empirically demonstrated for the negative path only.

### 7.2 Verification ladder and ModelJudgment

- Ladder and ModelJudgment: section 1 (`ladder.rs:19`, `:70-101`, `:421-500`). Implemented.

### 7.3 The Stage 1 "+0.30" experiment: where it lives and what it found

The experiment is in sea-rs, not Gauntlet. Gauntlet has no `frozen criterion (>= 0.1)` artifact; `grep` for "Stage 1 criterion" and "0.1 improvement" in gauntlet finds none. Evidence:

- Preregistration (frozen before any provider call): `/home/sprime01/projects/sea-rs/.agents/preregistrations/godspeed-bounded-judgment-T18.prereg.yaml`, `success_criterion_stage1` block. Criterion: "Condition B improves non-abstaining accuracy by >= 0.1 over condition A for at least one provider, AND the improvement is not solely on trivially-classifiable rows, AND teeth pass." Frozen sha256 `cd2ff459ef1f81f5eca13889657de68f72a4c45fe69cd8901cdb9109c2704b26` (recorded in the decisions.yml T18 prereg-frozen entry, ~line 1295-1300; entry id not read). Classification: Empirically demonstrated (frozen artifact exists).
- Runner: `/home/sprime01/projects/sea-rs/.agents/evidence/godspeed-bounded-judgment/T18/run_paired.py`.
- Initial report: `/home/sprime01/projects/sea-rs/.agents/evidence/godspeed-bounded-judgment/T18/paired-report.yml` (DeepSeek A 0.50 -> B 0.80, +0.30, 8 corrections, 0 regressions; Muse A 0.12 -> B 0.25, +0.13, 5 corrections / 2 regressions; Muse abstention 0.68). This is the source of the "+0.30" figure.
- Decision log: `/home/sprime01/projects/sea-rs/.agents/evidence/godspeed-bounded-judgment/decisions.yml`:
  - D-2026-09-18-T18-02 (~line 1365): initial result, "H_REPRESENTATION SUPPORTED", "STAGE 1 AUTHORIZES STAGE 2".
  - D-2026-09-18-T18-03 (~line 1381): exact paired McNemar, fresh-to-fresh. The "+0.30" compared PERSISTED condition-A answers (0.50) with FRESH condition-B answers; fresh condition A scored 0.80. Correct result: DeepSeek 0 corrections / 2 regressions (one-sided p = 0.25); Muse 2 corrections / 9 regressions (p = 0.033, wrong direction). "H_REPRESENTATION is NOT SUPPORTED... Do not proceed to Stage 2."
  - D-2026-09-18-T18-04 (~line 1478): settled-negative-result; teeth disposition; A re-acquired fresh in the same session.
- So the premise "DeepSeek +0.30 with zero regressions" is the superseded cross-session figure. The corrected within-session result is a negative (not significant for DeepSeek; significantly worse for Muse). Classification of the corrected result: Empirically demonstrated.
- Muse "improved from a low base with high abstention": true of the superseded figure (A 0.12 -> B 0.25, abstention 0.68, `paired-report.yml`). It was also a 2-regression/9-regression result in the corrected analysis.

### 7.4 Method, step by step (what the experiment did)

1. Baseline: T16 undifferentiated representation (condition A). Persisted answers (`T16/expanded-round/provider-raw-results.json`) were the first reference, later superseded by fresh A in the same session (T18-03/T18-04).
2. Frozen criterion before any provider call: prereg frozen with sha256 (T18 prereg `frozen_before: "any provider call"`).
3. Independent evaluation: a separate provider leg (DeepSeek via ClinePass, Muse contributor-free) answers the same judgment question; scoring against mapped truth.
4. Regression check: paired per-row corrections and regressions (`T18` prereg `paired_comparison`). The McNemar analysis (T18-03) is the regression test that overturned the initial result.
5. Parser corrections: T16 round-2 to round-3 scoring defects were preserved as failed and corrected under a "harness correction round" (decisions.yml around lines 955-972: parser validated against the wrong vocabulary; truth mapping corrected). Classification: Empirically demonstrated.
6. Guards against post-outcome relabeling: addenda are append-only and frozen before re-judgment (T21 addendum-2 frozen before T23 round-2 re-judgment, decisions.yml ~1500-1520); round-1 records untouched; a post-hoc addendum is disclosed (decisions.yml ~1641: "post-hoc construction of addendum-3 disclosed and recorded"); an outcome is not rewritten (T16 `t16-outcome.yml` states "round-5 ... supersedes the round-4 outcome" and keeps the superseded record).
7. Teeth: shuffle tooth executed and failed at one point; label-removal, random-role, case-identity teeth were not implemented after the McNemar result made them moot (decisions.yml T18-04).

### 7.5 What is reusable as a generic experiment pattern

Reusable (Implemented in sea-rs evidence practice, not as code):
- Frozen prereg with sha256 before any call, and an append-only addendum for each change (`prereg-check` pattern: `/home/sprime01/projects/gauntlet/scripts/prereg-check.sh`, read-only recomputed hash). Classification: Implemented (script exists in gauntlet; sea-rs equivalent `scripts/fde-anchor.sh`, `scripts/fde-claim-ledger.py`).
- Fresh-to-fresh paired comparison with exact McNemar and a corrections/regressions table.
- Superseded outcomes kept as preserved records; the outcome record names what it supersedes (`t16-outcome.yml`).
- Narrowing the claim when the criterion is not met (T16 letter C; "no binary verdict").

Not yet reusable as code: the paired runner is per-experiment Python; the McNemar and teeth logic is not in a shared module.

## 8. Missing pieces for a generic "baseline vs candidate skill" loop (summary)

1. Candidate artifact type that covers skill/prompt/tool/verifier/harness (Gauntlet delta is config-only; Workbench round is source-tree).
2. Frozen criterion that names protected regression and held-out sets (Workbench `invariantArgv` optional; Gauntlet `--regression` required).
3. Independent evaluator with a separate identity, wired to ModelRung or to an external judge, plus abstention accounting.
4. Paired statistics (McNemar/CP intervals) as a shared function, not per-experiment Python.
5. Rollback by name (re-point activation to a prior version, recorded).
6. `case.escalate` link Workbench -> Gauntlet on main (exists only on unmerged `#122` branch).
7. A common evidence record shape across Gauntlet settlement, Workbench experiment round, and Horizon VerifierEvidence (R3).

## 9. Unknowns

- U1. Whether `#145` exists in SEA-Forge (not located).
- U2. Whether any real model-judged Gauntlet `improve evaluate` run has been executed end to end (not verified; no runs in this pass).
- U3. Whether Workbench `J-COG-search` passes on main (not run).
- U4. Whether a rollback surface exists in the Workbench capability runtime beyond activate/deactivate (not found).
- U5. Whether `ticket/122-gauntlet-escalate` should merge; a separate decision.

## 10. Evidence index (short)

- Gauntlet: `gauntlet/crates/gauntlet-app/src/verify/ladder.rs:19,70-101,421-500`; `promote/gate.rs:1-55,210,229`; `promote/delta.rs:1-20,56`; `promote/metrics.rs:15-25`; `crates/gauntlet-cli/src/improve_cmd.rs:4-25,597`; `docs/SELF-IMPROVEMENT.md`; `docs/explanations/governed-self-improvement.md`; `scripts/prereg-check.sh`; `.agents/reports/baselines.json`; `.agents/specs/Core-spec.md:1447,1724`; `GLOSSARY.md:44`.
- Cognate Workbench: `src/cognitive/experiment.ts:1-59`; `src/cognitive/criterion.ts:1-41`; `src/capabilities/cognitive.ts:315-345`; `src/capabilities/capabilityBundles.ts:1-10,87-91,211`; `src/capabilities/capabilityRuntime.ts:505,554`; `src/capabilities/authorityGrants.ts:19-157`; `src/workbench/reducer.ts:495-500`; `src/experts/state.ts:52-54`; `src/experts/service.ts:143`; `test/J-COG-search.test.ts:20-21`.
- Cognate: `packages/runtime-api/src/rlm.ts:1-15`.
- Horizon: `contracts/identity/v1/operations.yaml` (class_defaults); `src/contracts/identity/manifest.ts:1-35`; `src/domain/approval-inbox.ts:1-12`; `src/capabilities/panel-answers.ts:1-8,26,251`; `src/domain/expectation.ts:245-279`.
- NeatCode: `skills/neatcode/SKILL.md`; `skills/neatcode/references/evidence.md:1-12`; `lib/verify.mjs:1-56`; `lib/envelope.mjs:18-150`.
- sea-rs experiment: `.agents/preregistrations/godspeed-bounded-judgment-T18.prereg.yaml`; `.agents/evidence/godspeed-bounded-judgment/T18/{paired-report.yml,run_paired.py}`; `.agents/evidence/godspeed-bounded-judgment/decisions.yml` (~lines 955-972, 1300-1520, 1641, 1822-1835); `.agents/evidence/godspeed-bounded-judgment/T16/t16-outcome.yml`.
