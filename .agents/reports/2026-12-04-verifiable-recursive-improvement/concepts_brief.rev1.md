> **Historical (review-time brief).** Superseded by `concepts_brief.md` and `design.md`; see `README.md`. Do not implement from this file.

# Governed, verifiable, recursive improvement in the GodSpeed ecosystem

*   **Author:** Sam Prime
*   **Date:** 2026-12-04
*   **Inputs:** `synthesis.md` (working hypothesis), `DECISION-LOG.md` (owner decisions OD-RV1,
    OD-RO1, OI-GSA1, OD-LAB1, OD-AN1), `recon/R1-R12`, `recon/M1-M5`, and
    `../2026-12-03-artifact-native-knowledge-work/design.md`.
*   **Review:** six Goldfish lenses in BRAINSTORM mode. Raw findings are in `egm-review/<lens>.md`.

| Reviewer | Role title | Status |
|---|---|---|
| `egm-design` | Skeptical Architect Brainstormer | completed |
| `egm-codebase-details` | Code Reuse and Accuracy Brainstormer | completed |
| `egm-zoom-out` | Contrarian / YAGNI Brainstormer | completed |
| `egm-comprehension` | UX & Ergonomics Brainstormer | completed (read R9 and R3 only from the recon) |
| `egm-implementation-readiness` | Migration & Rollout Readiness Brainstormer | completed |
| `egm-structural` | Long-Term Tech Debt & Maintenance Brainstormer | completed |

All findings come from reading files. Nothing was built or run. The synthesizer re-checked one claim
first-hand: `crates/sea-forge-authority/src/cep/obligation.rs:297-306` (finding B5).

## Overview

The concept: the GodSpeed components that already exist can improve their own work, and the way
they improve it, under governance. One SEA-Forge case lifecycle carries three loops: ordinary work
(A), capability changes (B), and changes to the improvement policy (C). Each function has a single
owner:

- SEA-Forge holds the contract, the decision and the rollback.
- RealityTrace holds expectations, observations and residue.
- Gauntlet runs paired evaluations.
- THOTH answers questions.
- GodSpeed-Agent selects and proposes work.
- Fresh-context evaluators judge.

The owner gets capability gains that have been demonstrated, not asserted, with a record of what was
tried and a way back.

The review keeps the core finding. The improvement loop is built in several partial pieces and closed
nowhere. A fail-open defect sits at the centre: a completed run with no declared criteria settles as
accepted. Fixing that defect comes first.

The review rejects the proposed path to the first loop. Four "reuse" claims turn out to be new code:

- saga activation of a `~/.agents` pin;
- Gauntlet evaluating a tool, skill or instruction change;
- per-case contracts on the CEP path;
- registration on settlement.

The structural guarantee that "the improving agent cannot write its evaluator" does not cover the
agents that will do the improving. The first experiment, as written, has no task set, no oracle and
an empty regression set, so it would pass without testing anything.

A smaller first loop exists, needs no blocked tickets, and the implementation-readiness lens
estimates it at 3-5 weeks. The path in synthesis section 9 takes about 2-3 months and depends on
other teams.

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

*   **In-scope goals:**
    - Fix the fail-open settlement defect (0a, then 0b) and show it with a test: a completed run with
      no criterion is never accepted.
    - **Milestone M0:** one ordinary case settled end to end with a real criterion, before any
      improvement loop runs.
    - **Loop 1:** one capability candidate, chosen by a person, judged against a frozen contract by
      an evaluator that is a different execution from the proposer, recorded under its own
      identity.
      - The contract files are owned by a separate OS account and pinned by digest at allow.
      - SEA-Forge decides.
      - Activation and rollback are reversible and recorded in the disposition record.
    - Adversarial checks G2.1-G2.3 pass in loop 1: a fabricated evidence file, a contract edit, and
      an empty contract are each refused.
    - A client-scope tag on every case, residue entry, task set and candidate, from the first
      record.
    - A recorded policy version per improvement cycle (cheap; enables Loop C later).
    - A single disposition card for the owner, and a stated target number of owner decisions per
      week.
*   **Out-of-scope non-goals (for loop 1):**
    - The desk-door grant (AN-1), registration on settlement (AN-3), the file-backed panel (AN-2).
      These remain committed under OD-AN1 and are staged after loop 1.
    - WP-22 saga activation of `~/.agents`; copy-at-digest projection in `agy-sync`.
    - Artifact-IP stage transitions as the capability record.
    - Elephant selection through THOTH; Loop C claims; the L1-L5 rubric; the cross-domain insurance
      case.
    - Gauntlet as the loop-1 executor; converging the criteria shapes; deleting the other promotion
      paths.
    - The Jetson leakage critic or second judge (pending D11).
    - Held-out splits, edit budgets, novelty bonuses, replay, probes, parallel candidates, RuVector,
      IRT calibration, neural surfaces.
    - Encoding the five verification grounds as a field.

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

## Key Decisions & Staging for Next Steps

### Decisions carried forward (recommendations; owner decides)

| Id | Decision | Recommendation | Default if unanswered |
|---|---|---|---|
| K1 | Evaluator separation | OS-owned, read-only contract directory, plus a contract digest at allow and a re-hash by the evaluator; freezing done by a person or fixed controller; proposals cite contracts by digest only | as recommended |
| K2 | Place of AN-1 / AN-3 (OD-AN1 stands) | After loop 1, in the first loop where an agent proposes; AN-3 registers at accepted disposition, not at every write | as recommended |
| K3 | Step 0 | 0a `Escalated` + basis `no_criterion` now; 0b refusal at freeze time after one warn release; historic accepts flagged, never rewritten | as recommended |
| K4 | Outcome and disposition | Judge words mapped to OCS S/F/U/C; per-claim rules frozen in the contract; deterministic aggregation; canon disposition set, or an argued new one; additive fields, readers first | needs owner ruling on the canon obligation rule (undefined = failure) |
| K5 | Loop-1 executor | Generalized T18 paired runner; Gauntlet unification later | as recommended |
| K6 | First experiment | TE tool-list pruning in one repository with fast tests: Git-history task set, A/A calibration, k = 3, non-inferiority bound, static cost; TE autonomous demotion off; proposals regenerated. Fallback: a deterministic-oracle skill experiment | as recommended |
| K7 | Activation and rollback in loop 1 | Git commit / revert or TE apply / restore, recorded in the disposition record; revert is its own case | as recommended |
| K8 | Residue | One field set in the SEA-Forge disposition record; cites sxr by digest; `case_ref` distinct from `trace_case_id` | as recommended |
| K9 | Client scope | Scope tag on every record from the first case; scope filter in THOTH in code; a global-scope gate plus a provenance check before anything enters `~/.agents` | as recommended |
| K10 | Owner load | One disposition card (outcome, paired delta, regressions, cost delta, prediction vs observed, rollback reference, residue link); a weekly decision target; D7 and D9 excluded from default-on-silence | as recommended |
| K11 | Vocabulary hygiene | Drop "promotion"; "evaluation gate"; "write receipt"; source-prefixed identifiers (VRI-D, AN-D, CANON-D); a glossary at the top of the design | as recommended |

### Staging

| Stage | Content | Depends on | Effort (reviewer estimates) |
|---|---|---|---|
| S0 | Re-check the drainer state (R1 vs M5), sxr version pin, TE proposal age; collect baselines that exist today (spend per session, maintenance size, settlement rate filtered by basis) | none | S |
| S1 | Step 0a plus test; caller audit of `settle_inner`; planner templates and manager carry explicit criteria | none | M (caller audit makes it larger than S) |
| S2 | **M0**: one ordinary case settled with a real criterion; empty-criteria case shown not accepted | S1 | S |
| S3 | Contract repository under a separate OS account, read-only to agents; `contract:<sha256>` in the allow's `policy_refs`; evaluator re-hash | S1 | S-M |
| S4 | Loop-1 harness: Git-history task set with oracles, generalized T18 paired runner in fresh worktrees, A/A calibration | S3 | M-L |
| S5 | **Loop 1 (G1)**: pruning candidate, paired run, disposition card, SEA-Forge disposition, activation by apply/commit, residue in the disposition record; G2.1-G2.3 adversarial checks | S2, S4 | S-M |
| S6 | Step 0b (refusal at freeze time), additive outcome and disposition fields, scope tags enforced in THOTH | S5 | M |
| S7 | **Loop 2**: an agent proposes; AN-1 grant with issuer refusal of protected paths; AN-3 registration at accepted disposition; activation as a per-artifact compare-and-swap pin; copy-at-digest projection | S5, #137/Cognate #98, #117, `hardened` Cell | L |
| S8 | Elephant selection through THOTH; policy-version records feeding a later Loop C replay; Gauntlet unification; convergence deletions with zero-caller done-tests | S7 and evidence volume | M each |

Estimated time to loop 1 on this staging: about 3-5 weeks, with no external blockers
(implementation-readiness lens). On synthesis section 9 as written: about 2-3 months, gated on other
teams.

### Open items for the owner before `/egm-draft`

- Rule on the canon's obligation rule (undefined obligation = failure) versus `unresolved`, and on
  OCS section 16 (D7). Do not apply either by default.
- Confirm or revise D9 (GodSpeed-Agent as selector), which OI-GSA1 marked "not a final ruling".
- Confirm that loop 1 may run before AN-1 and AN-3, with OD-AN1 still committed.
- Set the minimum regression-set size and the non-inferiority bound G1 must state.

## Revision 1 after the owner's review (2026-12-04)

**Owner instructions recorded.** The owner gave licence to propose altered designs for the best way to
do this, preferring convergence over expansion (OD-CV1 in `DECISION-LOG.md`). The five review responses
are adopted as the working direction: K1 (OS-owned, read-only contract directory plus a contract digest
at allow), the relabelling of four "reuse" claims as new code, K6 (measurable first experiment), K3/K4
(`Escalated` + `no_criterion` now; outcome and disposition separated), and K2 (register at accepted
disposition only). The owner also asked that the whole artifacts-to-IP work be covered by this design,
not implemented separately (OD-AN1 extended).

### The artifacts-to-IP work, covered in full

Before this revision the staging covered registration (AN-3) but left the rest of the artifact-IP
pipeline out (stage transitions were rejected as the capability record). That rejection stands for
*capability*: whether the arrangement reliably does something is `sea-forge-capability`'s question.
IP maturity is a different question: whether an artifact (a document, a list, a skill, a model, code)
has become an intellectual asset, a product or capital. The two do not duplicate each other if each
answers only its own question:

| Question | Owner | Relation |
|---|---|---|
| Is this candidate accepted? | SEA-Forge disposition | — |
| Is it the version in use? | activation record (Git commit / TE apply in loop 1; per-artifact compare-and-swap pin from loop 2) | needs an accepted disposition |
| Has the arrangement demonstrated this capability? | `sea-forge-capability`, from independent later settlements | — |
| What is this artifact, where did it come from, and how mature is it as IP? | artifact-IP pipeline: registration, lineage, `synthesize` → `productize` → `capitalize` | `capitalize`'s value evidence may cite capability records and later settlements; it never creates them |

**One lifecycle for stage transitions.** A stage transition is itself an ordinary Loop A case: its
frozen contract is the pipeline's existing validation (required metadata, semantic anchors, value
evidence from another case, lifecycle authority, SoD), and SEA-Forge settles it. No second approval
path is added.

**Work items added (from R12's ten gaps), stage S9, after S7:**

| Item | Change | Kind | Convergence note |
|---|---|---|---|
| IP-1 | Registration producer: an accepted disposition whose output is a durable file appends `artifact_evidence` and the registration at the settled digest; a person registers a file explicitly through a governed action with the person as author | small code | replaces the plan of registering every write |
| IP-2 | Server/SFWP verbs for register, transition, verify and attest, wrapping the existing library functions; the CLI keeps its commands as thin callers | wiring | no new logic; library already validates |
| IP-3 | Transition plans get per-transition case and run ids (today fixed literals `case_transition_proposal` / `run_transition_proposal`) | fix | prevents id collisions |
| IP-4 | Leaving a stage: retirement and demotion as forward transitions opened as their own case (same rule as K7's "revert is its own case"); history never rewritten | small code | gives `retired` its first runtime writer |
| IP-5 | Artifact types: candidates register as existing types where one fits; add a type only when a profile refuses `Other` in practice | none until needed | avoids enum growth |
| IP-6 | Rights: every artifact under `~/.agents` and every client artifact carries a licence string and rights profile at registration; client scope (K9) is part of the rights profile | small code + data | one place for scope and rights |
| IP-7 | Artifact-native increments AN-0 (attached Projects, `file:` binder) and AN-2 (file-backed panel) are scheduled: AN-0 in S7 beside AN-1; AN-2 before the first experiment whose contract a person edits at the desk | as designed in `2026-12-03` design | contract files keep OS ownership (K1); the panel writes them as the operator |
| IP-8 | WP-22 saga: it has no production caller and K7/S7 replace it with Git/TE activation then a per-artifact pin. Proposed for deletion once the per-artifact pin lands, after a caller audit | deletion | one activation mechanism, not two |
| IP-9 | Gauntlet's and SWE_SEED's gates: they feed evidence to SEA-Forge cases and never record an acceptance of their own | convergence | one authority for disposition |

With these items, implementing this design implements the artifact-native design (increments 0-3)
and wires the existing artifact-IP pipeline end to end. Nothing about artifacts-to-IP is left for a
separate effort, except new IP features beyond the existing pipeline's stages.

### Staging addendum

| Stage | Content | Depends on |
|---|---|---|
| S7 (amended) | adds AN-0 beside AN-1 and AN-3 | as before |
| S9 | IP-1 to IP-6, IP-8, IP-9; AN-2 before any desk-edited contract | S7 |

## Grilling round 1 outcome (2026-12-04)

The owner accepted K1, K3, K5, K8, K9, K11, D9, the Q1 sequencing (loop 1 before AN-1/AN-3), the Q3
missing-evidence rule and OD-AN2 as recommended (`DECISION-LOG.md`, G1-Q1 to G1-Q10). K10 is amended
(G1-Q11): decisions are triaged by class; reversible engineering and mechanical classes may be decided
automatically under policy; one-way-door and canon-level decisions stay with the owner. The class
table follows in round 2.
