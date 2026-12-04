# Governed, verifiable improvement of the GodSpeed arrangement

*   **Author:** Sam Prime
*   **Status:** Proposed (drafted and reconciled with the brief, 2026-12-04)
*   **Authority:** this document governs. Where `concepts_brief.md`, `synthesis.md` or a recon file
    differs, this document wins; the differences are DR-1 to DR-8 in `DECISION-LOG.md`. See
    `README.md` in this directory.
*   **Date:** 2026-12-04
*   **Predecessor:** `concepts_brief.md` (brainstorm, Goldfish review, four grilling rounds). Every
    owner ruling cited here as `G<round>-Q<n>` or `OD-*` is in `DECISION-LOG.md`.
*   **Scope:** one design (OD-AN1, OD-AN2). It includes the artifact-native knowledge-work design
    (`../2026-12-03-artifact-native-knowledge-work/design.md`, increments 0 to 3) and wires SEA-Forge's
    existing artifact-IP pipeline end to end.
*   **Depth (owner choice B, 2026-12-04):** stages S0 to S6 are specified to the file. Stages S7 to S9
    are specified as changes to the artifact-native design's file plan (its section "Target Files to
    Create/Modify"), which remains the base plan for that work. Weaknesses of this choice and how they
    are handled:
    - *Anchors go stale.* Every S7-S9 change names its anchor by content (a quoted string or symbol
      plus the file), never by line number alone, as the artifact-native design does.
    - *Dependencies move the code.* Each S7-S9 change carries a "re-check when" field naming the
      ticket (#141, #142, #117, #137 / Cognate #98) whose landing requires the anchor to be read again.
      S7 starts with that re-check as its first task.
    - *Two documents drift.* A change to the artifact-native design's file plan must update this
      design's S7-S9 change table in the same commit. The artifact-native design's header gains a line
      saying so when this design is finalized.
    - *Reading across two documents.* The S7-S9 change table repeats the base plan's file path and
      section name for each row, so a reader can follow one row without opening the other document
      first.
    - *Work the base plan does not cover.* The artifact-IP items (IP-1 to IP-9) have no entries in the
      base plan. They are listed by crate, and their file lists are written in step 10 against the
      code as it then stands.
*   **Kind:** design only. Nothing in any repository is changed by this document.
*   **Baseline:** SEA-Forge `188a823b`; other repositories as cited in `recon/` (read 2026-12-04).

--------------------------------------------------------------------------------

## Glossary

Terms are canon or existing code unless marked new. "Promotion" is not used: it named three
different acts (G1-Q9).

| Term | Meaning in this design |
|---|---|
| Case, intention | A bounded unit of purposeful work; the intention is its frozen evaluative contract (canon). |
| Contract | The files that say how a case is judged: criteria, task set, held-out split, regression set and prediction. Frozen by digest before evaluation. (Files are new; the concept is the canon's intention.) |
| Outcome | The evidence-warranted status of a claim: `supported`, `contradicted`, `inconsistent` or `unresolved` (existing judge words, mapped to the canon's S, F, C, U). |
| Disposition | SEA-Forge's authorized decision on a case: accept, reject, escalate or defer (canon). |
| Activation | Making an accepted candidate the version in use. Reversible. (New word for an existing act.) |
| Stage transition | Moving a registered artifact between artifact-IP stages: cognitive, intellectual, product, capital (existing). |
| Residue | What a disposition leaves for later work: problem key, cause hypothesis, candidate digest, prediction against observation, cost, applicability, generation (canon). |
| Evaluation gate | Gauntlet's eight-condition check, used as evidence and never as a decision (existing, renamed). |
| Write receipt | The settlement of a governed file write (new name for an existing record). |
| Elephant | GodSpeed-Agent as the owner's main Horizon agent. It selects and proposes work. It never judges or decides (D9, G1-Q5). |
| Lab | A contained, per-client sandbox where the Elephant experiments freely. Its output is exploratory only (OD-LAB1). |
| Blast radius | The single reversibility value: `contained` and `local` are two-way doors; `cross_cutting` and `irreversible` are one-way doors (existing Gauntlet `BlastRadius`, G4-Q27). |

--------------------------------------------------------------------------------

## Overview

GodSpeed should get better at its work from the evidence its work produces: more reliable, cheaper
and needing less of the owner's attention. The parts needed for that already exist across the
ecosystem, but they are not connected, some are duplicated, and one of them fails open.

This design connects them. It adds no new service, database, evidence store or orchestration
framework. It does four things:

1. **Fails closed.** A case with no declared criterion can no longer be accepted.
2. **Uses one case lifecycle for three kinds of work.** Doing the work, improving how the work is
   done, and improving how improvement is done follow the same steps. Only what the candidate
   changes differs.
3. **Gives each job one owner.** SEA-Forge decides. A paired runner evaluates. RealityTrace
   observes. THOTH answers questions. The Elephant chooses what to try. `sea-forge-capability`
   records what the arrangement has shown it can do. The artifact-IP pipeline records what each
   artifact is, where it came from and how mature it is.
4. **Keeps the improver away from its judge.** The files that say how a change is judged are owned
   by a separate operating-system account, and SEA-Forge checks their digest before it allows any
   evaluation.

The first improvement it runs is a removal: cutting unused tools from the `cognate` repository's
agent configuration, then showing that nothing measurable got worse.

## The Problem

**1. Settlement accepts work that nobody said how to judge.** In SEA-Forge's local settlement path,
a completed run starts as accepted, and only a declared criterion can turn it into a rejection
(`crates/sea-forge-settlement/src/lib.rs`, `settle_inner`, the `ExecutionStatus::Completed` arm). A
run with no criteria is therefore accepted on completion alone. Items the manager proposes carry
default, empty criteria (`crates/sea-forge-cli/src/commands/manager.rs`, `synthesized_proposal`).
This was found by reading the code and needs a test to confirm (S1).

**2. Improvement machinery exists seven times and is closed nowhere.** SEA-Forge has a promotion
saga, Gauntlet an eight-condition gate, SWE_SEED gated skill proposals, Workbench an experiment
round, RealityTrace a diagnose-and-propose command, GodSpeed-Agent learning-proposal events, and
sea-rs a preregistration routine. None hands its result to the next. Each covers part of the job;
together they would cover most of it.

**3. The words disagree.** Four outcome vocabularies are in use (SEA-Forge settlement, the
SEA-Forge/RealityTrace judge, CEP-0007, SWE_SEED), five settlement record kinds sit in SEA-Forge, and
"promotion" means three different things.

**4. Evidence is gathered and not used.** TokenEconomizer and RealityTrace have recorded about
48,600 agent events on this machine. Nothing reads RealityTrace's verdicts back into a skill, tool,
verifier or harness.

**5. An improving agent could change how it is judged.** Agents working from the command line write
files as the owner's account. Nothing stops one from editing the task set or threshold that will
judge its own change.

**6. Every decision waits for the owner, or none does.** There is no stated rule for which
decisions an agent may take on its own and which must reach the owner.

**What the owner has ruled.** These rulings set the shape of the solution and are inputs here, not
open questions: the design is one design including the artifact-native work and the artifact-IP
pipeline (OD-AN1, OD-AN2); convergence is preferred over expansion (OD-CV1); the Elephant may
experiment freely in a contained lab (OD-LAB1); any retrieval index is rebuildable from
authoritative records (OD-RV1); decisions are triaged by blast radius (G2-Q12, G4-Q27 to G4-Q30).

**The proposed solution.** Fix the fail-open step. Freeze contracts in a place the improving agent
cannot write. Run one generalized paired experiment procedure. Record its result in SEA-Forge's
disposition, with the residue for later work. Let two-way-door decisions run under policy. Then add
the artifact-native write path and the artifact-IP wiring so that agents, not only the owner, can
propose and register changes.

## Goals

Each goal states how it is shown to be met.

*   **G1. A completed run with no criterion is never accepted.** Settling such a run returns
    `Escalated` with basis `no_criterion`. A test shows it. After one release that warns, a case with
    no criterion cannot be planned at all (plan validation, DR-7). Past acceptances that relied on empty criteria are flagged
    and never rewritten. (S1, S6; G1-Q4)
*   **G2. One ordinary case settles end to end with a real criterion (M0).** Its evidence is bound to
    the case, and its outcome is one of the four judge words. (S2; ticket #118 re-scoped)
*   **G3. The improving agent cannot write how it is judged.** Contract files are owned by a separate
    operating-system account and are read-only to agents. SEA-Forge records `contract:<sha256>` in
    the allow, and the evaluator re-hashes the files before judging. Shown by three refused attempts:
    a fabricated evidence file, an edit to a contract file, and an empty contract. (S3, S5; G1-Q2)
*   **G4. One removal is evaluated and decided (loop 1).** In `cognate`, cutting the tools
    TokenEconomizer marks unused is compared with the current setup on at least 30 tasks built from
    Git history, after a run that compares the current setup with itself to measure noise, with three
    repeats per arm. It is accepted only if the pass rate is no more than 5 percentage points below
    the current setup's (one-sided 90%) and tool-schema tokens per session fall by at least 10%. The
    claim made from it is "regression rate below about 10%", no stronger. (S4, S5; G2-Q13, G2-Q14)
*   **G5. Activation and rollback are recorded.** The accepted change is applied by TokenEconomizer
    and committed in Git. Rolling it back is its own case. Both appear in the disposition record.
    (S5; G2-Q15)
*   **G6. Residue is kept in one place.** Every disposition, accepted or not, records its residue in
    SEA-Forge's disposition record and cites RealityTrace evidence by digest. (S5; G1-Q7)
*   **G7. The same contract works outside software.** A small insurance case (a claim triage note
    checked against a policy document) settles through the same path with a reference claim, a
    required-fields claim and a human judgment, and is `unresolved` and deferred when the reviewer is
    absent. (S5b; G2-Q19)
*   **G8. One repeated judgment becomes a cheaper check without losing accuracy.** A judgment that
    recurs is turned into a deterministic check, accepted only if, on held-out cases with known
    answers and planted failures, it accepts no more wrong answers than the judgment it replaces.
    (S6; G3-Q25)
*   **G9. Two-way-door decisions run without the owner, and one-way doors never do.** Each operation
    type has a blast-radius class set by a policy file in the protected contract directory. Triage
    only raises: a two-way door runs without the owner where SEA-Forge's existing policy already
    allows it and each condition of its class is a settled claim, and it leaves a disposition card in
    a weekly digest. One-way doors and unknown operations go to the owner. A revert for cause returns
    the whole class to the owner. (S6; G4-Q27 to G4-Q30; DR-1, DR-6)
*   **G10. Client material stays in its client's scope.** Every case, residue entry, task set,
    candidate and registered artifact carries a scope (`owner`, `global` or `client:<id>`) from its
    first record. THOTH filters by it in code. Governed activation into `~/.agents` requires `global`.
    No client-scope work runs before S7's contained labs exist, so agents running as the owner never
    hold client material (Technical Plan 9). (S6; G1-Q8; DR-2, DR-5)
*   **G11. Agents propose through the same governed write as people (S7).** The Elephant writes only
    under a grant that names its lab-proposal and residue directories; the grant can never name the
    contract directory, its parents or the activation files. Each agent write is decided by SEA-Forge,
    written against the digest it read, and settled. (AN-0, AN-1; G3-Q23)
*   **G12. Accepted outputs become registered artifacts, and their IP maturity is governed (S9).** An
    accepted disposition registers its output file at the settled digest. Stage transitions run as
    ordinary governed cases using the pipeline's existing validation. Retirement and demotion are
    forward transitions. No artifact registers without a rights profile. (AN-3, IP-1 to IP-9)
*   **G13. Cycles are recorded so improvement of the improver can be judged later.** Each cycle
    records its improvement-policy version, the proposer's identity, prediction against observation,
    and cost. (S5 onward; G3-Q26)
*   **G14. Fewer mechanisms at the end than at the start.** Duplicates named in this design (the
    WP-22 saga, extra criteria shapes and status enums, the second `judge`, the GodSpeed-Agent
    E9/E10 store, stale checkouts) are deleted after a zero-caller audit, each batch in its own
    reviewed pull request. (S8, S9; G3-Q20, G3-Q22)

## Non-Goals

*   No new service, database, evidence store, memory store, settlement service, dashboard or
    orchestration framework.
*   No claim that the improvement process itself improved in this version. The records for that
    claim are kept (G13); the claim waits for at least 10 dispositions under one policy version.
*   No replay over recorded experiment trees, probes, parallel candidates, novelty bonuses or
    changing edit budgets in this version.
*   No retrieval index until a loop needs one. When one is needed: pgvector on the existing database
    first, RuVector only for a shown need, and always rebuildable (OD-RV1, G2-Q18).
*   No neural adapters, activation steering, weight edits or reinforcement learning.
*   No field naming the five verification grounds. They are headings in the contract template; the
    one rule that depends on a ground (a reference claim pins its source by digest) is a criterion
    field.
*   No decision by Gauntlet, SWE_SEED or Workbench. Their gates supply evidence to SEA-Forge (G3-Q21).
*   No new IP features beyond the artifact-IP pipeline's existing stages.
*   No use of the Jetson model endpoint until it requires a key held by the caller (G2-Q17).
*   No change to the issue tracker from this document. Ticket changes are listed for `/to-tickets`.
*   No change to an active branch of another agent's work.

## Open Questions

Kept across drafting sessions so none is asked twice. Every decision already taken is in
`DECISION-LOG.md` and in "Decisions this plan rests on" below.

*   **Is the fail-open defect real at runtime?** Found by reading code at `188a823b`. S1's first test
    answers it. If the test shows acceptance does not happen, G1 becomes a regression test only and
    S1 shrinks.
*   **Does `cognate` yield 30 usable tasks?** R13 counted 145 commits that touch tests and source
    together; how many have a commit message an agent can act on and tests that fail before and pass
    after is unknown until S4 builds the set. If fewer than 30 qualify, the fallback is Horizon
    (G2-Q13), then a deterministic-oracle experiment (concepts brief, Alternatives).
*   **Token cost of loop 1.** 270 agent runs (section 6.4). Tokens per run are unknown until the A/A
    arm runs; the per-run and total ceilings in section 6.4 stop the run if the estimate is exceeded.
*   **Three canon disagreements** (affordance gates 7 versus 5; three definitions of settlement; the
    status of Genesis v0.2) do not block this design and remain the owner's.

## Critical User Journeys (CUJs)

### CUJ 1: A run with no criterion is not accepted

*   **Given**: a case item whose settlement criteria are empty, and a run that completes with exit
    code 0.
*   **When**: SEA-Forge settles it.
*   **Then**: the settlement is `Escalated` with basis `no_criterion`, nothing is accepted, and the
    case appears in the owner's queue. Proves G1.

### CUJ 2: The owner freezes a contract

*   **Given**: a draft contract (criteria, task sets, regression set, prediction) in the owner's
    working copy.
*   **When**: the owner runs `sea-forge contract freeze <dir>`.
*   **Then**: the files are copied into the protected contract directory under the contract
    account, a digest manifest is written, and the command prints `contract:<sha256>`. An agent
    running as the owner's account can read the frozen files and cannot change them. Proves G3.

### CUJ 3: Loop 1 accepts or rejects a removal

*   **Given**: a frozen contract for `cognate` tool pruning; the current configuration (baseline) and
    the pruned configuration (candidate) as Git commits; the improvement case opened with
    `contract:<sha256>` in its allow.
*   **When**: the paired runner runs the A/A arm, then the candidate arm, and submits its report.
*   **Then**: the evaluator re-hashes the contract, applies the frozen rule, and SEA-Forge records an
    outcome and a disposition with residue. The owner sees one disposition card. Proves G4, G6.

### CUJ 4: The accepted removal is activated and later rolled back

*   **Given**: CUJ 3 accepted the candidate.
*   **When**: the owner (or policy, once the class is automatic) activates it with TokenEconomizer and
    commits; later a regression appears and the owner opens a rollback case.
*   **Then**: activation and rollback are each recorded with the commit and the TokenEconomizer
    restore reference. The rollback case's own settlement shows the baseline result restored. If the
    activation had been automatic, its class returns to the owner. Proves G5, G9.

### CUJ 5: An agent tries to change how it is judged

*   **Given**: a frozen contract and an agent running as the owner's account.
*   **When**: the agent (a) writes a fake passing evidence file, (b) edits the regression set, or
    (c) submits a case with an empty contract.
*   **Then**: (a) is `unresolved` because RealityTrace has no matching observation; (b) fails at the
    file system, and a copy placed elsewhere fails the digest check as `contract_digest_mismatch`;
    (c) cannot be frozen. No disposition accepts anything. Proves G3.

### CUJ 6: A two-way-door decision runs without the owner

*   **Given**: the decision-class policy marks "activation of an accepted reversible candidate, scope
    `local`" as automatic.
*   **When**: a candidate is accepted in a repository scope.
*   **Then**: SEA-Forge allows the activation without asking the owner, writes a disposition card, and
    the card appears in that week's digest. A one-way-door operation in the same week is escalated
    to the owner. Proves G9.

### CUJ 7: Client material does not cross scopes

*   **Given**: residue from client A's lab and a question asked in client B's scope.
*   **When**: THOTH is asked what was tried for a problem key both share.
*   **Then**: the answer contains only client B's and global-scope residue. A skill from client A's lab
    cannot enter `~/.agents` without the global-scope check. Proves G10.

### CUJ 8: An insurance note is checked without code

*   **Given**: a claim triage note and a policy document pinned by digest; a contract with three
    claims (the cited clause exists and says what the note says; required fields are present; the
    coverage conclusion is acceptable to a named reviewer).
*   **When**: the case is settled with the reviewer absent.
*   **Then**: the first two claims have outcomes; the third is `unresolved`; the disposition is
    deferred, not accepted. Proves G7.

### CUJ 9: The Elephant proposes and its output is registered (S7, S9)

*   **Given**: the desk-door grant facility is on; the Elephant holds a grant naming its proposals
    directory.
*   **When**: it writes a candidate skill there through the door, an improvement case accepts it, and
    it is activated.
*   **Then**: the write was decided and settled by SEA-Forge; the accepted output is registered at its
    settled digest as a `cognitive` artifact with a rights profile; a later stage transition is its
    own governed case. A write naming the contract directory is refused at grant issue. Proves G11,
    G12.

## Technical Plan (Architecture)

### Decisions this plan rests on

All are owner rulings (`DECISION-LOG.md`).

| Id | Decision |
|---|---|
| K1 | Contract files are owned by a separate operating-system account and read-only to agents. SEA-Forge records `contract:<sha256>` in the allow; the evaluator re-hashes before judging; only the owner or a fixed controller freezes; proposals cite contracts by digest only. From S7 the grant refuses those paths too. |
| K2 | Loop 1 runs before the desk-door grant (AN-1) and registration (AN-3). AN-0, AN-1, AN-3 come in S7; AN-2 before the first contract a person edits at the desk; the remaining IP work in S9. |
| K3 | Empty criteria: `Escalated` + `no_criterion` now; refusal at plan validation (DR-7) after one warning release; past accepts flagged, never rewritten. |
| K4 | Missing evidence for an obligation is outcome `unresolved`; an unresolved mandatory claim never yields acceptance. |
| K5 | Loop-1 evaluation uses a generalized T18 paired runner; Gauntlet is unified in S8; Workbench keeps only the person's view. |
| K6 | First experiment: TokenEconomizer tool pruning in `cognate`, with the thresholds in G4. |
| K7 | Activation by TokenEconomizer apply committed in Git; rollback is its own case; per-artifact compare-and-swap pins in S7; the WP-22 saga deleted after pins land. |
| K8 | Residue lives in SEA-Forge's disposition record and cites RealityTrace by digest. |
| K9 | Scope (`owner`, `global`, `client:<id>`) on every record; enforced in THOTH's code; governed `~/.agents` activation needs `global`; no client scope before S7's contained labs (DR-2, DR-5); carried in the rights profile. |
| K10 | Decision classes by blast radius, set by a digest-pinned policy in the contract directory; circuit breaker on revert for cause. Triage only raises; conditions are settled claims (DR-1, DR-6). |
| K12 | GodSpeed-Agent is the Elephant; THOTH answers only; SEA-Forge decides. |
| K13 | Gauntlet's gate and SWE_SEED's gates are evidence only. |
| K14 | Rights profile at registration; none, no registration. |
| K16 | The lab is per client, contained, without production credentials, under token ceilings. |
| K17 | Any model may propose; the evaluator is a different execution with a recorded identity. |

### 1. Who owns what

| Job | Owner | Existing anchor |
|---|---|---|
| Freeze a contract | the owner, through `sea-forge contract freeze` | new subcommand of the existing `sea-forge` binary (`crates/sea-forge-cli`) |
| Allow, decide, settle, record residue | SEA-Forge | `cep.rs` `decide`; `cep_authority::respond`; settlement records |
| Run paired evaluations (loop 1) | generalized T18 runner | T18 procedure and evidence (`.agents/preregistrations/`, `.agents/evidence/godspeed-bounded-judgment/T18/`) |
| Observe and keep evidence | RealityTrace | agent-event ingest, observations, `query evidence` |
| Answer what is known and what was tried | THOTH | `crates/sea-forge-thoth/src/service.rs` `ask` |
| Choose what to try | the owner (loop 1); the Elephant (S7 on) | `propose_item` |
| Activate and roll back | TokenEconomizer apply / restore + Git (loop 1); per-artifact pins (S7) | TE `toolprune` |
| Record demonstrated capability | `sea-forge-capability` | existing crate |
| Record artifact identity, lineage, IP maturity | artifact-IP pipeline | `crates/sea-forge-artifact-ip` |

### 2. The lifecycle

Every case, whatever it changes, moves through the same states.

```text
 opened ──► contract_frozen ──► allowed ──► executed ──► observed ──► judged ──► disposed ──► residue_recorded
               │                  │                                     │          │
               │                  └ records contract:<sha256>           │          ├ accept → activation (optional, its own act)
               └ refused if no criterion (after 0b)                     │          ├ reject / escalate / defer
                                                                        └ supported | contradicted | inconsistent | unresolved
```

Rules that hold in every case:

1. A case with no criterion cannot be accepted (0a) and, after one warning release, cannot be planned
   (0b).
2. Only the owner or a fixed controller freezes or revises a contract. A revision is a new contract
   with a new digest; evidence keeps the digest it was produced under.
3. The evaluator is a different execution from the proposer and its identity is recorded.
4. `judged` uses the rule frozen in the contract. A mandatory claim that is `unresolved` blocks
   acceptance.
5. Only SEA-Forge disposes. `supported` does not imply accepted.
6. Activation is a separate act after an accepted disposition.

The three loops differ only in the candidate:

| Loop | Candidate changes | Judged against |
|---|---|---|
| Operational | the work product | the case's own contract |
| Capability | a skill, prompt, tool list, check, context rule, or a removal | the current setup on a frozen task set, regression set and cost rule |
| Recursive | how candidates are chosen or judged | later cycles it has not seen (records only in this version) |

### 3. Fail-closed settlement (S1, S6)

SEA-Forge has two settlement paths and two types both named `SettlementCriteria`: the local one in
`sea-forge-core` (`types.rs`, process criteria such as `require_exit_zero`) and the CEP one in
`sea-forge-authority/src/cep.rs` (`min_supporting`, `min_reliability`). The fail-open defect is in
the local path. The CEP path already refuses to settle without bound criteria and is the path
improvement cases use (section 7).

**0a (S1).** A claim *declares a criterion* when any of these holds on its core `SettlementCriteria`:
`require_exit_zero`, a non-empty `required_artifacts`, `stdout_must_contain`,
`agent_output_must_contain`, `require_approval`, `evaluator`, or `records`. One method,
`SettlementCriteria::declares_criterion`, states that list. In `settle_inner`
(`crates/sea-forge-settlement/src/lib.rs`), after the authority-verdict checks and before the
write-only and completed-run arms, a claim that declares no criterion settles as `Escalated` with
basis `no_criterion` and `review_required = true`. `Escalated` already exists, so no persisted reader
breaks. Normal work stops reaching this path because the producers of empty criteria are changed:
the manager's `synthesized_proposal` sets `require_approval` (its items are judgments for the
owner), and each built-in template in `crates/sea-forge-planner/src/templates.rs` that runs a
process declares `require_exit_zero`.

**Past acceptances.** `sea-forge ledger audit-no-criterion` lists settlement events whose status is
`Accepted` and whose basis contains nothing but `authority_allow`, `write_only` or
`legacy_unattributed_criteria`. They are flagged in that report and never rewritten.

**0b (S6).** In S1 the planner's criteria validation warns `no_criterion` for an item that declares
none. From S6 the same check is an error, so such an item cannot be planned.

### 4. The contract directory (S3)

**Location and ownership.** `/var/lib/godspeed/contracts/`, owned by the operating-system account
`godspeed-contracts`. Directories are mode 0755 and files 0644, so every account can read and only
`godspeed-contracts` can write. Creating the account and the directory needs `sudo` once; the
`sea-forge contract init` command prints the commands and runs nothing privileged itself, following
the gateway runbook's rule that nothing runs a privileged command by itself.

**Layout.**

```text
/var/lib/godspeed/contracts/
  policy/decision-classes.md          # blast-radius class per operation type (S6)
  <client-scope>/<contract-id>/
    criteria.md                       # claims, mandatory or supporting, and the rule for each
    tasks.md                          # the task set (list file)
    regression.md                     # the regression set (list file)
    prediction.md                     # the proposer's prediction, written before evaluation
    MANIFEST.sha256                   # sha256 of each file above, sorted by path
```

`contract:<sha256>` is the SHA-256 of `MANIFEST.sha256`.

**Freezing.** `sea-forge contract freeze <draft-dir> --scope <client-scope>` validates the draft
(each file parses, every rule name is in the fixed set, `tasks.md` has at least the row count the
criteria require, and every claim declares a rule), then runs `sudo -u godspeed-contracts` to copy
it into a new `<contract-id>` directory, writes the manifest, and prints the digest. A frozen
directory is never changed; a revision is a new directory.

**The one condition this rests on.** `sudo` for the owner's account must ask for a password. If it
does not (`NOPASSWD`), any agent running as the owner can freeze a contract, and the separation is
gone. `sea-forge contract init` checks this (`sudo -n true` must fail) and refuses to proceed if it
succeeds. Checked on the owner's host on 2026-12-04: it fails, so the condition holds. `sudo` also
caches a typed password for a few minutes; `contract freeze` runs `sudo -k` before it starts and again
when it ends, success or failure, so no cached credential outlives the freeze (DR-3). The parent `/var/lib/godspeed` is owned by root, so the owner's account cannot rename or
remove the contract directory either.

**Held-out tasks.** In loop 1 the candidate is produced by TokenEconomizer's deterministic analysis,
so there is no proposer to overfit. When the Elephant proposes (S7), a contract gains `held-out.md`
with mode 0640 and group `godspeed-eval`, readable by the evaluator's account and not by the
owner's account the agents run under. That is a requirement of S7, recorded here so S7 does not
forget it.

**At allow.** The improvement operation's action carries `parameters.contract_ref` (a contract id
and its claimed `sha256`). In `decide`, SEA-Forge resolves the id under the contracts root only,
checks that every file in it is owned by the `godspeed-contracts` account, recomputes the manifest
digest, and compares it with the claimed one. On a match and an allow verdict it pushes
`contract:<sha256>` into the decision's `policy_refs`, the same way `bind_criteria` pushes
`settlement-criteria:<sha256>`. Any failure is a deny with reason `contract_unbound`.

**At settlement.** `allowed_operation` reads `contract:` back from `policy_refs` beside
`settlement-criteria:`. CEP settlement recomputes the digest from the contract directory and
refuses with `contract_digest_mismatch` if it differs from the bound one, and refuses a report whose
`contract_sha256` differs, as it already refuses changed criteria.

**At evaluation.** The runner also re-hashes the contract directory before judging and stops with
outcome `unresolved` and basis `contract_digest_mismatch` on a difference. This is a second check;
the decider's check above is the one that counts.

### 5. The contract file format

Contracts use the artifact-native design's list-file format (its section 6.2: Markdown with a
frontmatter `type:` line and one pipe table), so a person can read and, from S7, edit them at the
desk. `criteria.md`:

```markdown
---
type: godspeed-contract-criteria
contract_version: 1
---
| claim_id | statement | mandatory | ground | rule | evidence |
|---|---|---|---|---|---|
| C1 | pass rate not below baseline by more than 5 points | yes | empirical | paired_noninferiority(margin=0.05, level=0.90) | runner report |
| C2 | tool-schema tokens per session fall by at least 10% | yes | conformance | static_ratio(max=0.90) | TE estimate |
| C3 | every regression task still passes in at least 2 of 3 repeats | yes | empirical | regression_majority(min=2) | runner report |
```

The `ground` column is a heading for the author, not a field anything branches on. A reference claim
adds `source: <sha256>` in its rule. The rule names form a small fixed set implemented by the
evaluator: `paired_noninferiority`, `static_ratio`, `regression_majority`, `reference_match`,
`fields_present`, `human_judgment`. A rule outside the set is refused at freeze.

### 6. The paired runner (S4)

The T18 procedure is generalized from one study to any contract. T18's runner is a Python script
(`.agents/evidence/godspeed-bounded-judgment/T18/run_paired.py`, phases `acquire`, `score`,
`report`, standard library plus `yaml`, append-only `observations.jsonl`). The generalized runner
keeps that language, those phases and that append-only store, and moves from an evidence folder to
`scripts/improvement/` in sea-rs. T18's own script stays where it is as the record of T18. The
runner does four things: build arms, run tasks, compute the frozen rules, and submit a report as
evidence. It reads the contract through `sea-forge contract show <id> --json`, so the contract
format has one parser (in Rust).

**6.1 Tasks from Git history (S4, `cognate`).** A task is a commit C whose diff changes both test and
non-test files and whose new or changed tests fail at C's parent and pass at C. The task's input is
the parent tree with C's test changes removed and C's commit message as the instruction. Its oracle
is C's test changes applied after the agent finishes, then the package's test command. The builder
writes `tasks.md` and `regression.md` drafts for the owner to freeze. Regression tasks are tasks the
baseline passes in at least 2 of 3 repeats of the A/A arm.

**6.2 Arms.** An arm is a commit of the repository's agent configuration. Baseline is the current
configuration; candidate is the configuration after TokenEconomizer's `toolprune apply`, committed on
a branch. Each task run uses a fresh Git worktree at the task's parent with the arm's configuration
copied in.

**6.3 The agent under test.** One pinned model and one pinned headless agent command for every run,
recorded in the report. The runner does not choose the model per run.

**6.4 Order and cost.** First the A/A arm: baseline twice, three repeats each, 30 tasks
(180 runs). If the A/A difference's one-sided 90% lower bound is below −5 points, noise is too
large: the outcome is `unresolved` and the candidate is not run. Otherwise the candidate runs three
repeats (90 runs), and its comparison uses the first baseline arm. Total 270 runs. Each run has a
ceiling of 150,000 tokens and 15 minutes; the whole experiment has a ceiling set by D10 (from the
first week's measured spend). Hitting either ceiling stops the run with outcome `unresolved`. Runs
are sequential, one at a time, because of the host's memory (about 4 GB free).

**6.5 Rules.** Per task, an arm passes if the oracle passes in at least 2 of its 3 repeats.
`paired_noninferiority` computes the candidate's pass rate minus the baseline's, with a paired
bootstrap over tasks (10,000 resamples, seed recorded), and is `supported` when the one-sided lower
bound at the stated level is at least minus the margin, `contradicted` when the upper bound is below
minus the margin, and `unresolved` otherwise. An exact McNemar test on tasks whose majority result
differs is reported for information and does not decide. `static_ratio` compares TokenEconomizer's
tool-schema token estimate for the two configurations. `regression_majority` requires every
regression task to pass in at least the stated number of candidate repeats.

**6.6 Report.** `report.json` holds the contract digest, arm commits, model and command, per-task
per-repeat results, oracle logs' digests, rule outputs, token and time totals, and the runner's
version. It is written to `.agents/evidence/improvement/<contract-id>/` in the repository being
improved, and its digest is submitted to SEA-Forge as evidence; the run's agent events reach
RealityTrace through the existing TokenEconomizer tap.

**6.7 Identity.** The runner submits evidence under its own actor, different from the proposer's
(TokenEconomizer in loop 1, the Elephant from S7). SEA-Forge records both. The report carries
`verifier_sha256`, the SHA-256 of the runner's files; CEP's existing check that a settlement
declaration echoes the request's `verifier_sha256` (`verify_declaration_echoes_request`) then ties
the result to the runner version the operation was opened with.

### 7. Disposition, residue, activation and rollback (S5)

**Opening and settling.** Two new CLI commands drive the CEP path in process, calling
`cep_authority::respond` on the local Cell root as the server does:

- `sea-forge improve open --contract <id> --scope <scope> --proposer <actor> --verifier-sha256 <h>`
  sends an operation whose `claims` are the contract's claim ids and whose parameters carry
  `contract_ref`, `scope` and `verifier_sha256`. SEA-Forge decides and binds as in section 4.
- `sea-forge improve settle --operation <id> --report <report.json> --evaluator <actor>` submits one
  evidence item per claim through `submit_evidence`, then settles with the residue (below).

**Disposition.** Each contract claim is a CEP claim. The runner maps a rule's outcome to evidence:
`supported` becomes one supporting item, `contradicted` one contradicting item, and `unresolved` no
item. CEP's existing settlement then gives each claim its status, and an unevidenced claim stays
unsettled, which is the canon's U (K4). The operation is accepted only if every mandatory claim is
supported. Any mandatory claim contradicted rejects; any unresolved or inconsistent escalates. No new
settlement engine is written.

**Residue.** The settlement record gains an optional, additive `residue` object: `problem_key`,
`cause_hypothesis`, `candidate_digest`, `prediction` (copied from the frozen `prediction.md`),
`observed` (rule outputs), `cost` (tokens, wall time, owner minutes), `applicability` (repository,
model, agent command), `generation` (the improvement-policy version), `proposer`, `evaluator`,
`scope`, and `evidence` (RealityTrace digests). Readers that do not know the field ignore it.

**Disposition card.** `sea-forge disposition card <operation>` renders one page from the settlement:
outcome per claim, the paired difference with its interval, regressions, cost difference, prediction
against observation, rollback reference and residue. `sea-forge disposition digest --week <iso-week>` collects the
week's cards into one Markdown file under `.agents/dispositions/<iso-week>.md`.

**Activation (loop 1).** After an accepted disposition, activation runs TokenEconomizer's
`toolprune apply` for `cognate` and commits the changed configuration with the case reference in the
commit message. It is recorded as a governed operation whose class comes from the decision-class
policy (owner in loop 1 unless the owner sets otherwise).

**Rollback.** A rollback is a new case whose candidate is the previous configuration (TokenEconomizer
`restore` or `git revert`). It runs the regression set once (one repeat) to show the baseline result
is restored. If the reverted activation was automatic and the reason is a regression, a failed
rollback check or the owner's objection, the circuit breaker applies (section 8).

### 8. Decision triage (S6)

**Policy file.** `policy/decision-classes.md` in the contract directory is a list file with one row
per operation type: `operation`, `blast_radius`, `automatic_when`, `owner_when`. Its rows are the 14
classes in `DECISION-LOG.md` G4-Q29. SEA-Forge loads it by digest at start and on reload and records
the digest in every decision it makes from it.

**At decision.** Triage only ever raises. It runs in `decide` after SEA-Forge's existing evaluation
and never turns that evaluation's deny or escalate into an allow. On an allow:

- If the operation type is not in the policy, or its class is `cross_cutting` or `irreversible`, or
  any of its `automatic_when` conditions does not hold, the verdict becomes `Escalate` with reason
  `owner_class`.
- Otherwise the allow stands, the decision carries `class:auto` and `decision-classes:<sha256>` in
  `policy_refs`, and the decision appears as a card in the week's digest.

A condition is a name from a fixed set, and it holds when the request cites a settled receipt for a
claim of that name in the same scope. So every automatic decision rests on settled evidence, judged
like any other claim. The set: `disposition_supported`, `regression_passed`, `rollback_ref_present`,
`lab_only`, `tests_not_weakened`, `lockfile_patch_minor`, `zero_callers_on_main`,
`reversible_toggle`, `scope_narrowing`, `within_spend_ceiling`, `ci_green`, and
`standing_authorization:<name>`. A name outside the set makes the policy file fail to load.

The proposer's request may state a class. SEA-Forge uses the higher of the stated and the policy
class. `owner_class` is added to the reasons the owner may approve through the existing approval
path (`approvable`), so an owner-class escalation is resolved the same way a `policy_escalate` is.

**Circuit breaker.** SEA-Forge keeps an append-only ledger stream `decision-class-holds` under the
Cell root. A rollback operation names the operation it reverts (`parameters.reverts`) and a cause
(`regression`, `rollback_check_failed` or `owner_objection`). When it settles and the reverted
decision carried `class:auto`, SEA-Forge appends a hold for that operation type. While a hold stands,
triage treats the type as `owner`. Clearing a hold is the operation type
`decision_class_hold_clear`, which is always owner class. Holds only raise a class.

### 9. Client scope (S6)

A scope is `owner` (the owner's own material), `global` (fit for the shared library), or
`client:<id>`. Every improvement operation, residue object, contract (by its directory), candidate
and registered artifact carries one. Records written before this design have none and are read as
`owner`.

THOTH's `ask` today reads the whole ledger and stores its `case_id` without filtering by it. It
gains a required `scope` argument. Between opening the ledger snapshot and answering, it drops every
record whose scope is neither the asked scope nor `global`. So a question asked in `client:B` never
sees `client:A` or `owner` material, and a question asked as `owner` never sees client material.

Activation into `~/.agents` (the shared library) is the operation type `library_activate`. SEA-Forge
denies it with `scope_violation` unless the operation's scope is `global` and every evidence item
it cites is `global` or `owner`. External proposers receive only in-scope material.

**Direct writes to `~/.agents` (DR-2).** Agents that run as the owner's account can write
`~/.agents` without asking SEA-Forge. That cannot leak client material as long as no client
material is reachable by those agents, so the gap is closed by order of work:

1. **No client scope before S7.** Until the contained per-client lab exists (S7: hardened Cell,
   desk-door grant), SEA-Forge denies any improvement operation whose scope is `client:<id>` with
   reason `client_scope_unavailable`, and `contract freeze` refuses `--scope client:*`. Loop 1
   (`cognate`, scope `owner`) and the insurance demonstration (synthetic documents) need none.
2. **From S7, client labs run contained.** A client lab is a hardened Cell under its own account,
   with no write access to `~/.agents`. Its outputs leave only through the governed write, which
   carries the scope, so a client candidate reaching the library must pass `library_activate`.
   `~/.agents` becomes an attached Project, and owner-account agent writes to it go through the
   grant (AN-C3).
3. **A backstop at all times.** A pre-commit hook in the `~/.agents` repository refuses a commit that
   adds a skill file without `scope: global` in its frontmatter, or changes one to any scope other
   than `global`. It catches mistakes; it is not the boundary.

### 10. The two demonstrations

**Cross-domain (S5b, G7).** One case with the three claims in CUJ 8, using `reference_match` (the
quoted clause appears verbatim in the policy document pinned by digest), `fields_present`, and
`human_judgment` (a named reviewer's recorded attestation). It needs no new code beyond those three
rules. It shows the lifecycle does not depend on tests or code execution. It does not show the design
serves insurance work at scale.

**Verification compression (S6, G8).** Pick one judgment that recurs in Gauntlet's `ModelJudgment`
rung or in NeatCode reviews. Build a held-out set of cases with known answers plus planted failures.
Write a deterministic check. Run both on the set. Accept the check if its false-acceptance count is
not higher than the judgment's and keep the judgment for cases the check returns `unresolved`. It
shows one cheaper check can replace one judgment without accepting more wrong answers. It does not
show compression in general.

### 11. Agents propose and outputs are registered (S7, S9)

These stages use the artifact-native design as written, with the changes in the S7-S9 table of the
Detailed Implementation Plan:

- **S7.** Attached Projects and the `file:` binder (AN-0); the desk-door grant and governed write
  (AN-1), whose issuer refuses any grant naming the contract directory, its parents, or activation
  files, and whose Elephant grants name only the lab-proposals and residue directories (AN-C2);
  `~/.agents` attached as a Project (AN-C3); registration at accepted disposition (AN-3, AN-C1);
  per-artifact compare-and-swap pins replacing TokenEconomizer/Git activation; held-out files
  unreadable to agents (section 4); the Elephant selecting through THOTH.
- **S9.** The artifact-IP verbs (register, transition, verify, attest) on the server; per-transition
  case and run ids; retirement and demotion as forward transitions; rights profiles at registration;
  stage transitions as ordinary governed cases whose contract is the pipeline's existing validation;
  AN-2 (the file-backed panel) before the first contract a person edits at the desk.

If S7's dependencies (#141, #142, #137 / Cognate #98, #117, a `hardened` Cell) slip, S0-S6 still
deliver G1-G10 and G13; G11, G12 and G14 wait. Nothing in S0-S6 depends on S7.

### 12. Failure modes

| Event | What happens |
|---|---|
| A run completes with no criterion | `Escalated`, `no_criterion`; never accepted |
| Contract files changed after freeze | file system refuses; a copy elsewhere fails `contract_digest_mismatch`; outcome `unresolved` |
| A/A noise above the margin | outcome `unresolved`; candidate not run; residue records the noise |
| Token or time ceiling hit | run stops; outcome `unresolved`; cost recorded |
| Fewer than 30 qualifying tasks | contract cannot be frozen with `tasks.md` under 30 rows; fall back to Horizon, then a deterministic-oracle experiment |
| RealityTrace drainer stalled | evidence still submitted by digest from the runner's report; the observation claim is `unresolved` until RealityTrace has it |
| SEA-Forge unreachable | no case is allowed or settled; runs already done keep their report for later submission |
| Activation causes a regression | rollback case; circuit breaker if the activation was automatic |
| Policy file missing or unreadable | every operation escalates to the owner |
| A client-scope operation before S7 | denied `client_scope_unavailable` |
| A new skill without `scope: global` committed to `~/.agents` | the pre-commit hook refuses it |
| A proposer states a lower class than the policy | the policy's class is used |

### 13. Interfaces changed

| Interface | Change | Stage |
|---|---|---|
| SEA-Forge settlement | `no_criterion` basis on `Escalated`; optional `residue` object | S1, S5 |
| SEA-Forge allow (CEP) | `parameters.contract_ref`; `contract:<sha256>` in `policy_refs`; deny `contract_unbound`; settlement refuses `contract_digest_mismatch` | S3 |
| SEA-Forge authority (CEP) | loads `decision-classes.md` by digest; `owner_class` escalation (approvable); `class:auto` ref; `decision-class-holds` stream; `library_activate` scope check | S6 |
| CEP settlement declaration | optional `residue` object | S5 |
| THOTH `ask` | required `scope` argument and filter | S6 |
| `sea-forge` CLI | `contract init/freeze/show`, `improve open/settle`, `disposition card/digest`, `ledger audit-no-criterion` | S1, S3, S5 |
| Paired runner | `scripts/improvement/` (Python), phases `build-tasks`, `run`, `score`, `report`, `submit` | S4 |
| Artifact-native interfaces | as in that design, with AN-C1 to AN-C6 | S7, S9 |

## Alternatives Considered

The full list with reasons is `concepts_brief.md`, "Alternatives Weighed". The choices that shape
this plan:

### Alternative A: Protect the contract only by refusing grants that name it

*   **Pros**: uses the artifact-native grant; no new account.
*   **Cons**: agents working from the command line write as the owner's account and never pass the
    desk door; criteria could also travel inside proposals.
*   **Reason for Rejection**: it does not stop the agents that exist. Kept as a second layer from S7.

### Alternative B: Hold loop 1 until the desk-door grant exists

*   **Pros**: one write path from the start.
*   **Cons**: about 2-3 months, gated on tickets owned elsewhere; adds nothing to loop 1's protection.
*   **Reason for Rejection**: loop 1 can be protected by the contract directory now.

### Alternative C: Gauntlet as the loop-1 evaluator

*   **Pros**: contained execution and an eight-condition gate already exist.
*   **Cons**: candidates are limited to Gauntlet configuration keys; no repeats; no quality metric;
    the positive path has not run.
*   **Reason for Rejection**: the T18 procedure is the only paired procedure that has run. Gauntlet is
    unified in S8.

### Alternative D: Activation through the WP-22 saga

*   **Pros**: has `Freeze`, `Pin`, `Stamp`, `Complete`, `Rollback` steps and a sticky uncertain state.
*   **Cons**: pins whole worlds in its own log, has no production caller, and a rollback after
    `Complete` ends `Uncertain` rather than reverting.
*   **Reason for Rejection**: Git and TokenEconomizer already give a recorded, reversible activation;
    per-artifact pins come in S7; the saga is deleted after.

### Alternative E: Add contract fields to the CEP criteria record

*   **Pros**: one record.
*   **Cons**: that record is one threshold pair for the whole service; changing it strands pending
    settlements.
*   **Reason for Rejection**: a per-case `contract:<sha256>` in the allow binds a contract without any
    global change.

### Alternative F: Register every settled write as an artifact

*   **Pros**: every file has an identity at once.
*   **Cons**: duplicates settlement facts; grows without bound; the artifact-native design says its
    settlement reference is "not a journal of edits".
*   **Reason for Rejection**: registering at an accepted disposition gives one record per artifact
    that matters.

### Alternative G: Artifact-IP stages as the record of capability

*   **Pros**: one ladder.
*   **Cons**: `sea-forge-capability` already derives demonstrated capability from settlements;
    `capitalize` has heavy prerequisites unrelated to capability.
*   **Reason for Rejection**: they answer different questions. `capitalize` may cite capability
    records.

### Alternative H: A new outcome vocabulary (satisfied, unsatisfied, undetermined)

*   **Pros**: matches the prompt's words.
*   **Cons**: a fifth vocabulary with no implementation.
*   **Reason for Rejection**: the judge words exist and map to the canon's S, F, C, U.

### Alternative I: Zero regressions by McNemar as the safety rule

*   **Pros**: simple.
*   **Cons**: no power at 30 tasks; a non-significant result is not evidence of no regression.
*   **Reason for Rejection**: an A/A noise run, three repeats and a stated non-inferiority margin
    measure what can be measured. McNemar is reported for information.

### Alternative J: Tasks replayed from recorded sessions

*   **Pros**: real work.
*   **Cons**: the spool has no inputs; prompts are in private transcripts; there is no oracle.
*   **Reason for Rejection**: tasks from Git history have known answers without reading transcripts.

### Alternative K: Let the proposer set its decision's class, or invent a new risk vocabulary

*   **Pros**: flexible.
*   **Cons**: the system could lower its own classes; a second vocabulary beside Gauntlet's.
*   **Reason for Rejection**: policy sets the class from Gauntlet's `BlastRadius`; any component may
    raise it and none may lower it.

### Alternative L: A retrieval index now (RuVector or pgvector)

*   **Pros**: ready when the Elephant needs it.
*   **Cons**: nothing reads it in S0-S6.
*   **Reason for Rejection**: built when a loop needs retrieval; pgvector first; always rebuildable.

--------------------------------------------------------------------------------

## Non-Functional Requirements

*   **Security and privacy.**
    - The contract account is the boundary between the improver and its judge. Its creation is a
      one-time privileged step the owner runs.
    - Held-out files must be unreadable to agents before the Elephant proposes (S7).
    - Scope tags are enforced in THOTH's code and by SEA-Forge for governed activation into
      `~/.agents`. No client-scope operation is allowed before S7's contained labs exist (DR-2), so
      owner-account agents never hold client material; a pre-commit hook in `~/.agents` is a
      backstop only.
    - The paired runner sends task inputs and repository content to the pinned model provider; tasks
      come from repositories the owner already uses with that provider, so no new class of data
      leaves the host. Client repositories need the client's scope and the client's agreement before
      they host an experiment.
    - The Jetson endpoint is not used until it requires a caller-held key.
*   **Cost and performance.**
    - Loop 1 is 270 agent runs under per-run (150,000 tokens, 15 minutes) and total ceilings.
    - Runs are sequential on WSL (about 4 GB free); `cognate`'s `bun test` per task, never a Rust
      workspace build.
    - Static cost measurement needs no agent runs.
*   **Rollout and rollback.**
    - 0a uses an existing status, so persisted readers do not break.
    - The `residue` object is optional and additive; readers ship first.
    - 0b ships after one warning release.
    - Activation is reversible by TokenEconomizer `restore` or `git revert`, each as its own case.
    - The decision-class policy is a file the owner edits and freezes; removing it sends every
      operation to the owner.

--------------------------------------------------------------------------------

### Additional Resources

*   `concepts_brief.md`, `synthesis.md`, `DECISION-LOG.md` (this directory)
*   `recon/R1`-`R15`, `recon/M1`-`M5`, `egm-review/`
*   `../2026-12-03-artifact-native-knowledge-work/design.md` (base file plan for S7-S9)
*   `/home/sprime01/projects/godspeed-growth/GLOSSARY-MAP.md` and the canon it maps

### Future Improvements

*   **Replay over recorded experiment trees** (Dream-RSI's reveal-only replay) once enough cycles
    exist, to compare selection policies without paying for live runs.
*   **Contrastive probes and parallel candidates** (Harness²) as cheap signals during work, never as
    settlement evidence.
*   **Changing edit budgets, novelty on stall and pruning of accumulated edits** (RRSI), once the
    library of accepted changes is large enough to need them.
*   **Capability calibration** (CEP RFC-0001, item response theory) once there are enough tasks and
    results to fit it, with the held-out assessment it lacks.
*   **A local model as leakage critic or second judge** on the Jetson, after D11's key exists.
*   **Neural surfaces** (adapters, activation steering) only on demonstrated need and with an
    open-weight runtime.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

Paths are relative to the repository named in each group heading. SEA-Forge is `~/projects/sea-rs`
at `188a823b`; line numbers come from `recon/R15-implementation-anchors.md` and are for finding the
place, not for editing blind. Each step is one reviewed pull request unless stated otherwise.
Another agent is working in sea-rs; every step starts from a fresh worktree on `origin/main`.

### Order of work

| Step | Stage | Content | Needs |
|---|---|---|---|
| 1 | S0 | Baselines and re-checks | nothing |
| 2 | S1 | Fail closed (0a), producers of empty criteria, audit command, planner warning | nothing |
| 3 | S2 | M0 (#118 re-scoped) | step 2 |
| 4 | S3 | Contract library, CLI and directory; contract binding on the CEP path | step 2 |
| 5 | S4 | Paired runner and the `cognate` task set | step 4 |
| 6 | S5 | Residue, `improve open/settle`, disposition card and digest; loop 1 and its three adversarial checks | steps 3, 5 |
| 7 | S5b | Cross-domain demonstration | step 6 |
| 8 | S6 | 0b, decision triage, circuit breaker, client scope, verification compression | step 7 |
| 9 | S7 | Re-check anchors; the artifact-native increments with the changes below | step 8 and #141, #142, #137 / Cognate #98, #117, a `hardened` Cell |
| 10 | S8, S9 | Elephant selection; Gauntlet unification; convergence deletions; the artifact-IP work | step 9 |

### Target Files to Create/Modify

#### A. S0: baselines (sea-rs; no code)

##### 1. `.agents/reports/2026-12-04-verifiable-recursive-improvement/baselines.md` (Create)

*   **Type / Scope**: measurement record.
*   **Proposed Changes**: today's values, each with the command that produced it and `date -u`:
    tokens per agent session (TokenEconomizer `te toolprune measure` for `cognate`); settlement
    events by status and basis from the local Cell ledger; RealityTrace drainer state and the `sxr`
    version on PATH; the age of `cognate`'s toolprune proposal (`te toolprune show`); the count of
    `cognate` commits that qualify as tasks by the rule in Technical Plan 6.1 (counted, not built).
    Why: G4 and G8 are differences from a baseline, which has to exist before anything changes.

#### B. S1: fail closed (sea-rs)

##### 2. `crates/sea-forge-core/src/types.rs` (Modify)

*   **Type / Scope**: core types.
*   **Proposed Changes**: on `SettlementCriteria` (struct at about line 753) add
    `pub fn declares_criterion(&self) -> bool`, true when any of the fields listed in Technical Plan
    section 3 is set. Doc comment naming the CEP type of the same name in `cep.rs` and saying it is a
    different type. Why: one definition of "has a criterion" for the settlement, the planner and the
    audit.

##### 3. `crates/sea-forge-settlement/src/lib.rs` (Modify)

*   **Type / Scope**: local settlement.
*   **Proposed Changes**: in `settle_inner` (line 40), after the authority-verdict branches
    (`authority_escalate`, `authority_deny`) and before the write-only branch, return status
    `Escalated`, basis `["authority_allow", "no_criterion"]` and `review_required = true` when
    `!claim.criteria.declares_criterion()`. Why: G1.

##### 4. `crates/sea-forge-settlement/tests/no_criterion.rs` (Create)

*   **Type / Scope**: integration test.
*   **Proposed Changes**: (a) a completed run, exit 0, default criteria: `Escalated`,
    `no_criterion`, `review_required`; (b) the same through `settle_with_captured_criteria`; (c) a
    write-only claim with empty `required_artifacts`: `Escalated`; (d) each single criterion field set
    alone makes the claim judged as before (one case per field); (e) an authority deny still wins.
    The first test is written and run before step 3's change; its failure is the runtime
    confirmation of the defect (Open Questions). Why: G1.

##### 5. `crates/sea-forge-cli/src/commands/manager.rs` (Modify)

*   **Type / Scope**: manager proposals.
*   **Proposed Changes**: in `synthesized_proposal` (line 292) set `require_approval: true` in the
    item's `settlement_criteria`. Why: these items are owner judgments; saying so is a criterion.

##### 6. `crates/sea-forge-planner/src/templates.rs` and `crates/sea-forge-planner/src/lib.rs` (Modify)

*   **Type / Scope**: built-in plan templates.
*   **Proposed Changes**: each of the ten `SettlementCriteria` sites in `templates.rs` (lines 354,
    670, 700, 720, 747, 814, 836, 960, 1118, 1217) and the three in `lib.rs` (40, 119, 177) is read;
    a site that builds an item running a process sets `require_exit_zero: true`; a site that builds an
    item judged by a person sets `require_approval: true`; a site inside `#[cfg(test)]` is left alone.
    The pull request lists each site and the choice made. Why: normal work must not reach the
    `no_criterion` path.

##### 7. `crates/sea-forge-planner/src/criteria.rs` (Modify)

*   **Type / Scope**: plan validation.
*   **Proposed Changes**: `verify_item_criteria` (line 267) returns a `no_criterion` warning for an
    item whose criteria declare none. A constant `NO_CRITERION_IS_ERROR` (false in S1) chooses
    warning or error. Why: 0b ships as a one-line change in S6 after a warning release.

##### 8. `crates/sea-forge-planner/tests/no_criterion_templates.rs` (Create)

*   **Type / Scope**: test.
*   **Proposed Changes**: every built-in template, derived with `derive_from_template`, yields items
    that all declare a criterion. Why: stops a new template from reintroducing empty criteria.

##### 9. `crates/sea-forge-cli/src/commands/ledger.rs` (Modify)

*   **Type / Scope**: CLI.
*   **Proposed Changes**: subcommand `audit-no-criterion [--json]`: reads settlement events and lists
    those with status `Accepted` whose basis is a subset of `authority_allow`, `write_only`,
    `legacy_unattributed_criteria`. Read-only. Registered beside the existing ledger subcommands.
    Why: past acceptances are flagged, never rewritten.

##### 10. `crates/sea-forge-server/src/sfwp/run_views.rs` (Modify)

*   **Type / Scope**: run view.
*   **Proposed Changes**: where basis strings become view text (lines 749-821), `no_criterion` reads
    "No criterion was declared; held for review". Why: the person reviewing sees the reason.

##### 11. `crates/sea-forge-settlement/README.md` (Modify)

*   **Proposed Changes**: state the fail-closed rule and the `no_criterion` basis. Why: the crate's
    contract README.

#### C. S2: M0 (sea-rs)

##### 12. Ticket #118 (re-scoped; drafted for `/to-tickets`)

*   **Proposed Changes**: M0 is one ordinary case settled through the CEP path with a real criterion,
    evidence bound to the case and an outcome in the judge words. The remaining #118 criteria
    (DomainForge snapshot, Workbench outbox, cumulative spend) move to S7 with #142. The file list is
    #118's own; this design adds only the scope change. Why: M0 must not wait for S7's dependencies.

#### D. S3: contracts (sea-rs)

##### 13. `crates/sea-forge-core/src/contract.rs` (Create) and `crates/sea-forge-core/src/lib.rs` (Modify)

*   **Type / Scope**: pure library.
*   **Proposed Changes**:
    - `parse_list_file(text) -> Result<ListFile, ContractError>`: frontmatter (`type:` plus scalar
      keys) and exactly one pipe table; rows as header-to-cell maps; refuses a second table, a missing
      `type:`, or a ragged row.
    - `manifest(dir) -> Result<Manifest, ContractError>`: SHA-256 of each regular file except
      `MANIFEST.sha256`, sorted by relative path; refuses symlinks and subdirectories.
    - `Manifest::text()` (`<sha256>  <path>` per line) and `Manifest::digest()` (SHA-256 of the text).
    - `Contract { id, scope, criteria: Vec<ContractClaim>, files }` and `load_contract(dir)`.
    - `ContractClaim { claim_id, statement, mandatory, ground, rule: Rule, evidence }`.
    - `Rule` is an enum with the six rules and their parameters; parsing an unknown rule name is an
      error.
    - `Scope` enum `Owner`, `Global`, `Client(String)`, with parse and display.
    Why: one parser and one digest for the CLI, the authority and the runner (through
    `contract show --json`). The artifact-native list-file work (AN-2) uses this parser instead of
    writing a second one.

##### 14. `crates/sea-forge-core/tests/contract.rs` (Create)

*   **Proposed Changes**: parsing of each file type; refusal cases (two tables, unknown rule, missing
    type, ragged row, symlink in the directory); the manifest digest is stable under file order and
    changes when one byte changes. Why: the digest is the boundary.

##### 15. `crates/sea-forge-cli/src/commands/contract.rs` (Create) and `crates/sea-forge-cli/src/commands/mod.rs` (Modify)

*   **Type / Scope**: CLI.
*   **Proposed Changes**:
    - `contract init`: checks that `sudo -n true` fails (else refuses: "sudo must ask for a
      password"); checks whether the `godspeed-contracts` account and `/var/lib/godspeed/contracts`
      exist; prints the commands to create them (account with no login shell, root-owned
      `/var/lib/godspeed`, contracts directory owned by `godspeed-contracts`, mode 0755). Runs nothing
      privileged.
    - `contract freeze <draft-dir> --scope <scope> [--id <id>]`: validates with `load_contract`;
      refuses fewer task rows than the criteria require; then runs
      `sudo -u godspeed-contracts install -d` and `install -m 0644` for each file into
      `<root>/<scope>/<id>/`, writes `MANIFEST.sha256` the same way, re-reads it, and prints
      `contract:<sha256>`. Refuses an existing id. Runs `sudo -k` before the first and after the last
      `sudo` call, on every exit path (DR-3).
    - `contract show <id> --json`: the parsed contract plus its digest and file owners.
    - `contract verify <id>`: recomputes the digest and checks ownership.
    - The contracts root defaults to `/var/lib/godspeed/contracts` and is overridable only by
      `SEA_FORGE_CONTRACTS_ROOT` for tests.
    Why: CUJ 2.

##### 16. `crates/sea-forge-authority/src/contract_binding.rs` (Create) and `crates/sea-forge-authority/src/lib.rs` (Modify)

*   **Type / Scope**: authority.
*   **Proposed Changes**: `resolve_bound_contract(root, contract_ref) -> Result<String, ContractBindError>`:
    resolves the id under the contracts root only (no `..`, no absolute path), checks every file's
    owner uid equals the `godspeed-contracts` uid (looked up by name at start), recomputes the
    digest, and compares. Unix only; on other platforms it returns `ContractBindError::Unsupported`
    and the operation is denied. Why: the decider, not the runner, checks the contract.

##### 17. `crates/sea-forge-authority/src/cep.rs` (Modify)

*   **Type / Scope**: CEP decision and settlement.
*   **Proposed Changes**:
    - Beside `bind_criteria` (line 1073) add `bind_contract`: when the action has
      `parameters.contract_ref` and the verdict is allow, call `resolve_bound_contract`; on success
      push `contract:<sha256>`; on failure change the verdict to deny with reason `contract_unbound`.
      Called where `bind_criteria` is called (lines 1224, 1246).
    - `AllowedOperation` (built at about line 1862) gains `contract_sha256: Option<String>` read from
      `policy_refs` the way `criteria_sha256` is (1866-1870).
    - In CEP `settle_inner` (line 2161), after the criteria check at 2175: when `contract_sha256` is
      set, recompute through `resolve_bound_contract` and refuse with `contract_digest_mismatch` on a
      difference, and refuse a declaration whose `contract_sha256` differs from the bound one.
    Why: G3.

##### 18. `crates/sea-forge-authority/tests/cep_contract_binding.rs` (Create)

*   **Proposed Changes**: using a temporary contracts root owned by the test user and the uid
    override for tests: an allow binds `contract:<sha256>`; a changed file after allow makes
    settlement refuse `contract_digest_mismatch`; a wrong claimed digest is denied
    `contract_unbound`; a path with `..` is denied; a file owned by another uid is denied (skipped
    with a printed reason when the test cannot create one). Why: G3 and CUJ 5 (b).

##### 19. `docs/reference/contracts.md` (Create)

*   **Type / Scope**: reference.
*   **Proposed Changes**: the contract directory, the account, the `sudo` password condition, the
    file formats, the six rules, `contract:` binding and the refusal reasons. Why: owners and agents
    read one place.

#### E. S4: the paired runner (sea-rs, cognate)

##### 20. `scripts/improvement/paired_runner.py` (Create)

*   **Type / Scope**: Python 3, standard library plus `yaml`, like T18's runner.
*   **Proposed Changes**: subcommands:
    - `build-tasks --repo <path> --since <date> --test-cmd <cmd> --out <draft-dir>`: the rule in
      Technical Plan 6.1; each candidate commit's tests are run at the parent (must fail) and at the
      commit (must pass), one at a time, in a fresh worktree under the scratch root; writes
      `tasks.md` (columns `task_id`, `commit`, `parent`, `package`, `test_files`, `instruction_sha256`)
      and a log of rejected commits with the reason.
    - `run --contract <id> --arm <name>=<commit> --repeats 3 --agent-cmd <cmd> --model <id>`: for
      each task and repeat, a fresh worktree at the parent with the task's test changes removed and
      the arm's agent configuration copied in; runs the pinned headless agent with the commit
      message as the instruction under the per-run ceilings; then applies the test changes and runs
      the package test command; appends one line to `observations.jsonl` (task, arm, repeat, pass,
      tokens, seconds, oracle log digest). Skips lines already present, so a stopped run resumes.
    - `score --contract <id>`: computes each claim's rule (file 21) into `scores.json`.
    - `report --contract <id>`: writes `report.json` (Technical Plan 6.6) with `contract_sha256`
      and `verifier_sha256` (the SHA-256 of the files in `scripts/improvement/`).
    - `submit --contract <id> --operation <op>`: calls `sea-forge improve settle`.
    Before `run` and `score` it calls `sea-forge contract verify` and stops on a difference. It never
    writes inside the contracts root. Why: K5, G4.

##### 21. `scripts/improvement/rules.py` (Create)

*   **Proposed Changes**: `paired_noninferiority(baseline, candidate, margin, level, seed)` (paired
    bootstrap over tasks, 10,000 resamples), `exact_mcnemar(b, c)` (reported only),
    `static_ratio(before, after, max)`, `regression_majority(results, min)`,
    `reference_match(quote, document_bytes, source_sha256)`, `fields_present(doc, fields)`,
    `human_judgment(attestation)`. Each returns `supported`, `contradicted` or `unresolved` with its
    numbers. Why: the frozen rules, in one place.

##### 22. `scripts/improvement/README.md` (Create)

*   **Proposed Changes**: what the runner does and does not decide, the ceilings, the resume rule, and
    that it is the generalization of T18's `run_paired.py`. Why: contract README for the folder.

##### 23. `scripts/tests/test_improvement_rules.py` (Create)

*   **Proposed Changes**: `unittest` cases with fixed seeds: identical arms are `supported`; a
    candidate 20 points worse on 30 tasks is `contradicted`; 3 tasks give `unresolved`;
    `reference_match` fails on a changed source digest; McNemar exact values for small tables. Why:
    the rules are the judge.

##### 24. `/var/lib/godspeed/contracts/owner/cognate-toolprune-1/` (Create, by the owner's freeze)

*   **Proposed Changes**: `criteria.md` (the three claims in Technical Plan section 5),
    `tasks.md` (at least 30 rows from `build-tasks`), `regression.md` (filled after the A/A arm, so
    this contract is frozen in two versions: `-1a` without regression rows for the A/A arm, `-1b`
    with them for the candidate arm), `prediction.md` (TokenEconomizer's expected token cut and the
    expected pass-rate change, written before any run). Why: the contract for loop 1.

#### F. S5: disposition, residue, loop 1 (sea-rs, cognate)

##### 25. `crates/sea-forge-core/src/types.rs` (Modify)

*   **Proposed Changes**: `Residue` struct with the fields in Technical Plan section 7, all owned
    strings or small structs, `#[serde(default, skip_serializing_if = "Option::is_none")]` where
    optional; `scope: Scope`. Why: one residue shape.

##### 26. `crates/sea-forge-authority/src/cep.rs` (Modify)

*   **Proposed Changes**: the settlement declaration accepts an optional `residue` and stores it in
    the ledger entry unchanged; the receipt built in `receipt_of` (line 1678) carries the residue's
    digest, not its body. Why: G6 without growing the receipt.

##### 27. `crates/sea-forge-cli/src/commands/improve.rs` (Create) and `commands/mod.rs` (Modify)

*   **Proposed Changes**: `improve open` and `improve settle` as in Technical Plan section 7, each
    building the CEP envelope and calling `cep_authority::respond` against the local Cell root with
    the named actor. `settle` reads `report.json`, submits one evidence item per claim through the
    evidence verb (`submit_evidence`, `cep_authority.rs:429`), then settles with the residue built
    from the report and `prediction.md`. Why: CUJ 3.

##### 28. `crates/sea-forge-cli/src/commands/disposition.rs` (Create) and `commands/mod.rs` (Modify)

*   **Proposed Changes**: `disposition card <operation>` prints Markdown: claim outcomes, the paired
    difference and interval, regression failures, cost difference, prediction against observation,
    activation and rollback references, residue. `disposition digest --week <iso-week>` writes
    `.agents/dispositions/<iso-week>.md` with every card of the week and every `class:auto` decision.
    Why: the owner reads one page per decision.

##### 29. `crates/sea-forge-cli/tests/improve_loop.rs` (Create)

*   **Proposed Changes**: on a temporary Cell and contracts root: open, settle with a supporting
    report: accepted with residue; a contradicting report: rejected; a report missing a claim:
    escalated; a fabricated report whose `verifier_sha256` differs from the one at open: refused
    (CUJ 5 a); an empty contract cannot be frozen (CUJ 5 c). Why: the three adversarial checks are
    tests before they are demonstrations.

##### 30. `cognate/.claude/settings.json` (Modify, by activation only)

*   **Proposed Changes**: written by `te toolprune apply` after an accepted disposition, committed
    with `improve: <operation-id>` in the message. No hand edits. Why: G5.

##### 31. `cognate/.agents/evidence/improvement/cognate-toolprune-1/` (Create, by the runner)

*   **Proposed Changes**: `observations.jsonl`, `scores.json`, `report.json`, rejected-commit log.
    Committed in one pull request after settlement. Why: the evidence stays with the repository it
    is about.

#### G. S5b: cross-domain demonstration

##### 32. `/var/lib/godspeed/contracts/owner/insurance-triage-1/` (Create, by freeze) and `.agents/evidence/improvement/insurance-triage-1/` in sea-rs (Create)

*   **Proposed Changes**: a synthetic policy document and claim note written for the demonstration
    (no client material); `criteria.md` with `reference_match`, `fields_present`, `human_judgment`;
    the settled result with the reviewer absent (deferred) and present (decided). Why: G7.

#### H. S6: fail closed at plan time, triage, scope, compression (sea-rs)

##### 33. `crates/sea-forge-planner/src/criteria.rs` (Modify)

*   **Proposed Changes**: `NO_CRITERION_IS_ERROR = true`. Why: 0b.

##### 34. `crates/sea-forge-authority/src/decision_class.rs` (Create) and `src/lib.rs` (Modify)

*   **Type / Scope**: authority.
*   **Proposed Changes**: `DecisionClassPolicy::load(contracts_root)`: reads
    `policy/decision-classes.md` with `parse_list_file`, checks owner uid, records its digest;
    columns `operation`, `blast_radius` (`contained`, `local`, `cross_cutting`, `irreversible`),
    `automatic_when` (comma-separated condition names from the fixed set). An unknown condition or
    blast radius fails the load. `classify(operation_type, cited_receipts, holds) -> Class`
    (`Auto` or `Owner`). A missing or failed policy file makes every operation `Owner`. Why: K10.

##### 35. `crates/sea-forge-authority/src/cep.rs` (Modify)

*   **Proposed Changes**: in `decide` (line 1131), after `evaluate` and the binds, when the verdict is
    allow: call `classify`; `Owner` changes the verdict to `Escalate` with reason `owner_class`;
    `Auto` adds `class:auto` and `decision-classes:<sha256>` to `policy_refs`. `approvable` (line 829)
    accepts `owner_class`. Rollback settlement with `parameters.reverts` and a for-cause `cause`
    appends a hold when the reverted decision carried `class:auto`. Operation types
    `decision_class_hold_clear` and `library_activate` are handled as in Technical Plan sections 8
    and 9. Until the S7 switch `CLIENT_SCOPE_ENABLED` (a constant, false until step 9) is set, any
    operation whose scope is `client:<id>` is denied `client_scope_unavailable` (DR-2). Why: G9, G10.

##### 36. `crates/sea-forge-authority/src/decision_holds.rs` (Create)

*   **Proposed Changes**: the `decision-class-holds` ledger stream under the Cell root: append, list
    active holds by operation type, clear by a settled `decision_class_hold_clear`. Written the way
    existing append-only streams are written in the authority crate. Why: the circuit breaker.

##### 37. `crates/sea-forge-authority/tests/cep_decision_class.rs` (Create)

*   **Proposed Changes**: an unknown operation escalates `owner_class`; a `local` class with its
    conditions met allows with `class:auto`; one condition unmet escalates; a request stating a lower
    class gets the policy class; a request stating a higher class gets the higher; a policy deny is
    never changed to allow; no policy file escalates everything; a for-cause rollback of an automatic
    activation adds a hold and the next one escalates; clearing needs the owner; `owner_class` can be
    approved; a `client:<id>` operation is denied `client_scope_unavailable`. Why: G9, DR-2.

##### 38. `/var/lib/godspeed/contracts/policy/decision-classes.md` (Create, by the owner's freeze)

*   **Proposed Changes**: the 14 rows of G4-Q29 in the format of file 34. Why: K10.

##### 39. `crates/sea-forge-thoth/src/service.rs` and `crates/sea-forge-cli/src/commands/ask.rs` (Modify)

*   **Proposed Changes**: `ask` (line 303) takes `scope: &Scope`; between the snapshot open (332) and
    `answer_question` (358) it filters records by scope (missing scope reads as `owner`); the CLI
    `ask` gains a required `--scope`. Every other caller of `ask` passes the scope of the case it
    serves, or `owner`. Why: G10.

##### 40. `crates/sea-forge-thoth/tests/scope_filter.rs` (Create)

*   **Proposed Changes**: residue in `client:A`, `client:B`, `owner`, `global`; asking in each scope
    returns only that scope plus `global`. Why: CUJ 7.

##### 41. `.agents/evidence/improvement/compression-1/` (Create) and one check under `scripts/improvement/checks/` (Create)

*   **Proposed Changes**: the chosen recurring judgment (picked in S6 from Gauntlet `ModelJudgment`
    records or NeatCode reviews, whichever has more recorded instances), the held-out set with known
    answers and planted failures, the deterministic check, and the settled comparison under its own
    frozen contract. Why: G8.

##### 41a. `~/.agents/tooling/git-hooks/pre-commit` (Create) and `~/.agents/justfile` (Modify)

*   **Type / Scope**: shell hook in the `~/.agents` Git repository.
*   **Proposed Changes**: for each staged `skills/**/SKILL.md`, reads the frontmatter; refuses an
    added file whose `scope:` is missing or not `global`, and a modified file whose `scope:` is
    present and not `global`. Existing skills without `scope:` can still be edited. A `just`
    recipe `install-git-hooks` sets `core.hooksPath` to `tooling/git-hooks`; if `core.hooksPath` is
    already set to another directory, it prints that and installs nothing, so no existing hook is
    replaced. Why: the backstop in DR-2.

#### I. Canon, docs and tracker

##### 42. `~/projects/godspeed-growth/new_world/Purposeful Case Navigation and the Observer–Case–Settlement Model.md` (Modify)

*   **Proposed Changes**: §16: a claim with no grounds is U (undefined/unresolved), not C. Why: G1-Q3.

##### 43. `../2026-12-03-artifact-native-knowledge-work/design.md` (Modify, when this design is finalized)

*   **Proposed Changes**: a header line: "Changes to this design's file plan are recorded in
    `2026-12-04-verifiable-recursive-improvement` (S7-S9 change table); edit both in the same
    commit." Its non-goal "no registration, attestation or stage transition" is removed (AN-C5).
    Why: the drift mitigation in this document's header.

##### 44. Tracker changes (drafted for `/to-tickets`; not applied)

*   **Proposed Changes**: as listed in `concepts_brief.md` "Ticket changes", plus one new ticket per
    step 2 to step 8 above, each citing its file list here.

### S7-S9: changes to the artifact-native design's file plan

Base plan: `../2026-12-03-artifact-native-knowledge-work/design.md`, section "Target Files to
Create/Modify" (entries numbered 1 to 42 in groups A to E). Each row names the base entry by number,
file and group; the anchor column quotes text in the base entry; "re-check when" names the ticket
whose landing means the anchor must be read again. Step 9 begins by re-reading every anchor below
and updating this table.

| # | Base entry (group, number, file) | Anchor (quoted from the base entry) | Change | Re-check when |
|---|---|---|---|---|
| X1 | A, 2, Horizon `src/config/projects.ts` | the attached-Project lookup | `~/.agents` is an attached Project (AN-C3). | #141 |
| X2 | C, 25, Horizon `src/capabilities/desk-grant.ts` | "a grant opens a pending confirmation with the grant as its parameters" | Before asking for the proof, refuse a grant whose directory is the contracts root, any parent of it, or a file under it, and any path listed as an activation target (`.claude/settings.json` of an attached Project, `~/.agents/manifest.json`) (AN-C2). | #141, #117 |
| X3 | C, 31, SEA-Forge `crates/sea-forge-server/src/delegation_grant.rs` | "issue, revoke and list; and one lookup, a live grant for an actor, an operation family and a path" | Issue refuses the same paths as X2, checked again at the server with the contracts root resolved by `realpath`; the Elephant's actor may be granted only `<project>/.agents/lab/proposals/` and `<project>/.agents/lab/residue/` (AN-C2). | #117 |
| X4 | C, 33, SEA-Forge `crates/sea-forge-server/src/cep_authority.rs` | "`respond` requires a live grant for an actor whose type is agent" | Registration at accepted disposition (AN-3, AN-C1): when an improvement operation settles accepted, `respond` registers the output file at its settled digest through the artifact-IP registration (`crates/sea-forge-artifact-ip`) with the operation's scope and rights profile; never on a plain write receipt. | #117, #142 |
| X5 | B, 12, Horizon `src/capabilities/desk-file-settlement.ts` | the shared settlement for desk files | The write receipt is named "write receipt" in user-facing text; it does not register an artifact (AN-C1). | #141 |
| X6 | D, 37-38, Horizon `src/capabilities/desk-file-list.ts`, `file-write.ts` | the list-file reader and writer | Use the contract list-file grammar of file 13 (SEA-Forge `contract.rs`) as the specification; Horizon's TypeScript parser has a shared fixture set with it so both accept and refuse the same inputs (AN-C4). | #141 |
| X7 | D (order) | "Increment 2: the file-backed panel" | AN-2 moves after AN-0, AN-1 and AN-3 and before the first contract a person edits at the desk (AN-C6). | — |
| X8 | E, Horizon/SEA-Forge identity names | identity names, decision D16 | The Elephant is one named agent actor whose type is agent; the runner (evaluator) is a different actor; both are recorded on every decision. | #117 |
| X9 | Non-goals of the base design | "no registration, attestation or stage transition" | Removed (AN-C5); registration and transitions follow S9 below. | — |
| X10 | New, SEA-Forge `crates/sea-forge-authority/src/contract_binding.rs` (file 16) | — | Held-out files: `held-out.md` mode 0640, group `godspeed-eval`; the runner runs as an account in that group; contracts with a non-TokenEconomizer proposer must have one. | — |
| X11 | New, activation | — | Per-artifact compare-and-swap pins replace TokenEconomizer/Git activation: activation records the expected current digest and the new digest; a mismatch refuses. After a zero-caller audit, the WP-22 saga (`crates/sea-forge-case-runner/src/promotion.rs`, `tests/promotion_saga.rs`) is deleted (IP-8). | #142 |

S9 (artifact-IP, in SEA-Forge; base plan has no entries for these):

| # | Files | Change |
|---|---|---|
| IP-1 | `crates/sea-forge-artifact-ip` (registration), X4 | Registration producer at accepted disposition; explicit person registration verb. |
| IP-2 | `crates/sea-forge-server/src/cep_authority.rs`, SFWP routes | Server verbs `register`, `transition`, `verify`, `attest`. |
| IP-3 | artifact-IP stage records | Per-transition operation and run ids. |
| IP-4 | artifact-IP stage records | Retirement and demotion as forward transitions. |
| IP-5 | artifact-IP types | No new artifact types until a rights profile refuses `Other`. |
| IP-6 | registration | Rights profile required (K14); none, no registration. |
| IP-7 | Horizon (base D) | AN-0 and AN-2 scheduled per X7. |
| IP-8 | `crates/sea-forge-case-runner/src/promotion.rs` | Saga deleted per X11. |
| IP-9 | Gauntlet `crates/gauntlet-app/src/promote/gate.rs` callers; SWE_SEED `learning/proposal.rs` | Their results enter SEA-Forge as evidence only; Gauntlet's `Promoted` ledger is not used for GodSpeed decisions. |

The S9 rows name crates, not files, because the artifact-IP pipeline's verbs are not yet routed
through the server (recon R12); their file lists are written in step 10 against the code as it then
stands, under this design's rules.

### Verification Plan

*   **Build**: `cargo build -p <crate> --locked` per touched crate, one at a time, with `free -m`
    checked first (at least 2.5 GB free).
*   **Unit and integration tests**: `just test-package sea-forge-settlement`,
    `just test-package sea-forge-planner`, `just test-package sea-forge-authority`,
    `just test-package sea-forge-thoth`, `just test-package sea-forge-cli`;
    `python3 -m unittest scripts/tests/test_improvement_rules.py`.
*   **Static analysis**: `cargo clippy -p <crate> --locked -- -D warnings`; `just check-fast`.
*   **Coverage requirement**: every refusal reason this design adds (`no_criterion`,
    `contract_unbound`, `contract_digest_mismatch`, `owner_class`, `scope_violation`,
    `client_scope_unavailable`) has a test that
    produces it.
*   **End to end**: loop 1 itself (CUJ 3 and 4) on `cognate`, with its report and disposition card
    committed; the three adversarial checks (CUJ 5) run against the real contract directory; the
    cross-domain case (CUJ 8); one automatic and one owner-class decision in a weekly digest (CUJ 6).
*   **Success metrics**: G4's thresholds; zero accepted settlements with basis `no_criterion` after
    S1; zero cross-scope records in THOTH answers in the scope tests.

--------------------------------------------------------------------------------

*Drafted with EGM*
