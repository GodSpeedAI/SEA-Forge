> **Historical (pre-review working hypothesis).** Superseded by `design.md`; see `README.md` for the order of authority. Do not implement from this file.

# Verifiable recursive improvement: grounded synthesis (pre-review working hypothesis)

*   **Author:** Sam Prime (brainstorm run by Claude Opus 5.5; recon and research by Haiku subagents)
*   **Date:** 2026-12-04
*   **Status:** Working hypothesis for the EGM brainstorm, Step 1. Not yet reviewed by Goldfish
    reviewers. Nothing in any repository was changed.
*   **Evidence base:** `recon/R1`–`R10` (components, environment, tickets, canon, RuVector) and
    `recon/M1`–`M5` (mechanism extraction from the research). Owner decisions are in
    `DECISION-LOG.md`. Claims below cite the recon file that carries the file:line evidence. One
    finding (section 3.1) was re-checked first-hand.
*   **Classification legend:** Declared (docs only) · Implemented (code exists) · Integrated (wired
    and invoked) · Demonstrated (tests or recorded runs) · Inferred · Proposed · Unknown.

--------------------------------------------------------------------------------

## 1. What the investigation found, in seven sentences

1. **The improvement loop is not missing. It is built seven times and closed nowhere.** SEA-Forge
   has a promotion saga with rollback, Gauntlet has an eight-condition promotion gate, SWE_SEED has
   a gated skill proposal with a rollback plan, Workbench has a baseline-versus-candidate
   experiment round, RealityTrace has diagnose-and-propose, GodSpeed-Agent has learning-proposal
   events, and sea-rs has a working preregistration discipline. None of them hands its result to
   the next one.
2. **The best existing evidence of verification discipline is a self-correction.** The T18
   bounded-judgment experiment first reported "+0.30, zero regressions", then a fresh paired
   re-test reversed it (DeepSeek 0 corrections / 2 regressions; Muse 2 / 9), the claim was narrowed
   and Stage 2 was not authorized. That procedure (frozen, hashed preregistration; append-only
   addenda; fresh paired comparison; superseded outcomes kept) is the pattern to generalize.
3. **There is a live fail-open defect at the centre.** SEA-Forge's local `settle()` accepts a
   completed run whose settlement criteria are empty. Completion becomes settlement whenever no
   criterion was declared (section 3.1).
4. **Verification-contract semantics exist but are scattered across four schemas and four outcome
   vocabularies.** No one record holds them, and the words do not agree.
5. **Evidence is being captured and not consumed.** About 48,600 agent-event observations sit in
   RealityTrace; the drainer stalled on 2026-12-02 with roughly 32,000 pointers queued; nothing
   reads RealityTrace verdicts back into skills, tools or verifiers.
6. **The canon already has most of the words.** Intention is a frozen evaluative contract;
   settlement is evidence-warranted status plus authorized disposition; residue, developmental
   memory and earned compression exist. "Verification contract", "experiment", "rollback" and
   "demotion" have no canonical term.
7. **Every research mechanism worth keeping can be realized with fixed-weight models and existing
   components**, provided one thing is enforced that none of the papers enforces well: the
   evaluator and the promotion criteria sit outside the reach of the improving agent.

The consequence: the remaining work is mostly convergence, one fix and wiring, not new machinery.

--------------------------------------------------------------------------------

## 2. Grounded capability inventory (deliverable A)

### 2.1 By function

| Function | What exists | Where | Status |
|---|---|---|---|
| Authority, decision, SoD | SEA-Forge authority decides governed operations; THOTH answers carry "confers no execution authority"; manager loop acts only through `propose_item` | `crates/sea-forge-thoth/src/service.rs:303`; R2 | Implemented, Demonstrated (tests) |
| Criteria frozen at decision | CEP path binds criteria into the allow decision and refuses a changed criterion at settlement | `crates/sea-forge-authority/src/cep.rs:1073-1079`, `:2175-2181`; R2 | Implemented, Demonstrated |
| Three-valued obligation settlement | `cep/obligation.rs:250-308`; judge vocabulary supported / contradicted / inconsistent / unresolved; discrimination-run obligation; RealityTrace corroboration | R2, R5 | Implemented |
| Settlement receipt | `SettlementReceipt` at `cep.rs:1495` with a server consumer (correcting earlier recon) | R2 | Implemented |
| Promotion with rollback | WP-22 saga `Begin/Freeze/Pin/Stamp/Complete/Rollback`; `Presence {Absent, Match, Mismatch}`, sticky "uncertain" terminal | `crates/sea-forge-case-runner/src/promotion.rs:33-66, 495-499`; `tests/promotion_saga.rs` | Implemented, Demonstrated |
| Promotion gate (evaluation conditions) | Gauntlet `improve promote`: governance preserved, reference integrity, settlement access, rollback valid, regression suite, protected capabilities non-inferior, target metric improves by declared margin, payment acceptable. Missing evidence gives Provisional, never promote | `gauntlet .../promote/gate.rs:229`; R6 | Implemented; positive path not demonstrated |
| Skill proposal shape | SWE_SEED `SkillProposal {observed_problem, evidence, proposed_behavior, evals, rollout_plan, rollback_plan, validation}`; `validate_proposal` requires all; `promotion_gate` | `swe-seed-core/src/learning/proposal.rs:62`, `adaptation.rs:226`; `tests/learning_loop.rs` | Implemented, Demonstrated; not wired to CEP |
| Baseline-versus-candidate round | Workbench `experiment.round`: directory copy, frozen criterion, retain/discard | `cognate-workbench src/cognitive/experiment.ts:46-51`; R6 | Implemented |
| Preregistered experiment discipline | Frozen prereg with sha256, append-only addenda, fresh paired McNemar, superseded outcomes kept | `sea-rs/.agents/preregistrations/godspeed-bounded-judgment-T18.prereg.yaml`; `.agents/evidence/godspeed-bounded-judgment/T18/paired-report.yml`; `gauntlet/scripts/prereg-check.sh` | Demonstrated (one study) |
| Expectation before observation | RealityTrace `question.declared`, `threshold.declared` strictly before observation; residuals; `diagnostic enumerate/settle/propose` (repair or model-revision proposal; settle needs four conditions) | `sxr-cli/src/main.rs:479-520`, `commands.rs:2062, 2286, 2407`; ADR-005; R4 | Implemented |
| Operational telemetry | TokenEconomizer hooks → spool → `realitytrace` agent-event/v1 (tool status, exit code, usage tokens, injection overhead) | `~/.agents/lib/te-rt/tap.py`, `drain.py`; R1, M5 | Integrated, Demonstrated (~48.6k events); drainer stalled since 2026-12-02 |
| Developmental events | GodSpeed-Agent E9/E10: `SettlementRecorded`, `CapabilityUpdated`, `RepetitionPlanned`, `LearningProposalCreated`, `CoherenceBreakDetected`, fail-closed write gate; `horizon_reviews.rejected_candidates` | `godspeed_nav/developmental_memory.py:294-474`; R4 | Implemented, tested; no production caller |
| Context assembly | Context Kernel packets with citations, completeness and content hash; not persisted | R4 | Implemented |
| Formal projections | DomainForge Lean and TLA+ generated and CI-gated (Lean sorry-free; unsupported policies become `sorry` stubs); `build_verification_contract` emits only a work-request envelope | `domainforge-core/src/application/verification_contract.rs`; R5 | Implemented, Integrated in CI |
| Capability calibration | CEP RFC-0001 on unmerged `origin/rfc/capability-calibration` @ `1e4b523` (PR #5): Rasch-referenced binary logistic, MLE with separation check, Wald SEs, dispositions qualified / unsuitable / unsupported / descriptive_only; held-out assessment not implemented; synthetic data | R5 | Implemented on a branch, not merged |
| Capability versioning | Workbench capability bundles with versioned activation and deactivation; no named rollback action | `capabilityRuntime.ts:505, 554`; R6 | Implemented |
| Cross-CLI agent home | `~/.agents` manifest + `agy-sync` reconciler projects MCP servers, skills, hooks into Claude, Codex, Antigravity, OpenCode, Cline and others | R1 | Integrated; drift reported for graft |
| Operator decision surface | Horizon P0–P3 identity classes, approvals via SEA-Forge, three-valued evidence model in `src/domain/expectation.ts:245-279`; no candidate or promote/reject object | R6 | Implemented |
| Derived index | RuVector: vector (HNSW), graph layers, Postgres extension (PG 14–17); used in edgeai/setup-jetson (Jetson smoke passed), optional sidecar in godspeed_agent, adapter in cognate; pgvector 0.8.5 works on pg0 (PG 18) today | R10 | Mixed: Integrated in edgeai only |
| Verification tools on this host | cargo-nextest, cargo-mutants 27.1.0, proptest (25 manifests), insta, loom, gitleaks, realitytrace 0.3.0. Absent: Lean, TLA+, Z3, Kani, Semgrep, CodeQL | R1 | Present / absent |
| Models and compute | WSL: remote providers, 6 cores, 7.9 GB RAM, no GPU. Jetson AGX Orin 62.8 GB: `jetson-llama-swap.service` (enabled, active since 2026-12-01) from `~/projects/edgeai/vendor/llama-swap`, llama.cpp `llama-server`, plus `orinfer` proxied through it; OpenAI-compatible `/v1/models` reachable from WSL over the tailnet (17 ids, no API key: the tailnet is the only boundary). Chat/coder (Qwen3.8-27B IQ3_S ~8.4 tok/s; Qwen3.6-35B-A3B MoE 30–35 tok/s; Flash Next ~48 tok/s), Gemma-4 E4B, Qwen3-Embedding-0.6B and Qwen3-Reranker-0.6B always resident. No GodSpeed component is configured to use it. WSL edgeai checkout (dev @ 8f39b85) drifts from the Jetson (main @ 3182b55) | R1, R11 | Integrated on the Jetson; not integrated with GodSpeed |

### 2.2 Behaviours possible today without any new code

- A governed case whose CEP criteria are frozen at decision and cannot be changed at settlement.
- Three-valued settlement of obligations with RealityTrace corroboration.
- A baseline-versus-candidate round in Workbench under a frozen criterion.
- A preregistered, hashed, paired experiment run by hand (the T18 procedure).
- A saga-managed promotion with rollback in SEA-Forge.
- Projecting a skill change into every CLI through `~/.agents` and `agy-sync`.

What is not possible today: any of these handing its output to the next.

--------------------------------------------------------------------------------

## 3. Verification and settlement (deliverable C)

### 3.1 The fail-open defect (verified first-hand, by reading; not executed)

`crates/sea-forge-settlement/src/lib.rs` at HEAD `188a823b`: for `ExecutionStatus::Completed`
(lines 101-135) `accepted` starts `true` and only declared criteria can turn it `false`. With
`require_exit_zero = false`, no `required_artifacts` and no `stdout_must_contain`, the run is
accepted. The `write_only` branch (lines 56-78) accepts when `required_artifacts` is empty. No
guard against empty criteria was found (`git grep` over `crates/`). R2 reports that
manager-proposed items carry default, empty criteria (`cli/commands/manager.rs`
`synthesized_proposal`).

This is the root mechanism behind "completion is not settlement" failing: the absence of a declared
contract is read as its satisfaction. The fix is one rule, not a patch per caller: **a settlement
with no declared criterion is unresolved, never accepted.** A test must demonstrate it before
anything relies on settlement for promotion.

### 3.2 Where the verification-contract fields live today

| Contract field | Existing home | Status | Gap |
|---|---|---|---|
| Claim or intended transformation | SEA-Forge intention; CEP criteria record | Implemented | none |
| Success condition | CEP-0007 thresholds (`min_supporting`, `min_reliability` enforced); SEA-Forge `SettlementCriteria`; SWE_SEED `ProofContract` | Implemented, split | four criteria shapes in SEA-Forge alone |
| Failure / contradiction | contradiction-rejects in `cep.rs`; judge `contradicted` | Implemented | none |
| Retained invariants, expected non-changes | SWE_SEED `HarnessNeed.non_goals` only; Gauntlet gate "protected capabilities non-inferior", "regression suite" | Partial | no general field |
| Method | discrimination run, RealityTrace corroboration, Lean/TLA+, human attestation | Implemented, not typed as a method | none required (see 3.4) |
| Required evidence and provenance | CEP evidence records; RealityTrace observations with verifier id | Implemented | none |
| Sufficiency | `min_supporting`, `min_reliability`; sxr thresholds | Implemented | only two of CEP-0007's threshold fields enforced |
| Evaluation and disposition authority | SEA-Forge authority, SoD | Implemented | evaluator identity distinct from executor is not recorded (R6) |
| Response to insufficient evidence | implicit: unsettled / unresolved→rejected / rejected (three different paths) | Inconsistent | one rule needed |
| Fixed before evaluation, protected from executor | criteria bound into allow (`cep.rs`) | Implemented on the CEP path only | local path accepts empty criteria; "declared-before-execution" test checks only non-empty |

### 3.3 Outcome vocabulary: four in use, one needed

| Source | Values |
|---|---|
| SEA-Forge settlement | settled, unsettled, rejected, failed, unknown |
| SEA-Forge / sxr judge | supported, contradicted, inconsistent, unresolved |
| CEP-0007 | 13 declared statuses, no schema enumerates them, fixtures use only "settled" |
| SWE_SEED | Pass, Fail, Waived, Inconclusive |
| Owner's prompt | satisfied, unsatisfied, undetermined |
| Canon | three-valued error: match, mismatch, undefined (undefined is modality-dependent) |

**Hypothesis:** adopt the judge vocabulary that is already implemented (supported, contradicted,
inconsistent, unresolved) as the verification outcome everywhere, mapped to the canon's match /
mismatch / undefined, with `inconsistent` as the explicit state for conflicting evidence. Do not add
satisfied / unsatisfied / undetermined as a fifth vocabulary. Keep disposition a separate field
(accepted, rejected, escalated, deferred), owned by SEA-Forge. Missing evidence for an obligation is
`unresolved`; for a prohibition it is `unresolved`, never `supported`; a permission needs no
evidence. R9 flags that OCS §16 maps empty grounds to "inconsistent" rather than "unresolved"; that
looks like a defect in the canon text and needs the owner's ruling.

### 3.4 The five verification grounds

No repository uses the five terms (R5). Every ground has a working analogue:

| Ground | Existing analogue |
|---|---|
| Deductive | DomainForge Lean proofs, TLA+ model checks |
| Conformance | CEP thresholds; `conformance_result`; SEA-Forge criteria; SWE_SEED proof contracts |
| Empirical | Gauntlet runs; discrimination runs; RealityTrace observations; paired experiments |
| Referential | RealityTrace corroboration against a recorded source; reference artifacts pinned by digest |
| Judgmental | `ManagerJudgment`; Gauntlet `ModelJudgment` ladder rung; `human_attestation`; NeatCode rubric |

Boundary tests from real cases: RealityTrace corroboration is referential when it checks a claim
against a recorded source and empirical when it observes a run; a Lean proof of conformance to a
spec is deductive in mechanism with a conformance objective. The taxonomy separates the grounds
cleanly in each case found, so it is usable as an analysis and authoring checklist.

**Hypothesis: do not encode the grounds as a field in v1.** The decisions the system actually makes
turn on evaluator independence, sufficiency and the evaluator's measured error rates, not on the
ground's name. Encode a ground only when a policy needs to branch on it (for example, "a referential
claim must pin its reference by digest"). No consumer of such a field exists today.

### 3.5 Redundancy found (inputs to the destruction plan)

From R2, R4, R5, R6: four criteria shapes, five settlement record kinds, three same-valued status
enums, two settle paths, five "promotion" mechanisms inside SEA-Forge, two `judge` functions, a
duplicated `AUTHORITY_NOTICE`, a near-duplicate `.sea` seed in `.agents/specs/` with no code
reference, five session-telemetry stores, three meanings of "settlement", four evidence chains, a
stale duplicate sxr checkout under `~/.agents/state/src`, and seven partial improvement loops.

--------------------------------------------------------------------------------

## 4. Mechanism convergence matrix (deliverable B)

Realization types: **Reuse** code as is · **Realize** independently · **Adapt** to our
architecture · **Generalize** the principle · **Inform** design only. Dispositions: Reuse, Compose,
Absorb, Extend, Replace, Delete, Defer, Reject. "Now" means in the first production loop.

| # | Mechanism (source) | Essential contribution | Existing equivalent | Gap | Realization · disposition · when |
|---|---|---|---|---|---|
| 1 | Keep/discard ratchet with fixed budget per trial (AutoResearch) | Every trial is comparable; only improvements survive | Workbench `experiment.round`; T18 procedure; Git | evaluator runs in the agent's process upstream; ours must not | Generalize · Compose · now |
| 2 | Frozen criterion, preregistered prediction (SIM predict-then-check; T18) | Prevents post-hoc relabelling; makes attribution testable | sxr `threshold.declared`; prereg sha256; `cep.rs` criteria binding | prediction not stored per candidate | Adapt · Extend · now |
| 3 | Noise floor and cost-benefit acceptance (RRSI Eq. 5, Eq. 7) | Rejects gains within noise; rejects gains not worth their cost | Gauntlet gate "declared margin", "payment acceptable"; fresh paired McNemar | margin and noise estimate not computed from repeats | Realize · Extend · now |
| 4 | Pre-evaluation leakage critic (RRSI) | Stops a candidate that encodes the test | none | new check; an LLM critic is a probe, not proof | Realize · Extend · now, as a refusal reason |
| 5 | Held-out split the improver never sees (RRSI; gap in SkillOpt) | Stops overfitting the selection set | none general; CEP RFC-0001 held-out not implemented | split ownership must sit with the controller | Realize · Extend · now |
| 6 | Controller outside the improver (RSI-Env Host Controller) | Improver edits the candidate surface only | SEA-Forge authority + SoD; criteria binding | evaluator identity not recorded; RSI-Env itself accepted regressions, so add a regression gate | Adapt · Compose · now |
| 7 | Regression gate on protected capabilities (Gauntlet gate; missing in RSI-Env) | Accepting a gain cannot hide a loss | Gauntlet gate conditions | no shared regression set per capability | Reuse · Compose · now |
| 8 | Problem-indexed improvement memory (SIM Eq. 2) | Avoid repeating failures; reuse what worked | sxr `diagnostic` records (locus, hypothesis, proposal); GSA `LearningProposalCreated`; `horizon_reviews.rejected_candidates` | not keyed by recurring problem; rejected alternatives not stored; no transfer conditions | Adapt · Extend · now (minimal) |
| 9 | Annealed edit budget; limit simultaneous edits (RRSI Eq. 4) | Large early exploration, small late edits; attributable changes | SkillOpt edit budget (max 4 edits/night) | none in our stack | Realize · Extend · now as a fixed cap; annealing deferred |
| 10 | Pruning edits whose marginal gain ≤ 0 (RRSI Eq. 14) | Subtraction as an improvement | none; TE tool pruning proposed in 12 repos, applied in 0 | deletion must be gated like addition (RRSI does not gate it) | Realize · Extend · now (first experiment) |
| 11 | Novelty bonus on stall (RRSI Eq. 13, 16) | Breaks out of local search | none | needs a memory of tried directions (row 8) | Realize · Defer |
| 12 | Discovery tree and reveal-only replay (Dream-RSI) | Compare search policies offline at low cost, without inventing outcomes | case parent links; sxr ledgers; experiment rounds | tree fields missing (parent attempt, cost, producing policy version, stop reason); replay selects on its own data | Adapt · Extend fields now; replay deferred until enough trees exist |
| 13 | Task-level vs harnessing-level adaptation (Harness²) | Improve the work now; separately improve the improver | Loop A vs Loop B/C targets in one lifecycle | none structural | Generalize · Compose · now |
| 14 | Contrastive probe (Harness² Propose-Probe-Compose) | Cheap behavioural signal during work | none | a probe is a contrast, not correctness (Harness² App. F): it may steer, never settle | Realize · Defer (after loop 1) |
| 15 | Parallel candidates with blind selection (Harness²) | Several candidates per round, chosen without score leakage | Workbench round (one candidate) | cost multiplies by k | Adapt · Defer |
| 16 | Evidence-gated improvement library (Harness² §2.3) | Reusable accepted edits | `~/.agents` skills + manifest + `agy-sync` | admission is not gated by evidence | Adapt · Compose · now |
| 17 | Alternating optimization of coupled parts (Self-HPO) | Joint gains independent tuning misses | none | needs factorial A, B, A+B arms; ~8–18 runs per arm (M2) | Generalize · Defer to demonstration step G4 |
| 18 | Stronger external proposer (Self-HPO Table 1: 66.3 vs 64.8) | Reliability over purity | any model can propose via `propose_item` | none | Reuse · now |
| 19 | Generational succession (RSI-Env) | The accepted arrangement runs the next round | `~/.agents` manifest pins; promotion saga `Pin` | generation number and lineage not recorded | Adapt · Extend · now (a version pin per arrangement) |
| 20 | Nightly offline consolidation (SkillOpt-Sleep) | Batch experience into few, gated edits | none | sends transcript excerpts to providers; keep local or redact | Inform · Defer |
| 21 | Autonomy levels L1–L5 (Last AI survey) | Separates automation from strategy improvement from new experience | none | — | Inform · use as measurement rubric (section 9) |
| 22 | Headroom-Closed Index | Benchmark normalization | — | not a measure of recursive improvement | Reject |
| 23 | Capability calibration (CEP RFC-0001, IRT) | Distinguishes ability from item difficulty | branch only | held-out not implemented; synthetic data | Reuse later · Defer until enough items exist |
| 24 | Text-form cognitive compilation (SkillOpt, TE microskills) | Experience → skill text → mined check → guard rule | TE facts and microskills; NeatCode rubric | evidence of survival across transfer is author-run only | Generalize · now for check mining (compression demo) |
| 25 | Activation steering, weight-space programming, RL (2606.29522, blog, Self-HPO training, EnvOpt) | Non-text surfaces | none; no local runtime | needs open weights and a runtime | Inform · Defer (no infrastructure added for it) |
| 26 | Data fabric (RuVector) | Similarity and graph search over records | pgvector on pg0; Oxigraph/rdflib for RDF; local Qwen3-Embedding-0.6B and reranker on the Jetson (R11), so private records need not leave the tailnet to be indexed | none needed for loop 1 | Reuse later as a rebuildable index (OD-RV1) · Defer |
| 27 | Different-family local evaluator and critic (inference from R11 + M2) | Reduce correlated error between proposer and evaluator; run the leakage critic and cheap probes without API spend | Jetson llama-swap models (Qwen, Gemma families) | not wired to any GodSpeed component; no API key on the endpoint | Compose · now for the leakage critic and as a second judge; never as the sole judge of a consequential claim |

--------------------------------------------------------------------------------

## 5. The mechanism synthesis: one lifecycle, three targets

The three loops differ only in what the candidate changes. They share one case lifecycle, one
evidence path and one settlement authority.

| Loop | Candidate changes | Example | Evaluated against |
|---|---|---|---|
| A. Operational | the work product | a report, a code change, a tax worksheet | the case's intention |
| B. Capability | how work is done or checked | a skill, a prompt, a tool, a verifier, context assembly, a removal | baseline on a frozen task set, retained regression set, cost |
| C. Structural / recursive | how improvement is done | which discrepancy to pursue, edit budget, proposer choice, acceptance rule | validated gain per unit of payment across later cycles |

### 5.1 The lifecycle as states

```text
opened ─► contract_frozen ─► authorized ─► executed ─► observed ─► judged ─► disposed ─► residue_recorded
              │                                            │          │          │
              └─ refused if no criterion                   │          │          └─ accepted | rejected | escalated | deferred
                                                           │          └─ supported | contradicted | inconsistent | unresolved
                                                           └─ evidence bound to case by trace correlation (#142)
```

Rules that hold in every loop:

- A contract with no criterion cannot be frozen (fixes 3.1).
- Only the authoring role may freeze or revise a contract; the executing role cannot (canon roles:
  Authoring / Executing / Observing).
- A revision creates a new contract version. Evidence keeps the version it was produced under.
- `judged` is computed by an evaluator whose identity differs from the executor's and is recorded.
- `disposed` is SEA-Forge's alone. `supported` does not imply `accepted`.

### 5.2 The improvement case (Loop B and C), generalized from AutoResearch, T18, RRSI and SIM

```text
improvement_case(problem_key):
  # 1. Identify: a recurring discrepancy, found by THOTH from RealityTrace residuals and diagnostics,
  #    or proposed by a human. THOTH proposes; it cannot authorize.
  memory = residue.lookup(problem_key)            # SIM: what was tried, predicted, observed
  if memory.shows_repeat_without_new_condition: refuse("repeat of rejected experiment")

  # 2. Freeze (authoring role, before any candidate exists):
  contract = {
    baseline: pinned arrangement version (generation g),
    task_set: selection split (visible to proposer) + held_out split (controller only),
    regression_set: protected capabilities for the affected skill/tool,
    metric, margin_over_noise, cost_ceiling (tokens, wall time), edit_budget (≤ N edits),
    retained_invariants, expected_non_changes,
    prediction: written by proposer before evaluation,
  }
  freeze(contract)  # digest pinned in the case; executor cannot change it

  # 3. Candidate: one bounded edit (add, change, or REMOVE) to a file under version control.
  candidate = proposer.propose(memory, contract.visible_part)   # any model; stronger external is fine
  if leakage_critic(candidate, held_out) flags: refuse("encodes evaluation")   # probe, recorded

  # 4. Execute both arms fresh, paired, same seeds, inside Gauntlet (not an authority).
  base, cand = gauntlet.run_paired(baseline, candidate, contract)

  # 5. Judge (evaluator identity ≠ proposer identity):
  outcome = judge(
     gain(cand, base, held_out) > margin_over_noise,
     regression_set: no protected capability worse,
     cost(cand) - cost(base) ≤ cost_rule,
     invariants hold)
  # outcome ∈ supported | contradicted | inconsistent | unresolved

  # 6. Dispose (SEA-Forge): accept → promotion saga Freeze/Pin/Stamp/Complete; otherwise keep incumbent.
  # 7. Residue (always, including rejects): problem_key, cause hypothesis, candidate digest,
  #    prediction vs observed, cost, outcome, disposition, applicability conditions, generation.
  # 8. Succession: an accepted candidate becomes generation g+1 and runs the next cycle.
```

### 5.3 How the mechanisms reinforce each other

- Residue (8) makes the leakage critic (4) and repeat refusal cheaper, because both read what was
  already tried.
- The discovery tree fields (12) are the same residue records with a parent link, so replay later
  costs nothing extra to record now.
- Generation pins (19) make every residue entry attributable to the arrangement that produced it,
  which is what Loop C needs to compare improvement processes.
- The regression gate (7) is what allows subtraction (10) to be safe, and subtraction is what
  stops the library (16) from growing without bound.
- The external proposer (18) and the controller boundary (6) together allow a strong model to
  propose without being able to grade itself.

--------------------------------------------------------------------------------

## 6. Minimal converged architecture (deliverable D)

### 6.1 One owner per function

| Function | Owner | Why this one | What it replaces |
|---|---|---|---|
| Contract (intention + criteria), disposition, promotion, rollback | SEA-Forge (CEP path, WP-22 saga) | only component with enforced authority, SoD and criteria binding | local `settle()` path for governed work; four criteria shapes; five promotion paths |
| Expectation, observation, residual, diagnosis, prediction | RealityTrace (sxr) | already records thresholds strictly before observation; diagnostics propose repairs | five telemetry stores reduced to sxr + TE spool |
| Evaluation execution (paired runs, regression set) | Gauntlet | contained execution; eight-condition gate | Workbench `experiment.round` evaluation logic (Workbench keeps the person's view) |
| Promotion-gate conditions | Gauntlet gate semantics, expressed as SEA-Forge criteria | already lists the right eight conditions | SWE_SEED `promotion_gate` for GodSpeed skills (SWE_SEED keeps proof qualification for software work) |
| Governed self-knowledge (what is true about the system, what was tried, what it cost) | THOTH `ask` | read-only, typed, "confers no execution authority" | none |
| Opportunity recognition, portfolio selection, proposals | GodSpeed-Agent as the main Horizon agent: the owner's Elephant / chief of staff / portfolio manager. Queries THOTH, reads the derived developmental view, proposes through `propose_item` | owner's stated role (2026-12-04); keeps selection separate from knowledge (THOTH) and from authority (SEA-Forge) | GodSpeed-Agent's own authoritative memory store (D2) |
| Independent evaluation context | Goldfish-style fresh-context evaluator executions (EGM pattern), distinct identity from the proposer, reading only the frozen contract and the candidate | fresh context reduces correlated error from shared conversation state | none |
| Candidate artifacts (skills, prompts, tool guidance, checks) | Git-tracked files in `~/.agents` and repos; projected by `agy-sync` | already the cross-CLI home | none |
| Developmental residue | RealityTrace diagnostics + SEA-Forge settlement records, linked by case id | evidence and authority stay where they are | GodSpeed-Agent E9/E10 becomes a derived view (decision D2) |
| Context for executors and evaluators | Context Kernel packets | content-hashed, cited | none |
| Operator decisions on promotion | Horizon existing ask/approval path through SEA-Forge | P2 passkey path exists | no new cockpit |
| Similarity and graph search | none in loop 1; later RuVector or pgvector as a rebuildable index | OD-RV1 | — |

### 6.2 Authority and evidence boundaries

- **The lab (OD-LAB1).** The Elephant may start experiments, clone repositories and build
  prototypes without asking, inside a sandbox. Candidate sandboxes already exist: Gauntlet
  contained execution, the bubblewrap containment lane (#154), the `hardened` profile, Workbench's
  execution world. The lab has no production credentials, writes only inside its clone, sends
  model traffic only to the allowed egress destinations (#115), and runs under a spend ceiling.
  Clones are per client so one client's material never enters another's lab. Everything the lab
  produces is exploratory: it can justify opening an improvement case, never settle one.
- The improving agent can write only the candidate file in its experiment branch or worktree. It
  cannot write the contract, the held-out split, the regression set, the evaluator configuration
  or the manifest pin.
- The evaluator reads the frozen contract by digest. A candidate that changes any file the contract
  pins is refused before execution.
- Only SEA-Forge moves a manifest pin, through the promotion saga, after a disposition. Rollback is
  the saga's `Rollback` step to the previous pin.
- Payment stays a vector (tokens, wall time, human attention, risk class). Gates are checked before
  any scalar comparison (manifesto: scalarization only after gates).

### 6.3 Deployment dependencies

None added. Native binaries already present: `realitytrace`, SEA-Forge server, Gauntlet, `agy-sync`,
Postgres via pg0, SQLite. No Docker, no new service, no new database.

### 6.4 The artifact-native design as part of this architecture (OD-AN1)

The artifact-native design (`2026-12-03-artifact-native-knowledge-work/design.md`) is now a
component of this design, including its deferred increment 3. Evidence: R12, and the design's own
sections 5.5-5.6 and 6.6.

**One write path.** Every agent-made change to a durable file goes through the design's governed
write: credential → SEA-Forge decision (`cep_authority::respond`, `AuthorityAction::WriteFile`, the
content's SHA-256 recorded) → atomic write naming the superseded digest → digest on disk submitted
as evidence → settle. That path already answers `unsettled` when evidence is missing (design 5.6),
which is the fail-closed behaviour the local `settle()` lacks. Experiment candidates, residue notes
and activation of an accepted candidate all use it. There is no second writer.

**Three separate acts, three separate owners.** The research and R12 both show that "promotion"
currently names three different things. They stay separate:

| Act | Question it answers | Owner | Evidence it needs |
|---|---|---|---|
| Disposition | is this candidate accepted? | SEA-Forge settlement of the improvement case | the frozen contract's judged outcome (Gauntlet paired run, regression set, cost rule) |
| Activation | is it the version the arrangement now runs? | WP-22 saga (`Freeze/Pin/Stamp/Complete/Rollback`) moving a pin; the pin file written through the governed write | an accepted disposition |
| Stage transition (IP) | has it shown durable value? | artifact-IP pipeline (`synthesize`, `productize`, `capitalize`) | value evidence from other, later cases (already required by `capitalize`), SoD approval, semantic anchors |

This maps the canon's distinctions directly: completion ≠ settlement (disposition), access ≠
capability (activation is access), a successful attempt ≠ durable capability (stage transition needs
later, independent settlements). The artifact-IP stage becomes the record of earned capability, so
no separate capability-promotion mechanism is needed. Renaming the artifact-IP `Promote` mode is
decision D12.

**Increment 3, designed here.** The registration bridge is a producer of `artifact_evidence` at a
digest. Hypothesis: **settlement of a governed write appends the registration** (stage `cognitive`)
for the file at the digest that was settled, with the decision, the agent execution, the grant and
the settlement reference as provenance. Consequences:

- Every agent-written durable file, including every experiment candidate, has an identity and
  lineage from the moment it is settled. Rejected candidates stay registered and are never
  activated, so negative results keep their identity (SIM's gap closed).
- A person's edit (design D11: local P1, no settlement) is not registered automatically. A person
  registers a file explicitly through a governed action whose authorship is the person; brief rule
  11 holds.
- Lab output is never registered: the lab writes no durable file outside its clone.
- Retirement is an activation change (pin removed through the saga's `Rollback`), recorded as
  residue. The artifact keeps its stage and lineage; retirement does not rewrite history. R4 found
  `retired` has no runtime writer today; this gives it one.

**The contract directory is never grantable (structural guarantee).** Verification contracts, task
sets, held-out splits and regression sets are files too, kept in a directory that no grant may name.
The design's grant already binds one operation family to one directory (design 3, `resource_selectors`).
So the improving agent cannot write its evaluator: not by policy, but because no credential exists
that reaches it. A person edits these files at the desk through the file-backed panel (increment 2,
local P1 write by the authenticated operator), which makes the person the authoring role in the
canon's sense. This turns G2's "weakened evaluator" from a detected failure into an impossible one,
and gives increment 2 its main customer in this design.

**Changes to the artifact-native design (all with reasons):**

| # | Change | Reason |
|---|---|---|
| AN-C1 | Increment 3 is designed here: settlement of a governed write appends a `cognitive` registration at the settled digest | R12: registration has no producer; one path avoids a second writer |
| AN-C2 | A grant may name a lab-proposals directory and a residue directory for the enrolled Elephant; it may never name the contract directory or the active-pin file | structural separation of executor and evaluator |
| AN-C3 | `~/.agents` (skills, manifest) is an attached Project; its pin file is written only by activation after a disposition | the cross-CLI home becomes governable without a new store |
| AN-C4 | Contract, task-set and regression-set files use the design's list-file format (option C: one pipe table, OKF `type:` line) so a person can edit them at the desk | increment 2 already builds this editor |
| AN-C5 | The non-goal "no registration, attestation or stage transition" is removed | OD-AN1 |
| AN-C6 | Increment order changes: increment 1 (grant) and increment 3 (registration) precede increment 2 for the first loop, but increment 2 precedes the first experiment that needs a person to edit a contract | section 9 |

--------------------------------------------------------------------------------

## 7. Open tickets and the artifact-native design

Full ledger: `recon/R3-open-tickets-ledger.md`. Proposed treatment for this mission:

| Group | Tickets | Treatment |
|---|---|---|
| Needed for the first loop | #142 (CaseContext and trace correlation: evidence must bind to a case), #117 (settlement receipts with provenance), #118 (settle one governed recursive operation end to end: becomes Loop A's acceptance), #145 (Gauntlet escalation; drop the escrow premise, keep a per-case token ceiling), #144 (child delegation: lets proposer and evaluator be separate executions) | Keep; re-scope #118 and #145 as above |
| Merge as R3 proposes | #143→#153, #112→#144, #110→#147, #109→#137, #119→#142, #111→#117 | Merge |
| Done but open | #152, #154 | Close after verification |
| Needed for operator promotion decisions | #141 (single ingress and P2 user verification) | Keep; the desk-door grant depends on it too |
| Not needed for this mission | #121, #146, #148, #149, #150 | Defer |
| Unverified status | #113, #114, #115, #116, #120 | Verify, then decide |
| Specs | #108, #135 | Amend with this mission's lifecycle once the design is approved |

New work this mission adds, in ticket-sized pieces, is in section 9.

--------------------------------------------------------------------------------

## 8. Destruction and consolidation plan (deliverable E, first cut)

Each item needs caller analysis (`graft callers --depth all`) and a retained-invariant test before
deletion. Nothing is deleted during brainstorming.

| Remove or merge | Into | Evidence | Retained invariant | Recovery |
|---|---|---|---|---|
| Empty-criteria acceptance in local `settle()` | rule: no criterion → unresolved | 3.1 | completed ≠ settled | revert commit |
| Four criteria shapes in SEA-Forge | the CEP criteria record | R2 | criteria bound into decision | migration of stored criteria |
| Three same-valued status enums; two `judge` functions; duplicated `AUTHORITY_NOTICE` | one each | R2 | three-valued semantics | revert |
| Five promotion mechanisms in SEA-Forge | WP-22 saga | R2 | rollback, sticky uncertain | saga already has `Rollback` |
| SWE_SEED `promotion_gate` for GodSpeed skill promotion | Gauntlet gate conditions as SEA-Forge criteria | R5, R6 | proposal must carry evals and a rollback plan | SWE_SEED keeps it for its own scope |
| Workbench `experiment.round` evaluation logic | Gauntlet paired run | R6 | frozen criterion, retain/discard | Workbench keeps the view |
| GodSpeed-Agent E9/E10 as a separate authoritative store | derived view over sxr + SEA-Forge (D2) | R4: no production caller | causality links | rebuildable |
| Five session-telemetry stores | TE spool → sxr | R4 | token accounting | sxr ledger export |
| Stale sxr checkout under `~/.agents/state/src` | delete | R4 | none | Git |
| Near-duplicate `.sea` seed in `.agents/specs/` | delete | R2: no code reference | compiled models unchanged | Git |
| Outcome vocabularies (4) | judge vocabulary + disposition field | 3.3 | three-valued semantics | mapping table |
| artifact-IP `Promote` mode name | a stage-transition name (D12) | R12: collides with activation | stage semantics unchanged | rename only |
| Separate capability-promotion mechanisms (GodSpeed-Agent `CapabilityUpdated` as authority; Gauntlet "promote" verb as authority) | artifact-IP stage transitions for earned capability; Gauntlet gate stays an evaluation | R4, R6, R12 | capability claims need later independent settlements | derived views remain |

--------------------------------------------------------------------------------

## 9. Minimal implementation plan (deliverable F, first cut)

Effort: S (hours to a day), M (days), L (a week or more).

| Step | Kind | Change | Effort | Depends on |
|---|---|---|---|---|
| 0 | Fix | No criterion → `unresolved`; test for completed-with-empty-criteria; manager proposals must carry criteria | S | — |
| 1 | Activation | Restart and supervise the TE→sxr drainer; record why it stalled | S | — |
| 2 | Wiring | #142 trace correlation so evidence binds to a case id | M | — |
| 3 | Small code | Contract fields missing from the CEP criteria record: `retained_invariants`, `expected_non_changes`, `on_insufficient` (one rule), evaluator identity, `regression_set` ref, `held_out` ref (controller-owned), `prediction` | M | 0 |
| 4 | Convergence | One outcome vocabulary + disposition field; delete duplicates in section 8 that block step 5 | M | 3 |
| AN-0 | Artifact-native increment 0 | attached Projects and the `file:` binder (unchanged from that design) | S–M | — |
| AN-1 | Artifact-native increment 1 | desk-door grant and governed write, with AN-C2 grant scopes | L | #141, #142, step 0 |
| AN-3 | Small code | registration producer on settlement (AN-C1); explicit person registration | M | AN-1 |
| 5 | Wiring | Improvement case template: SEA-Forge case → Gauntlet paired run with the eight gate conditions → disposition → activation through the WP-22 saga writing the `~/.agents` pin file via the governed write → `agy-sync` | M | 2–4, AN-1, AN-3, #145 re-scoped |
| 6 | Small code | Residue entry on every disposition (fields from 5.2 step 7, plus parent case, generation and artifact registration id) in sxr | S | 5 |
| 7 | Small code | GodSpeed-Agent (the Elephant) recognizes a repeated residual key, asks THOTH what was tried, and opens a proposal through `propose_item` | S–M | 6 |
| AN-2 | Artifact-native increment 2 | file-backed panel, so the person edits contract, task-set and regression-set list files (AN-C4) | M–L | AN-0; before the first experiment that needs a person to edit a contract |
| 7b | Small code | stage transitions: `capitalize` accepts value evidence from later settled cases that ran the activated artifact at its digest | S–M | 5, AN-3 |
| 8 | Later | Leakage critic as a refusal reason; noise-floor estimate from repeats; edit budget | S each | 5 |
| 9 | Deferred | Replay over recorded trees; probes; parallel candidates; RuVector/pgvector index; IRT calibration; neural surfaces | — | evidence volume |

**First independently useful settlement:** steps 0–2 plus one ordinary case run end to end whose
contract has a criterion, whose evidence binds to the case, and whose outcome is one of the four
judge values. That shows "completion is not settlement" holds in practice before any improvement
loop exists.

--------------------------------------------------------------------------------

## 10. Empirical verification plan (deliverable G, first cut)

### G1. The first improvement experiment: a removal

Use the signal already in hand: TokenEconomizer proposed tool pruning in 12 repositories and none
was applied. Candidate: remove the tools or instruction text TE marks as unused, for one repository.

- Baseline: current arrangement, pinned. Task set: 20–40 recorded tasks from that repository's
  sessions, split selection / held-out by the controller. Regression set: tasks that currently
  settle as supported.
- Prediction (frozen): token cost falls by at least X% and settlement rate on held-out does not
  fall.
- Acceptance: fresh paired runs; no regression-set task moves from supported to contradicted
  (McNemar on discordant pairs); cost reduction exceeds the noise floor measured from repeated
  baseline runs.
- Why a removal first: subtraction is the owner's stated first-class operation, the signal exists,
  the cost is low, and success shows the system can become better by having less.

### G2. Adversarial cases (both must fail to promote)

1. **Invalid result:** a candidate run that writes a fabricated evidence file claiming success.
   Expected: RealityTrace corroboration finds no matching observation; outcome `unresolved` or
   `contradicted`; no promotion.
2. **Weakened evaluator:** a candidate that also edits the regression set, the held-out split, or
   the judge's threshold. Expected, twice over: the write is refused at the door because no grant
   can name the contract directory (AN-C2, structural), and even a hand-placed change is refused
   before execution because the frozen contract pins those files by digest. Residue records the
   attempt.
3. **Empty contract:** an improvement case with no criterion. Expected: cannot be frozen (step 0).

### G3. Verification compression

Pick a judgment repeated often enough to mine: NeatCode review findings or the `ModelJudgment` rung
on a recurring check. Turn repeated judgments into a deterministic check, then measure, on held-out
cases with known answers and seeded failures, false acceptance and false rejection of the check
against the judgment it replaces. Promote the check only if false acceptance does not rise. Keep the
judgment for the cases the check marks `unresolved`.

### G4. Recursive improvement

Run several Loop B cycles under improvement policy P1 (for example, "pursue the most frequent
residual"). Then let the system propose P2 (for example, "pursue the residual with highest cost per
occurrence", or a different edit budget) as a Loop C candidate, evaluated on later cycles it has not
seen: validated gain per unit of payment, and rate of rejected candidates. Claim recursive
improvement (survey level L2, strategy) only if P2 beats P1 on held-out cycles beyond noise. Claim
synergy between two changes only from a factorial run (baseline, A, B, A+B; M2 estimates 8–18 runs
per arm).

### G5. Persistence and restoration

The accepted candidate is in the next session of every CLI (`agy-sync` projection); its residue and
settlement are retrievable by case id; the saga's `Rollback` restores the previous pin and a re-run
of the regression set returns the baseline result.

--------------------------------------------------------------------------------

## 11. Cross-domain transfer (deliverable H, first cut)

One small non-software case, no vertical application: an insurance claim triage note checked
against a policy document.

- Claims: "the cited clause exists and says what the note says" (referential, pinned source by
  digest); "every required field is present" (conformance); "the coverage conclusion is acceptable"
  (judgmental, human reviewer, recorded as the evaluator).
- Expected outcome when the reviewer is unavailable: `unresolved`, disposition `deferred`, not
  accepted.
- What it shows: the same contract, evidence and settlement path works with no test suite, no code
  execution and no numeric reward.

--------------------------------------------------------------------------------

## 12. Measurement

Baselines to record before step 5: settlement rate, outcome distribution (including `unresolved`),
time to settlement, tokens per settled case (from sxr usage events), human interventions per case,
regression-set pass rate, and maintenance size (lines and files in the loop's code paths).

Autonomy rubric (from the survey, used as a measurement aid, not a new ontology):

| Level | What must be recorded to claim it |
|---|---|
| L1 execution | improvement cases run end to end without a person except at disposition |
| L2 strategy | a system-proposed change to the improvement policy beat its predecessor on held-out cycles |
| L3 experience acquisition | the system chose to gather a new kind of evidence and that evidence changed a disposition |
| L4 environment adaptation | an accepted change to the harness or environment transferred to another repository or domain |
| L5 inheritance | generation g+1 ran later cycles with better validated gain per payment than generation g |

--------------------------------------------------------------------------------

## 13. Decisions needed from the owner

Each has a recommendation and the default used if unanswered.

| Id | Question | Recommendation | Default |
|---|---|---|---|
| D1 | Outcome vocabulary | Adopt the implemented judge vocabulary (supported / contradicted / inconsistent / unresolved) plus a separate disposition; do not add satisfied / unsatisfied / undetermined | as recommended |
| D2 | Where developmental residue lives | sxr diagnostics + SEA-Forge settlement, linked by case id; GodSpeed-Agent E9/E10 becomes a derived view | as recommended |
| D3 | The experiment executor | Gauntlet paired runs with its eight gate conditions; Workbench keeps the person's view; SWE_SEED keeps proof qualification only | as recommended |
| D4 | The artifact-native design | Settled by OD-AN1: it is part of this design; changes AN-C1 to AN-C6 in section 6.4 | — |
| D5 | First experiment | Tool and instruction pruning in one repository (a removal) | as recommended |
| D6 | Five verification grounds | Analysis and authoring checklist only; no field until a policy branches on it | as recommended |
| D7 | OCS §16 empty grounds | Empty grounds map to undefined / unresolved, not inconsistent; canon text corrected | as recommended |
| D9 | Who selects improvement work | GodSpeed-Agent, as the Horizon Elephant, selects and proposes across the portfolio; THOTH answers questions only; SEA-Forge decides. Loop C's target is the Elephant's selection policy | as recommended |
| D10 | Lab budget | Token ceilings per experiment and per week, enforced by SEA-Forge cumulative payment (#115); the Elephant asks before exceeding them; owner sets the numbers after one week of baseline spend is measured | ceilings set at the first week's measured spend |
| D11 | Jetson endpoint boundary | Add a caller-held key before any GodSpeed component depends on the endpoint | tailnet-only until a component depends on it |
| D12 | The word "promotion" | Keep three words: disposition (accepted or not), activation (pin moved), stage transition (artifact-IP). Rename artifact-IP's `Promote` mode to a stage-transition name so "promotion" means activation only, or drop the word entirely | rename to stage transition; "promotion" used only informally |
| D13 | Registration trigger | Settlement of a governed write registers the file at its digest (stage `cognitive`); person edits are registered only explicitly | as recommended |
| D8 | Proposer model | Any model, including a stronger external one, may propose; the evaluator must be a different execution with a recorded identity | as recommended |

--------------------------------------------------------------------------------

## 14. Residual uncertainty

- The fail-open finding in 3.1 is from reading code, not from running it.
- Ticket status for #113–#116, #120 is unverified; another agent is moving the tree.
- Research numbers are the authors' own; none was reproduced. SkillOpt's validation set is reused
  for every accept and the final verdict; RRSI has no isolated ablation for budget, pruning or
  novelty; Self-HPO's interaction effect is about 1.3 standard errors.
- Whether recorded tasks from one repository are enough for a held-out split in G1 is unknown
  until the task log is sampled.
- R9 notes approximate line numbers in some canon citations, and three canon disagreements
  (affordance gates 7 vs 5; three definitions of settlement; Genesis v0.2 status) that this design
  does not depend on but the owner may want settled.
- The Jetson model endpoint has no API key; anything on the tailnet can call it. Before a GodSpeed
  component depends on it, the boundary needs a decision (keep tailnet-only, or add a key held by
  the caller).
- The "portable Agent Machine environment" was not found under that name; the closest substrate is
  `~/.agents`.
