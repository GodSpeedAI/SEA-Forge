# Governed, verifiable, recursive improvement in the GodSpeed ecosystem

* **Author:** Sam Prime
* **Date:** 2026-12-04
* **Status:** Brainstorm complete; superseded by `design.md` in this directory. Where this brief and
  `design.md` differ, `design.md` governs; the differences are recorded as DR-1 to DR-8 in
  `DECISION-LOG.md` and amended in place below (marked "DR-n"). Read `README.md` for the order of
  authority among the files here.
* **Scope:** this design and the artifact-native knowledge-work design
  (`2026-12-03-artifact-native-knowledge-work/design.md`, increments 0-3) are one design (OD-AN1,
  OD-AN2). It also wires SEA-Forge's existing artifact-IP pipeline end to end.
* **Sources:** `synthesis.md` (grounded inventory and mechanism matrices), `recon/R1-R14` and
  `recon/M1-M5` (evidence), `egm-review/` (raw reviewer findings), `DECISION-LOG.md` (every owner
  ruling, G1-Q1 to G4-Q30). The review-time version of this brief is `concepts_brief.rev1.md`.

## Glossary (terms this design uses; each is canon or existing code unless marked new)

| Term | Meaning here | Source |
|---|---|---|
| Case, intention | A bounded unit of purposeful work; the intention is its frozen evaluative contract | canon |
| Contract | The files that state how a case is judged: criteria, task set, held-out split, regression set, prediction. Frozen by digest before evaluation | canon "intention"; files are new |
| Outcome | The evidence-warranted status of a claim: supported, contradicted, inconsistent, unresolved | existing judge vocabulary, mapped to OCS S/F/C/U |
| Disposition | SEA-Forge's authorized decision on a case (accept or not, escalate, defer) | canon |
| Activation | Making an accepted candidate the version in use; reversible | new word for an existing act |
| Stage transition | Moving a registered artifact through artifact-IP stages (cognitive → intellectual → product → capital) | existing artifact-IP |
| Residue | What a disposition leaves for later work: problem key, cause hypothesis, candidate digest, prediction vs observed, cost, applicability, generation | canon |
| Evaluation gate | Gauntlet's eight-condition check, used as evidence, never as a decision | existing; renamed |
| Write receipt | The settlement of a governed file write | new name for an existing record |
| Elephant | GodSpeed-Agent as the owner's main Horizon agent: selects and proposes work, never judges or decides | owner role (D9) |
| Lab | A contained, per-client sandbox where the Elephant experiments freely; its output is exploratory only | owner ruling OD-LAB1 |
| Blast radius | The single reversibility value: contained, local (two-way doors); cross_cutting, irreversible (one-way doors) | existing Gauntlet `BlastRadius` |
| "Promotion" | Not used. It named three different acts (disposition, activation, stage transition) | dropped (G1-Q9) |

## Overview

GodSpeed already has most of the machinery for improving itself, built several times over and
connected nowhere. Seven partial improvement loops exist (SEA-Forge promotion saga, Gauntlet
evaluation gate, SWE_SEED skill proposals, Workbench experiment rounds, RealityTrace diagnose-and-
propose, GodSpeed-Agent learning events, the sea-rs preregistration routine). Four outcome
vocabularies and five promotion paths sit beside each other. Evidence is captured and not consumed.
And the settlement step fails open: a completed run with empty criteria is accepted.

This design makes improvement a property of the existing arrangement by converging, not adding:

1. **Fail closed first.** A case with no criterion settles as `Escalated` (basis `no_criterion`),
   then cannot be frozen at all.
2. **One case lifecycle for three kinds of work.** Ordinary work, improving how work is done, and
   improving how improvement is done differ only in what the candidate changes.
3. **One owner per function.** SEA-Forge decides; a generalized T18 paired runner evaluates (Gauntlet
   later); RealityTrace observes; THOTH answers; the Elephant selects; `sea-forge-capability`
   records demonstrated capability; artifact-IP records identity, lineage and IP maturity.
4. **The improver cannot reach its evaluator.** Contracts and the decision-class policy live in a
   directory owned by a separate OS account and are pinned by digest at allow. From S7 the desk-door
   grant refuses those paths as a second layer.
5. **Decisions triaged by blast radius.** Triage only raises: a two-way door is decided without the
   owner only where SEA-Forge's existing policy already allows it and every condition for its class
   is a settled claim, and it leaves an auditable card; one-way doors and unknown operations go to
   the owner; a circuit breaker returns a class to the owner on any revert for cause (DR-1, DR-6).
6. **The first improvement is a removal**: TokenEconomizer's tool pruning in `cognate`, measured
   against a task set built from Git history.
7. **The artifact-native design is part of this design.** Its governed, digest-bound write is the one
   write path for agent-made durable files; accepted outputs are registered as artifacts; stage
   transitions run as ordinary governed cases.

## Analysis

Severity follows the EGM scale. Each finding lists the lenses that raised it.

### Blockers

**B1. The evaluator-separation guarantee covers the wrong channel.**
*Lenses: design, codebase-details, zoom-out, structural, comprehension.*

Synthesis 6.4 claims the improving agent cannot write the contract directory "not by policy, but
because no credential exists that reaches it". Three facts break this.

- **CLI agents bypass the door.** Claude Code, Codex and GodSpeed-Agent write through their own file
  and shell tools under the operator's account. They never pass through the Horizon door that grants
  govern (design.md:35-37, 445-453). The `resource_selectors` grant code does not exist yet.
- **Criteria travel inside proposals.** A manager proposal (`PlanItem`) carries
  `settlement_criteria`, `entry_criteria` and `exit_criteria` (`cli/commands/manager.rs:292-324`).
  The Elephant proposes through `propose_item`, so it can write its contract without touching any
  file.
- **Ancestor grants are not refused.** A grant on a parent directory reaches the contract
  subdirectory. Refusing that is an issuer-side policy check.

What actually protects the contract is file ownership plus a digest check. Recommended:

- The contract directory is owned by a separate OS account. It is bound read-only in the lab and in
  the Elephant's sandbox (bubblewrap, #154).
- Freezing a contract is a separate act. A person or a fixed controller process performs it, never
  the proposer.
- The proposal may cite a contract by digest but may not carry criteria.
- SEA-Forge records the contract digest at allow. The evaluator re-hashes the contract and refuses on
  mismatch.
- The grant issuer refuses any selector that equals or contains a protected path, with a test.

Describe the guarantee as "prevented by the OS in the lab, detected by digest everywhere", not
"impossible".

**B2. Activation through the WP-22 saga is new code, and the rollback it relies on does not exist.**
*Lenses: codebase-details, design, structural, zoom-out, implementation-readiness.*

How the saga works today (`crates/sea-forge-case-runner/src/promotion.rs`):

- It pins an opaque `candidate_world_ref` as a line in its own `pins.jsonl` (`:136-162`, `:268`,
  `:472-475`).
- `Rollback` only cleans up a saga that stopped partway (`:750-766`). After `Complete`, a rollback
  classifies as `Uncertain`, not reverted (`:632-646`).
- Undoing a completed promotion is `repin` (`:918-937`), and it re-pins the whole world, so it undoes
  later, unrelated activations too.
- The base-world check (`:707`) runs every improvement case against one arrangement, one at a time.
- No production code calls the saga.

On the `~/.agents` side:

- No pin exists. Skills are a symlink farm over the working tree (`~/.agents/architecture.md:169`).
- The manifest schema has no per-skill digest.
- `~/.claude/skills`, `~/.codex/skills` and the plugin caches are separate skill homes.

The plan also contradicts itself. AN-C2 forbids any grant from naming the pin file, yet step 5
writes the pin "via the governed write". The governed write exists only for grant-holding agents,
and under `hardened` the Horizon account cannot read the operator's home directory.

Synthesis 6.2, 6.4 (retirement) and G5 all describe the saga wrongly.

**B3. The CEP "criteria record" is one service-wide threshold pair, not a per-case contract.**
*Lenses: implementation-readiness, codebase-details.*

- `cep.rs:58-103` hashes `{min_supporting, min_reliability}` for the whole service.
- `:1073-1078` binds that hash into every allow.
- `:2175-2181` compares it with the service's *current* criteria at settlement.

Step 3 ("add contract fields to the CEP criteria record") would apply one contract to every
operation, and any edit would strand every pending settlement with "criteria changed".

Recommended: leave that record as the sufficiency floor. Bind a per-operation
`contract:<sha256>` into the allow's `policy_refs`, using the same mechanism, and compare it with the
digest stored with the decision.

**B4. The first experiment (G1) cannot be measured as written.**
*Lenses: all six; the detail comes from codebase-details and implementation-readiness.*

- **Empty regression set.** The regression set is "tasks that currently settle as supported".
  Ordinary CLI sessions never pass through SEA-Forge settlement, and `supported` exists only on the
  CEP obligation path. With an empty set, the no-regression rule passes without testing anything:
  the fail-open defect again, at the experiment level.
- **No replayable tasks.** The spool records no inputs or paths (M5:180). Prompts exist only in
  private transcripts. Sessions have no outcome record. Journeys score whether tests ran, not whether
  they passed (`te-rt/journeys.py:21-60`).
- **Stale, narrow proposals.** TE's proposals are tool lists in `untool.json`, last updated
  2026-10-28. TE does not propose instruction-text pruning.
- **The candidate is not where the design expects it.** TE `apply`/`restore` writes repo-local
  settings files, not `~/.agents` (`plugin/denylist.py:52-56`).
- **TE already has its own controller.** Its probe and demotion logic (`MAX_DEMOTIONS_PER_TASK`)
  amounts to a sixth promotion path. It would act on the same tools as the governed loop.
- **Gauntlet cannot run it.** Candidates are deltas over Gauntlet's own config keys, and unknown keys
  are refused (`promote/delta.rs:203-240`). The arms run one control and one treatment, with no
  repeats. The metrics cover economics only (`metrics.rs:20-25`). The gate has never demonstrated a
  positive promotion.
- **The statistics are too weak.**
  - Exact McNemar needs at least 5 one-directional discordant pairs. On 10-20 held-out tasks it has
    almost no power.
  - The real claim is non-inferiority, and a non-significant McNemar test is not evidence of no
    regression.
  - Hosted models offer no "same seeds".
  - If identical runs flip on roughly 10-15% of tasks (an inference, not measured), a zero-flip rule
    rejects a no-op change about 90% of the time at n=30.
- **The benefit needs no experiment.** Removed schema tokens times turns can be computed statically.

**B5. The judge vocabulary is mapped to the wrong canon level and, as implemented, mixes the outcome with the disposition.**
*Lenses: comprehension, design, codebase-details, implementation-readiness. Re-checked first-hand.*

- **Wrong canon level.** Synthesis 3.3 maps supported / contradicted / inconsistent / unresolved onto
  the canon's match / mismatch / undefined. Those are error values from comparing an expectation with
  an observation. The four judge words are settlement statuses (OCS S/F/U/C, R9).
- **Obligation rule contradicts the canon.** The canon says an undefined obligation is a failure. The
  synthesis says it is `unresolved`, without arguing the point.
- **The implemented `judge()` (`obligation.rs:297-306`) has two problems:**
  - It is existential over runs: any pass plus any fail gives `inconsistent`. With repeated
    stochastic model runs, most cases would come out `inconsistent`.
  - It returns a settlement status next to the outcome (`unresolved` → `rejected`). That breaks the
    rule that disposition is separate.
- **Step 0 cannot be expressed.** The core `SettlementStatus` is `Accepted | Rejected | Escalated`
  (`core/types.rs:922-926`), with no unresolved state.
- **More vocabularies than counted.** There are at least six, not four:
  - core `SettlementStatus`;
  - the CEP approval `SettlementStatus`;
  - the judge pairs;
  - Gauntlet `Promoted / Rejected / Provisional`;
  - artifact-IP terminals;
  - SWE_SEED.

  The synthesis's SEA-Forge row matches neither SEA-Forge enum.
- **The disposition set is new.** accepted / rejected / escalated / deferred appears in no source.
  The canon already has close-satisfied / close-failed / continue / revise / escalate / suspend.

### Major

**M1. The first loop waits on the largest piece of work, and the dependency list is partly wrong.**
*Lenses: implementation-readiness, zoom-out, design, structural.*

- **Listed dependencies that are not dependencies:**
  - AN-1 → #141: the design uses the existing phone-passkey confirmation (design.md:290, 473-477).
  - AN-1 → step 0: the governed write settles through Horizon's adapter, not through local
    `settle()`.
- **Missing dependencies:**
  - identity 0.12.0, blocked behind #137 and the 16-file conflict between Cognate #98 and main;
  - #117 receipt transport (branch unmerged, 130 commits ahead);
  - a running `hardened` Cell on this host, which no recon verified.
- **AN-2 is not on the G1 path.** Design D11 already lets a person edit a contract as a plain local
  file committed to Git.
- **Size of the first loop as written:**
  - about 11 components;
  - about 9 tickets;
  - about 30 new fields;
  - 7 or more new files or directories;
  - about 14 cross-repository contracts across 7 repositories and 3 languages.

**M2. "Settlement registers the file" duplicates a source of truth and grows without bound (Q2).**
*Lenses: design, structural, codebase-details, zoom-out, comprehension.*

- **Duplicate facts.** The settled write already records the digest, decision, grant and run.
- **Unbounded growth.** One changed byte gives a new artifact id. A contract file edited 50 times
  becomes 50 `cognitive` artifacts in an append-only stream.
- **Two new producers needed.** `register_verified` requires a URI under `artifacts/` and a matching
  `run_id`, which neither skill files nor person-authored files satisfy. Today nothing outside tests
  writes `artifact_evidence`.
- **Few readers.** Only `synthesize` and lineage queries read registrations.
- **The design rules it out.** design.md:391 says the settlement reference is "not a journal of
  edits".

Recommended: register lazily, at an accepted disposition or at the first stage-transition request,
derived from the settled-write record. Rejected candidates keep their identity through residue, the
digest and Git.

**M3. Stage transition as the record of earned capability duplicates an existing record (Q3).**
*Lens: design.*

- `crates/sea-forge-capability/src/promotion.rs:113-117, 485` already derives demonstrated capability
  from independent, qualifying settlements with a non-empty `criteria_ref`, and THOTH reads it. The
  synthesis does not mention this crate.
- `capitalize` needs a rights profile, semantic anchors and a license. That is heavy for a prompt
  file.

Verdict on Q3:

- **Disposition and activation:** the split is real. Keep two records.
- **Stage transition:** not needed in the improvement loop until IP maturity has a consumer. This is
  also R12's own recommendation.

**M4. Five state machines that can disagree and that no one reconciles.**
*Lenses: structural, codebase-details.*

The five:

- the case lifecycle (it has no activation state);
- settlement;
- the saga, with a sticky `Uncertain` terminal;
- Gauntlet's write-once decision ledger, whose re-ask floor keeps a revision `Rejected` even after a
  later passing re-run;
- artifact-IP stage and lifecycle.

Examples of disagreement:

- accepted while the saga is `Uncertain`;
- Gauntlet `Promoted` while SEA-Forge rejects;
- the stage still `capital` after a revert for cause.

Recommended:

- Add an activation state (`pending | active | uncertain | reverted`) to the case.
- Make SEA-Forge the single reconciler.
- Gauntlet emits evaluation records only, never decisions.
- Emit an event per activation step and gate verdict, so drift is visible.

**M5. The Elephant can leak material across clients (Q7).**
*Lenses: design, structural.*

"Clones per client" is a policy, and it covers only the lab. The other routes:

- The skill library is machine-global and symlinked into every client's sessions. A skill accepted
  on client A's tasks, with A's examples in it, runs in client B's sessions.
- THOTH denies `CustomerPrivate` by question class (`protocol.rs:52, 79`). But a "what was tried"
  answer carries free-text residue (cause hypothesis, applicability conditions) derived from the
  client.
- GodSpeed-Agent also writes `settlements`, `capabilities`, `payments` and `horizon_reviews` ledgers
  (R4:124), not only E9/E10.
- The TE spool and the sxr ledger are single streams.
- External proposers (D8) would receive task sets and residue.

Recommended:

- Tag every case, residue entry, task set and candidate with a client scope at write time.
- THOTH filters by the scope of the asking execution, in code.
- Activation into the global `~/.agents` requires a global-scope contract and a provenance check.
- External proposers get only global or redacted material.

**M6. The fail-open fix is on the main settlement path, and it is a migration, not a one-line change.**
*Lenses: codebase-details, implementation-readiness, zoom-out.*

- **Where the code runs.** `settle_inner` runs for server case dispatch
  (`case_dispatch.rs:1077, 1132`), the case runner, cell episodes and every CLI pipeline and resume.
  "Local" undersells it.
- **How much depends on the defaults.** 104 default-criteria constructions across 36 files depend on
  today's behaviour, including planner "Evidence gate" templates (`templates.rs:700, 720, 814`).
- **No safe new status.** Adding an `unresolved` variant breaks readers of persisted
  `settlement.json`.

Recommended:

- **0a (S):** empty criteria return `Escalated` with basis `no_criterion`. No schema change; a clean
  revert.
- **0b (M):** refuse empty contracts at freeze time, in warn mode for one release, after templates
  and the manager carry explicit criteria.
- **History:** flag past accepts whose basis is only `authority_allow` in a derived view. Never
  rewrite them.

For Loop A, fail closed at settlement rather than refusing to open cases.

**M7. Residue has no single writer.**
*Lenses: structural, comprehension.*

- The synthesis puts residue in four places: sxr diagnostics, the SEA-Forge settlement, a granted
  residue directory, and "residue notes".
- "case id" already means a TE-assigned opaque string in sxr `agent_event`.

Recommended: residue is a field of the SEA-Forge disposition record, written atomically with the
disposition, citing sxr diagnostics by digest. Give the two keys distinct names (`case_ref` vs
`trace_case_id`).

**M8. Loop C cannot be evaluated at the expected volume.**
*Lenses: design, zoom-out.*

- Running P1 then P2 in sequence is confounded: P1 uses up the easy wins and the environment drifts.
- Nothing pairs the comparison.
- The Elephant is both the selector and the subject, so P2 can improve its score by choosing easy
  problems.

Recommended: record the policy version per cycle now, which is cheap, and make no Loop C claim in
v1. Evaluate later by reveal-only replay on a fixed problem pool the Elephant does not choose. Until
then, test only parameters that can be A/B-tested inside one paired Loop B run.

**M9. Too much is marked "now".**
*Lenses: zoom-out, comprehension.*

- The matrix marks 17 of 27 mechanisms "now". For one hand-picked candidate evaluated once, only
  rows 1, 2, 6, 7 and 18 are needed, plus row 3 as an A/A run.
- The matrix contradicts itself:
  - row 4 is "now" but step 8 is "later";
  - row 27 wires in the Jetson "now", while D11 and section 6.3 say nothing depends on it yet.
- The L1-L5 rubric, the insurance case (section 11), Elephant selection (step 7) and most of the
  destruction plan are premature.

**M10. The owner's decision load is never stated.**
*Lens: comprehension.*

- Section 5.1 says disposition is SEA-Forge's alone. Section 12 says a person acts at disposition.
  The two are never reconciled.
- Horizon has no candidate object, and the synthesis says "no new cockpit".
- For one candidate, the owner may need to:
  - author the contract;
  - approve the disposition with a passkey;
  - approve activation;
  - give separation-of-duties approval for a stage transition.
- Eleven of twelve decisions default to "as recommended" on silence. That includes D7, which edits
  the canon, and D9, which the owner marked "not a final ruling" (OI-GSA1).

**M11. Evidence conflicts the synthesis did not resolve.**
*Lenses: codebase-details, implementation-readiness.*

- **Drainer.** R1:175 says the drainer has been stalled since 2026-12-02 with about 32k pointers
  queued. M5:178 reads a drain at 2026-12-04T16:04:48Z with no errors, and the spool is an
  append-only log, not a queue. Step 1 may cost nothing.
- **Telemetry pin.** TE pins sxr at `4d154b1` while sxr HEAD is `e314487`.

**M12. Vocabulary convergence will stall unless it is additive.**
*Lenses: structural, implementation-readiness.*

- Old status strings sit in append-only ledgers, so readers must decode them forever.
- Four of the "five promotion paths" live in other repositories. SEA-Forge can only stop calling
  them.

Recommended:

- Add `outcome` and `disposition` fields next to the old status.
- Upgrade readers first, the writer last.
- Read any unknown value as "not accepted".
- Use a versioned mapping at the read boundary with a tested sunset.
- Give each deletion a done-test: zero callers, checked with `graft`.

**M13. Terms and identifiers block a new reader.**
*Lens: comprehension.*

- **Undefined:** CEP, OCS, WP-22, sxr, TE, SoD, EGM, Elephant, Goldfish, desk door, grant, P1/P2,
  generation, controller.
- **Settlement gains another meaning:** every governed write is "settled", so a candidate can be
  "settled" and "unresolved" at once.
- **"Promotion" persists:** it stays in formal positions despite D12.
- **"Controller" is undefined:** the held-out split belongs to "the controller", while section 6.4
  says only a person writes the contract directory.
- **Identifiers collide:** the D-, G- and R-numbers clash between the synthesis, the design, R9 and
  the recon.

**M14. The `~/.agents` projection makes any pin decorative.**
*Lens: structural.*

- With a symlink farm, every edit is live in every client immediately.
- A pin means something only if `agy-sync` copies content at a digest. That puts `agy-sync`
  (TypeScript, about 12 adapters, existing drift on `graft`) on the trusted path.
- The owner's manual edits become a second writer.

### Nits

- **Q4: the five verification grounds.** Leaving them unencoded is right. Use them as headings in a
  contract template, not as a field. "A referential claim must pin its source by digest" is a real
  policy branch: make it a field on the criterion, not a ground.
- **G2.2 counts twice.** Its "twice over" claims two layers. State one prevention (OS) and one
  detection (digest).
- **AN-C2 vs the design.** AN-C2 names two directories in one grant. The design allows one operation
  family and one directory per grant, so it needs two grants.
- **Kill switches.** Each rollout step needs a named kill switch. For AN-1 it is the issuer config
  being absent; for AN-3, stopping the producer.
- **"Demonstrated" overstates the saga.** Synthesis 2.1 calls the saga "Demonstrated"; it is
  demonstrated only in tests.

### Answers to the seven questions

1. **Desk-door grant before the first loop.** Not justified.
   - The grant does not protect against shell agents (B1). It sits behind blocked tickets (M1).
   - OS-level read-only ownership plus a digest pinned at allow gives stronger protection for the
     actors that exist.
   - OD-AN1 stands. AN-1 and AN-3 move to the first loop in which an agent, not a person, proposes.
2. **"Settlement registers the file".** Yes, it adds noise and a second record of the same facts
   (M2). Register at accepted disposition, derived from the settled write.
3. **Disposition, activation and stage transition.**
   - Disposition and activation: the split is real. Keep two records, one mechanism per act.
   - Stage transition: duplicates `sea-forge-capability` for the purpose of earned capability (M3).
     Leave it out of the loop.
4. **Five grounds unencoded.** Right. Use template headings. The one real policy branch (digest
   pinning for referential claims) becomes a criterion field.
5. **Judge vocabulary as the single outcome vocabulary.**
   - Adequate as words.
   - Not adequate as implemented: existential over runs, and it emits a disposition. It is also
     mapped to the wrong canon level (B5).
   - It needs a per-claim statistical rule frozen in the contract, and a deterministic aggregation
     rule to disposition.
   - Use the canon's disposition set, or argue for a new one.
6. **First experiment measurable.** Not as written (B4).
   - The cost side is measurable statically.
   - The safety side needs:
     - a task set built on purpose;
     - an A/A calibration;
     - repeats;
     - a stated non-inferiority bound. Zero regressions in 30 clean tasks supports only "regression
       rate below about 10%".
7. **Cross-client leakage.** Yes, through the global skill library, THOTH residue answers, global
   telemetry and external proposers (M5). Isolation is policy today, not structure.

## Goals vs. Non-Goals

Note on the Analysis above: it records the review findings as raised. Their resolutions are the owner
rulings in `DECISION-LOG.md` and the Key Decisions below; where the Analysis and the Key Decisions
differ, the Key Decisions are current.

*   **In-scope goals:**
    - **G-0 Fail closed.** A completed run with no criterion is never accepted: `Escalated` +
      `no_criterion` now (0a); refusal at plan validation after one warning release (0b, DR-7); historic accepts
      flagged, never rewritten. Shown by a test.
    - **M0.** One ordinary case settled end to end with a real criterion, evidence bound to the case,
      and an outcome in the judge vocabulary (re-scoped #118).
    - **Loop 1.** TokenEconomizer tool pruning in `cognate`, chosen by the owner: ≥30 regression tasks
      from Git history, A/A noise run, 3 repeats per arm, pass rate no more than 5 points below
      baseline (one-sided 90%), ≥10% fewer tool-schema tokens per session (static). Activation by TE
      apply committed in Git; rollback by restore or revert as its own case. The claim is stated as
      "regression rate below about 10%".
    - **Adversarial checks in loop 1.** A fabricated evidence file, an edit to a contract file, and
      an empty contract are each refused.
    - **Evaluator separation by structure.** Contract directory under a separate OS account,
      read-only to agents; `contract:<sha256>` in the allow; evaluator re-hash; proposals cite
      contracts by digest only.
    - **Decision triage.** Blast-radius class per operation type set by policy (never by the
      proposer); triage only raises; two-way doors automatic, where existing policy allows them and
      their conditions are settled claims, with a disposition card in a weekly digest; one-way doors
      to the owner; unknown operations to the owner; circuit breaker on revert for cause (DR-1, DR-6).
    - **Client scope from the first record** (`owner`, `global` or `client:<id>`; records without a
      scope read as `owner`, DR-5), enforced in THOTH's code; governed activation into `~/.agents`
      checked by SEA-Forge; direct writes to `~/.agents` caught by a pre-commit guard until S7's grant
      closes them (DR-2); rights profile carries the scope.
    - **Residue in the disposition record**, citing RealityTrace by digest.
    - **Recording for later recursion**: improvement-policy version, proposer identity, prediction vs
      observed, and cost per cycle.
    - **Cross-domain demonstration** (insurance claim triage note against a policy document) after
      loop 1.
    - **Verification compression demonstration** (a recurring judgment mined into a deterministic
      check, accepted only if false acceptance does not rise) in S6.
    - **Artifact-native increments 0-3** and **the artifact-IP pipeline wired end to end** (IP-1 to
      IP-9) in S7 and S9.
    - **Convergence deletions** after zero-caller audits, each batch as its own reviewed PR.
*   **Out-of-scope non-goals:**
    - Any Loop C claim in v1, replay over experiment trees, probes, parallel candidates, novelty
      bonuses and annealed edit budgets (until ≥10 dispositions under one policy version).
    - A retrieval index before a loop needs one; then pgvector first, RuVector only on demonstrated
      need, always rebuildable.
    - Neural adapters, activation steering, weight edits, reinforcement learning.
    - Encoding the five verification grounds as a field.
    - A new memory database, evidence store, settlement service, dashboard or orchestration
      framework.
    - New IP features beyond the existing artifact-IP stages.
    - Editing the issue tracker from the brainstorm: ticket changes are drafted for `/to-tickets`.

## Alternatives Weighed

Each rejected option and why. "Synthesis" marks the working hypothesis's original choice.

| Option | Disposition | Reason |
|---|---|---|
| Evaluator separation by "no grant may name the contract directory" alone (synthesis 6.4) | Rejected as the primary guard; kept as defence in depth once AN-1 exists | CLI agents and the Elephant write through their own tools under the operator's account; criteria also travel in `propose_item` proposals; ancestor grants are not refused (B1) |
| Contract directory as a separate OS account / read-only bind plus digest at allow | Adopted | Covers the agents that actually improve things; uses existing digest fields (`criteria_sha256`, `verifier_sha256`, prereg sha256) |
| Proposer authors the contract (criteria inside the proposal) | Rejected | The proposer would write its own evaluator; freezing is a separate act by a person or fixed controller |
| Desk-door grant (AN-1) as a prerequisite for the first loop (synthesis section 9) | Rejected for loop 1 | Effort L, blocked by #137/Cognate #98, #117 and an unverified `hardened` Cell; does not protect against shell agents; needed first when an agent proposes |
| Activation through the WP-22 saga writing a `~/.agents` pin (synthesis 6.4, step 5) | Rejected for loop 1 | The saga pins opaque world refs in its own store, has no production caller, rolls back only partial sagas, re-pins whole worlds; `~/.agents` has no pins; contradicts AN-C2 (B2) |
| Activation as a governed compare-and-swap write of one per-artifact pin entry | Considered for loop 2 | One mechanism for activation and rollback; requires AN-1 |
| Loop-1 activation by Git commit / `git revert`, or TE `toolprune apply/restore`, recorded in the disposition | Adopted | Already reversible and recorded; gives up crash-safe "uncertain" handling, acceptable for one operator |
| "Rollback to the previous pin" via saga `Rollback` | Rejected | After `Complete` it classifies as `Uncertain`; revert or retirement is a new forward action opened as its own case |
| Adding contract fields to the CEP criteria record (step 3) | Rejected | The record is service-wide; any change strands every pending settlement (B3) |
| Per-operation `contract:<sha256>` in the allow's `policy_refs` | Adopted | Same mechanism as today's criteria binding; no global effect |
| Seven new contract fields now (`retained_invariants`, `expected_non_changes`, `held_out`, `prediction`, ...) | Deferred | No consumer branches on them in loop 1; add each when one does |
| Registration on every settled governed write (AN-C1, D13) | Rejected | Duplicates settlement facts, unbounded growth, two new producers needed, design says "not a journal of edits" (M2) |
| Registration at accepted disposition or first stage transition | Adopted for when AN-3 is built | One record per artifact that matters; derived from the settled write |
| Artifact-IP stage transitions as the record of earned capability | Rejected for the loop | `sea-forge-capability` already derives demonstrated capability from independent settlements; capitalize prerequisites are heavy (M3) |
| Merging disposition and activation into one concept | Rejected | They answer different questions and can diverge; keep two records, allow one owner action that writes both |
| Judge vocabulary mapped to canon match / mismatch / undefined (synthesis 3.3) | Rejected | Crosses canon levels; map to OCS S/F/U/C (B5) |
| Existing existential `judge()` as the case-level outcome | Rejected | Any pass plus any fail gives `inconsistent`; it emits a disposition; use per-claim frozen statistical rules plus a deterministic aggregation rule |
| New disposition set accepted / rejected / escalated / deferred | Rejected unless argued | The canon has a disposition set; a new one adds a vocabulary |
| Satisfied / unsatisfied / undetermined as a fifth vocabulary | Rejected (synthesis agreed) | Adds a vocabulary with no implementation |
| Step 0 as "no criterion → `unresolved`" | Rejected for now | No `unresolved` variant exists; adding one breaks persisted readers. Use `Escalated` + basis `no_criterion` (0a), converge later |
| Refuse-to-freeze for every Loop A case immediately | Rejected | 104 default-criteria constructions in production paths; fail closed at settlement first, refuse at freeze after a warn release |
| Encoding the five verification grounds as a field | Rejected (synthesis agreed) | No consumer; use template headings; make digest-pinning for referential claims a criterion field |
| G1 regression set = "tasks that currently settle as supported" | Rejected | The set is empty; it would pass without testing anything. Require a minimum regression-set size stated in the contract |
| G1 tasks replayed from recorded sessions | Rejected | The spool has no inputs; prompts sit in private transcripts; there is no oracle |
| G1 tasks built from Git history (parent commit + message; oracle = the tests that commit added) in one repo with fast tests | Adopted | Known answers without transcript access; not sea-rs, given 7.9 GB RAM |
| Zero-flip McNemar as G1's safety rule | Rejected | No power at n = 10-40; a non-significant result is not evidence of no regression; noise rejects a no-op |
| A/A calibration, k = 3 repeats, stated non-inferiority bound, static cost measurement | Adopted | Separates noise from effect; cost side needs no agent runs |
| "Same seeds" for hosted models | Rejected | Not available; use repeats |
| Gauntlet as the loop-1 executor (D3) | Rejected for loop 1 | Candidates are limited to Gauntlet config keys; no quality metric; no repeats; positive path undemonstrated |
| T18 paired runner, generalized, as the loop-1 executor | Adopted | The only demonstrated paired procedure (prereg, fresh paired runs, exact McNemar) |
| First experiment inside Gauntlet's existing key vocabulary (model or budget keys) | Recorded as a fallback | The gate can promote these today, but it says little about agent capability |
| A deterministic-oracle first experiment (a skill checked by `cargo test`, or G3 on known answers) | Recorded as a fallback | Use it if the Git-history task set for pruning stalls |
| Removal (TE tool-list pruning) as the first experiment | Kept, reframed | Cost side is static; safety needs the task set and bound above; TE's autonomous demotion must be off for that repository, and proposals regenerated before freezing |
| Residue in sxr diagnostics plus SEA-Forge settlement joined by case id (D2) | Rejected | Two writers and a key collision; residue goes in the disposition record and cites sxr by digest |
| GodSpeed-Agent E9/E10 rebuilt as a derived view | Rejected for loop 1 | No production caller; delete or freeze it |
| Gauntlet's write-once `Promoted` decision ledger in the loop | Rejected | It would be a second authority; its re-ask floor conflicts with contract versioning |
| Symlink projection for activated skills | Rejected once pins exist | The pin is decorative under symlinks; copy at digest and verify after activation |
| Loop C claims in v1 (G4) | Rejected | Confounded and too little volume; record the policy version only |
| Elephant selection via THOTH (step 7) in loop 1 | Deferred | A person picks candidate 1; selection enters with AN-1 |
| Jetson critic or second judge "now" (matrix row 27) | Deferred | The endpoint has no key (D11), and the synthesis's own section 6.3 says nothing new is added |
| L1-L5 rubric and the insurance case before loop 1 | Deferred | Nothing to measure yet; generality before one working domain |
| A separate lifecycle for improvement cases | Rejected (reviewers agreed with the synthesis) | B and C share the candidate-versus-baseline shape; one lifecycle is the simpler arrangement |
| Per-candidate passkey approval for every disposition | Rejected at scale | Unsustainable once the Elephant proposes continuously; batch reversible, low-risk, supported candidates |
| "Promotion" kept as an informal word (D12 default) | Rejected | Keeping it guarantees drift; drop it; call the Gauntlet gate an "evaluation gate"; call governed-write settlement a "write receipt" |
| A new risk vocabulary for decision triage | Rejected (G4-Q27) | Gauntlet `BlastRadius` already exists with an implemented refusal path; SEA-Forge adopts its four words |
| The proposing agent declares its decision's class | Rejected (G4-Q28) | The system could reclassify its own decisions; policy sets the class, any component may raise it, none may lower it |
| Per-decision owner approval for every class | Rejected (G1-Q11) | Unsustainable once the Elephant proposes; two-way doors are decided by policy with an audit card |
| Registration on every settled write | Rejected (G1-Q10, AN-C1) | Second source of truth; register at accepted disposition |
| Separate implementation effort for artifacts-to-IP | Rejected (OD-AN2) | Covered here: AN-0 to AN-3 in S7, IP-1 to IP-9 in S9 |
| Artifact-IP stages as the capability record | Rejected (G1-Q10) | `sea-forge-capability` owns demonstrated capability; artifact-IP owns identity, lineage and IP maturity; `capitalize` may cite capability records |
| RuVector as the first index | Rejected for now (G2-Q18) | pgvector works on pg0 (PG 18) today; RuVector's Postgres extension stops at 17 and builds from patched source on ARM64 |
| Horizon as the first-experiment repository | Fallback (G2-Q13) | Only 2 sessions behind its proposal and 67 network-touching test files; `cognate` chosen |
| GodSpeed-Agent E9/E10 as an authoritative developmental store | Rejected (G1-Q5) | No production caller; residue lives in the disposition record; frozen, then deleted after a caller audit |
| Jetson endpoint used without a key | Rejected (G2-Q17) | No GodSpeed component calls it until a caller-held key exists |

## Key Decisions & Staging for Next Steps

All decisions below are owner rulings recorded in `DECISION-LOG.md`.

### Decisions

| Id | Decision | Ruling |
|---|---|---|
| K1 | Evaluator separation | OS-owned read-only contract directory; `contract:<sha256>` in the allow; evaluator re-hash; only the owner or a fixed controller freezes; proposals cite by digest; grant refusal of those paths from S7 (G1-Q2) |
| K2 | Artifact-native order | Loop 1 before AN-1/AN-3; AN-0, AN-1, AN-3 in S7; AN-2 before the first desk-edited contract; IP work in S9 (G1-Q1, G3-Q23) |
| K3 | Empty criteria | 0a `Escalated` + `no_criterion`; 0b refusal at plan validation after one warning release (DR-7); historic accepts flagged (G1-Q4) |
| K4 | Missing evidence | Outcome `unresolved`; an unresolved mandatory claim never yields acceptance; OCS §16 corrected to U (G1-Q3) |
| K5 | Loop-1 executor | Generalized T18 paired runner; Gauntlet unification in S8; Workbench keeps the view (G1-Q6) |
| K6 | First experiment | `cognate`, TE tool pruning, thresholds as in Goals (G2-Q13, G2-Q14) |
| K7 | Activation and rollback | TE apply committed in Git; restore or revert as its own case; per-artifact compare-and-swap pins in S7; WP-22 saga deleted after pins land and a zero-caller audit (G2-Q15, G3-Q20) |
| K8 | Residue | In the SEA-Forge disposition record, citing RealityTrace by digest (G1-Q7) |
| K9 | Client scope | Tag on every record (`owner`, `global`, `client:<id>`; DR-5); enforced in THOTH code; governed `~/.agents` activation checked by SEA-Forge, direct writes caught by a pre-commit guard until S7 (DR-2); carried in the rights profile (G1-Q8, G2-Q16) |
| K10 | Decision triage | Blast-radius classes set by a digest-pinned policy in the contract directory; 14-row class table (`DECISION-LOG.md` G4-Q29); weekly digest; circuit breaker (G2-Q12, G4-Q27 to G4-Q30); triage only raises and every automatic condition is a settled claim (DR-1, DR-6); policy file created in S6 (DR-8) |
| K11 | Vocabulary | Glossary above; "promotion" dropped (G1-Q9) |
| K12 | Roles | GodSpeed-Agent is the Elephant (D9 final); THOTH answers only; SEA-Forge decides (G1-Q5) |
| K13 | Gates of other products | Gauntlet's gate is evidence only; its `Promoted` ledger retired for GodSpeed use; SWE_SEED's `SkillProposal` fields become improvement-case headings (G3-Q21) |
| K14 | Rights | Owner-authored artifacts default to the owner's proprietary profile; absorbed code keeps upstream licence and NOTICE; per-engagement client profiles; no profile, no registration (G2-Q16) |
| K15 | Index | None until needed; pgvector first; RuVector on demonstrated need; always rebuildable (G2-Q18, OD-RV1) |
| K16 | Lab | Free experimentation per client in containment; no production credentials; egress per #115; token ceilings per experiment and per week from the first week's measured spend (OD-LAB1, D10) |
| K17 | Proposer | Any model may propose; the evaluator is a different execution with a recorded identity (D8) |
| K18 | Recursion | Record policy version, proposer, prediction vs observed and cost per cycle; claims after ≥10 dispositions under one policy version (G3-Q26) |

### Changes to the artifact-native design (absorbed)

| # | Change |
|---|---|
| AN-C1 | Registration at accepted disposition, not on every write |
| AN-C2 | Elephant grants name only its lab-proposal and residue directories; the issuer refuses the contract directory, its ancestors and activation files |
| AN-C3 | `~/.agents` is an attached Project |
| AN-C4 | Contract, task-set and regression-set files use the list-file format; edited at the desk as the operator, under OS ownership |
| AN-C5 | The non-goal "no registration, attestation or stage transition" is removed |
| AN-C6 | Increment order: AN-0, AN-1, AN-3 in S7; AN-2 before the first desk-edited contract |

### Artifact-IP work items (S9)

IP-1 registration producer at accepted disposition, and explicit person registration · IP-2
server/SFWP verbs for register, transition, verify, attest · IP-3 per-transition case and run ids ·
IP-4 retirement and demotion as forward transitions · IP-5 no new artifact types until a profile
refuses `Other` · IP-6 rights profile at registration (K14) · IP-7 AN-0 and AN-2 scheduled · IP-8
WP-22 saga deletion (K7) · IP-9 other products' gates as evidence only (K13).

### Staging

| Stage | Content | Depends on |
|---|---|---|
| S0 | Re-check drainer state, sxr version pin, TE proposal age; collect today's baselines (spend per session, settlement rate by basis, maintenance size) | — |
| S1 | 0a + test; caller audit of `settle_inner`; planner templates and manager carry explicit criteria | — |
| S2 | M0 (#118 re-scoped) | S1 |
| S3 | Contract directory under a separate OS account (`sudo` must ask for a password, DR-3); `contract:<sha256>` in the allow; evaluator re-hash; commands on the `sea-forge` binary (DR-4) | S1 |
| S4 | Loop-1 harness: `cognate` Git-history task set with oracles; generalized T18 paired runner in fresh worktrees; A/A calibration | S3 |
| S5 | Loop 1 + adversarial checks; disposition card; residue in the disposition record | S2, S4 |
| S5b | Cross-domain demonstration (insurance triage) | S5 |
| S6 | 0b; additive outcome and disposition fields; scope enforced in THOTH; `~/.agents` pre-commit guard; verification compression demonstration; decision-class policy file and triage live (DR-8) | S5b |
| S7 | Elephant proposes: AN-0, AN-1 (grant, with AN-C2 refusals), AN-3 (registration at accepted disposition); per-artifact compare-and-swap pins; copy-at-digest projection | S6; #141, #142, #137/Cognate #98, #117, `hardened` Cell |
| S8 | Elephant selection through THOTH; Gauntlet unification; convergence deletions; retrieval index if needed | S7 and evidence volume |
| S9 | IP-1 to IP-9; AN-2 before any desk-edited contract | S7 |

### Ticket changes (drafted for `/to-tickets`, not applied)

Merge #143→#153, #112→#144, #110→#147, #109→#137, #119→#142, #111→#117. Close #152 and #154 after
verification. Defer #121, #146, #148, #149, #150. Re-scope #118 (M0) and #145 (Gauntlet escalation
with a per-case token ceiling, no escrow). Verify #113-#116 and #120 before deciding. New work becomes
new tickets under an amended #108; #135 keeps the environment work.

### Residual uncertainty carried into `/egm-draft`

- The fail-open settlement defect was found by reading code at `188a823b`; it needs the S1 test.
- Research results are the authors' own and were not reproduced.
- Loop 1's power is limited: a clean result supports only "regression rate below about 10%".
- Whether Gauntlet's scheduler enforces "irreversible never automatic" end to end is unknown (R14).
- Three canon disagreements (affordance gates 7 vs 5; three definitions of settlement; Genesis v0.2
  status) do not block this design and remain for the owner.
