# Convergence baseline digest — existing GodSpeed convergence programme

Date: 2026-12-03. Read-only reconnaissance for the "artifact-native human–agent knowledge work" investigation. Purpose: fix the existing convergence programme (#135 tickets #136–#150; #108 CognitiveOS with its sub-tickets) as an architectural dependency, from documents and read-only git evidence only.

Citation shorthand (all paths absolute, line numbers from the files as read on 2026-12-03):

- `108.md` … `150.md` = `/tmp/egm-artifact-research/issues/<n>.md`
- `P19/*` = `/home/sprime01/projects/sea-rs/.agents/reports/2026-11-19-cognitiveos-convergence/*`
- `P122/*` = `/home/sprime01/projects/_wt/cog-os/sea-int/.agents/reports/2026-12-02-godspeed-environment-convergence/*` (exists only on the `sea-int` worktree of `sea-rs`, branch `integration/cognitiveos-108` at `9bce7acd`)
- `WP23` = `/home/sprime01/projects/_wt/cog-os/sea-int/.agents/reports/2026-11-26-cognitiveos-108-wp23/REPORT.md`
- `PDM/*` = `/home/sprime01/projects/_wt/cog-os/sea-int/.agents/reports/2026-11-20-godspeed-domain-modeling/*`
- `GROWTH` = `PDM/glossary-patches/godspeed-growth.patch`
- Commit evidence is tagged `repo@branch (commit)`.

Tags: [IN-DOC] a document states it; [CODE] confirmed on a branch/worktree by read-only git; [NO-EVIDENCE] planned but no commit or code found.

---

## 1. Canonical entity model and vocabulary

### 1.1 The seven converged operator nouns

`P122/design.md:89` freezes "seven operator-facing nouns … and retires `Workspace` as an overloaded term (renaming Horizon's `/workspace` route to `/desk`)". Identical table in `P122/concepts_brief.md:58-68`, `P122/elephant-proposal.md:26-36`, and `135.md:48` ("Standardize the seven domain nouns (`Cell`, `Environment`, `World`, `Project`, `Case` / `Managed Case` / `Case View` / `Local Change Case`, `Session`, `Assignment` distinguishing `Case Assignment` from `Case-Step Correlation` and `Expert Assignment`)").

- **Cell** — "Isolated host/trust boundary holding policy, `server.sock`, ledger, and local SQLite stores (`~/.local/share/godspeed/cells/<name>)`. | `sea-forge-server` + local store | Never shares secrets, `server.sock`, or authority tokens across Cells." (`P122/design.md:93`)
- **Environment** — "Client-side endpoint record pointing to a local or remote Cell (`~/.config/godspeed/environments.toml`). | Operator client config | Connection metadata and device credentials only; holds no Cell policy." (`P122/design.md:94`) `environments.toml` is "solely for local/remote Cell endpoint switching" (`135.md:48`) with "zero Cell policy" (`140.md:16`).
- **World** — "Pinned `.sea` semantic rulebook governing a Cell (`world:<name>@sha256:<64hex>`). | `DomainForge` + `sea-forge-server` | Referenced via `scope.world_ref`; replaces manifest-only `worldHash`." (`P122/design.md:95`; grammar also `P19/A-actual-state.md:104`, `P19/D-minimal-contracts.md:277`)
- **Project** — "Code repository or working directory attached to a Cell. | Filesystem + Cell registry | Replaces the 'directory' meaning of `Workspace`." (`P122/design.md:96`)
- **Case family** — `PDM/semantic-convergence-ledger.md:11` (N2): "Case denotes a unit of purposeful judgment, two local projections, or a governed persisted unit" → canonical names **Purposeful Case**, **Case View**, **Local Change Case**, **Managed Case**; "Separate specialization and projections from the general concept … Current code does not establish universal case ID equivalence." Concordance: "The purposeful case is the bounded unit of judgment. Horizon projects work and facts into a Case View. Workbench projects a local candidate workflow into a Local Change Case. SEA-Forge owns the persisted Managed Case and plan. Projection or specialization gives no cross-system ID equality." (`PDM/semantic-concordance.md:13`) Managed Case owner: "`Horizon` / `sea-forge-server`" (`P122/design.md:97`).
- **Session** — "Interactive conversation thread inside a Case/Project (`agent.coding` or `expert.converse`). | `Cognate` / `Workbench` | Carries optional `CaseContext` (`caseId`, `worldRef`)." (`P122/design.md:98`)
- **Assignment** — "Bounded Expert or Team execution unit (`assign:<caseId>:<stepId>`). | `Cognate Workbench` (`src/experts/`) | Only recursion identity (`rlm.invoke` / child delegation binds to Assignment)." (`P122/design.md:99`) Note: `assign:<caseId>:<stepId>` is Horizon's *correlation* id; see 1.2.

### 1.2 The three Assignment kinds (plus Task and Role Invocation)

`PDM/semantic-convergence-ledger.md:13` (A1): "Cognate wire `Assignment` implements SEA-Forge's case obligation. Horizon's `assign:<case>:<step>` is correlation only. Workbench `Assignment` is persistent Expert work." → "Unify Cognate/SEA-Forge as **Case Assignment**. Separate **Case-Step Correlation**, **Expert Assignment**, **Task**, and **Role Invocation**. Established domain names. … Preserve both IDs when explicitly linked."

Concordance, full boundary rule: "Case-Step Correlation, Case Assignment, Expert Assignment, Task, Role Invocation | Related, distinct | Horizon's two-part correlation names a case step. An issued Case Assignment specifies an attempt and can be bound explicitly to a run. Workbench's Expert Assignment assigns durable Expert work and can survive a failed run and retry. A Task owns separate acceptance. Gauntlet dispatches role invocations against its frozen reference. An Expert Assignment may serve a Task and reference an issued Case Assignment. Preserve both references." (`PDM/semantic-concordance.md:22`)

The 2026-11-19 design's naming fix: "Workbench's record stays `Assignment` (agent delegation); Cognate's is referred to as `CaseAssignment`; the link field on the Workbench Assignment is `caseAssignmentId`. No wire ids are made interchangeable." (`P19/B-gap-and-convergence-ledger.md:105-107`)

#108 preserves both: "I want evidence to preserve the Case-Step Correlation and both assignment references, so that I can trace a handoff without confusing a step, an attempt and the Expert's work." (`108.md:48`)

### 1.3 Actor and adjacent identity nouns

"Expert, Agent Procedure, Actor, Principal, Run | Related, distinct | The Expert persists between runs. The procedure is executed. The actor is attributed. The principal is bound to the authority boundary. The run has a lifecycle. Workbench's Expert-to-principal binding is explicit and its authority depends on admitted work." (`PDM/semantic-concordance.md:23`)

Distinct roles: "Team Lead, Gauntlet Orchestrator, Run Controller, Cognate runtime, Recursive Execution | Distinct roles, mechanisms and technique … None supplies wider authority merely by dispatching." (`PDM/semantic-concordance.md:24`; ledger A3 `PDM/semantic-convergence-ledger.md:15` proposes Team Lead / Gauntlet Orchestrator / Run Controller / Recursive Execution, retaining RLM "as the name of the recursive mechanism/profile where actually offered")

Child run vs provider child: "A runtime child run has its own observable lineage. Delegated Expert work has its own durable assignment. A provider-internal child may be opaque to the caller. Under PR #107's design the caller would own assignment, authority ceilings, reservation and acceptance, and observation of a provider claim would supply no pre-approval." (`PDM/semantic-concordance.md:25`)

Phone principals: "Restrict `device:<id>` (`remote_controller`) phone principals to `/desk` and block `P3` and `Operational Settlement` requests (`403`)." (`135.md:50`); "Agents execute under `wb-agent:<expertId>` or bounded `Assignment` principals, never inheriting human-only `P3` approval standing." (`P122/elephant-proposal.md:60`)

### 1.4 Artifact tiers (the real names)

The only tier vocabulary in the corpus is the CognitiveOS doctrine **Artifact ladder**, carried in the godspeed-growth glossary patch (source: `godspeed-growth` `new_world/glossary.md`, mapped as CognitiveOS context owner at `PDM/GLOSSARY-MAP.md:9`):

> "**Artifact ladder** | The four rungs of increasing representational consequence: **cognitive artifacts** (extend the observer — notes, sketches, captures), **information artifacts** (organized for communication or decision — reports, specs, cases), **operational artifacts** (intended to produce action — software, workflows, prompts, policies), and **intellectual assets** (artifacts whose repeated settlement demonstrates durable strategic advantage). Work climbs when settlement keeps paying; climbing on one success is imaginary capability." (`GROWTH:67`, restated at `GROWTH:200`)

Adjacent doctrine nouns in the same patch: **Representation** ("the notes, tokens, files, diagrams, and documents that can actually be held and manipulated", `GROWTH:63`), **Representational settlement** ("a representation is transformed, through role-shaped human-agent control loops, into an artifact that produces consequences, generates evidence, and becomes available for future cognition, operation, governance, or valuation", `GROWTH:64`), **Residue** ("the lesson, trace, template, or scar. Captured residue is the raw material of development", `GROWTH:70`), **Metabolization** ("In the runtime: the promotion of a capability after ≥3 usable settlements", `GROWTH:75`). [IN-DOC]

The ladder is doctrine vocabulary only: no ticket #136–#150, no #108 sub-item, and no code on any integration branch implements artifact tiers. [NO-EVIDENCE]

### 1.5 Settlement kinds

Ledger S1: "'Settled' covers Workbench candidate adoption, Expert and Task acceptance, Gauntlet controlled execution, SEA-Forge adjudication, Horizon engineering closure, and GodSpeed-Agent learning" → "Keep **Settlement** for theory. Separate **Candidate Promotion**, **Assignment Acceptance**, **Task Acceptance**, **Controlled Run Settlement**, **Operational Settlement**, **Requirement Closure**, and **Developmental Assessment**." (`PDM/semantic-convergence-ledger.md:17`)

Concordance: "Gauntlet judges a controlled run against its own frozen reference. SEA-Forge adjudicates a governed operation or declared work contract on the applicable path. A result from either can inform another context through a new evidentiary judgment." (`PDM/semantic-concordance.md:36`) And: "Run completion, Assignment Acceptance, Task Acceptance, Candidate Promotion, Settlement Evaluation, Developmental Assessment | Related, distinct | Produced work, adoption, kernel-local finding and developmental update have different subjects, criteria and standing. An assignment can be accepted without accepting the encompassing Task. A verified candidate can remain unpromoted." (`PDM/semantic-concordance.md:37`)

S2 adds SEA-Forge internals: "**Settlement Evaluation**, **Settlement Declaration**, **Settlement Receipt** (record of the ruling), and **Operational Settlement** (ruling)." (`PDM/semantic-convergence-ledger.md:18`)

Operator-facing distinction: "I want to distinguish Assignment Acceptance, local Candidate Promotion, a governed attempt and a SEA-Forge receipt, so that I can tell which decision was actually made." (`108.md:42`) Lifecycle state machine: "`LocallyAccepted` is terminal for a local case only and carries `receiptRef: null`; `SettledGoverned` carries SEA-Forge's receipt id and its own `final` flag." (`P19/C-target-architecture.md:152-153`)

ADR preservation: "`Operational Settlement` vs. `Controlled Run Settlement` vs. `Candidate Promotion`" distinctions preserved in cross-system prose via GLOSSARY-MAP / semantic-concordance / terminology.md (`135.md:80`).

---

## 2. Contracts relevant to artifacts

### 2.1 CaseContext fields

Cognate published type (source of truth): "`cognate/packages/runtime-api/src/types.ts:14-38`" carries `worldRef`, `semanticRef`, `caseId`, `planItemId`, `kind: "evaluated" | "exploratory"`, and an `episodeRef` rule ("the published type's own rule, `types.ts:28-30`": `caseContext.kind === "evaluated"` without `episodeRef` is refused) (`P19/B-gap-and-convergence-ledger.md:184-186`, `P19/D-minimal-contracts.md:182`).

`rlm.invoke`'s optional `caseContext` block "mirrors the published CaseContext exactly; no new field is added to it": `worldRef`, `semanticRef`, `caseId`, `planItemId`, `role?` ("optional: Workbench has no SOP roles"), `kind: "evaluated" | "exploratory"`, `episodeRef?`, `assignmentId?`, `expectationRefs?: readonly string[]` (`P19/D-minimal-contracts.md:87-93`). Important: "`worldCorroboration` is NOT part of CaseContext (a published type). It is recorded in the run's evidence as `worldCorroboration: "verified" | "asserted"` by the caller." (`P19/D-minimal-contracts.md:93-95`)

Horizon→Workbench forwarding (T6): "forward `caseContext` (`caseId`, `worldRef`, `episodeRef`), `assertedBy`, `worldCorroboration`, and `traceparent` alongside `Caller`" (`P122/design.md:157`; same fields `142.md:14`, `135.md:53`). `assertedBy` is "recorded verbatim and never used as a refusal; attribution still comes from the session actor" (`P19/B-gap-and-convergence-ledger.md:232-233`; landed as `cognate-workbench@ticket/122-gauntlet-escalate (cfea9d3)` "record assertedBy verbatim without refusing an empty claim" [CODE]).

Evaluated-handoff refusal: "Refuse evaluated handoff while this binding is unavailable or invalid, including a link that is stale at Run admission." (`108.md:67`)

### 2.2 World Reference (`scope.world_ref`)

Grammar: `world:<name>@sha256:<64hex>` (`P122/design.md:95`, `P19/A-actual-state.md:104`, `P19/D-minimal-contracts.md:277`). "DomainForge owns the World Reference. Keep it identical for the registered world across the joined operation. Local execution digests never supply CEP world identity." (`108.md:68`) Owner decision O4: "Local `worldHash` as CEP `world_ref` — **Never**; local cases are `scope:"local"` … the grammar makes it unrepresentable, not merely disallowed" (`P19/I-closure-register.md:108`). Local cases "keep `worldHash` and are marked `scope:"local"`; they must never be presented to SEA-Forge as CEP worlds" (`P19/B-gap-and-convergence-ledger.md:194-195`).

Vocabulary split: **World Reference** (DomainForge/CEP identity) vs **Closure Digest** (equivalence) vs **Horizon Closure Pin** (boot pin) — Horizon currently conflates field names: "Horizon main derives its `world_ref` from the closure digest, while its misleadingly named `cognate_world_ref` carries the loader's actual DomainForge reference." (`PDM/semantic-convergence-ledger.md:7`) Execution World / Execution Manifest / Execution State Digest / Candidate State are separate, and "No conversion from a digest to a World Reference follows." (`PDM/semantic-concordance.md:12`)

### 2.3 Trace correlation key `(trace_id, case_id, assignment_id, world_ref)`

"every dispatch to propagate `Actor`, `Case-Step Correlation`, `Case Assignment` / `Expert Assignment` lineage, `World Reference` (`scope.world_ref`), `assertedBy`, `worldCorroboration`, and W3C `traceparent`, so that downstream execution, SEA-Forge authority checks, and `sxr` observations correlate end-to-end under `(trace_id, case_id, assignment_id, world_ref)`" (`135.md:38`). Implementation targets: "sea-forge-server enables tracing span propagation and records (trace_id, case_id, assignment_id, world_ref) in authority and SFWP logs" and "sxr-core observation metadata accepts optional trace_id and assignment_id correlation fields without breaking hash-chain verification on historical records" (`142.md:15-16`). Mechanism: "removing `.with_current_span(false)` and `.with_span_list(false)`" from `sea-rs/crates/sea-forge-server/src/main.rs:29-37` (`P122/concepts_brief.md:52`, `P122/design.md:168`). Current state: "Zero End-to-End Trace Correlation Across Five Hops … `workshop.ts:174` sends no `traceparent`" (`P122/concepts_brief.md:117-119`).

### 2.4 Generated apps and the postMessage bridge (#146)

- Limits: "Generated bundles validate app descriptors within 5 MiB / 200-file caps and refuse unauthorized executable or oversized payloads." (`146.md:14`) These are the existing `bundleStore.ts` caps: "`bundleStore.ts:15-20` caps bundles at `5 MiB` / `200` files and `main` refuses executables (`execSpawn.ts` is unmerged on `feat/capability-runtime-t4a`)" (`P122/concepts_brief.md:124`); "`execSpawn` remains disabled for untrusted bundles" (`P122/design.md:284`).
- Descriptor kinds: "an `app` descriptor (`static-html`, `workflow`, `skill`)" (`135.md:55`); schema `kind: "static-html" | "workflow" | "skill"` (`P122/design.md:284`).
- Rendering: "`static-html` inside a null-origin `<iframe sandbox="allow-scripts">` with default CSP `connect-src 'none'` (requiring an explicit install-time manifest allowlist for network)" (`135.md:55`); "allow-scripts, no `allow-same-origin`" (`146.md:15`); apps "cannot read Horizon cookies or tokens" (`146.md:15`).
- Bridge: "a nonce-bound, schema-validated `postMessage` bridge for read-only snapshots and `Decide`-gated `proposeAction` requests" (`135.md:41`); "validates a per-mount nonce, frame source, and strict message schemas, delivering sanitized read-only snapshots and routing `proposeAction` payloads exclusively through Horizon's Decide/P2 approval UI" (`146.md:16`).
- Surfaces: opened "from Horizon `Explore`, `Today`, or `Work`" (`135.md:41`); registration via Workbench bundleStore/plugins, "expose registered apps to Horizon `Explore`/`Today`/`Work` over Connect RPC" (`P122/design.md:284`).
- Refusal semantics: oversized or executable bundles refused (`146.md:14`); network access only via "explicit install-time domain allowlist" (`146.md:15`); negative case: "Generated app attempting cookie/origin read or `server.sock` access is blocked; oversized bundle rejected." (`P122/concepts_brief.md:146`)
- Non-goal bound: "No per-app Bun web server / database runtime inside `bundleStore.ts` in the baseline (sandboxed static HTML/JS + workflows/skills only)" (`P122/concepts_brief.md:201`); "Defer per-app Bun servers/stores until out-of-process `sea-forge-workload-exec` containment is wired" (`P122/elephant-proposal.md:19`).

### 2.5 Connect RPC stream replay (#143)

"Add monotonic `sequenceCursor` and `requestId` idempotency envelopes to Connect RPC streams across protocol-connect-bun, Horizon, and Workbench, backed by bounded 24-hour/per-turn persistence in Workbench's SQLite store and an in-memory hot buffer so Tailscale DERP drops and brief restarts recover deterministically." (`143.md:10`) Fields: "Connect RPC stream envelopes and Horizon's Workshop adapter transmit and track monotonic sequenceCursor and requestId idempotency tokens"; "Workbench persists turn-event checkpoints and requestId outcomes in its SQLite store with bounded 24h / per-turn retention and serves live replays from an in-memory hot buffer" (`143.md:14-15`). Refusal/recovery semantics: "Simulated Tailscale DERP drops and brief Workbench daemon restarts resume cleanly from the last cursor or return an explicit terminal state without silent 15-second ambiguity timeouts" (`143.md:16`); the defect being replaced is "`workshop.ts:112` times out at `15_000 ms` with `maybe_done: true`" (`P122/concepts_brief.md:129`). `135.md:35` adds "transient network drops or brief Workbench restarts replay missed events or return explicit terminal status without silent timeouts". `traceparent` headers are also persisted with the envelopes (`135.md:52`).

### 2.6 SQLite cutover (#139)

"Switch Cognate Workbench's default local Cell durable storage from bundled pg0 PostgreSQL to SQLite (cognate-store-sqlite), retain `COGNATE_POSTGRES_URL` strictly as an opt-in backend, and emit a non-blocking startup notice with manual export guidance when legacy pg0 data is detected." (`139.md:10`) Acceptance: "Local Cell store resolution defaults to SQLite without launching pg0"; "Setting COGNATE_POSTGRES_URL preserves PostgreSQL store connectivity as an explicit opt-in backend"; "a clear, non-blocking notice pointing to COGNATE_POSTGRES_URL and a manual export option without stalling sub-60-second boot"; "SQLite store boot, authority grant persistence, and concurrent read/write tests pass" (`139.md:14-17`). Target code: `storeConfigFor` / `storeConfigForHome` default to `{ sqlite: { path: join(dataPath, "workbench.sqlite") } }`, bypass `pg0Launch.ts`, add `"sqlite"` to `storeKind` in `authorityGrants.ts` (`P122/design.md:156,272`). Open question OQ4: "whether existing developer `pg0` homes require an explicit one-time `pg0 -> sqlite` export command or start cleanly" (`P122/design.md:44`).

### 2.7 Decide / P2 / P3 authority levels

- Horizon operation manifest is closed: "closed `P0/P1/P2/P3/PX` operation manifest (`src/contracts/identity/manifest.ts`)" (`P122/recon-findings.md:14`); "Uncatalogued route fails closed as `PX`" (`P122/concepts_brief.md:143`).
- Phones: "approve `P2` `Decide` requests by completing a fresh per-action WebAuthn `UV=true` assertion bound to the action digest and context, while `P3` operations, `Operational Settlement`, and `/workbench` admin access remain strictly blocked (`403`)" (`135.md:33`; same `141.md:17`, bound "to the action digest and `CaseContext`" at `135.md:50`).
- Offline: "Caching or honoring offline `Case`/`World`/workspace/external `P2/P3` authority grants when `sea-forge-server` is unreachable" is out of scope (NG3, `135.md:70`); "When `server.sock` is unreachable, all Managed Case, World, workspace, and external P2/P3 writes fail closed with zero cached offline grants" (`147.md:17`); only "`P0` read-only inspection, local diagnosis/repair, and Safe Mode, or running a local single-writer `sea-forge-server` Cell" is allowed (`P122/elephant-proposal.md:20`).
- Rationale: "Zero offline-grant primitives exist in `sea-forge-server` or `sea-forge-authority`; `cep_authority.rs:95-102` and `authoritySelection.ts:68-69` explicitly re-verify policy and `.sea` digests on every call so stale grants are never honored." (`P122/concepts_brief.md:112`)
- `/workbench` remote access: "expose `/workbench` through an authenticated reverse proxy strictly for full `Operator` passkey sessions while Workbench itself binds only to `127.0.0.1`" (`135.md:34`).

### 2.8 RLM contracts and refusals (artifact-adjacent: recursion carries artifacts in/out)

Capabilities `rlm.providers`, `rlm.invoke`, `rlm.inspect`, `rlm.cancel` (`108.md:58`; full schemas `P19/D-minimal-contracts.md:25-122`). Key contract fields of `rlm.invoke`: `invocationId` (stable across retries), `providerId`, `parent {runId, assignmentId, attempt, depth, maxDepth, authorityTools}` (caller-attested lineage), `task {purpose, acceptance[], contextRefs[], contextDigest}`, `authority {tools, mode: "read-only" | "workspace-write"}`, `budget {currency: "time"|"attention"|"money"|"risk"|"recovery", limit, reservationRef?}` (`P19/D-minimal-contracts.md:70-86`). Rules: `parent.runId` must equal `ctx.runId`; "a numeric `limit` without `reservationRef` is refused"; authority tools must be a subset — "refused (`rlm-authority-exceeds-parent`), not silently narrowed"; "a retry is a **new** invocation … Reusing an `invocationId` returns the existing run and never starts a second one" (`P19/D-minimal-contracts.md:98-102,217-240`).

Refusal codes (complete set): `rlm-provider-unknown`, `rlm-provider-unavailable`, `rlm-posture-refused`, `rlm-authority-exceeds-parent`, `rlm-depth-exceeded`, `rlm-budget-unverifiable`, `rlm-containment-unavailable`, `rlm-port-unavailable`, `rlm-egress-uncontrolled`, `rlm-context-digest-mismatch`, `rlm-invocation-unknown`, `rlm-invocation-ambiguous`, `rlm-top-level-invocation` (`P19/D-minimal-contracts.md:256-272`). Terminal statuses: `completed | failed | timedOut | cancelled` never change; `unknown` is not terminal and opens the existing `run.invocation.ambiguous` / `ambiguous-invocation` continuation resolved by `run.invocation.reconcile` (`P19/D-minimal-contracts.md:232-236`).

Context integrity (artifact-relevant): "`contextDigest` is sha256 over the canonical *resolved* artifacts, not over their ids, and is re-computed at child start; a mismatch refuses." (`P19/D-minimal-contracts.md:253-254`; user story "resolved input and artifact content checked against the pinned context digest" `108.md:25`)

StdioSpawnPort (host-implemented): `spawn(spec {argv, cwd, env, restrictions {filesystem?, network? {outbound}, caps? {memoryBytes?, cpuSeconds?}, subprocess?}}, ctx {intentId, runId})`, `write`, `readLines`, `kill` (`P19/D-minimal-contracts.md:156-167`). Port-governance declaration: `portGovernance {world: "contained-streaming" | "local", reach {filesystem: "workspace-ro" | "workspace-rw" | "none", network: "none" | "proxied" | "host-mediated" | "open", process: "group-kill" | "uncontrolled", lifetime: "parent-death"}, evidence: "fs-diff" | "process-ledger" | "none", egress? {via: "unix-socket" | "loopback-proxy", destinations[]}}` (`P19/D-minimal-contracts.md:291-303`). Admission: "A run governed by SEA-Forge requires Route B with `network` ∈ {`proxied`, `host-mediated`} and `evidence !== "none"`" (`P19/D-minimal-contracts.md:330-332`).

`case.escalate` result contract: `gauntlet run --config <path> <intent>`; "Exit code is authoritative and binary: 0 only for `settled`, 1 otherwise, 2 for usage. The six terminal states are `settled | blocked | budget_exhausted | escalated | aborted | inconclusive`"; Workbench archives `stdoutRef`/`stderrRef` and sets `gauntletTerminal`; "Workbench never calls that outcome 'settled' in its own vocabulary" (`P19/D-minimal-contracts.md:195-203`).

### 2.9 Evidence / receipt contract (SEA-Forge side)

Evidence validation: "11 ordered fail-closed checks; 7 `CORROBORATED_FIELDS` must match RealityTrace's own record" (`P19/A-actual-state.md:108`); `CORROBORATED_FIELDS = ["evidence_id","evidence_type","question_ref","representation_ref","relevance","reliability","direction"]` (`P19/recon/seaforge-authority-settlement-and-realitytrace.md:197`). Settlement criteria are pinned at authorization: "`SettlementCriteria … is bound into the allow decision at decision time (`bind_criteria`)` so settlement can never be judged against criteria other than those in force when the decision was made" (`P19/recon/seaforge-authority-settlement-and-realitytrace.md:193`).

Receipt allowlist crossing the SEA boundary (owner-approved): "an explicitly allowlisted, non-sensitive representation containing operation and subject references, DomainForge World Reference, committed authority decision reference, SEA-Forge issuer, disposition (including rejection), finality, opaque receipt/ledger reference, and existing integrity or correlation references necessary for verification. Raw evidence, questions, prompts, credentials, sensitive payloads and complete packets must not cross that boundary." (`108.md:123`) "A representation derived outside SEA-Forge is labeled a verified projection, not a newly SEA-issued receipt. An opaque reference grants no access. A final receipt can be unsuccessful; a governed attempt without an authentic receipt remains an attempt through restart and replay." (`108.md:125`) Wire form: "a distinct fail-closed request verb routed to the existing settlement authority: an older server must reject the verb rather than return a full packet" (`108.md:130`); landed as the `receiptRelay` verb pending SDK bump (sea-rs@integration/cognitiveos-108 (6c6d13d1) "feat(cli): add receipt-relay subcommand for authenticated Linux receipt exchange"; sea-int `.agents/CURRENT_STATUS.yaml` tail: "3 SeaForgeAuthority ledgerEntry tests and boundary-sfwp receiptRelay verb await T1b SDK bump") [CODE]. Known hole found in test: "a caller with socket access but without the settlement-declaration grant could retrieve a prior final packet" (`108.md:132`). #108 joined proof still open: "Cross-repo #108 joined proof against live sea-forge-server + receipt-relay + sxr 0.5.0 + DomainForge 0.23.0 is next to finish T1a (#136)." (sea-int `.agents/CURRENT_STATUS.yaml` tail) [CODE]

---

## 3. Planned retirements, deletions and consolidations

| # | Target | Source (document line) | Integration-branch evidence |
|---|---|---|---|
| 1 | `gs-term` (browser PTY console) | `150.md:15`; `P122/elephant-proposal.md:12`; `P122/design.md:29` | [NO-EVIDENCE] — repo/dir untouched on branches; `gs-term` still listed live in `P122/recon-findings.md:22` |
| 2 | `sea-rs/workbench` legacy React admin UI | `150.md:15`; `135.md:43`; `P122/design.md:169` | [NO-EVIDENCE] — `/home/sprime01/projects/sea-rs/workbench` still exists on main (verified on disk 2026-12-03); ADR-004 supersession recorded only in `135.md:78` |
| 3 | `sea-rs/apps/godspeed-cognitive-ui` | `150.md:15`; `P122/design.md:169` | [NO-EVIDENCE] — still exists on main (verified on disk) |
| 4 | `sea-rs/apps/godspeed-casework-go` (keep `crates/sea-forge-case-runner`) | `150.md:15`; `135.md:43`; `P122/elephant-proposal.md:12` | [NO-EVIDENCE] — still exists on main (verified on disk); precondition: re-baseline `godspeed-readiness` `BM-RTO` (`150.md:14`, `P122/concepts_brief.md:128`), itself [NO-EVIDENCE] |
| 5 | `Horizon/src-tauri/` + `Horizon/scripts/build-sidecar.ts` | `150.md:15`; `P122/design.md:169,300`; `P122/elephant-proposal.md:68` | [NO-EVIDENCE] — `Horizon/src-tauri` still present (verified on disk) |
| 6 | `cognate-workbench/src-tauri/` | `150.md:15`; `P122/design.md:169,300` | [NO-EVIDENCE] — `cognate-workbench/src-tauri` still present (verified on disk) |
| 7 | Duplicate auth: `Horizon/src/remote/{webauthn,cbor,pairing}.ts`, `cognate-workbench/src/remote/{webauthn,cbor,pairing}.ts`, `cognate-workbench/src/auth/identity.ts` (`wbs1.`); Workbench `MobileRemote` pairing server | `135.md:49`; `141.md:14`; `P122/design.md:150,260`; `P122/elephant-proposal.md:66` | [NO-EVIDENCE] — no deletion commits on any branch |
| 8 | `seed:v1` permanent seed lock → per-id idempotent boot seeding + `experts.restore` | `P19/B-gap-and-convergence-ledger.md:267-269` (DELETE); `135.md:56`; `147.md:15` | [CODE] done on integration: `cognate-workbench@integration/cognitiveos-108 (ae43820)` "feat(experts): operator-only restore of built-in Experts and Team (#110)" (in `main..integration` log); `safeMode.ts` T4a also merged (`bbe6c73` "T4a presentation slots and safe mode") |
| 9 | Stale vendored tarballs (`.cognate/vendor/*.tgz`, `godspeed-identity-0.1.0.tgz`) | `137.md:15`; `P122/design.md:252` | Partially [CODE]: `cognate@integration/cognitiveos-108 (ae1883c1)` "un-privatize @godspeed/identity at 0.11.0"; Horizon alignment explicitly incomplete: `Horizon@integration/cognitiveos-108 (14be523)` "chore(checkpoint): preserve incomplete Cognate alignment" |
| 10 | Bundled `pg0` out of default boot | `139.md:14`; `P122/design.md:272` | [NO-EVIDENCE] |
| 11 | Horizon `/workspace` route → `/desk` (remove old route from census) | `140.md:14`; `135.md:29` | [NO-EVIDENCE] |
| 12 | Dual onboarding modals → one 3-step `/desk` wizard (≤5 decisions) | `148.md:14-15` | [NO-EVIDENCE] |
| 13 | Duplicate Prime TS protocol/driver extraction (`cognate-rlm-prime`) | `P19/B-gap-and-convergence-ledger.md:375` (B4) | Superseded by decision, not done: "The Cognate adapter speaks **ACP** instead of extracting Gauntlet's TypeScript host … Gauntlet's host stays unchanged" (`P19/I-closure-register.md:94-97`) [IN-DOC]; no `cognate-rlm-prime` package found [NO-EVIDENCE] |
| 14 | Ad-hoc stdio plumbing in `mcp/client.ts` | `P19/B-gap-and-convergence-ledger.md:375` | [NO-EVIDENCE] |
| 15 | Unused `cognate-profile-harness` dependency (if unimported) | `P19/B-gap-and-convergence-ledger.md:321` | [NO-EVIDENCE] |
| 16 | `pluginRegistry.ts` deletion | Changed to KEEP: "A live registry with a capability mounted on it is not legacy by self-description" (`P19/B-gap-and-convergence-ledger.md:307-313`) | Kept by design; #108 line 65 "Retain `pluginRegistry` and existing standalone suites" |
| 17 | ADR-004 and ADR-006 superseded by converged Horizon+Workbench architecture | `150.md:10,16`; `135.md:77-79` | [NO-EVIDENCE] |
| 18 | Consolidations (not deletions): Assignment naming (`caseAssignmentId`), one Cognate version line for both consumers, vocabulary | `P19/B-gap-and-convergence-ledger.md:105-110,373`; `P19/B-gap-and-convergence-ledger.md:298-305` | [CODE] vocabulary landed: `cognate@main (86fb45d1)`, `Horizon@main (cdf8066)`, `cognate-workbench@main (eab0dc2)`, `sxr@main (e314487)` all "docs(domain): consolidate approved GodSpeed vocabulary"; `cognate@integration/cognitiveos-108 (6c42025b)` same. Version consolidation (I0) partially landed: cwb integration pins 0.11.0 (`eec0f4a`); Horizon checkpoint incomplete (`14be523`) |
| 19 | Workbench safe-mode as outer boot shell + `godspeed doctor` (new CLI) | `147.md:10,14`; `P122/design.md:288` | Safe-mode T4a merged [CODE] (see row 8); outer boot shell independent of DurableStore/server.sock and `godspeed doctor` [NO-EVIDENCE] |

---

## 4. Status table — tickets #136–#150 and #108 sub-items

All #136–#150 are OPEN with 0 comments, created 2026-12-03T01:14–15Z (`136.md:2` … `150.md:2`). `Increment 0` gate is #136+#137 (`135.md:51`).

| Ticket | Subject | Status | Evidence |
|---|---|---|---|
| #136 T1a | Upstream gate closure (#127, Cognate PR #94, Workbench egress, #108 proof) | **In progress** | sea-rs@integration/cognitiveos-108 (034b0d55 "#127 committed records", 9247a85b #133 timestamps); cognate integration carries PR #94 delta-5 (`d498d4ee`) and terminal-recovery fixes; cwb integration carries egress (`72b3c79`, `9d6a706`) and required SEA/bwrap CI jobs (`d027502`, `d979c99`); joined proof still open (sea-int `.agents/CURRENT_STATUS.yaml`: "Cross-repo #108 joined proof … is next to finish T1a (#136)") [CODE] |
| #137 T1b | @godspeed/identity publication, 0.11.0 SDK alignment, exact version gate | **In progress** | cognate@integration/cognitiveos-108 (ae1883c1) un-privatized identity 0.11.0; cwb pinned 0.11.0 (eec0f4a); Horizon checkpoint incomplete (14be523 "preserve incomplete Cognate alignment"); sea-int status: "cwb-int still pins 0.11.0 until T1b (#137) bumps the Cognate SDK"; exact-version gate in `check-single-cognate.ts` [NO-EVIDENCE] |
| #138 T2 | Cell security profiles & hardened server.sock mediation | **Branch exists, no distinct commits** | `feat/t2-cell-security-profiles` (sea-rs) and `feat/t2-gateway-cell-profiles` (Horizon) both point at the integration checkpoint commits (9bce7acd / 14be523); no profile commits found |
| #139 T3 | SQLite cutover + legacy pg0 notice | **No evidence** | `cognate-store-sqlite` exists as a package (Horizon already uses it, `P122/concepts_brief.md:45`) but no Workbench cutover commit |
| #140 T4 | `/desk` rename, single default Cell, environments.toml | **No evidence** | No /desk commits found |
| #141 T5 | Single Horizon ingress, device:<id> P2 UV gate, headless bootstrap | **No evidence** | Predecessor fixes exist (`Horizon/src/remote/server.ts:37-64` device scoping is on main per `P122/concepts_brief.md:39`) but no T5 commits |
| #142 T6 | CaseContext handoff & trace correlation | **Partially landed** | `Horizon@integration/cognitiveos-108 (de33473)` "feat(workshop): forward a CEP caseContext with provenance on handoff"; `cognate-workbench@ticket/122-gauntlet-escalate (21bd760)` "carry an optional CEP caseContext through expert.converse"; sea-forge-server span propagation and sxr correlation fields [NO-EVIDENCE] |
| #143 T7 | SQLite-backed Connect replay & idempotency | **No evidence** | No sequenceCursor commits found |
| #144 T8 | Bounded rlm.* (#112) | **Mostly landed (upstream)** | `cognate@ticket/112-rlm-contract (63c3e1b4)` merged into cognate integration; `cognate-workbench@ticket/112-workbench-rlm (572d807)` merged (2776635 "Merge #112 and #114"); Workbench egress gating landed (`72b3c79`); #144's egress-enabled cloud providers depend on #136 completion |
| #145 T9 | case.escalate → gauntlet run with atomic BillingReservation escrow (#122) | **Contradicted on the integration branch** | `cognate-workbench@ticket/122-gauntlet-escalate (f26636d)` "add optional operator Gauntlet escalation capability (#122)" exists but is NOT merged; the integration branch instead carries the drop: `cognate-workbench@integration/cognitiveos-108 (52ee3fd)` "fix(workbench): drop unqualified Gauntlet escalation"; WP23 line 42: "Gauntlet #122 was closed as not planned under the agreed scope guard. The removal is on Workbench integration." Escrow ("escalation-gauntlet" BillingKind, `reserveEscalationCeiling`) [NO-EVIDENCE] |
| #146 T10 | Null-origin sandboxed generated apps & postMessage bridge | **No evidence** | Only substrate exists: `bundleStore.ts` caps on cwb main (`P122/concepts_brief.md:124`); no `app` descriptor or bridge commits |
| #147 T11 | Outer Safe Mode self-repair, experts.restore, godspeed doctor | **Partially landed** | `ae43820` (#110 experts.restore) and T4a safe mode (`bbe6c73`) merged into cwb integration; outer boot shell independent of DurableStore/server.sock and `godspeed doctor` [NO-EVIDENCE] |
| #148 T12 | Unified 3-step /desk onboarding wizard | **No evidence** | |
| #149 T13 | Prebuilt 7-binary installer | **No evidence** | sea-rs packaging exists (amd64/arm64 `.deb`/tar.gz per `P122/recon-findings.md:13`) but no mise unified installer commits |
| #150 T14 | BM-RTO re-baselining & retirements | **No evidence** | See section 3 rows 1–7, 17 |

**#108 sub-items** (numbering per WP23 lines 21-29 and 43; #108 parent spec at `108.md`):

| Sub-item | Subject (as evidenced) | Status | Evidence |
|---|---|---|---|
| #109 | Package alignment / 0.11.0 pin | Landed on integrations | cwb@integration (eec0f4a "pin @godspeedai/cognate-* to the published 0.11.0 (#109)", 4fdcc85 gate) [CODE] |
| #110 | Experts restore prerequisite | Landed on cwb integration | ae43820; 34faa32 "block default Team restore on archived required Experts" [CODE] |
| #111 | Bounded affordance field | Landed on cwb integration | 4fe806b "expose the bounded affordance field (#111)"; conservative projection checkpoint on `ticket/111-affordance-truthfulness (7f1a726)` unmerged [CODE] |
| #112 | Workbench rlm consumer | Landed | bec9fb5 "consume the Cognate rlm.* child-run contract"; merged 2776635 [CODE] |
| #113 | Cognate no-re-invoke after resume | Landed on cognate integration | 62a0f05c "record rlm dispatch intent and never re-invoke the provider on re-entry (#113)"; a61347a9/3f3344b9 invocation aggregate (#113) [CODE] |
| #114 | Contained StdioSpawnPort (bubblewrap) | Landed | bcef6b9 "host-owned contained StdioSpawnPort on bubblewrap"; d5efa6f launch plan digest; edb4f72 merge [CODE] |
| #115 | Metered egress (cumulative reservation at model egress) | Landed on cwb integration | 72b3c79 "meter contained model egress"; 7a45cf7 "enforce root assignment budget"; live distinct-UID proof still open (WP23:60,69) [CODE] |
| #116 | SEA allow bound to execution-profile digest | Landed on sea-rs integration | 0f3d16f5 "bind a cognate_capability allow to one execution profile"; 1844c356 "bind the stable execution_profile_digest claim"; ADR-016/017 (124a9537, c85d8bf5); merged 469366ab [CODE] |
| #117 | Receipt replay/ownership + provenance | Landed on sea-rs + cwb integrations | sea-rs: d244b6ca, b1e90a9c, merged 3ccf5a9a; cwb: d661019 "tag local vs governed settlement and observe receipts (#117)", 8a18064; distinct-UID live proof and dedicated service identity still open (`108.md:132`, WP23:18,54) [CODE] |
| #118–#121 | (not itemized in WP23) | **No evidence** in the input corpus | WP23:21,31 "Not started: … #118–#121" |
| #122 | Gauntlet escalation | **Closed as not planned; removal on integration; reopened by #135/#145** | WP23:42; cwb integration 52ee3fd; branch `ticket/122-gauntlet-escalate` retains the capability [CODE] |
| #108 joined proof | DomainForge → Horizon → Workbench → SEA-Forge → sxr | **Not yet demonstrated** | WP23:36,43,69; sea-int CURRENT_STATUS limits [CODE] |

WP23 interim state (2026-11-26, updated through 2026-12-02): "Workbench main is red. The WP-23 browser journey fails at random, 2 of 5 hosted runs." (WP23:16); "Cognate PR #93 … is not merged" at that time, later landed as `d498d4ee` on integration [CODE]; Cognate release blocked pending "one committed owner for those decisions" (WP23:67); DomainForge 0.23.0 published on crates.io/GitHub, npm pending org-scope identity (WP23:51,59).

---

## 5. Artifact / panel / surface / generated-app / file / document / knowledge / memory / provenance / evidence statements (exhaustive ledger feed)

### 5.1 Issues

- `108.md:25` — "I want resolved input and artifact content checked against the pinned context digest, so that the provider investigates the intended material."
- `108.md:37` — "As a Reviewer, I want access to the returned work, artifacts and evidence with independent observable checks, so that I can make an acceptance judgment without the Builder's private context."
- `108.md:39` — "I want evidence tied to the exact operation, decision, trace and World Reference, so that another operation's evidence cannot settle this one."
- `108.md:40` — "I want inadequate or contradictory evidence to prevent successful Operational Settlement, so that a completed execution cannot pass on its own."
- `108.md:42` — "distinguish Assignment Acceptance, local Candidate Promotion, a governed attempt and a SEA-Forge receipt."
- `108.md:43` — "I want observation replay to preserve producer, operation, issuer and finality, so that historical records retain the standing their source supports."
- `108.md:58` — "Expose provider facts and actual isolation, result and evidence references, and payment basis."
- `108.md:63` — "record destination, byte size and body digest without retaining secret-bearing payloads"; "Workspace content can reach the approved model destination. The proof covers control and accounting of that channel."
- `108.md:64` — "Carry the same operation, committed decision reference and DomainForge World Reference through execution trace, admitted evidence and the final SEA-Forge receipt. Pin settlement criteria at authorization. Reuse execution manifests, before/after comparison and applicable repository status as host observations. Use independent verification and RealityTrace corroboration … Provider messages and ACP events are attributable claims. A material evidence discrepancy blocks successful settlement. Preserve the committed settlement packet and ledger reference as the Settlement Receipt, with subject, issuer, disposition and finality."
- `108.md:65` — "Keep Candidate Promotion operator-controlled with verified evidence for the current parent. Use the observation outbox for local promotion, governed attempts and actual receipts. Preserve the original producer and subject, and carry issuer and finality from the receipt when available. Keep event identifiers stable and use provenance to interpret records, including legacy `world.settled` and `workbench.settlement.recorded` events. A governed attempt without a receipt remains an attempt. Missing fields alone do not reclassify historic events."
- `108.md:66` — "the current affordance field and its bounded operation catalogue to expose eligible and blocked moves" (story 30, `108.md:45`); `experts.restore` verbatim restore.
- `108.md:67` — Horizon handoff: "exploratory handoff to carry the DomainForge World Reference and explicit provenance through the existing Workbench call … Asserted context stays asserted. A verified status requires corroboration against the registered world … Keep the Horizon Closure Pin, frozen fields and boot pins in their existing roles. A Workbench Execution State Digest identifies its Execution Manifest."
- `108.md:68` — CEP: "Keep retrieval completeness, citations and omissions explicit. Refuse unsupported profiles, invalid provenance or mismatched world scope. If a required datum has no profile field, refuse and raise the exact gap through the CEP owner."
- `108.md:123` — receipt allowlist (quoted in §2.9).
- `108.md:125` — "verified projection, not a newly SEA-issued receipt"; "A final receipt can be unsuccessful; a governed attempt without an authentic receipt remains an attempt through restart and replay."
- `108.md:96-98` — baseline facts: "DomainForge emits a `semantic_snapshot`. The Cognate/Workbench runtime evidence producer builds the `evidence_packet` accepted by SEA-Forge … Workbench already records coding-run settlement attempts and successful responses, and the current observation outbox includes `world.settled` while omitting the governed settlement family. The existing reconciliation capability can synthesize a generic success marker."

### 5.2 2026-11-19 design package

- `P19/README.md:52-57` — revision-5 closure: port-governance mechanisms (grant→fs mode, proxied egress with credential substitution, systemd pid/memory ceilings, manifest-diff evidence), ACP adapter.
- `P19/A-actual-state.md:72-73` — "Local vs external settlement labels | Two event families with different producers … Both feed the same SXR observation stream … with no local/global tag" (later corrected, see contradictions §8).
- `P19/A-actual-state.md:87-89` — "CEP identity in Workbench. No `world_ref`, no profile, no semantic snapshot anywhere in Workbench `src/` … Workbench's `worldHash` is a hash of its own manifest (`src/capabilities/cognitive.ts:161-164`)."
- `P19/A-actual-state.md:104-116` — the eight CEP schema files (7 profiles + `world-transition.v1`), world pinned by `scope.world_ref`; "No verified producer/consumer pair exists for a CEP envelope crossing into Workbench, Gauntlet or Horizon's handoff item. That is the single largest semantic gap in the ecosystem, larger than the missing RLM." (`:114-116`)
- `P19/A-actual-state.md:120` — "Durable pre-dispatch billing; unknown price never zero; ceiling fails closed | `src/experts/billing.ts:1-9`, `:149-164`"
- `P19/A-actual-state.md:122-123` — "Local case lifecycle + human-only `world.settle`"; "Affordance resolution (`possibility != affordance`, blockers, successor)".
- `P19/B-gap-and-convergence-ledger.md:181-196` (G9) — extend `expert.converse` with `caseContext`; "record the mapping `localWorldHash ↔ worldRef` in the Assignment's evidence"; `worldCorroboration: "verified" | "asserted"`; "a registry check is performed only when DomainForge/SEA-Forge is configured, and its absence is recorded rather than implied."
- `P19/B-gap-and-convergence-ledger.md:198-214` (G10) — Horizon handoff item gains "`world_ref`, `semantic_refs[]`, `acceptance[]`, `uncertainties[]`, and `cep: {profile, version}`"; today "`handoffItem` carries five keys; `settlement_criteria` is always empty; no expectation, uncertainty or citation travels".
- `P19/B-gap-and-convergence-ledger.md:237-256` (G12) — payloads gain "`settlementScope: "local" | "governed"` and `receiptRef: null` for local"; "readers treat absence as `local` (conservative)"; "a governed settlement always has a non-null `receiptRef`."
- `P19/B-gap-and-convergence-ledger.md:273-291` (G14) — "a data-defined `OPERATIONS` catalogue … plus one read capability `affordance.field`"; move kinds "clarify, investigate, model, prototype, specify, implement, verify, settle, escalate"; "no learned score".
- `P19/B-gap-and-convergence-ledger.md:346-363` (G18) — lost transport yields `unknown`, "never `failed`".
- `P19/C-target-architecture.md:75` — "`world.settle` (human only) => settlementScope 'local'".
- `P19/C-target-architecture.md:99` — "escalation never writes world.settled and never a receipt".
- `P19/C-target-architecture.md:118` — handoff item "(world_ref, semantic_refs, acceptance, uncertainties)".
- `P19/C-target-architecture.md:135-153` — CEP lifecycle: Represented → Authorized → Attempted → Observed → Evidenced → SettledGoverned / LocallyAccepted; Unknown loop; "`represented ≠ authorized ≠ attempted ≠ observed ≠ evidenced ≠ settled`".
- `P19/C-target-architecture.md:207-209` — "an RLM child is a *run of the same Assignment*, so the lineage is `Assignment → run → provider invocation`; the provider cannot mint identities."
- `P19/D-minimal-contracts.md:93-95` — `worldCorroboration` recorded in run evidence (quoted §2.1).
- `P19/D-minimal-contracts.md:230-231` — evidence rule 6: "Every terminal outcome records: run id, provider id and executable digest, context digest, result ref, isolation actually used, and payment basis."
- `P19/D-minimal-contracts.md:336-366` — port governance limits: no per-tool policy for opaque binaries; exfiltration via model channel named and recorded, `network:"open"` refused under governance; "Subprocess counting … `subprocess: "not-enforced"` for every world kind"; "Approval inside the child … Impossible by construction. Any operation needing advance approval becomes a `case.escalate`".
- `P19/I-closure-register.md:36-44` — proxied egress: host proxy "forwards only there, injects the real credential (sandbox holds a dummy), records destination + byte size + body digest per request, and caps body size."
- `P19/I-closure-register.md:64-72` (G-I6) — evidence of what the child did: "Reuse `worldManifest`/`worldHash` … for before/after digests, plus `git status --porcelain` … plus ACP `tool_call` records … Store the manifest diff as evidence"; "If the diff cannot be computed, the run records `evidence:"none"` and cannot be accepted as verified."
- `P19/I-closure-register.md:106-110` — O6: "Treat ACP events as **claims**, corroborated by the fs diff; a mismatch records `evidence-discrepancy` and blocks acceptance"; O4 (line 108) local worldHash never a `world_ref`.
- `P19/DECISION-LOG.md:154-165` (decision 11) — "keep both machines, add `settlementScope`/`receiptRef`"; "Absence of the field reads as `local`"; falsifier: "if a third settlement authority appears, the field becomes a three-value enum and each value must name its receipt issuer."
- `P19/DECISION-LOG.md:180-195` (decision 13) — the seven CEP profiles mapping: "`semantic_snapshot` for representation, `authority_request/decision` for authorization, `execution_trace`/`evidence_packet` for observed evidence, `settlement_packet` for settlement, `context_bundle` for the Horizon handoff"; "if a required field has no home in any profile, document the gap and raise a CEP change proposal — do not smuggle it into a free-form extension."

### 5.3 2026-12-02 environment convergence package

- `P122/recon-findings.md:14` — Horizon desk views "`Today`, `Conversation`, `Explore`, `Decide`, `Work`", closed `P0/P1/P2/P3/PX` manifest, `delegatingAuthority` (`on_behalf_of`); "`expert.converse` still lacks merged case context on `main`."
- `P122/recon-findings.md:16` — Workbench owns "capability bundles (`bundleStore.ts` hash-addressed `<store>/<id>/<hash>/`), `pluginInstall`, `mcpManage`, `skillOs`, `authoritySelection`, `executionPosture`"; "`seedExperts` permanently skips once `receipts["seed:v1"]` exists."
- `P122/recon-findings.md:19` — RealityTrace "Rust hash-chained ledger … corroborated by SEA-Forge (`CORROBORATED_FIELDS`)"; "Live joined proof … still open."
- `P122/recon-findings.md:21` — Context Kernel "(Rust retrieval + `context_bundle`)"; godspeed_agent "Python developmental memory/capability loop, E1/E8"; "Connected in `sea-rs/scripts/e2e-world-loop.sh` … not unified into the Horizon/Workbench daily operator path."
- `P122/recon-findings.md:30` — the five overlapping surfaces "all run separate servers/builds and overlap on terminal, case inspection, approvals, and agent steering."
- `P122/elephant-proposal.md:13` — surfaces must stay "reachable over **Connect RPC** + **Tailscale** so desktop wrappers are never runtime or authority dependencies."
- `P122/elephant-proposal.md:19` — generated apps restricted to "sandboxed null-origin static HTML/JS (`<=5 MiB` / `<=200` files …) or declarative workflows/skills … surfaced in Horizon's `Explore`/`Today`/`Work` without exposing Horizon origin cookies/tokens."
- `P122/elephant-proposal.md:35` — Case: "Primary human work objective, decisions, plan items, and settlement lineage."
- `P122/elephant-proposal.md:41` — sea-forge-server: "Headless case/plan/world registry, CEP `authority_request`/`settlement` … corroborated against `sxr` ledger. (Optional only in explicitly un-governed standalone developer Workbench mode, never silently bypassed when configured.)"
- `P122/elephant-proposal.md:44` — standardize `Horizon/src/adapters/workshop.ts` (`expert.converse`) "to propagate authenticated `Caller`, `CaseContext` (`caseId`, `worldRef`), and `assertedBy`."
- `P122/elephant-proposal.md:49` — "Propagate one `(trace_id, case_id, assignment_id, world_ref)` tuple across Connect RPC (`workshop.ts`), SFWP/`sea-forge-server` … and `sxr` observation metadata, and expose one unified `godspeed doctor` diagnostic command."
- `P122/elephant-proposal.md:52-55` — Context Kernel "already wired via `Horizon/src/adapters/context-kernel.ts`"; SWE_SEED via "`COGNATE_PROOF_SOURCE=swe_seed`"; Gauntlet "treat `gauntlet run` as an operator CLI with frozen references (no second settlement)"; DomainForge/RealityTrace/CEP on demand.
- `P122/elephant-proposal.md:60` — phone principal fix and agent principals (quoted §1.3).
- `P122/elephant-proposal.md:65-70` — deletions and consolidation list (see §3).
- `P122/concepts_brief.md:66` — Case noun: "Horizon `/workspace` route is renamed to `/desk` so 'Workspace' has one or zero meanings."
- `P122/concepts_brief.md:64` — World: "replaces Workbench manifest-only `worldHash`".
- `P122/concepts_brief.md:124` — generated apps risk (quoted §2.4).
- `P122/concepts_brief.md:143-146` — journeys B and E negative cases: "Uncatalogued route fails closed as `PX`; missing `server.sock` blocks `P2/P3`"; "Generated app attempting cookie/origin read or `server.sock` access is blocked; oversized bundle rejected."
- `P122/concepts_brief.md:145` — journey C negative: "Gauntlet cannot mark a case settled."
- `P122/concepts_brief.md:166-168` — reviewer pushback on generated-app scope: "restricting baseline generated apps to sandboxed null-origin static HTML/JS or workflows/skills."
- `P122/design.md:24` — G1: desk surfaces + "prebuilt on-demand Rust CLIs (`DomainForge`, `sxr`, `SWE_SEED`, `Context_Kernel`, and `Gauntlet`) using only **Rust binaries + Bun** in the core default install."
- `P122/design.md:56` — CUJ2: "`Caller`, `CaseContext` (`caseId`, `worldRef`), `assertedBy`, and `trace_id` propagate across every hop … uncatalogued operations (`PX`) or exhausted budgets fail closed without altering `Case` settlement."
- `P122/design.md:61` — CUJ3: "records `(trace_id, case_id, assignment_id, world_ref)`, and rejects any forged agent `on_behalf_of`, tampered `.sea` file, or uncorroborated settlement."
- `P122/design.md:71` — CUJ5: "Static HTML/JS executes inside a null-origin sandboxed frame isolated from Horizon WebAuthn/Connect tokens, declarative workflows route through `Work`/`Decide`."
- `P122/design.md:97` — Case: "Primary human work objective, decisions, plan items, and settlement lineage."
- `P122/design.md:150` — identity core: `@godspeed/identity` "already exports `cbor.ts`, `challenges.ts`, `pairing.ts`, `posture.ts`, `service.ts`, and `webauthn.ts`, backed by each service's `DurableStore` so pairing registrations survive restarts."
- `P122/design.md:157` — Context forwarding (quoted §2.1).
- `P122/design.md:162` — escalation: `BillingKind` + `"escalation-gauntlet"`, `reserveEscalationCeiling(assignmentId, sessionId, ceilings)`; "Gauntlet remains prohibited from emitting `world.settled` or SEA-Forge settlement receipts."
- `P122/design.md:166` — generated apps (quoted §2.4).
- `P122/design.md:168` — trace correlation (quoted §2.3).
- `P122/design.md:221-223` — NFRs: phone controllers "solely under `device:<id>` … never root `operatorIdentityId`"; "Generated static HTML/JS apps run inside null-origin sandboxed frames with strict CSP (`no-same-origin`)"; "`case.escalate` and `rlm.invoke` fail closed when `SpendingCeilings` or pricing metadata is missing."

### 5.4 #135 and ticket files

- `135.md:15` — two surfaces + SEA-Forge + "seven prebuilt `x86_64`/`aarch64` Rust CLIs using only **Rust binaries and Bun** in default Cell installs".
- `135.md:20` — "null-origin sandboxed generated apps with `connect-src 'none'` and a nonce-bound `postMessage` bridge, outer Safe Mode self-repair, end-to-end trace correlation, a unified 3-step onboarding flow, and clean surface retirements."
- `135.md:35` — replay user story (quoted §2.5).
- `135.md:38` — trace tuple user story (quoted §2.3).
- `135.md:41` — generated apps user story (quoted §2.4).
- `135.md:42` — Safe Mode boot shell story: "launch independently of `DurableStore`, `server.sock`, and provider keys, allowing `experts.restore`, plugin quarantine, provider key updates, and local Cell config repair (audited locally for reconnect) while strictly failing closed on all `Case`/`World`/workspace/external `P2/P3` writes."
- `135.md:43` — retirements list (quoted §3 row set).
- `135.md:47` — "Keep Horizon and Workbench as two separate OS processes in this phase rather than collapsing them."
- `135.md:53` — handoff fields (quoted §2.1).
- `135.md:54` — Gauntlet invariant: "Gauntlet never emits `Operational Settlement` or `Settlement Receipt`s (`Controlled Run Settlement` only)."
- `135.md:80` — ADR-0001/013/014 preserved: "`Managed Case` / `Case View` / `Local Change Case`, `Case Assignment` vs. `Case-Step Correlation` vs. `Expert Assignment`, `Operational Settlement` vs. `Controlled Run Settlement` vs. `Candidate Promotion`."
- `146.md:10,14-16`; `143.md:10,14-16`; `139.md:10,14-17`; `141.md:10,14-18`; `142.md:10,14-17`; `145.md:10,14-17`; `147.md:10,14-17`; `150.md:10,14-17` — quoted in §§2.4–2.7 and §3.

### 5.5 WP23 report and domain-modeling package

- WP23:8 — "Integration lane status revision 383 records the hosted results for both lanes and the honest limit: the joined journey proves admission only."
- WP23:12 — "#117 replay and receipt hardening … It is not pushed yet" (subsequently landed; see §4).
- WP23:36 — "These runs cover the named suites. The full #108 investigation still needs its end-to-end proof."
- WP23:43 — "The remaining #108 proof must observe the same committed allow, enforced Linux profile, metered traffic, independent corroboration and authentic receipt across the integrated repositories."
- WP23:54 — "Workbench proved one cumulative budget across two real Linux child processes through the normal server entry point with a fake model endpoint. The standalone SEA receipt relay passed both UID rejection controls. A real dedicated-UID success, joined RealityTrace corroboration and the final receipt in the outbox remain open."
- `PDM/GLOSSARY-MAP.md:26-31` — relationships: "Horizon projects a purposeful case into the current decision and its assessed choices"; "CEP carries DomainForge semantic identity and profile-specific meaning across product boundaries"; "Handoffs can carry a case reference and, when bound by the case authority, a Case Assignment"; "Execution can yield observations and evidence. Acceptance or settlement is scoped to the criteria and authority that issued it"; "Citations supply context to a decision or run. Retrieval access and authority to act have separate owners"; "Proof qualification can support an operational ruling."
- `PDM/semantic-concordance.md:9` — "A projection exposes selected distinctions in a consumer's form and preserves provenance."
- `PDM/semantic-concordance.md:11` — "A syntactically valid reference remains an assertion until its required binding is verified."
- `PDM/semantic-concordance.md:34` — "An observation records what was seen. Evidence binds relevant observations to a question or criterion. Corroboration checks claims against their sources. A verification result reports the check against declared criteria. Each can be incomplete or disputed."
- `PDM/semantic-concordance.md:35` — "SEA-Forge's operation-level committed packet can serve as a Settlement Receipt. Ingest and display preserve issuer and finality."
- `PDM/semantic-concordance.md:38` — context chain: "Context Need → Context Packet → Context Bundle → working context … The contracts give no equivalence between those outputs. Expert Memory is retained across work, and Developmental Memory requires a consequence-bearing effect on later navigation."
- `PDM/semantic-concordance.md:39` — "Context Access, Proof Qualification, Operational Settlement | Distinct scoped judgments | Retrieval access concerns information disclosure. SWE_SEED's proof and layer gates concern a work or assembly contract. SEA-Forge's authority and operation-level settlement concern consequential work and its outcome."
- `PDM/semantic-convergence-ledger.md:19` (E1) — "Extend the projection only after source and receipt binding are defined. Treat original 'both' as contradicted." (see §8)
- `PDM/semantic-convergence-ledger.md:20` (E2) — "'Evidence' names raw observations, sourced claims, comparison findings, and receipts. Command success and proof qualification can be reported as settlement." → "**Observation**, **Evidence**, **Verification Result**, **Proof Qualification**, **Settlement Receipt**."
- `PDM/semantic-convergence-ledger.md:21` (X1) — "**Working Context**, **Expert Memory**, **Reference Citation**, **Context Packet**, **Context Bundle**, **Context Access**, **Harness**, and **External Harness Session** … Keep **Developmental Memory** for consequence that informs subsequent navigation."
- `PDM/semantic-convergence-ledger.md:22` (L1) — capability/promotion: "**Capability** names the theory's disposition. **Capability Promotion** records what the current authority actually assessed. Reserve **Metabolization** for retained consequence at reduced burden." "Owner decides which theory requirements must gate the next deployment tier."
- `GROWTH:67,200` — artifact ladder (quoted §1.4). `GROWTH:63-64` — Representation / Representational settlement. `GROWTH:70` — Residue. `GROWTH:75` — Metabolization "≥3 usable settlements". `GROWTH:143` — Sentry: "A declared criterion guarding entry to or exit from work … Entry sentries are the affordance test plus authority-precedes-autonomy installed as a gate; exit sentries are settlement criteria declared before work starts. A sentry that never reads the case file is governance theater in miniature."

---

## 6. Constraints and non-goals bounding artifact design

- **NG1**: "Building a unified Tauri 2 desktop shell or shipping `unkernel.wasm` inside desktop installers or core Linux packages (`NG1`)." (`135.md:69`; `P122/design.md:33`)
- **NG2**: "Collapsing Horizon and Cognate Workbench into a single OS process/UID or migrating Workbench tool spawning onto `sea-forge-workload-exec` in this phase (`NG2`)." (`135.md:70`; "Do not merge Horizon and Workbench into one OS process/UID or rewrite Workbench spawning into `sea-forge-workload-exec` as part of this design" `P122/design.md:34`) Security reason: "Merging both into one process/UID lets any agent-triggered execution inside Workbench forge `on_behalf_of` approvals unless all Workbench tool spawning is moved out-of-process to `sea-forge-workload-exec`." (`P122/concepts_brief.md:36`)
- **NG3**: "Caching or honoring offline `Case`/`World`/workspace/external `P2/P3` authority grants when `sea-forge-server` is unreachable (`NG3`)." (`135.md:71`; `P122/design.md:35`) Alternatives E rejection: "cached grants bypass revocation and `.sea` digest checks" (`P122/design.md:198`).
- **NG4**: "Including Python ML/NATS (`godspeed_agent`), Python `scipy` calibration, Python `baml-py`, `uv`, or Node `>=22` BBS+ attestation in default Cell installs or runtime (`NG4`)." (`135.md:72`; `P122/design.md:36`)
- **NG5**: "Running per-app Bun web servers/databases for generated apps, hosting multiple concurrent local Cells on one workstation, or adding distributed CRDT state replication across Cells (`NG5`)." (`135.md:73`; baseline generated apps "are null-origin sandboxed static HTML/JS `<=5 MiB` or declarative workflows/skills" `P122/design.md:37`)
- **Two Cell security profiles**: "Hardened Gateway Cell (separate gateway/SEA-Forge UID `#118` and Horizon runtime UID sharing `0o660` socket group `godspeed-sock`, with Workbench's user UID excluded so Horizon mediates all `server.sock` traffic) and `Rootless Single-User Dev Cell` (same user UID, receipts tagged `authority_profile: rootless_dev`, `sea-forge-sandbox` child containment, and remote Tailscale blocked unless upgraded or `--allow-rootless-remote`)." (`135.md:47`; acceptance criteria `138.md:14-17`, incl. "`rootless_dev` … ineligible for Hardened/Team settlement")
- **Phone principal limits**: quoted in §2.7 — `/desk`-only, `P2` requires fresh per-action `UV=true` bound to action digest + `CaseContext`, `P3`/Operational Settlement/`/workbench` = 403 (`135.md:33,50`; `141.md:17`); "my phone … never receives root `Operator` standing" (`135.md:32`).
- **Linux-only governed provider route (O7)**: "Linux only for Route B; macOS/Windows run the ordinary loop and refuse providers under governance." (`P19/I-closure-register.md:111`) "Unsupported platforms retain ordinary Workbench use and refuse governed external providers." (`108.md:62`)
- **Gauntlet settlement ceiling**: "Gauntlet never emits `Operational Settlement` or `Settlement Receipt`s (`Controlled Run Settlement` only)" (`135.md:54`; `145.md:17`; `P122/design.md:162`; `P19/C-target-architecture.md:99`).
- **Local worldHash never a world_ref (O4)** and **local scope** rule (`P19/I-closure-register.md:108`; `P19/B-gap-and-convergence-ledger.md:194-195`).
- **No silent fallback**: "missing `server.yaml` in governed mode refuses silent fallback" (`P122/design.md:51`); project AGENTS.md parallel: never "silently fall back when policy/jail infrastructure is unavailable" (root AGENTS.md §4).
- **Receipt boundary**: raw evidence/questions/prompts/credentials/complete packets must not cross the SEA boundary (`108.md:123`).
- **Per-effect mediation out of scope**: "Per-effect authorization inside opaque providers, non-Linux governed port parity, mandatory Prime or Gauntlet, and redesign of Gauntlet's Prime host" are out of scope (`108.md:87`).
- **Unkernel exclusions** (if ever evaluated): "Keep `unkernel` strictly as an optional external Node/Bun-hosted sandbox spike … with `9p` excluded from settlement and evidence paths." (`P122/elephant-proposal.md:17`; "`unkernel` `9p` mount disallowed on settlement/evidence paths" `P122/concepts_brief.md:149`); rejected for "GPL-2.0-only vs sea-rs LICENSE friction, emulated aarch64 CPU speed (~250–300 MIPS), fixed 1000ms 9p metadata cache, missing UDP/TCP half-close in wispBackend, and WebKitGTK JSPI/COOP-COEP risk" (`P122/elephant-proposal.md:17`).
- **Bundle limits**: `<=5 MiB` / `<=200` files, executables disabled (`146.md:14`; `P122/design.md:284`).
- **Install/onboarding budgets**: `<=10 min` cold install, `<=3 min` active setup, `<=5` decisions, `<=60 s` returning launch; `BM-RTO` `<=20,000 ms` (`135.md:24,29`; `149.md:16`; `150.md:14`).

---

## 7. Open questions, residual uncertainties and owner decisions

From the 2026-12-02 design (`P122/design.md:41-44`), OQ1 and OQ3 are retained by `135.md:81`:
- **OQ1** — "`tailscale serve` MagicDNS WebAuthn `rpId` Behavior: Verify cross-OS WebAuthn `rpId` and `__Host-` cookie behavior under `tailscale serve` TLS across native Linux, WSL2, Jetson ARM64, and mobile Safari/Chrome".
- **OQ2** — "External Dependents on Retired Surfaces: Confirm via repository/org search whether any script outside `sea-rs` and `godspeed-readiness` invokes `apps/godspeed-casework-go` or `gs-term` before deleting".
- **OQ3** — "`0.8.0 -> 0.11.0` Upgrade Surface in `Horizon` and `cognate-workbench`".
- **OQ4** — "Legacy `pg0` Local Data Continuity: … explicit one-time `pg0 -> sqlite` export command or start cleanly".

From the 2026-12-02 concepts brief, six owner decisions "Required from User in Step 3 Refinement" (`P122/concepts_brief.md:222-228`): desktop wrapper (drop Tauri), Unkernel scope, process/store boundary (Phase-2 collapse question), Gauntlet & `rlm.*` disposition, offline authority & generated apps scope, runtime deletions. The #135 spec (created 2026-12-03) effectively answers several of these (Tauri dropped: NG1; offline: NG3; Gauntlet+rlm in Phase 1: G4/#144/#145; deletions: #150), but the Phase-2 single-process question and `sea-forge-workload-exec` migration remain open as NG2 "in this phase" (`135.md:70`).

From the 2026-11-19 package: "Nothing here is waiting on a decision" (`P19/I-closure-register.md:136`); the five execution-dependent checks were converted to pass/fail decision trees (`P19/G-residual-uncertainty.md:96-108`, `P19/I-closure-register.md:114-122`) — including "`CaseContext` in 0.9.2", "DomainForge → SEA-Forge `evidence_packet`", "A real Prime invocation under ACP", "Gauntlet escalation" (if it "needs more than one config + reference projection, **drop I6**; it is optional").

Accepted residual risks that bound any artifact work (`P19/I-closure-register.md:124-132`): proxied providers can disclose workspace content to their model provider; the whole workspace is readable at `workspace-ro`; subprocess count unenforced without a user systemd manager; no seccomp filter (`partial`); ACP tool events are claims; Horizon attribution remains bearer-key based.

Still-open execution items recorded by the programme (as of the latest evidence):
- #108 joined proof not demonstrated (WP23:36,43,69; sea-int CURRENT_STATUS limits) [CODE].
- Distinct-UID receipt relay live proof and typed outbox delivery open (WP23:60,69); dedicated service account "the owner must provision" (WP23:18); receipt acceptance "remains closed pending a host trust decision" (`108.md:132`).
- DomainForge npm release "requires an identity that can create the platform packages under the organization scope" (WP23:59; also `P122/recon-findings.md:17`).
- Cognate release pending "one committed owner for those decisions" (WP23:67); Cognate independent review found "acceptance and cancellation can still disagree and that recovery can depend on erased content" (WP23:67).
- Vocabulary decisions flagged for the owner: "Owner decides when to change frozen Horizon contracts and whether startup pins one identity or checks both" (`PDM/semantic-convergence-ledger.md:7`); "Theory and math drafts remain open for owner ratification before frozen semantics change" (`PDM/semantic-convergence-ledger.md:10`); "Owner decides which theory requirements must gate the next deployment tier" (`PDM/semantic-convergence-ledger.md:22`).

---

## 8. Contradictions between documents

1. **Gauntlet / #122 status — the sharpest one.** The #108 spec makes `case.escalate` optional and drop-eligible ("Drop the integration if it needs more than one configuration plus reference projection. The central governed proof has no Gauntlet dependency." `108.md:69`). The integration branch executed the drop (`cognate-workbench@integration/cognitiveos-108 (52ee3fd)`; WP23:42 "Gauntlet #122 was closed as not planned"). But #135 (created later) mandates "ship `case.escalate -> gauntlet run` with atomic `BillingReservation` escrow" (`135.md:20`) and #145 requires it with escrow semantics (`145.md:10,14-17`), while the capability survives on the unmerged `ticket/122-gauntlet-escalate` branch (f26636d). `P122/recon-findings.md:20` explicitly flags this: "`CognitiveOS #108` closed Issue `#122` as not planned and added branch `cognitiveos/122-drop-gauntlet` removing Gauntlet from Workbench integration, whereas the environment vision still expects Gauntlet." Any artifact design must not assume either disposition is stable.
2. **Tauri status.** `sea-rs/workbench` removed Tauri on 2026-10-13 (`P122/concepts_brief.md:33`; also root sea-rs AGENTS.md: "the Tauri desktop shell was removed on 2026-10-13"), while `Horizon/src-tauri` and `cognate-workbench/src-tauri` still exist and are only slated for deletion by #150 (verified present on disk 2026-12-03). Root-AGENTS-style statements about "Tauri removed" describe only sea-rs/workbench, not the other two shells.
3. **Storage backend sequencing.** `P122/elephant-proposal.md:43-45` defers "dropping bundled `pg0` in favor of SQLite" to "Phase 2, conditional on moving all Workbench shell/MCP/bundle execution out-of-process to `sea-forge-workload-exec`"; `P122/design.md:26` (G3) and #139 (`139.md:10`) instead put the SQLite cutover in this convergence, unconditional on workload-exec. The later issue supersedes the elephant proposal, but the two documents disagree on the ordering dependency.
4. **Settlement observation: "both feed SXR" vs omission.** The 2026-11-19 package stated both settlement event families "feed the same SXR observation stream" (`P19/A-actual-state.md:72`); the domain-modeling ledger contradicts this from source inspection: "Workbench forwards local `world.settled` into observations and omits `workbench.settlement.recorded` at inspected heads. EGM decision text originally said both feed SXR … Treat original 'both' as contradicted." (`PDM/semantic-convergence-ledger.md:19`; same finding `P19/B-gap-and-convergence-ledger.md:242-244`)
5. **Cognate SDK version chain.** `P19/A-actual-state.md:129-131` (baseline 2026-11-19): Workbench pins 0.9.2, Horizon 0.10.0, installed 0.8.0. `108.md:75` repeats "Workbench main and the inspected capability-runtime refs pin 0.9.2". `P122/concepts_brief.md:42` corrects: "declare `0.10.0` (updating `A-actual-state.md`'s older `0.9.2` note)" with installed 0.8.0 and main 0.11.0. Sea-int CURRENT_STATUS then says cwb integration pins 0.11.0 with T1b (#137) about to bump to "0.12.0/0.11.0". Any artifact work must re-resolve the live version at implementation time rather than citing any single document.
6. **sea-rs workspace crate count.** Root AGENTS.md says "22 Rust workspace crates"; `P122/elephant-proposal.md:5` and `P122/concepts_brief.md:49` count "25 workspace crates in `Cargo.toml`"; `P122/concepts_brief.md:134` flags the 22→25 update as baseline drift.
7. **CEP profile count.** CEP profile preamble "says six profiles while listing seven" (`PDM/semantic-convergence-ledger.md:9`, W3); the 2026-11-19 package settles it: "Seven profiles + one record schema … the spec's 'Six' is stale" (`P19/G-residual-uncertainty.md:17`).
8. **Report locations: main vs integration worktree.** The 2026-12-02 package, the 2026-11-26 WP23 report, and the 2026-11-20 domain-modeling package exist only under `/home/sprime01/projects/_wt/cog-os/sea-int/.agents/reports/` (verified: `sea-rs` main `.agents/reports/` lacks all three, checked 2026-12-03). Yet `P122/concepts_brief.md:6` cites them as `file:///home/sprime01/projects/sea-rs/.agents/reports/2026-12-02-godspeed-environment-convergence/...` — paths that do not resolve on the sea-rs main checkout. Conversely, sea-rs main's copy of the 2026-11-19 package has a newer `DECISION-LOG.md` (mtime Dec 3) while the canonical spec citations in `108.md:94` point at `ae21ea39` vocabulary consolidation ("docs/godspeed-domain-modeling" branch, ahead-1 of main per `git branch -v`).
9. **Workbench main health.** WP23:6 says the WP-23 hand-off "merged to main as d02efd60", but WP23:16 says "Workbench main is red. The WP-23 browser journey fails at random, 2 of 5 hosted runs"; #108 comments (2026-11-24/25) record repeated full-gate failures at 52ee3fd/3496c65/3336923 with cause isolated to a test-helper lifecycle defect (`108.md:147-157`). "Merged" and "green" must not be conflated for Workbench main.
10. **Phone pairing privilege.** Workbench's existing remote stack "binds paired phone passkeys directly to `this.host.operatorIdentityId` and calls `revokeDevices("remote: restarted")` on every `start()`" (`P122/concepts_brief.md:38`), while #135 forbids root standing for phones (`135.md:32,50`) and Horizon already scopes to `device:<id>` but "deadlocks first-phone enrollment" (`P122/concepts_brief.md:39`). Two pre-programme implementations directly contradict the target contract.
11. **Affordance gate count (doctrine drift).** The growth-glossary patch's older entry defines Affordance with five conjunctive conditions ("visible, reachable, payable, governable, and settleable — all five", `GROWTH:89`), while ledger N1 says "v17" names "**Affordance** (seven conjunctive conditions in v17)" and the five-gate summaries "omit distinctions v17 names" (`PDM/semantic-convergence-ledger.md:10`). Five vs seven is an unresolved doctrinal count inside the source material itself.
12. **Unkernel disposition language.** `P122/recon-findings.md:23` presents Unkernel as an "External Candidate" with real capabilities; `P122/elephant-proposal.md:17` and all six Goldfish lenses reject it from Tauri/core (`P122/concepts_brief.md:19,107-110`). Not a hard conflict (candidate vs rejected), but read together the recon table can mislead.

---

### Cross-cutting note for the artifact investigation

Three facts most constrain a new artifact design: (a) all settlement vocabulary is already owned (S1/S2 in `PDM/semantic-convergence-ledger.md:17-18`; ADR-0001/013/014 preserved, `135.md:80`); (b) all cross-boundary carriers are already named — CEP profiles for exchange (`P19/DECISION-LOG.md:190-193`), `CaseContext` for runs, the receipt allowlist for the SEA boundary (`108.md:123`); and (c) the CognitiveOS doctrine already defines the artifact ladder and representational settlement (`GROWTH:63-75`) but nothing in tickets #136–#150 or #108 implements tiers of artifacts — the only artifact-shaped contract surfaces are bundles (5 MiB/200 files), case records (`case.record.append` v2 on sea-rs fde/integration, commits `ff18b64c`/`b1279e48`), and the Horizon handoff item (`P19/B-gap-and-convergence-ledger.md:203-205`).
