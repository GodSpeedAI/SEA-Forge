# Convergence ledger

Brief section 15. Date: 2026-12-03. One row per mechanism, with the disposition required by the
mandate's order of preference (expose, connect, consolidate, absorb, replace, retire, minimally
extend, new only when nothing else suffices).

Evidence tags as in the other documents: [SRC] read by me; [RECON] recorded by a research agent
with an anchor; [ABSENT] searched for and not found. `Hn` is a section of `recon/first-hand-checks.md`.
"Surface Δ" is the expected change in maintained architectural surface once the disposition is
carried out: `−` smaller, `0` unchanged, `+` larger, with the reason.

## 1. Horizon

| Id | Mechanism | Current implementation, owner | Intended responsibility | Overlaps or competes with | Disposition | Depends on; journeys | Surface Δ | Evidence required |
|---|---|---|---|---|---|---|---|---|
| HZ-01 | Closed operation catalog `P0/P1/P2/P3/PX` | `contracts/identity/v1/operations.yaml` (1,928 lines), loaded by `src/contracts/identity/manifest.ts`; Horizon | price every operation by consequence; refuse anything unlisted | none; Workbench has no equivalent and uses readiness tiers P02/P03/P05 instead [RECON] | retain; add rows HC1 | journeys 1, 2, 3 | 0 (rows, not structure) | catalog tests stay green with the new rows; an unlisted write still resolves to `PX` |
| HZ-02 | `agent.surface.publish` (P1) | route `POST /agent/panels`, `show_surface`; Horizon | let an agent put up or update its own panel at P1 | none | expose; carry the creation rule A1 | journey 1 | 0 | a panel published with an unchanged key updates; with another key it is refused |
| HZ-03 | Desk panel model | `src/ui/desk/panels-model.ts`, `src/ui/surface2/panel-blocks.ts`; Horizon | agent panels of three shapes (`text`, `rows`, `question`) and the person's answer, pin, close, open | Workbench Semantic Surface (HZ-06, CW-02) | minimally extend: content operations on `rows` (HC2), door fix (HC7) | journeys 1, 7 | + one operation family | the acceptance tests in synthesis A2 |
| HZ-04 | Panel records | `src/capabilities/panel-records.ts`; Horizon store | durable panels, answers and board with version checks | SDK artifact blobs (CK/SDK-01); Context Kernel documents | retain; add a save-to-file operation (A3) | #139; journey 7 | + one operation | the restart test still passes after the store cutover |
| HZ-05 | Surface grammar `horizon.surface/3` | `src/ui/surface2/grammar.ts`; Horizon | one strict, provenance-carrying block vocabulary; no code, no markup, no frame | Workbench Semantic Surface (CW-02); the agent panel's three shapes (HZ-03) | retain as the larger vocabulary; extend `file:` roots (HC3); decide HC4; consolidate CW-02 into it by mapper (A4) | #140; journeys 2, 3 | 0 after consolidation | a test that no block name maps to two shapes |
| HZ-06 | Notes and drafts | `deskSaveNote`, `currentDraft`, `saveDraft` in `src/app.ts`; Horizon store | the person's own text, with conflict detection | Project files; Workbench has no note feature [RECON] | retain; connect through save-to-file (A3) | journeys 2, 3 | 0 | a saved note opens as a file in a terminal |
| HZ-07 | Catalogue for agents | `GET /desk/panels/catalogue`; Horizon | tell an agent which parts it may build with | none | expose; add the creation rule (A1) | journey 1 | 0 | the catalogue text carries the rule |
| HZ-08 | `media` block | `grammar.ts:513-538`; `mediaUrl: () => null` at `src/ui/desk/Panels.tsx:115` [RECON] | show run artifacts | none | connect or retire: it is declared and never drawn | journey 3 | − if retired | either a drawn media item or the block removed from the grammar |
| HZ-09 | Two panel systems | persisted desk board versus unpersisted `/surface` frames [RECON, Horizon Q1] | the board for the person; frames for projections of one state | each other | consolidate the storage rule: whatever must outlive a request is a record | journey 7 | − | no second persistence path remains |
| HZ-10 | CaseContext forwarding | `deriveCaseHandoff` in `src/adapters/workshop.ts:199-225` [RECON] | carry case, world and provenance to Workbench | none | connect (T6 owns it) | #142 | 0 | `traceparent` present at the Workbench boundary |
| HZ-11 | Agent file access | none; `FILE_ROOTS` are six in-repo directories [SRC, H9.1] | keep agents away from arbitrary files | Workbench `tool.read` inside runs | minimally extend for registered Project roots, read-only (HC3) | #140, #138; journeys 2, 3 | + one root source | the traversal, symlink and protected-path refusals |
| HZ-12 | Handoff to Workbench | an operator session key on disk plus Connect RPC and deep links [RECON, Workbench Q8] | move a person from desk to cockpit with context | none | retain; no artifact push is added before A3 | journeys 2, 3 | 0 | |
| HZ-13 | Delegation grant and issuer profile | defined, not built: `HorizonDelegationGrant` in `contracts/identity/v1/records.json`; `issuer-profile.yaml`, frozen 2026-11-09 [SRC, `recon/identity-interop-and-ideolect.md` M6, M7] | let a desk agent act under a bounded grant from the person | Workbench `AuthorityGrant`; SEA-Forge's kernel `ActionGrant`, which is not a delegation | implement for one operation family, off by default (ruling R2; brief C4, C5, D14, D15) | SEA-Forge as delegation authority; Cognate as issuer; #138, #141, #142 | +: enrollment, grants, credentials, a door path and one write operation, all inert while unconfigured | unconfigured refusal as `grant_required`; every granted write recorded with enrollment, grant, execution and epoch |
| HZ-14 | Settlement of a governed capability | the decision on the governed `run.invocation`, evidence from RealityTrace, a `settlement_reference` whose values run from `settled` to `unavailable`: `src/adapters/settlement.ts:2-11`, `src/capabilities/navigation-settlement.ts:3-6, 33-45`, `src/settlement/settle-awaiting-closure.ts:1-8`; SEA-Forge verbs `authority.evidence`, `authority.settle`, `authority.closure` (`sea-forge-server/src/lib.rs:3254-3639`) [SRC, H19] | record that an execution reached its declared state, and never upgrade what could not be obtained | none | reuse for the granted write and the person's edit; add no settlement path | HZ-13 | 0 | a granted write's outcome carries SEA-Forge's answer as given, and `unsettled` is never upgraded |
| HZ-15 | The runtime account's access to Project files under `hardened` | none: `godspeed-horizon` is a system account and the runbook grants it no read or write on a Project, and runs no privileged command by itself (`docs/gateway-runbook.md:15-19, 31-42`) [SRC, H19] | the operator's files stay the operator's | none | the operator sets the permission for a granted directory; no mechanism is added. The runbook should say so: observed debt | #138 (closed) | 0 | a Project the runtime account cannot read is refused by type and the panel is not lost; a grant is not asked for while the directory is not writable |

## 2. Cognate SDK

| Id | Mechanism | Current implementation, owner | Intended responsibility | Overlaps or competes with | Disposition | Depends on; journeys | Surface Δ | Evidence required |
|---|---|---|---|---|---|---|---|---|
| SDK-01 | `packages/artifacts` | `ArtifactService`, 211 lines; run-scoped blobs with content hash and representations; Cognate | hold run output bytes with identity, access and retention | Project files; SEA-Forge run evidence (SF-02) | retain for run output; do not extend into a document store; record the scope in the specification (D4) | journey 4 (bundles) | 0 | the specification names its scope; no reader is added |
| SDK-02 | Capability contracts | `CapabilityContract`, `Policy` (default deny), `Governor`, `SeaForgeAuthority` over `server.sock` [RECON] | decide whether a capability may run | none | retain | all governed paths | 0 | unchanged refusal when authority is unreachable |
| SDK-03 | AG-UI events | `CUSTOM cognate.artifact`; `STATE_SNAPSHOT`, `STATE_DELTA` [RECON] | stream run output to a client | Horizon panel transport | retain; not a carrier for working artifacts | none | 0 | |
| SDK-04 | `Principal` and identity | `Principal { id, kind }`; `@godspeed/identity` 0.11.0 [RECON] | name actors | Horizon's `device:<id>` grammar is Horizon's own | retain; OKF actors are derived from it as `human:<id>` or `<producer>/<version>` | #137 | 0 | |
| SDK-05 | Recall of artifacts | `cognitive-api` declares `artifact:` source references; the runtime resolves only `run:<id>` [RECON] | bring earlier content into a run's context | Context Kernel retrieval | connect: resolve `artifact:` for Project files after A3 | journey 6 | + one resolver | a run's context cites a file revision by digest |

## 3. Cognate Workbench

| Id | Mechanism | Current implementation, owner | Intended responsibility | Overlaps or competes with | Disposition | Depends on; journeys | Surface Δ | Evidence required |
|---|---|---|---|---|---|---|---|---|
| CW-01 | Artifact model | planned; listed under "Plan sections not built" in `docs/known-gaps.md:41` [SRC, H11.1] | a model of artifacts and their preview | would duplicate Project files and SDK-01 | replace the plan with A3: files plus the read and write operations; no separate model | D2 | − (a planned subsystem not built) | the gap entry is closed by reference to A3 |
| CW-02 | Semantic Surface grammar | `src/cognitive/surface.ts`; seven block types, `intent`, `lifetime`; Workbench | let components return a reviewable surface without JSX | Horizon's grammar (HZ-05) | consolidate: mapper now (A4), one package at the trigger | D5; journeys 1, 2 | − after the package | one Horizon shape per Workbench block |
| CW-03 | Surface lifetime | `while-condition`, `until-settled`, `session`, `persistent-if-human-pinned` [SRC, H11.2] | say how long a surface lives | Horizon has no equivalent; panels persist after close | expose the idea to Horizon through A4; try the agent-side rule before HC6 | journey 1 failure modes | 0 | |
| CW-04 | File browser | `workspace.files.list`, `workspace.file.read`; read-only, operator only [SRC, H11.4] | let a person inspect a Project | Horizon has no file view | minimally extend: `workspace.file.write` with a digest precondition (A3) | journeys 2, 3, 7 | + one capability | an agent run cannot call the write; a stale digest is refused |
| CW-05 | Capability bundle store | `bundleStore.ts`; version folders, 5 MiB and 200 files, active + 3 [SRC, H11.5] | hold governed capability code | would be misused as a document store | retain for code; #146 may add the `app` descriptor; never for documents | #146 | 0 | |
| CW-06 | Expert memory | three scopes, four kinds, lexical retrieval [RECON] | remember per Expert | Context Kernel; the canon's developmental memory | retain; no extension for artifacts | none | 0 | |
| CW-07 | Storage | PostgreSQL through `COGNATE_POSTGRES_URL` or pg0 [SRC, H11.6] | durable records | Horizon's SQLite store | retain; #139 owns the cutover | #139 | 0 | |
| CW-08 | Skills, plugins, MCP registries | `skillOs.ts`, `pluginInstall.ts`, `mcpManage.ts` [RECON] | install governed extensions | none | expose for official Agent Skills after per-skill checks (A9) | none | 0 | each installed skill passes a license and tool check |

## 4. SEA-Forge

| Id | Mechanism | Current implementation, owner | Intended responsibility | Overlaps or competes with | Disposition | Depends on; journeys | Surface Δ | Evidence required |
|---|---|---|---|---|---|---|---|---|
| SF-01 | Artifact IP pipeline | `crates/sea-forge-artifact-ip` (3,985 lines); stages, identity, attestation, lifecycle, value evidence; SEA-Forge | the only governed ladder from Cognitive to Capital | none; the canon ladder is doctrine | retain as the sole IP pipeline and settlement authority | D1; journeys 5, 6 | 0 | the M8 conformance suite |
| SF-02 | Run evidence artifacts | `crates/sea-forge-evidence`; per-run `evidence.jsonl`; `ifl:hash:` pre-mint identity for `SeaModel` only [SRC, H14.2] | record what a run produced | SDK-01 | connect: a producer for `artifact_evidence` and `run_evidence` (A6) | T6; journey 5 | + one producer | synthesis A6 acceptance |
| SF-03 | Artifact door | CLI `sea-forge artifact synthesize\|productize\|capitalize\|attest`; no server dependency on the crate [SRC, H14.1] | register, transition, attest | none | minimally extend: a server verb and a P3 row (A6) | T6, D9 | + one verb | nothing registers without separation of duty |
| SF-04 | `ArtifactType` | `SeaModel`, `GeneratedContract`, `EvidenceFile`, `Other` [SRC, H14.1] | classify artifacts | OKF `type` is free-form and never a substitute | minimally extend after D1, or keep documents as `Other` with an extension field | D1 | 0 or + values | identity changes when the type changes, by construction |
| SF-05 | `.agents/` conventions | fixed roles for specs, plans, evidence, reports; append-only `CURRENT_STATUS.yaml` [RECON] | the agent workbench | OKF bundles | absorb: OKF frontmatter where Markdown is exchanged (A7); roles unchanged | D6 | 0 | synthesis A7 acceptance |
| SF-06 | graft graph | `graft/` nodes generated by `@nanonets/graft` 0.17.0, MIT [SRC, H4] | code context for agents | OKF concepts; Context Kernel | retain as generated output; never hand-edited; not an OKF target | none | 0 | |
| SF-07 | Changeset and promotion pins | git pinned-base collection; case and world pins [RECON] | exact before and after state of governed changes | Git itself | retain; not a general file-identity mechanism | journeys 5, 7 | 0 | |
| SF-08 | Retiring UIs | `workbench/`, `apps/godspeed-cognitive-ui`, `apps/godspeed-casework-go` still present [RECON] | superseded operator consoles | Horizon and Workbench | retire per #150; their file and artifact views are replaced by CW-04 and HZ-05 | #150 | − | #150's gates |
| SF-09 | Identity, sponsorship and grants | socket peer uid, with the actor bound to it; gateway `on_behalf_of` with an audit record; an agent binding needs a sponsor; `ActionGrant` is a move-only proof for one action [SRC, `recon/identity-interop-and-ideolect.md` S1 to S10] | decide who may act, and record both principals | Workbench `AuthorityGrant`; the frozen contract's delegation grant | keep as the one delegation authority; add grant records and `authority_epoch` for HZ-13 | HZ-13; #142 | +: grant records and an epoch | approver and requester distinct on the record; an unsponsored agent escalated |

## 5. DomainForge, RealityTrace, Context Kernel, GodSpeed-Agent, Gauntlet, CEP

| Id | Mechanism | Current implementation, owner | Intended responsibility | Overlaps or competes with | Disposition | Depends on; journeys | Surface Δ | Evidence required |
|---|---|---|---|---|---|---|---|---|
| DF-01 | `.sea` and `WorldRef` | Pest grammar; `WorldRef` with recompute-and-compare [SRC, H15]; DomainForge | the semantic authority for a world | three equality regimes across products [RECON] | retain; not an artifact format; the one semantic reference an OKF `resource` may name | journey 2 | 0 | |
| RT-01 | RealityTrace ledger | hash-chained `LedgerRow`; whole-tree digest [SRC, H15]; RealityTrace | independent record of what was observed | SEA-Forge ledger (field names mirror it) | retain; T6 adds trace and assignment identifiers; no per-file record is added | T6; journey 7 | 0 | hash chain preserved on historical rows |
| RT-02 | Version pin | sea-rs depends on `sxr-core` 0.3.0 by git revision, not 0.5.0 [RECON] | a stable dependency | none | replace with the 0.5.0 workspace when convergence settles | convergence | − (one pinned line) | the joined proof |
| CK-01 | `Document` and `Artifact` | location-hash id, `checksum`, out-of-band payloads [SRC, H7]; Context Kernel | retrieval units and their large payloads | SDK-01 (both are content-addressed blobs) | retain for retrieval; not extended into authoring | journey 6 | 0 | |
| CK-02 | Citations and `context_bundle` | wired into Horizon through `src/adapters/context-kernel.ts` [RECON] | record which documents entered a run's context | SF-01 value evidence | expose as reuse evidence (A8), after verification | journey 6 | 0 | synthesis A8 acceptance |
| GA-01 | GodSpeed-Agent | no artifact primitive; navigation gate is wired, its continuous kernel is test-only [RECON] | developmental navigation | the canon's stack table assigns it settlement classification | not a dependency of this design; excluded from default Cells (NG4) | none | 0 | |
| GU-01 | Gauntlet | run outputs in PostgreSQL; labels `PASS/FAIL/INCONCLUSIVE` [RECON] | long-horizon controlled runs | #145 against the integration branch | no artifact role; disposition owned by #145 | none | 0 | |
| CEP-01 | Profiles | seven profile schemas plus one record schema [RECON] | carry meaning across products | none | retain; an artifact record uses the existing profiles; no new profile without a CEP change proposal | journeys 5, 6 | 0 | |

## 6. External references

| Id | Reference | License at the inspected revision | Disposition | Responsibilities preserved or reason not needed | Maintenance obligation | Evidence required |
|---|---|---|---|---|---|---|
| EXT-01 | Claude Artifacts | proprietary | reference for policy: creation rule, human precedence, stale-write refusal | nothing is deleted; the policy is written in our own words | none | synthesis A1, A2 acceptance |
| EXT-02 | Plannotator main | `MIT OR Apache-2.0` [SRC, H12] | reference; adapt the review-surface pattern (A5) | no code is taken | none | synthesis A5 acceptance |
| EXT-03 | Plannotator guides | no license [SRC, H12] | reference only; nothing copied | | none | |
| EXT-04 | OKF v0.3 | Apache-2.0 [SRC, H5] | absorb the frontmatter convention on Markdown knowledge files (A7) | no runtime, service or database is introduced | a small validator; revalidate at each minor release | synthesis A7 acceptance |
| EXT-05 | `JimLiu/open-artifact` | Apache-2.0 [SRC, H13] | reference | its daemon, harness hooks and gateway duplicate Horizon and Workbench | none | |
| EXT-06 | `13point5/open-artifacts` | MIT [SRC, H13] | reject | unsandboxed frame, wildcard message target, archived, unofficial prompt text | none | |
| EXT-07 | `xiagaohui/local-artifacts-for-claude-code` | MIT [SRC, H13] | reject | Python, one artifact at a time, no history | none | |
| EXT-08 | `anthropics/skills` | Apache-2.0 per skill; `doc-coauthoring` unlicensed in its directory [SRC, H13] | absorb selectively through CW-08 (A9) | each skill reviewed on its own | per-skill review | a license and tool check per installed skill |

## 7. New subsystems, and deletions

**New subsystems proposed: none.** Each gap is closed by an operation, a row, a mapper or a
producer inside an existing component:

| Gap | Why existing mechanisms are insufficient | Why external implementations are insufficient | What closes it |
|---|---|---|---|
| a person cannot change an agent's content | no catalogued operation does it, and a desk agent cannot write a file | no external project supplies an edit path that fits the closed grammar | superseded on 2026-12-03: the desk-door grant (HZ-13) and file-backed editing, not HC1 and HC2 |
| a Project document cannot be shown at the desk | `file:` reaches six in-repo directories | Claude Artifacts is hosted; the open-artifact clones bring their own servers | HC3 |
| nothing carries an exact revision into the pipeline | the records registration reads have no producer | no reference system has a governed ladder | A6 |
| two surface vocabularies | two independent designs | none applies | no mapper; one package waits for the trigger (brief D5) |

**Deletions or non-builds proposed, and how their responsibilities survive:**

| Mechanism | Action | Responsibilities preserved by |
|---|---|---|
| Workbench's planned artifact model (CW-01) | do not build | Project files, CW-04 read and write, HZ-05 `document` block |
| Workbench Semantic Surface definitions (CW-02) | do not replace now; one package at the trigger (brief D5) | each grammar keeps its own blocks until a journey must move a surface |
| Horizon `media` block (HZ-08) | draw it or remove it | if removed: run artifacts are shown through `document` and `entity` blocks |
| Horizon `/surface` frame persistence path (HZ-09) | one persistence rule | panel records |
| RealityTrace 0.3.0 git pin (RT-02) | move to 0.5.0 | the 0.5.0 workspace, once the joined proof passes |
| Retiring UIs (SF-08) | retire per #150 | CW-04 and HZ-05 |

## 8. Net effect on maintained surface

**Correction after the Goldfish review** (structural finding F7, `egm-review/structural.md`).
The table below was first written as if every "−" were a reduction. It is not. A reduction
counts only when code that exists today is removed. On that rule this package removes nothing
by itself: CW-01 is code that was never built, CW-02 waits on D5, HZ-09 moves a responsibility
into records that are separately counted as an addition, SF-08 belongs to #150, and RT-02 waits
on the joined proof. The first four increments **add** a bounded set of operations to live
surface (catalog rows, a grammar version, two file operations, one record kind, one export, one
verb, one verify operation). The benefit of the concept is what it avoids building, listed under
"Planned but unbuilt", and that must not be booked as a deletion. Decision D12 in
`concepts_brief.md` asks the owner to accept that trade. `concepts_brief.md` supersedes this
ledger wherever the two differ.

**Second revision, 2026-12-03.** The second revision of `concepts_brief.md` removes the
content-change record kind and the save-to-file export from the counted additions, and adds the
desk-door grant: enrollment, delegation grants held by SEA-Forge, credentials, a door path, one
write operation, grant records and an authority epoch. The grant is off by default.

| Area | Change |
|---|---|
| Stores, services, databases | no new store, service or database. The durability of the Workbench side of increment 2 is conditional on #139 (store cutover), which has no code. #137's exact-version check is on Horizon's integration branch at `1734c58` (`scripts/check-single-cognate.ts`, run by `verify`) |
| Grant mechanism | one, off by default: enrollment, delegation grants, credentials and a door path (HZ-13) |
| Public interfaces | catalog rows (door fix, grant rows, the granted write), one grammar version, one Workbench file write, one producer, one verb, one verify operation; no mapper |
| Vocabularies | one identity module across the three `.sea` interaction models, bound by pack hash; the two surface grammars stay separate until the trigger (D5) |
| Planned but unbuilt subsystems | two not built (Workbench artifact model; editing of panel records, if D13 is confirmed) |
| External code absorbed | OKF frontmatter (a convention) and selected Agent Skills |
| Policies adopted from references | a creation rule, human precedence with stale-write refusal, a review-surface pattern |
