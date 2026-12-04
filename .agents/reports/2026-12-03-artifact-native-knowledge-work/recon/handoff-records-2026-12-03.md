# Handoff records of 2026-12-03, recovered

Written 2026-12-04. These records were entered in the repository's ledgers on 2026-12-03 and were
dropped from the tracked files the same night, when local `main` was reset to `origin/main`.
Upstream's status history carries its own revisions 289 to 423, so the local numbers collided.
The text below is copied unchanged from commit `d1cb62e7` of 2026-12-03T22:22:22-05:00, which no
branch points to and which only the reflog keeps. Nothing here is in a tracked file now. The
question of how status is kept when two sessions write it is still the owner's.

## 1. `.agents/OBSERVED_DEBT.md`: one entry

```text
## Open: the hardened profile gives the runtime account no access to Project files (artifact-native knowledge work design draft)

- Observed: 2026-12-03.
- Evidence: under `hardened` the Horizon runtime runs as the system account `godspeed-horizon`, and
  "Your login is in neither service account nor the socket group" (`docs/gateway-runbook.md:15-19`,
  Horizon `integration/cognitiveos-108` at `42f37bd`). The runbook's setup list sets no read or
  write permission on a Project (`:31-40`) and states "Nothing runs privileged commands by itself"
  (`:42`). Issue #138 closed with the two profiles and no such permission.
- Impact: under `hardened`, a Horizon `file:` block that names a file in the operator's Project is
  refused unless the operator has opened the path by hand, and nothing tells them to. Any design in
  which the runtime reads or writes a Project file, the desk-door grant among them, inherits this.
  The design draft has the operator set the permission for a granted directory and adds no
  mechanism (`design_draft.md`, sections 4 and 5.2).
- Next move: propose to Horizon that its runbook state the permission for reading a Project and for
  a granted directory. Not changed from this repository.
```

## 2. `.agents/OPEN_QUESTIONS.md`: two entries

```text
## Resolved: artifact-native knowledge work: who gives a desk grant's row, where the issuer runs, and what Workbench's AuthorityGrant becomes

- Resolved: 2026-12-03. The owner accepted the recommendations. D13: editing of panel records is
  dropped. D15: the credential issuer runs inside the Horizon runtime under its service account.
  D17: Workbench's `AuthorityGrant` migrates onto the delegation grant later, and increments 0 to 2
  do not touch it. Recorded in
  `.agents/reports/2026-12-03-artifact-native-knowledge-work/design_draft.md`, under "Decisions this
  plan rests on".

## Open: two sessions append to one status history and take turns over one mirror

- Raised: 2026-12-03. `.agents/CURRENT_STATUS.yaml` is one append-only history, and
  `.agents/CURRENT_STATUS.md` shows only the latest snapshot. On 2026-12-03 two sessions wrote to
  it within twelve minutes: revision 290, the artifact-native design draft, and revision 291, the
  CognitiveOS convergence. `just status` reads the last line, so it shows whichever session wrote
  last, and each rewrite of the mirror hides the other stream's next move.
- Impact: a session that resumes either stream can be shown the other's state as "the status". The
  design-draft stream kept its last revision at 290 and recorded later progress in its package
  README, to leave the mirror to the active implementation stream.
- Decision needed: whether status is kept per work stream, one history each with a combined mirror,
  or one history with a rule for concurrent sessions, for example a mirror that lists the latest
  revision of every open stream.
- Next move: the owner decides. Until then, a session that finds another stream's revision last
  reads the lines above it before it acts.
```

## 3. `.agents/CURRENT_STATUS.yaml`: revisions 289 and 290

One-line JSON each, as the file requires.

```text
---
{"revision":289,"recorded_at":"2026-12-03T19:55:21Z","stage":"Artifact-native knowledge work: EGM brainstorm complete (two review rounds, rulings R1 to R3); design draft starting","summary":"Artifact-native human-agent knowledge work package added (design only): reconnaissance of the GodSpeed components and three external references, a convergence ledger, a concepts brief in its second revision, and two Goldfish review rounds. Owner rulings: Horizon's contract is not frozen for its own sake (R1); a grant for the desk door, off by default (R2); the human grants use of it within the human's authority (R3). No runtime code changed.","verified":["32 files under .agents/reports/2026-12-03-artifact-native-knowledge-work (8,375 lines), untracked on main; concepts_brief.md has five sections, 15 resolved decisions (C1 to C15) and 16 open owner decisions (D1 to D17 without D14)","Two review rounds, every anchor a relied-on finding cites re-read by the lead: six first-round Goldfish reports (66 findings: 12 blocker, 33 major, 21 nit) and three second-round reports (27 findings: 0 blocker, 18 major, 9 nit); reconciliations in egm-review/review-record.md sections 3 and 7","git status on the three integration worktrees read (Horizon 1734c58, SEA-Forge 9bce7acd, Cognate Workbench 90658c9) shows 0 changed paths; the Horizon and Workbench heads moved by one commit each during the session and no cited anchor moved","Structure and wording checks on the brief by search: five top-level sections; no promotional adjectives, apologies or '(Recommended)' labels","Owner rulings R1, R2 and R3 recorded in the package README and recon/first-hand-checks.md"],"limits":["Design only: no build, test suite, proof gate or live cross-process run was executed; behaviour claims are source-level","The package is uncommitted; the active convergence branches were not touched","The desk-door grant is defined by Horizon's frozen identity contract and built nowhere; increment 1 is a documented proposal to the owners of #138, #141 and #142 and is not implemented during the convergence","16 owner decisions remain open; the most consequential are D13 (drop editing of panel records), D15 (where the credential issuer runs) and D17 (one target for the grant mechanisms)","With the grant facility off by default, the first journey (a person edits an agent's list directly) is not served","Not verified: Workbench AuthorityGrant enforcement beyond the model text and the governance adapter; whether Horizon's launch secret is checked anywhere; remaining citations in the two investigator reports; the validation outputs of the three .sea interaction models"],"next":"Run /egm-draft on concepts_brief.md: draft the design document section by section, putting each architecture decision with more than one defensible answer to the owner as a single-choice gate, starting with D13, D15 and D17.","evidence":[".agents/reports/2026-12-03-artifact-native-knowledge-work/README.md",".agents/reports/2026-12-03-artifact-native-knowledge-work/concepts_brief.md",".agents/reports/2026-12-03-artifact-native-knowledge-work/convergence-ledger.md",".agents/reports/2026-12-03-artifact-native-knowledge-work/egm-review/review-record.md",".agents/reports/2026-12-03-artifact-native-knowledge-work/recon/identity-interop-and-ideolect.md",".agents/reports/2026-12-03-artifact-native-knowledge-work/recon/first-hand-checks.md"],"spec":".agents/reports/2026-12-03-artifact-native-knowledge-work/concepts_brief.md","ledger":".agents/OBSERVED_DEBT.md"}
---
{"revision":290,"recorded_at":"2026-12-04T01:47:12Z","stage":"Artifact-native knowledge work: EGM design draft in progress; Technical Plan written, one owner decision pending before its approval gate","summary":"egm-draft on concepts_brief.md, scoped to increments 0 to 2: Overview, The Problem, Goals G1 to G13, Non-Goals, Open Questions, ten Critical User Journeys and the Technical Plan are written in design_draft.md. The owner accepted twelve recommendations, which settle D2, D9, D11, D13, D15, D16, D17 and the desk grant's class. The draft was re-grounded on the evening heads after #138 and #140 closed and #139's cutover merged. On a read-back before approval the lead found the plan ended a granted write at SEA-Forge's decision; it now carries evidence and settlement on the path a governed navigation commit already uses, and names a credentialed agent where Horizon's delegating authority names a signed-in operator.","verified":["design_draft.md: 584 lines with Overview, The Problem, Goals, Non-Goals, Open Questions, Critical User Journeys and the Technical Plan (ten parts). Alternatives Considered, Non-Functional Requirements and the Detailed Implementation Plan are not drafted yet","Every anchor added on the evening of 2026-12-03 re-read by the lead in the integration worktree and recorded as H19.1 to H19.8 in recon/first-hand-checks.md: Horizon src/adapters/settlement.ts, src/capabilities/navigation-settlement.ts, src/settlement/settle-awaiting-closure.ts, src/adapters/delegating-authority.ts, docs/gateway-runbook.md, contracts/identity/v1/policy.yaml and issuer-profile.yaml; sea-forge-server/src/lib.rs authority verbs","Issue states re-read on GitHub (GodSpeedAI/SEA-Forge): #138 and #140 CLOSED at 2026-12-04T00:21Z; #136, #137, #139, #141, #142 and #146 OPEN","git status --short on the three integration worktrees shows 0 changed paths (Horizon 42f37bd, SEA-Forge 8ba5e432, Cognate Workbench 0a2b619); the Workbench branch moved from 1c6d40c to 0a2b619 at 20:45 local by one commit that changed test/J-RLM-child-run.test.ts only","just status-check passed after revision 289 and after the package update that precedes this record"],"limits":["Design only: no build, test suite, proof gate or live cross-process run was executed; behaviour claims are source-level","The package and this status record are uncommitted on main; the active convergence branches were not touched","The Technical Plan is not approved: the format of an editable list file is an open owner decision (three options, Technical Plan section 7) and the section approval gate has not been passed","Under hardened, Horizon's runbook gives the runtime account no access to Project files; the plan has the operator set the permission and adds no mechanism. Recorded in OBSERVED_DEBT.md","Three questions are held for the implementation plan: under which security profile a desk grant is admitted, what evidence a grant uses before #141 lands, and how a write whose settlement call did not reach SEA-Forge is settled later","The desk-door grant is a proposal to the owners of #138, #141 and #142 and is not implemented during the convergence","The heads moved four times during the day; anchors are cited by content, and a later head may shift a line number"],"next":"Put the list-file format to the owner as a single-choice gate, then the Technical Plan approval gate. Then draft Alternatives Considered, Non-Functional Requirements and the Detailed Implementation Plan, settling the profile and pre-#141 evidence questions there, reconcile against the brief, and save the design document.","evidence":[".agents/reports/2026-12-03-artifact-native-knowledge-work/design_draft.md",".agents/reports/2026-12-03-artifact-native-knowledge-work/README.md",".agents/reports/2026-12-03-artifact-native-knowledge-work/concepts_brief.md",".agents/reports/2026-12-03-artifact-native-knowledge-work/convergence-ledger.md",".agents/reports/2026-12-03-artifact-native-knowledge-work/recon/first-hand-checks.md"],"spec":".agents/reports/2026-12-03-artifact-native-knowledge-work/design_draft.md","ledger":".agents/OBSERVED_DEBT.md"}
```
