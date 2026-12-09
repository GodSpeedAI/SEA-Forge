# R3: Horizon recon (convergent governed execution)

Investigator: recon agent R3. Date: 2026-12-07. Repo: `~/projects/Horizon` (GitHub GodSpeedAI/Horizon).
Method: `git fetch --all --prune`, then reads via `git show origin/main:<path>` and `git grep ... origin/main`. No checkout, reset, pull, commit, push, stash or edit of any repo.
Citation form: `path:line` on origin/main unless a branch is named. "Inference:" marks my judgement.

## 1. Repo state

### 1.1 origin/main

| Item | Value |
| --- | --- |
| origin/main head | `3394453c62c5` 2026-12-05, `fix(gateway): run the runtime from its state directory and stage contracts (#75)` |
| Local `main` | same sha (worktree `~/projects/Horizon`, clean at last check) |
| Recent main history with product relevance | `ac8d001` desk handler checks at `/desk` routes (#140); `05cde36` serve operator desk on `/desk`, switch Cells by environment (#140); `8533b79` Cell security profiles and hardened gateway mediation (#138); `de33473` CEP `caseContext` with provenance on handoff (`ticket/119`) |
| Latest release-please branch | `origin/release-please--branches--main--components--horizon`, "chore(main): release horizon 0.2.0" (2026-12-06) |

### 1.2 Branches (refs read; "ahead/behind" against origin/main)

| Ref | Ahead / behind | Stat vs origin/main | What it adds | Relevance |
| --- | --- | --- | --- | --- |
| `origin/feat/runtime-receipt-relay` (local `feat/runtime-receipt-relay`) | 3 / 2 | 8 files, +173 / -27 | `fcf4732` installs the SEA-Forge receipt relay for the Horizon runtime; gateway installer/setup scripts and tests; pulls in `62a69c2` Cognate 0.12.0 pin | Unmerged. Directly relevant to receipt/evidence flow into SEA-Forge |
| `origin/fix/137-cognate-0.12.0` | 1 / 3 | 7 files, +222 / -131 | Pin Cognate 0.12.0, harden pin gate, settlement-finality test | Unmerged. Settlement correctness |
| `origin/fix/137-identity-npm` | 1 / 6 | 44 files, +167 / -129 | Consume `cognate-identity` 0.11.0 from npm, gate exact registry pins | Unmerged. Inference: superseded by the 0.12.0 pin line |
| `origin/fix/runtime-unit-state-cwd` | 1 / 1 | 6 files, +34 / -19 | Gateway runtime runs from its state directory, stages contracts | Unmerged. Gateway runtime |
| `origin/fix/gateway-run-dir-at-boot` | 2 / 5 | 7 files, +77 / -23 | Gateway run-dir at boot (status-merge commits) | Unmerged. Gateway runtime |
| `origin/dependabot/*` (5 bun bumps) | n/a | n/a | Dependency bumps only | Not relevant |
| `feat/t4-desk-default-cell` | 1 / 13 | 3 files, +26 / -18 | Commit `be3da6d` has the same subject as `ac8d001` already on main | Inference: superseded duplicate |
| `ticket/119-horizon-handoff`, `feat/t2-gateway-cell-profiles`, `feat/t1b-horizon-sdk-gate`, `feat/t5-remote-ingress`, `integration/cognitiveos-108` | 0 ahead | none | Fully reachable from origin/main (merged) | Merged. Local refs only; safe to ignore for this study |
| `backup/horizon-local-2026-12-06` | not diffed | not diffed | Parked unpushed agent-skills docs (AGENTS.md, docs/agents) | Not read |

### 1.3 Worktrees (`git worktree list` plus `~/projects/_wt/`)

- Main checkout `~/projects/Horizon` on `main`.
- `~/.local/state/horizon-approval-test/checkout` (detached, `3a71fd2`), `~/projects/gsr-heads/horizon` (detached, `4242d31`).
- `_wt/Horizon-137` (`fix/137-identity-npm`), `_wt/Horizon-137b` (`fix/137-cognate-0.12.0`).
- `_wt/cog-os/{119-horizon-handoff, horizon-int, t1b-horizon, t2-horizon, t4-horizon, t5-horizon}`.
- `_wt/horizon-relay` (`feat/runtime-receipt-relay`), `_wt/horizon-rundir`, `_wt/horizon-rundir2`, `_wt/horizon-runtime-cwd`.
- `sea-rs/.tmp/cog108-horizon-packages` (`checkpoint/cognitiveos-108-horizon-packages`, 2026-11-23, "preserve incomplete Cognate alignment", 19 behind).

Inference: four worktrees and branches exist for ticket 137 alone. Consolidation is needed before any cross-product claim.

## 2. Operator identity and authority presentation

| Capability | Status | Anchors | Tests | Notes |
| --- | --- | --- | --- | --- |
| Durable operator to SEA-Forge actor mapping, config-only | implemented | `src/remote/operators.ts:66-75` (validation: rejects service identity, rejects non-delegable actor); `DEV_OPERATOR = "operator"` (single-operator dev default); no fallback | `test/remote-controller.test.ts`, `test/gateway-identity.test.ts` (not read in depth) | An operator with no mapping cannot commit (file header) |
| Delegated commit: gateway acts on behalf of operator | implemented | `src/adapters/delegating-authority.ts:36-39` (refuses with `unknown` if no actor; refuses service actor as operator; `decide(..., { onBehalfOf: { actor_id, role: "operator" } })`); `src/app.ts:583-588`, `:845-848` | `test/approval-inbox.test.ts`, `test/adversarial-operator-input.test.ts` | Principal of a commit is `onBehalfOf` in SEA-Forge calls (`connectors/github/sea-events.ts:83-84`, `connectors/github/index.ts:536-537`) |
| Operator from session, not request body | implemented | `src/app.ts:699-704` (`validateOperatorActors`; "gateway service identity cannot be used as the operator") | `test/desk-operator-scope.test.ts` | Consistent with mapping doc |
| Desk pairing (code, session cookie) | implemented | `src/desk/pairing.ts` (10-min code, 12-h session, 5 wrong codes then 60 s lock, cookie `horizon_desk`); routes `/desk/pair`, `/desk/pair/logout` (`src/app.ts:3366-3367`) | `test/desk-pairing.test.ts`, `test/desk-reads-paired.test.ts` | Code printed to terminal only |
| Agent keys and agent door | implemented | `src/desk/agent-keys.ts` (`addAgentKey`, `ownerOfKey`); `/agent/panels*` routes (`src/app.ts:2596`, `:3351`) | `test/desk-agent-identity.test.ts`, `test/desk-agent-door.test.tsx` | Agent authority is per key owner |
| Passkey (WebAuthn) for mobile remote | implemented (code); real-passkey acceptance not evidenced | `src/remote/webauthn.ts` (RP_NAME "Horizon", `registrationOptions`, `assertionOptions`, `verifyRegistration`, `verifyAssertion`); `src/remote/server.ts` routes `/m/api/auth/options`, `/m/api/auth/finish`, `/m/api/pair/*`, `/m/api/command`, `/m/api/events`, `/m/api/state`, `/m/api/signout` (`server.ts:502-626`); `src/remote/enrollment.ts`, `src/remote/identity-store.ts` | `test/remote-webauthn.test.ts`, `test/remote-enrollment.test.ts`, `test/remote-sessions.test.ts`, `test/E2E-remote.test.ts`, `test/support/remote-authenticator.ts` | Test authenticator is a fake; no evidence in repo of a real device passkey run |
| Phone approve/reject with receipt | implemented | `src/remote/phone.ts` (approve/reject copy at 210-219; "SEA-Forge is holding this for your approval on the desktop") | `test/remote-*.test.ts` | Phone commands go through `/m/api/command` |
| Workbench key (operator-scoped session key) | implemented | `src/adapters/workshop.ts` (key read only at call time, never logged; `keyState` expiry warnings at 7 days; companion `workbench.key.json` holds no secret) | `test/workshop-key-secrecy.test.ts` | Secret never in errors |

### 2.1 Contradiction with the memory note "uid=one actor"

- Memory (`~/.claude/projects/.../memory/godspeed-readiness-decisions-20261021.md`, summarized in MEMORY.md) records a 2026-10-21 decision "uid=one actor".
- Horizon HORIZON-001 spec `metadata.approval.amendments` `1.2.0`, approved 2026-11-02: "spec is stale, operator identity is configured, not the OS session" (`.agents/specs/horizon.agent.spec.yaml`, metadata block, lines ~13-20).
- The only `uid` in origin/main is fixture data: `"os_session": "uid:1000"` in `contracts/identity/v1/fixtures/record-cases.json` (many occurrences). No `uid=` decision text exists in `docs/`, `.agents/`, `AGENTS.md`, `README.md`, `PRODUCT.md`.
- Inference: the uid model is superseded in Horizon by spec 1.2.0. Flag for owner; do not use "uid=one actor" as a Horizon fact.

### 2.2 How operator authority is presented to SEA-Forge and Workbench

- To SEA-Forge: `onBehalfOf` actor on each delegated commit (above). Case keeper reads run as service; writes run as operator (`src/adapters/sea-forge-case.ts:32-38`, `CaseKeeper.operator` doc comment).
- To Workbench: CEP `CaseContext` built with `assertedBy` and `worldCorroboration: "verified" | "asserted"` (`src/adapters/workshop.ts:189-224`), forwarded on `expert.converse` (`workshop.ts:238-260`).
- Identity contract: `contracts/identity/v1/external-interfaces.json` declares `sea_forge.action_grant` with binding `HorizonDelegationGrant.grant_ref` (lines ~319-342). `contracts/identity/v1/operations.yaml` has 148 operation rows and 93 refusal mentions (refused rows at this freeze). Enforcement: `src/contracts/identity/enforcement.ts` (refused row performs no target effect and records a refusal).

## 3. Cockpit / Desk

### 3.1 Routes (origin/main `src/app.ts`, dispatcher around lines 3350-3830)

| Group | Routes (method) | Backing |
| --- | --- | --- |
| Pairing and session | `/desk/session` GET, `/desk/pair` POST, `/desk/pair/logout` POST | `src/desk/pairing.ts` |
| Page and assets | `/desk` GET (also `/desk/approvals`), `/desk/app.js`, `/desk/app.css`, `/`  | `deskPage()` |
| State | `/desk/state.json`, `/desk.json`, `/desk/work.json`, `/desk/conversation` GET, `/desk/economics`, `/desk/compare`, `/desk/lessons.json`, `/desk/setup-guide`, `/desk/first-move.json` | workspace model, durable store |
| Next decision | `/desk/next.json` GET (read-only; builds frame via `workspace({})`) | `src/app.ts:3562` |
| Search and find | `/desk/search` GET and POST | `search` capability |
| Composer writes | `/desk/note` POST (`deskSaveNote`, `app.ts:3249`), `/desk/draft` GET and POST, `/desk/conversation/discard`, `/desk/label` POST, `/desk/presenting` POST, `/desk/export` POST | `src/capabilities/notes.ts`, `handoff.ts` |
| Handoff (to case step) | `/desk/handoff/preview` POST, `/desk/handoff` POST (`deskHandoff(request, "send")`) | `app.ts:3541-3542`, `deskHandoffCore` at `app.ts:3103` |
| Case | `/desk/case` POST (form, `openCase`), `/desk/start` POST (`deskStart`, `startCase`) | `app.ts:3761`, `:2951-2999` |
| Decisions | `/desk/decide` POST (`deskDecideCore`, `app.ts:2022`), `/desk/decide.json` GET | accept, reject, hold, release |
| Panels (agent) | `/desk/panels/op` POST, `/desk/panels/catalogue` GET, `/agent/panels` POST, `/agent/panels/catalogue`, `/agent/panels/answers` | `src/ui/desk/Panels.tsx` |
| Lessons | `/desk/lesson` POST, `/desk/lessons.json` GET | `decideLesson` |
| Inspect | `/desk/inspect` GET (debugger ops), `/desk/intent` POST, `/desk/compare` GET, `/desk/economics` GET | `src/domain/debugger.ts` |
| Remote (phone) | `/desk/remote`, `/desk/remote/status`, `/desk/remote/events` (SSE), `/desk/remote/start`, `/desk/remote/refresh`, `/desk/remote/stop` | `src/remote/*` |
| Core runtime | `/health`, `/diagnostics`, `/frame` GET (`issueFrame`), `/intent` POST, `/surface` GET, `/surface/schema`, `/surface/intent` POST | `src/app.ts:3371-3449` |
| Phone | `/m`, `/m/pair`, `/m/health`, `/m/api/*` | `src/remote/server.ts:502-626` |

Note: `/desk/onboarding/skip` and `/desk/onboarding/resume` exist (`app.ts:3769-3773`).

### 3.2 Views and components

Views (`src/ui/desk/model.ts:15-21`; `Desk.tsx:141-146`; keys 1-5):

| View id | Label | Question it asks | Component | Data source |
| --- | --- | --- | --- | --- |
| `today` | Today | "What am I doing?" | `views/Today.tsx` | `DeskState` via `/desk/state.json` |
| `conversation` | Conversation | "What has been done, and what is waiting for me?" | `Conversation.tsx` (283 lines) | durable plan rows (`planAppend`, `src/capabilities/conversation.ts:67`) |
| `explore` | Explore | "What is here?" | `views/Explore.tsx` | notes via `NoteCard` (not connected state shown when no library) |
| `decide` | Decide | "What needs me?" | `views/Decide.tsx` renders `DecisionCard` (99 lines) and `NextDecision` (101 lines) | `/desk/decide.json`, `/desk/next.json` |
| `work` | Work | "What is running and how did it go?" | `views/Work.tsx` renders `ComparisonView.tsx` | `/desk/work.json`, `/desk/compare` |

Shell components: `Desk.tsx` (190), `Nav.tsx`, `StatusBar.tsx` (mounts `RemotePanel.tsx`), `Inspector.tsx` (246, mounted in Desk), `Composer.tsx` (633, mounted in Desk), `Panels.tsx` (177), `Commitment.tsx`, `Preview.tsx`, `LabelControl.tsx`, `NoteEditor.tsx`, `Answers.tsx`, `StateWord.tsx`, `Words.tsx`, `attention.ts`, `decide-build.ts`, `work-build.ts`, `commands.ts`, `keys.ts`, `webmcp.ts`, `webmcp-tools.ts`, `agent-view.ts`, `conflict-model.ts`, `conversation-model.ts`, `panels-model.ts`, `pair-words.ts`, `decision-words.ts`, `banned-words.ts`. `blocks/*.tsx` is a typed block renderer set (ask, ctx, data, guard, read, shared, viz).

Client: `src/ui/desk/client/main.tsx` (554 lines) polls state (`POLL_MS = 2000`, `model.ts:12`) and calls the routes above.

Sequential/terminal UI: `src/ui/sequential/terminal.tsx` and `controller.ts`, imported by `src/main.ts` (CLI entry). Vendor kit `src/ui/sequential/vendor/terminal-ui/` with themes `base`, `ascii`, `clack`, `high-contrast`.

Workspace/surface models: `src/ui/workspace/model.ts` (904), `compare.tsx`, `export-button.tsx`, `inspect.ts`, `presenting.ts`. `src/ui/surface2/` (grammar 885, render, catalog, panel-blocks, reducer, binder, project, equivalent) feeds `/surface` and `/desk/panels/catalogue` (`src/app.ts:72-73`, `:111`, `:149`). `src/ui/surface.ts` (renderer-neutral frame-based surface) and `src/ui/README.md` (says full cockpit vocabulary deferred to T05).

Desktop shell: `src-tauri/src/main.rs` starts the Horizon server as sidecar, waits for health, points the window at the `/desk` URL, and pairs that page once with the terminal code. `src/desktop.ts` provides `prepareServe`, `READY_MARKER`.

### 3.3 Next move, affordances, approvals, notifications

- Frame: `NavigationFrameV1` (`src/domain/frame.ts:14-35`; schema `horizon.navigation-frame/1`; fields observer_ref, world_ref, checkpoint_ref, focus_ref, case_ref, responsibility, choices). `buildStructuralFrame` (`frame.ts:56`), called from `issueFrame` (`src/app.ts:753-764`).
- Choices: `refreshBoundChoices` (`app.ts:~722-750`) assesses each configured bound operation (`loaded.config.operations`) against gates at request time. Status: `blocked` if a gate fails, `unknown` if any gate is not pass, otherwise `available`. Research unavailable sets `horizon.research.health` to `unknown` (`app.ts:757-761`).
- Caveat (in code): at frame time there is no expectation, so settlement readiness is assessed against a placeholder (`app.ts:722-725` comment).
- Gates and outcomes: `GATE_KEYS` = visibility, reach, payment, authority, capability, recovery, settlement_access (`src/domain/navigation.ts:23-31`); `AFFORDANCE_STATUSES` possible/available/blocked/unknown/conflicted (`navigation.ts:34`); `AUTHORITY_OUTCOMES` (`navigation.ts:37-45`); `REVERSIBILITY_CLASSES` read_only/reversible/compensable/irreversible/unknown (`navigation.ts:48`); `NAVIGATION_RESPONSIBILITIES` orient/inspect/choose/commit/observe/review (`navigation.ts:51`). Note: `src/domain/frame.ts:3` defines a second `AffordanceStatus` without "possible" (duplicate).
- Approvals: `src/domain/approval-inbox.ts` `buildInbox` (inbox readout with waiting and decided items). Desk card kinds: escalation, case_task, acceptance, human_step, lesson (`src/ui/desk/model.ts:115`). Decision choices: accept, reject, hold, release (`deskDecideCore`, `app.ts:2022-2090`). Approval resolves via `resolveNavigationApproval` (`app.ts` ~2050-2060). Case-task approvals judged by keeper.
- Human panels: operations `human.panel.open`, `human.panel.close`, `human.answer` (`contracts/identity/v1/operations.yaml:515-534`).
- Notifications: none found. Greps for `Notification(`, `pushManager`, `web-push`, `serviceWorker`, `notify-send`, `osascript` on origin/main `src` and `src-tauri/src` returned nothing. The Composer `notify(...)` (`Composer.tsx:218`) is inline feedback text. Attention model is in-page only (`src/ui/desk/attention.ts`: states, feed scroll, new-count).
- Journal: the Conversation rows are the journal (durable, `planAppend` / `store.commit`). Source is `you` or `agent`, with stage and outcome fields.
- Composer modes: Write (note save), Find (search), Ask (says "Not connected" when there is no reference library, `Composer.tsx:4`), Hand off (step into a case, preview then send; `DraftMode` at `src/capabilities/handoff.ts:11`).

## 4. The `.sea` interaction model and the frozen HORIZON-001 ruler

| Artifact | Status | Anchor |
| --- | --- | --- |
| `.sea/interaction/interaction-model.sea` (896 lines) | present; `NavigationIntentRecord` at line 218 (cited by `src/domain/frame.ts` doc comment) | canonical entities (glossary cites lines 170, 187, 206, 370, 454 per 2026-12-05 design) |
| `.sea/interaction/product-integration-contract.sea`, `canonical-journey-catalog.md`, `handoff.md`, `validation/` | present (not read in depth) | |
| `.agents/specs/horizon.agent.spec.yaml` (1419 lines) | `status: frozen`, `version: "1.2.0"`; amendments 1.0.1 (REQ-CMP-001, 2026-10-20), 1.1.0 (SPEC-CR-002, 2026-10-23), 1.2.0 (REQ-SEC-006 operator identity configured, 2026-11-02) | metadata block |
| Freeze rule | immutable while frozen; meaning change needs new version, owner approval, new SHA-256, plan rebind | spec metadata `freeze_rule` |
| `docs/glossary.md` (71 lines) | the glossary ruler; cites `.sea/interaction/interaction-model.sea` and the spec | lines 1-5 |
| Ruler says "Horizon's frozen identity contract" | consistent with `contracts/identity/v1/` | |

Glossary terms and implementation status (origin/main):

| Glossary term | Code | Status |
| --- | --- | --- |
| Navigation Frame | `src/domain/frame.ts:14` `NavigationFrameV1` | implemented |
| Case View | `src/projections/navigation-context.ts`, `src/ui/workspace/model.ts` | partial (projection exists; no separate Case View type found) |
| Read Checkpoint | `checkpoint_ref` in frame; `checkpointRefOf` in `app.ts` | implemented |
| Navigation Commitment | `buildCommitIntent` (`src/domain/intent.ts:48`), `IntentAttempt` audit (`app.ts` `audit()`) | implemented |
| Affordance Assessment | `assessAffordance` (`src/domain/frame.ts:221`) and gates (`navigation.ts`) | implemented |
| Consequential Operation | `requiresSettlement` (`src/domain/expectation.ts:175`), `reversibility` on bindings | implemented |
| Case-work Handoff | `handoffItem` (`src/capabilities/handoff.ts:78`), `deskHandoffCore` | implemented |
| Source Binding | `Source` / `SourceLine` (`src/ui/desk/model.ts:65`); debugger `VALUE_CLASSES` (`src/domain/debugger.ts:39`) | partial |
| Untrusted Reference | debugger value class `untrusted_reference` (`debugger.ts:39-40`); Context Kernel citation not implemented in repo | partial |
| Requirement Closure | spec and `.agents/` status only | described-only |
| Operational Fact | `src/domain/operational.ts`, `src/adapters/operational-objects.ts` | implemented (adapter) |
| Surface | `src/ui/surface2/grammar.ts` | implemented |
| Actor Attribution | `ActorAttribution` (`src/ui/surface2/grammar.ts:245`), `onBehalfOf` | implemented |
| Behavioral Journey | `behavioral/` (44 files), `ui-model/` | described-only at runtime (design artifacts) |
| Case-Step Correlation | `handoffStepId` / `handoffRequestId` (`handoff.ts:66-67`); distinct from SEA-Forge case assignment | implemented. Case Assignment identity is `assignmentId` in `src/adapters/workshop.ts` (imported `src/app.ts:107`) |
| Operator | `DEV_OPERATOR`, `src/remote/operators.ts` | implemented |

Inference: the ruler's `Horizon Closure Pin` and `World Reference` are in `world_ref` (frame) and config; not traced further.

## 5. Case lifecycle in Horizon

### 5.1 Creation and states

- SEA-Forge case: listed via `listCases(keeper)` (`src/adapters/sea-forge-case.ts:257`); state strings observed: `active`, `awaiting_approval` (`src/app.ts:1794` `isOpenCase`). Other states are not enumerated in Horizon.
- Create from template: `entryOptions` (`sea-forge-case.ts:313`), `preflight` verb `case_preflight` (`:180`), `commit` verb `case_commit` with `request_id` and preconditions (`:194`). Concrete create-case caller not traced.
- Horizon-local case: `/desk/case` POST calls `openCase(store, { tenant, operator, purpose, now })` (`src/app.ts:3761-3767`). Target of `openCase` (local store or SEA-Forge) not traced. Open question.
- Steps: a handoff adds a plan item (`addItem`, `sea-forge-case.ts:225`); the step stays `pending` until `case_advance` (`advance`, `sea-forge-case.ts:324`). Pending steps are listed as "Waiting to start" under Work (`app.ts` `waitingToStart`, ~2960-2975). Starting a case starts every waiting step, and the UI says so (`handoff.ts` / `Composer.tsx` `startsWords`).

### 5.2 Intent, execution, settlement

1. Intent: `buildCommitIntent` (`src/domain/intent.ts:48`), with `correlation_ref` set at commit (`frame.ts` doc).
2. Governed commit: Cognate run `NAVIGATION_COMMIT_AGENT` via `runtime.runtime.service.startRun` (`app.ts` `governedSubmit`, ~760-800). SEA-Forge `escalate` parks it on a durable approval (`app.ts` comment). Idempotent by intent id.
3. Approval: inbox (`approval-inbox.ts`), desk Decide card, or phone. On accept: `resolveNavigationApproval` then follow-up (`app.ts` ~2050-2100). Refusal is audited (`audit()`).
4. Execution record: `ExecutionRecord` (`src/capabilities/navigation-settlement.ts:14-21`).
5. Observation: RealityTrace (`src/adapters/settlement.ts:87` `RealityTraceEvidence`; env `COGNATE_REALITYTRACE_BIN`, `:25-27`). If unset, the observation is not connected. `RealityTraceObservation` at `navigation-settlement.ts:23-31`.
6. Window: `openWindow`, `windowOpen`, `runTimeoutS`, `DEFAULT_CLOSE_GRACE_S = 30` (`src/domain/expectation.ts:222-240`). Late closure after restart is settled unresolved (`app.ts` resume comment, ~775-780).
7. Evaluation: `ExpectedOutcome` (`expectation.ts:117`), verifier template (`:50`), `artifactMismatches` (`:103`), `RunResult` known_0 / known_nonzero / undefined (`:258`), `DiscriminationDecision` (`:260`). Obligation evidence: `src/settlement/obligation.ts` (`claimsFor`, `observedDigests`, `argvDigest`).
8. Settlement: `SettlementReference.status` = settled | unsettled | rejected | refused | unavailable | not_required | pending; `final` flag; `epistemic_status` = supported | contradicted | inconsistent | unresolved (`navigation-settlement.ts:33-46`). Stream `horizon.navigation-intent-settlements` (`:11-12`). Submission to SEA-Forge via `submitEvidence` / `settle` (`src/adapters/settlement.ts:174`).

Note: "inconclusive" is not a term in code or glossary. Nearest: `unsettled`, `unresolved`, `unavailable`.

### 5.3 Evidence presentation

- Inspector (`Inspector.tsx`, mounted in Desk) and `/desk/inspect` (debugger: why, impact, diff, timeline, counterfactual, reach, replay; `src/domain/debugger.ts:36`). Debugger VALUE_CLASSES: recorded, derived, unknown, effect, untrusted_reference.
- Work view `ComparisonView` (`src/ui/desk/ComparisonView.tsx`).
- FDE evidence read-only: `readFdeSources` (`src/adapters/fde-sources.ts:20`, paths from env `fdePathsFromEnv`), `selectEpisode`, `fdeDebuggerValues` (`src/adapters/fde-view.ts:39-51`). Presentation component `src/ui/desk/EpisodeEvidence.tsx` is imported only by `test/support/fde-harness.tsx`. Disconnected from the Desk.
- Settlement state in UI: `ui-model/views/history_timeline.yaml` ("settlement_state: persistent") and `evidence_inspector.yaml` are design specs; runtime mapping not verified.

## 6. Handoffs, interfaces, runtime

### 6.1 To Cognate Workbench (`workshop`)

| Item | Anchor | Status |
| --- | --- | --- |
| Transport and client | `src/adapters/workshop.ts` (`connectTransport`, `createRemoteRuntimeService`, `createClient` from `@godspeedai/cognate-*` 0.12.0) | implemented |
| Assign step to expert agent on send | `src/app.ts:3185-3216` (`assignToAgent`, `assignmentId`); requires `workshop.expert_id` and `workspace_id` config | implemented, conditional on config |
| CEP CaseContext with provenance | `src/adapters/workshop.ts:189-224` (`caseContextIssues`), `:238-260` | implemented |
| Demo workshop agent seed | `src/config/setup.ts`, `test/seed-workshop.test.ts` (commit `4057638`) | implemented (demo) |
| Tests | `test/workshop-assign.test.ts`, `test/workshop-case-handoff.test.ts`, `test/workshop-key-secrecy.test.ts`, `test/adversarial-workshop.test.ts` | exist |

### 6.2 To SEA-Forge

| Item | Anchor | Status |
| --- | --- | --- |
| Case keeper client (unix socket, service actor, operator actor) | `src/adapters/sea-forge-case.ts:32-38` | implemented |
| Verbs | `case_preflight`, `case_commit`, `case_advance`, case list, approval list and decide (`sea-forge-case.ts`) | implemented |
| SEA-Forge test double | `test/support/fake-case-keeper.ts`, `fake-case-keeper-stateful.ts`, `sea-forge-raw.ts`; `test/sea-forge-wire.test.ts` | test-only fakes |
| Gateway runtime | `src/runtime/create.ts`, `src/runtime/required-cognate.ts`, `src/runtime/resource-root.ts`; scripts `scripts/gateway-setup.ts`, `install-sea-forge-gateway.sh` (receipt relay on branch) | partial (relay branch-only) |
| Evidence submission | `src/adapters/settlement.ts:174` (`SettlementAuthority.submitEvidence`, `settle`) | implemented |
| Receipt relay | branch `feat/runtime-receipt-relay` `fcf4732` | branch-only |
| Events emitted | `run.invocation` (governed), `horizon.navigation-intent-settlement`, intent attempts audit, `approval.approve/reject`, `lesson.decide`, `handoff.send`, `decision.hold/release` (operation ids, `contracts/identity/v1/operations.yaml`) | implemented |
| GitHub connector (SEA events) | `connectors/github/sea-events.ts`, `index.ts:536-537` | present (not read in depth) |

### 6.3 Gateway and contracts

- `contracts/identity/v1/` (a3-mechanism.yaml, issuer-profile.yaml, operations.yaml, params.yaml, platform-claims.yaml, policy.yaml, records.json, external-interfaces.json).
- `contracts/fde/` (case-record-append.v1, frozen-reference.v1, observed-representation.v1, residual.v1; DIGESTS).

## 7. Capability inventory (summary)

| Capability | Status | Anchors | Tests | Notes |
| --- | --- | --- | --- | --- |
| Operator mapping and delegated commit | implemented | `operators.ts`, `delegating-authority.ts` | remote-controller, approval-inbox | |
| Desk pairing | implemented | `desk/pairing.ts`, `app.ts:3366` | desk-pairing | |
| Passkey mobile remote | implemented (fake authenticator in tests) | `remote/webauthn.ts`, `server.ts` | remote-webauthn, E2E-remote | real device evidence absent |
| Frame and bound choices | implemented | `domain/frame.ts`, `app.ts:722-764` | frame-retention, navigation-* | placeholder expectation at frame time |
| Affordance gates | implemented | `domain/navigation.ts`, `frame.ts:221` | navigation-negative | |
| Governed commit and approval | implemented | `app.ts governedSubmit`, `approval-inbox.ts` | approval-inbox, navigation-controller | depends on SEA-Forge |
| Settlement, observation | partial | `settlement.ts`, `navigation-settlement.ts`, `obligation.ts` | expectation-settlement, settlement-finality, settle-awaiting-closure | RealityTrace optional |
| Inconclusive result | none | not found | not found | |
| Case create (template) | implemented in SEA-Forge keeper client | `sea-forge-case.ts:180-226` | sea-forge-wire | caller not traced |
| Case step handoff and start | implemented | `deskHandoffCore`, `startCase` | desk-handoff-stages, handoff | |
| Workbench assignment | implemented, conditional on config | `workshop.ts`, `app.ts:3185-3216` | workshop-assign | |
| Notes with links | implemented | `domain/note.ts` (`LINK_KINDS`, line 11), `capabilities/notes.ts` | desk-* tests | link kinds: case, step, session, record, day, note |
| Workbench capture as note reference | none | `domain/note.ts` has no capture kind | none | matches 2026-12-05 design's "absent" claim |
| Desk-door file grant | none | no file/project/document operation in `operations.yaml`; no grant code path | none | contract has `HorizonDelegationGrant` and `sea_forge.action_grant` only |
| FDE evidence in UI | disconnected | `adapters/fde-*.ts` (wired to debugger); `EpisodeEvidence.tsx` only in test harness | `test/support/fde-harness.tsx` | |
| Notifications | none | | | |
| Next-move presentation | implemented | `NextDecision.tsx`, `/desk/next.json` | desk-decide, desk-attention | |
| WebMCP agent proposals | implemented | `src/ui/desk/webmcp*.ts`, `@mcp-b/webmcp-polyfill` | desk-agent-* | |
| Lessons | implemented | `/desk/lesson`, `decideLesson` | desk-decide-migration | |
| Controlled experiments (develop) | described-only at runtime | `frame.ts` responsibility literal `"develop"`; `ui-model` J06 | none found | |
| Adversarial cases | implemented (tests) | `delegating-authority.ts`, enforcement | adversarial-case-keeper, adversarial-operator-input, adversarial-workshop | |

## 8. Lifecycle mapping (the single-lifecycle question)

| Stage | Horizon provides | Anchors | Status |
| --- | --- | --- | --- |
| Intention / expected outcome | handoff text to step name; `ExpectedOutcome` with modality obligation, prohibition, permission; digest | `handoff.ts:72-78`, `expectation.ts:15-17, 117, 163` | partial (expectation supplied at commit, placeholder at frame) |
| Governing context (authority, scope, constraints) | frame (observer, world, checkpoint, case), 7 gates, identity contract, operator mapping | `frame.ts:14`, `navigation.ts:23-45`, `operators.ts` | implemented |
| Authorized execution | intent, governed Cognate run, SEA-Forge escalation/approval, case advance | `intent.ts:48`, `app.ts governedSubmit`, `approval-inbox.ts` | implemented |
| Observation of actual effects | RealityTrace execution trace and evidence | `settlement.ts:87`, `navigation-settlement.ts:23` | partial (env-gated) |
| Evaluation against explicit criteria | verifier templates, artifact mismatch, RunResult, discrimination | `expectation.ts:50-260`, `obligation.ts` | implemented (domain) |
| Evidence-bearing settlement or inconclusive | SettlementReference statuses, epistemic status | `navigation-settlement.ts:33-46` | partial (no inconclusive term) |
| Presentation in existing surface | Decide, Work, Conversation, Inspector, debugger | `views/*`, `Inspector.tsx`, `debugger.ts` | implemented; evidence component disconnected |
| Continuation from resulting state | next.json, waiting-to-start steps, request-id dedupe, labels | `app.ts:3562`, `requestIdFor` | partial |
| Controlled experiments | debugger counterfactual; `develop` responsibility literal | `debugger.ts:36`, `frame.ts:31` | described-only |
| Adversarial case (unauthorized consequence) | refusal audit, service-identity refusal, enforcement table | `enforcement.ts`, `delegating-authority.ts:36-39`, `app.ts audit()` | implemented (tests) |
| Failed / inconclusive work | refused, unavailable, pending states; "changed since you looked", "not recorded" | `attention.ts:14-18`, `navigation-settlement.ts` | partial |
| Developmental progression | `.agents/CURRENT_STATUS.jsonl` (repo status ledger, not runtime) | `.agents/` | none at runtime |

## 9. Interfaces to other products (emits / consumes)

| Direction | Product | Mechanism | Contract or kind |
| --- | --- | --- | --- |
| consumes | Cognate (runtime, store, identity, realitytrace, protocol) 0.12.0 | `package.json` deps; `src/runtime/*` | Cognate SDK |
| emits / consumes | SEA-Forge | case keeper socket, delegated commits with `onBehalfOf`, evidence submission, approvals | `external-interfaces.json` (sea_forge.action_grant, HorizonDelegationGrant) |
| emits / consumes | Cognate Workbench | `workshop` transport; assign step; CEP `CaseContext` on `expert.converse` | `contracts/identity`, `caseContextIssues` |
| consumes | RealityTrace | `COGNATE_REALITYTRACE_BIN`, observation outbox | `settlement.ts` |
| consumes | FDE case records | read-only files via env paths | `contracts/fde/*.json` |
| emits | horizon desk clients (browser, phone, Tauri) | HTTP JSON, SSE (`/desk/remote/events`, `/m/api/events`) | route table |
| emits | agents (WebMCP, agent door) | `/agent/panels*`, WebMCP tools | `agent.surface.*`, `agent.question.ask` ops |

Event kinds (operation ids in `contracts/identity/v1/operations.yaml`): `horizon.case.open` (347), `horizon.search.record` (364), `agent.surface.publish` (401), `agent.surface.arrange` (415), `agent.surface.annotate` (430), `agent.question.ask` (439), `remote.pair.redeem` (451), `remote.session.*` (466-492), `decision.hold` (502), `decision.release` (510), `human.panel.open/close` (515-522), `human.answer` (534), `ask.route` (541). Total 148 rows.

## 10. Duplications and disconnections

| Item | Side A | Side B | Assessment |
| --- | --- | --- | --- |
| `AffordanceStatus` defined twice | `src/domain/frame.ts:3` (available, blocked, unknown, conflicted) | `src/domain/navigation.ts:34` (possible, available, blocked, unknown, conflicted) | Duplicate types with different values |
| Two surface grammars | `src/ui/surface.ts` (frame-based, renderer-neutral) and `src/ui/README.md` ("cockpit vocabulary deferred to T05") | `src/ui/surface2/grammar.ts` (885 lines, live via `/surface`, `/desk/panels/catalogue`) | Inference: `surface.ts` and the README are stale. Consumers of `surface.ts` not verified |
| Case concepts | SEA-Forge managed case (`sea-forge-case.ts`) | Horizon local case (`/desk/case` → `openCase`) and notebook case (`notes.ts` place kind `case`, `note.ts` link kind `case`) | Three meanings of "case". Glossary says SEA-Forge managed case is separate |
| FDE evidence UI | `src/adapters/fde-view.ts` and debugger values (live) | `src/ui/desk/EpisodeEvidence.tsx` (imported only by test harness) | Disconnected component |
| Commit path from phone and desk | `/m/api/command` (`remote/server.ts`) | `/desk/decide` (`app.ts:3552`) | Inference: both use `deskDecideCore`; not verified |
| Ticket 137 branches | `fix/137-identity-npm`, `fix/137-cognate-0.12.0`, `feat/runtime-receipt-relay` | Worktrees `_wt/Horizon-137`, `_wt/Horizon-137b` | Four branches on one ticket; consolidate |
| t4 desk cell commit | `feat/t4-desk-default-cell` `be3da6d` | `main` `ac8d001` (same subject) | Duplicate |
| `ui-model/*.yaml` views | design YAML | runtime `src/ui/desk` views | Not mapped one-to-one; described-only |

## 11. Prior designs: claims confirmed or contradicted

### 11.1 2026-12-05 convergent referential interaction (lines 1-100, 150-170 read)

| Claim | Result |
| --- | --- |
| Horizon note link vocabulary is closed and has no Workbench capture kind | Confirmed: `src/domain/note.ts:11` `LINK_KINDS = ["case","step","session","record","day","note"]` |
| `/desk/note` dispatches note saves (`app.ts:3527`) and `deskSaveNote` at `app.ts:3249` | Confirmed (`app.ts:3527`, definition at `3249`) |
| Note save then separate conversation row (`app.ts:3249`) | Not verified line by line |
| `src/capabilities/notes.ts:94,113` optimistic concurrency (expected revision) | Partly: `notes.ts:94` is `place(kind)`, not verified as concurrency at 113 |
| Agent surface shaping in `src/ui/desk/{agent-view,webmcp-tools,webmcp}.ts` and `Preview.tsx` confirmation precedent | Files exist; behavior not read |
| `attention.ts` owns interruption and local pins | `attention.ts` exists with states and feed; "pins" not verified |
| Horizon side of slice 1 (capture-to-note adoption) | Not implemented in Horizon main (described-only). No capture reference type, no Workbench read in `src/`. Workbench side out of scope |
| `.sea` model lacks the browser capture-to-note journey | Not verified; plausible given note link kinds |
| Baseline `integration/cognitiveos-108` and design citing Horizon `763b33f` | Branch is an ancestor of origin/main (0 ahead, 7 behind), so the baseline is historical |

### 11.2 2026-12-03 desk-door grant (lines 1-50 read)

| Claim | Result |
| --- | --- |
| "The grant is the one Horizon's frozen identity contract already defines" | Partly confirmed: `contracts/identity/v1/external-interfaces.json` (lines ~319-342) has `sea_forge.action_grant` bound to `HorizonDelegationGrant.grant_ref`; `record-cases.json` has `HorizonDelegationGrant` fixtures |
| "At the desk an agent can publish a panel; the person can answer, pin, open and close it, cannot change one word" | Confirmed for answer, open, close (`human.panel.open/close`, `human.answer` in operations.yaml 515-534). Pin not verified |
| "#138 and #140 are closed" | Confirmed by main history (`8533b79`, `05cde36`, `ac8d001`) |
| Desk file view, file write, panel bound to file digest (increments 0-2) | Not implemented: no file, project or document operation in `operations.yaml`; no code path grep hits for desk-door or file grant |

### 11.3 Memory and other claims

- "uid=one actor" (MEMORY, 2026-10-21): contradicted by HORIZON-001 1.2.0 (2026-11-02), see 2.1.
- "Horizon projects a purposeful case into the current decision and its assessed choices" (`godspeed-growth/GLOSSARY-MAP.md:26`): consistent with `NavigationFrameV1` plus bound choices. Purposeful Case itself is not in this repo.

## 12. Open questions

1. What does `openCase` (`/desk/case`, `app.ts:3761`) write: a local Horizon record or a SEA-Forge case? Who calls `caseCommit` to create managed cases?
2. Does `src/ui/surface.ts` have live consumers, or is it legacy beside `surface2`?
3. Does `/m/api/command` reuse `deskDecideCore`?
4. Is there any runtime path for the `develop` responsibility or preregistered experiments?
5. Is the receipt relay (`feat/runtime-receipt-relay`) planned for main; is `scripts/install-sea-forge-gateway.sh` on main?
6. Owner confirmation: is the "uid=one actor" decision retired by spec 1.2.0?
7. Is a real-device passkey run recorded anywhere (`.agents/` evidence)? Not found in code.
8. Which `ui-model/views/*.yaml` map to shipped Desk views, and are any of them checked by a test (`test/desk-grammar-closed.test.ts`, `test/desk-parity.test.tsx`)?
9. The `backup/horizon-local-2026-12-06` branch contents (agent-skills docs) were not read.
