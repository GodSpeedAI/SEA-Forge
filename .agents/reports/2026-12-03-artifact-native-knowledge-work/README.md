# Artifact-native human–agent knowledge work: research package

Date: 2026-12-03. Status: **research complete; first Goldfish review complete; identity and vocabulary reading added after the owner's question; `concepts_brief.md` in its second revision, reconciled after a focused second review (27 findings, no blocker); rulings R1 to R3 recorded. EGM brainstorm complete and handed off; `/egm-draft` in progress in `design_draft.md`: Overview and Goals, and the Technical Plan, approved by the owner; Alternatives Considered drafted and awaiting its approval gate.**
Design only. No runtime code, test, dependency, schema or shared interface was changed.

This package answers the research part of the EGM brainstorm brief (sections 1 to 15): what the
GodSpeed environment actually implements today, what three external reference systems do, and
which existing mechanisms can carry the artifact experience with the least new surface. It is
input to the Goldfish review, not a design.

## Reading order

| File | What it is | Size |
|---|---|---|
| [`cross-reference-synthesis.md`](cross-reference-synthesis.md) | the comparison of Claude Artifacts, Plannotator and OKF against the code, concern by concern; a working conceptual model; candidate adoptions with acceptance criteria; counter-arguments; the seven journeys; increments; owner decisions | the document to read first |
| [`convergence-ledger.md`](convergence-ledger.md) | one row per mechanism: current owner, responsibility, overlaps, disposition, dependencies, change in maintained surface, evidence required | brief section 15 |
| [`external-reference-research.md`](external-reference-research.md) | each reference at the revision inspected: mechanisms, licenses, security, maintenance, what transfers | brief section 14 |
| [`brief.md`](brief.md) | the owner's brief, sections 1 to 15. Sections 1 to 13 are the attached file unchanged; sections 14 and 15 were transcribed from the owner's message | the problem statement |
| [`recon/first-hand-checks.md`](recon/first-hand-checks.md) | every anchor the synthesis leans on, re-read by the lead investigator; corrections to agent drafts; the identity anchors; owner rulings R1 to R3; the settlement and hardened-profile anchors read while drafting | H1 to H19 |
| [`concepts_brief.md`](concepts_brief.md) | EGM brainstorm output, second revision: definitions, the model, rules, findings by lens, journeys, goals, alternatives, owner decisions D1 to D17, staging. The first revision is kept as [`egm-review/concepts_brief.rev1.md`](egm-review/concepts_brief.rev1.md) | the deliverable |
| [`design_draft.md`](design_draft.md) | the design document being drafted with `/egm-draft` from the brief, for increments 0 to 2. Overview and Goals accepted by the owner; twelve recommendations and the list file format (option C) accepted by the owner; Technical Plan approved; Alternatives Considered, Non-Functional Requirements, Additional Resources and Future Improvements drafted, awaiting the approval gate | in progress |
| [`recon/implementation-plan-preparation.md`](recon/implementation-plan-preparation.md) | the reading the implementation plan needs: the two security profiles, the passkey evidence paths, what SEA-Forge does with an unsettled operation; three option sets for the owner, not ranked | written after the Technical Plan was approved |
| [`egm-review/`](egm-review/) | the six first-round Goldfish reports, one file each; `review-record.md` with status, triage and dispositions; the first revision of the brief; the second-round reports | 66 findings in round one |
| [`recon/identity-interop-and-ideolect.md`](recon/identity-interop-and-ideolect.md) | identity and interoperability across Horizon, SEA-Forge and Workbench; the three `.sea` interaction models; the owner's vocabulary decision of 2026-11-20; Horizon's frozen grant contract; the rename list | written after the owner's question |
| [`recon/horizon-identity-and-delegation.md`](recon/horizon-identity-and-delegation.md), [`recon/seaforge-identity-delegation-and-interop.md`](recon/seaforge-identity-delegation-and-interop.md) | two investigator reports behind that note | anchors re-read selectively by the lead |
| [`recon/`](recon/) | eleven read-only inventories: six local, one convergence digest, four external | about 3,700 lines |

Inventory files in `recon/`:

| File | Covers |
|---|---|
| `cognate-sdk-artifacts-and-primitives.md` | Cognate packages, `packages/artifacts`, capability contracts, stores, identity |
| `horizon-panels-artifacts-and-navigation.md` | Horizon panels, surface grammar, navigation views, case context, storage, tools, tests |
| `workbench-surfaces-capabilities-and-storage.md` | Workbench surfaces, capabilities, editors, storage, handoff |
| `seaforge-artifact-ip-pipeline-and-knowledge-formats.md` | the artifact IP crate, specs, `.sea`, graft, `.agents/`, evidence, file and Git integration |
| `domainforge-and-realitytrace.md` | `.sea`, `WorldRef`, observation records, hash chain |
| `agent-contextkernel-gauntlet-cep.md` | GodSpeed-Agent, Context Kernel, Gauntlet, CEP |
| `convergence-baseline-digest.md` | issues #108 and #135 to #150 and the three earlier design packages, with ticket status |
| `external-claude-artifacts.md` | official documentation only |
| `external-plannotator.md` | source of both repositories |
| `external-okf.md` | specification v0.3, tooling, local format comparison |
| `external-open-artifact-repos-and-anthropic-official.md` | three repositories and Anthropic's official material |

## Baseline

The live convergence state is on `integration/cognitiveos-108`, not on `main`, so that branch was
read wherever it exists.

| Repository | `main` | Integration branch read |
|---|---|---|
| SEA-Forge (`sea-rs`) | `2f2ef65c`, 2026-11-19 | `integration/cognitiveos-108` @ `9bce7acd`, 2026-12-03 (147 commits ahead); `8ba5e432` from 18:45 |
| Horizon | `cdf8066`, 2026-11-27 | `integration/cognitiveos-108` @ `14be523` when the session began; `1734c58` from 13:57; `42f37bd` from 16:16 on 2026-12-03 |
| Cognate (`cognate`) | `86fb45d1`, 2026-11-27 | `integration/cognitiveos-108` @ `ae1883c1`, 2026-12-03 (60 ahead) |
| Cognate Workbench | `eab0dc2`, 2026-11-27 | `integration/cognitiveos-108` @ `0b9c572` at the start of the session; `90658c9` from 13:28; `1c6d40c` from 16:50; `0a2b619` from 20:45; `738b3f5` from 20:47 on 2026-12-03. The last two are one test file and one status record; neither touched a file this package cites |
| DomainForge | `c79de94`, 2026-11-27 | none |
| RealityTrace (`sxr`) | `e314487`, 2026-11-27 | none |
| Context Kernel | `53471ff`, 2026-11-27 | none |
| GodSpeed-Agent, Gauntlet, CEP | `ff8230e`, `ab1e06b`, `d6d3b96` | none |
| CognitiveOS canon (`godspeed-growth`) | `8d3b509`, 2026-11-20 | none |
| OKF | `open-knowledge-format/open-knowledge-format` @ `527e81a`, 2026-11-18, spec v0.3 | |
| Plannotator | `f89a6aaa42208de6de607691fd26b51ccf30b4d0`; guides `3fc8c845ef66f0743ec472785aa5f9b7fcda9e21` | |
| `JimLiu/open-artifact` | `c4b5a6162a25cfac6defe91cd0c0eb65c1fa863f` | |
| `13point5/open-artifacts` | `c032aeb738dfe15777d9b75fabe9eb5adb76906c` | |
| `xiagaohui/local-artifacts-for-claude-code` | `ddb479689c3d3d5f3b935b4cadf0cc23fe931bb3` | |
| `anthropics/skills` | `6e83444ffacecd38b93d1be8381967de84a427f6` | |

The three integration heads moved several times during 2026-12-03. The brief and the identity
note cite the morning heads. `design_draft.md` cites Horizon `42f37bd`, SEA-Forge `8ba5e432` and
Workbench `1c6d40c`, and is current. With #138 and #140 closed at 19:21 and #139's cutover merged,
the brief's statements that these tickets have no code describe the morning only. Nothing in any
worktree was touched from this session. Among the anchors the brief cites, four Horizon files moved
in the afternoon: `src/app.ts`, `src/remote/server.ts`, `contracts/identity/v1/operations.yaml` and
`docs/gateway-runbook.md`. Horizon's `package.json` moved earlier and was re-read in
`recon/identity-interop-and-ideolect.md` (H13).

Issues read on 2026-12-03: #108 (with 13 comments) and #135 to #150, all open that morning.
States re-checked on GitHub the same evening: #138 and #140 closed, the others open.

## Findings that should be read before anything else

1. **No live surface lets a person change what an agent produced.** Horizon gives the person
   answer, pin, close and open. Workbench file browsing is read-only and lists its own artifact
   model as not built.
2. **Horizon has no artifact concept.** A panel draws `text`, `rows` and `question`. The grammar
   forbids markup, `iframe` and `script`. The agent door has no file access.
3. **Three closed surface vocabularies exist**, two of which share six block names with different
   shapes.
4. **The SEA-Forge pipeline is real at the top and unreachable at the bottom.** Stages, identity
   and attestation are coded and tested; the records registration reads have no producer outside
   tests; the server has no verb; the door is a shell command.
5. **A Project file is the only place a person and an agent already change the same object with
   exact history**, and no GodSpeed surface presents it as editable.
6. **Two tier vocabularies use "intellectual" for different rungs.**
7. **The OKF link in the brief is a frozen snapshot.** The current specification is v0.3 in a
   different organisation. A conformant concept needs one frontmatter key.
8. **The Plannotator guides repository has no license.**
9. **Anthropic publishes no open-source artifact implementation**, and does publish open skills
   for producing artifacts.
10. **Several convergence premises are not code yet**: SQLite cutover, stream replay, generated
    apps, trace correlation, the `/desk` rename, Gauntlet escalation, surface retirements.
11. **A desk key holds no grant.** Horizon's contract says the key "has no grant to spend until
    the issuer exists". The grant the desk door needs is defined in the same frozen contract
    (issuer profile, `HorizonDelegationGrant`) and nothing builds it.
12. **An agent is invisible to SEA-Forge** when a request it causes passes through Horizon: only
    the operator and the gateway are recorded.
13. **"Operator" is a person in SEA-Forge's model and the agent in Workbench's, and "grant"
    names four mechanisms.** The owner's vocabulary decision of 2026-11-20 already fixes the first;
    Workbench's model has not caught up.
14. **Execution is not settlement, and a governed write already has a settlement path.** Horizon
    settles a governed navigation commit through evidence and `authority.settle`, keeping a
    reference whose values run from `settled` to `unavailable` (`src/adapters/settlement.ts:2-11`,
    `src/capabilities/navigation-settlement.ts:33-45`). A granted write must use it. A decision
    alone is not the record of a write.
15. **The hardened profile gives the runtime account no access to Project files.** `godspeed-horizon`
    is a system account, the operator's login is in neither service account, and the runbook sets
    no read or write permission on a Project. It says nothing runs a privileged command by itself
    (`docs/gateway-runbook.md:15-19, 31-42`).

## Owner rulings recorded

| Id | Ruling | Effect |
|---|---|---|
| R1 | Horizon's contract is not frozen for its own sake. Change it when necessity requires; prefer no change otherwise. | every candidate change to a Horizon contract passes the necessity test in the synthesis, section 5.1 |
| R2 | Add a grant for the desk door; default off. Given 2026-12-03 in answer to the brief's question on panel editing against files. | the second revision of the brief: the grant is Horizon's frozen issuer profile, implemented, and off unless the operator turns it on; files then carry all editing and editing of panel records is dropped if D13 is confirmed |
| R3 | The desk defaults with the grant off; the human must grant use of it, within the human's authority. Given 2026-12-03 in answer to decision D14. | D14 is resolved as C15: a desk grant is the operator's own bounded grant of use, needs no second person, and gets its own row |

## How this package was produced

- Ten read-only research agents read the repositories, the issues, the earlier design packages and
  the external sources, and wrote the `recon/` inventories with `path:line` anchors.
- I re-read every anchor the synthesis leans on and recorded it in
  `recon/first-hand-checks.md`. Four agent claims were corrected there.
- External repositories were cloned into scratch directories under `/tmp/egm-artifact-research/`
  and only read. No code from them was executed.
- On the owner's question about identity, two further read-only investigators wrote the two
  identity reports, and the lead re-read every anchor the second revision of the brief relies on.
- `git status` on all seventeen repositories and worktrees used shows no change except this
  directory.

## Corrections to research drafts

| Draft claim | Correction |
|---|---|
| Claude Code writes its artifact to "a temporary directory outside your project" | not on the saved page or on a live re-fetch; marked unverified |
| "Each publish becomes a version" | not on the page in those words |
| Context Kernel `Document` has a content-hash id | the id hashes the document's location; content is a separate checksum field |
| OKF is at `GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md` | that copy says of itself to stop using it; v0.3 is elsewhere |
| Said in chat: Horizon writing a file on a desk agent's `show_surface` keeps the agent from acting as the operator | withdrawn the same day. The desk key holds no grant, and on the local profile the file would be the operator's to every other tool. Superseded by ruling R2 |
| Said in chat: sponsorship in SEA-Forge is declared and not implemented | wrong at the engine level. `automated_agent_requires_sponsor` gives an unsponsored agent `Escalate` (`sea-forge-authority/src/lib.rs:4450-4470`). "Remains specified" in the model refers to journey evidence |
| Horizon vendors `@godspeed/identity` 0.1.0 | true at `14be523`. `1734c58` vendors 0.11.0, which still has no issuer |
| The brief's resolved decisions were numbered K1 to K10 | renumbered C1 to C12 in the second revision, because `review-record.md` uses K1 to K22 for finding clusters |
| Three citations in the first Technical Plan of `design_draft.md` were off by a few lines (`issuer.ts`, `sea-forge-core/src/types.rs`, `sea-forge-server/src/identity.rs`), and the claim that panel records are never deleted cited a range that does not show it | found by an audit of all 39 citations in the draft against the integration worktrees; corrected the same evening. H19.9 and H19.10 |
| H19.4 and ledger row HZ-14 cited `sea-forge-server/src/lib.rs:2845-3025` and named five authority verbs | those lines were read in the `main` checkout, where the file is 400 lines shorter. The integration worktree has eight verbs at 3254 to 3639. Corrected the same evening |
| Goal G7 said a granted agent closes one of its own answered questions | the row keeps a fresh passkey as its human evidence, so the person approves each call. G7, 5.5 and 5.8 say so since the same evening (H22.1 to H22.3) |
| The first Technical Plan in `design_draft.md` ended a granted write at SEA-Forge's decision and called that decision the record of the write | corrected the same evening, before the section was put for approval (finding 14). The write goes on to evidence and settlement on the path a navigation commit uses |

## Verification status

- No build, test suite, proof gate or live cross-process run was executed. Behaviour claims are
  source-level.
- Licenses were read from `LICENSE` files at the pinned revisions. Transitive licenses of
  Plannotator could not be checked because its lockfile records none.
- `just status-check` passed after revision 289 was appended to `CURRENT_STATUS.yaml` at the
  brainstorm handoff, and again after the baseline update of the same evening.
- This directory is uncommitted.

## Not verified

- Whether Context Kernel adapters parse or ignore YAML frontmatter.
- Whether Context Kernel citation records can serve as value-evidence references.
- Whether `ArtifactRecord.representations` is populated by any producer.
- Block counts on Horizon `main` as opposed to the integration branch.
- Anything that only execution can settle, listed in the 2026-11-19 package's residual register.

## Goldfish review

Six fresh-context reviewers examined the anchored hypothesis on 2026-12-03: 66 findings, of
which 12 blockers, 33 major and 21 nits. The raw reports are in `egm-review/`; the status table,
the clusters and the disposition of each finding are in `egm-review/review-record.md`. The
review changed the concept in five ways:

1. "Revision" is now one thing, a content digest; a panel's store version is a transport detail.
2. A person's refused edit is kept and can be re-applied, and an agent's stale publish is
   refused by the server.
3. Person edits get their own record kind and do not ride the answers collection.
4. Desk records and Project files are two lifetimes joined by a one-way export, not two copies
   of one content. A read-only step goes first.
5. The surface-vocabulary mapper, the review card and the OKF validator are dropped or
   deferred.

The review also found errors in the first synthesis: panel durability was wrongly tied to #139,
and the ledger counted unbuilt code as reduction. Both are corrected in place.

## Second revision, after the owner's question

The owner asked whether an agent writing on the person's behalf was not a security risk, and
whether the identity mechanism had been examined for SEA-Forge, Horizon and interoperability.
It was a risk in the form then recommended, and the mechanism had been examined only in part.
The reading is in `recon/identity-interop-and-ideolect.md`. The owner then gave two directions:
the shared identities belong in the `.sea` interaction models, which could form one ideolect bound
by semantic packs, hashes and ledger entries, with a rename wherever one name carries two
meanings; and, by ruling R2, the desk door gets a grant, off by default. The brief changed in six
ways:

1. Files carry all editing. Editing of panel records in Horizon's store is dropped if D13 is
   confirmed, which removes four person operations, a record kind, a per-panel query, a retention
   rule, a size budget and a save-to-file export from the first revision.
2. The desk-door grant is Horizon's frozen issuer profile, implemented for one operation family and
   off unless the operator turns it on. It is the largest addition in the brief.
3. Writes and refusals are recorded in a journal beside the file, so editing puts nothing into the
   answers store.
4. A request an agent causes names the agent when it reaches SEA-Forge.
5. Identity records use the owner's vocabulary of 2026-11-20, and the `.sea` ideolect starts with
   an identity module.
6. With the facility off, the first journey is not served. The brief says so.

The parts that changed were then reviewed by three fresh-context reviewers (simplicity, migration,
long-term debt): 27 findings, no blocker, 18 major, 9 nit. Their reports are
`egm-review/round2-*.md`; the reconciliation is section 7 of `egm-review/review-record.md`. That
review changed the brief again:

7. The granted write is P2, not P1. The frozen record contract spends a delegation only on a
   governed operation, so every desk agent's file write is a SEA-Forge decision.
8. No journal beside files, and no child grants.
9. The grant family has a read and a write, because an agent must read before it can merge.
10. `answer.route` and `ask.withdraw` are P2 rows the catalog already refuses for want of the
    governed path. They leave the read-only step and unlock under the grant.
11. The ideolect starts with names only. Packs pinned by hash wait for a second consumer.
12. Granting is already classed in the catalog: P3, with a requester and an approver who must be
    two different people. The owner ruled (R3) that a desk grant is different: the human grants
    use of it within the human's own authority. It gets its own bounded row.

## Next step

`concepts_brief.md` is the deliverable of the brainstorm. Its second revision carries the owner
decisions D1 to D17 and a four-increment staging, reconciled after the second review. The owner
confirmed the brief's central principle on 2026-12-03 (R3) and chose to proceed to `/egm-draft`.
The design covers increments 0 to 2. The owner accepted twelve recommendations the same day, which
settle D13, D15, D17, D9, D11, D16 and the desk grant's row, among others; they are listed in
`design_draft.md` under Technical Plan. The owner then chose option C for the format of an
editable list file: one pipe table in a Markdown file with an OKF `type:` line. The owner approved the Technical Plan on the same day. Drafting is at
Alternatives Considered, awaiting its approval gate. After it come the Detailed Implementation Plan,
then reconciliation against the brief and the design document.
