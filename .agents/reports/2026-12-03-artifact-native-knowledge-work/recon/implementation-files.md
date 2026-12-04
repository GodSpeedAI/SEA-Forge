# Files for the implementation plan: what the code does today

Date: 2026-12-04. Status: research only, read by the lead in the integration worktrees at Horizon
`42f37bd`, SEA-Forge `bfcc7f99`, Cognate Workbench `8f93219`. Written for Step 5 of `/egm-draft`,
after the owner asked that the existing implementation be inspected first.

## 1. Horizon: how a governed operation runs and settles

This is the path the desk write and the person's edit must take. The owner ruled on 2026-12-04 that
navigation and write settlement converge on shared mechanisms.

| Fact | Anchor |
|---|---|
| Horizon registers agents with the Cognate runtime. | `src/app.ts:671` |
| A governed operation is a run: `service.startRun(actor(), { agent, input, idempotencyKey })`. The idempotency key makes one run per intent id. | `src/app.ts:774-795` |
| A run is awaited by polling `getRun`, with backoff from 5 ms to 200 ms, for 30 seconds by default. Past that the run "continues durably and records its own outcome". | `src/app.ts:800-811` |
| "A direct `service.invoke` cannot wait for a human: SEA-Forge's `escalate` would come back as a refusal. Inside a run, Cognate's Governor parks the invoke on a durable governance-approval continuation; the operator decides through SEA-Forge, and on resume Cognate revalidates with SEA-Forge, which alone decides whether the call proceeds." | `src/agents/navigation-commit.ts:31-37` |
| An agent is an `AgentDefinition` with an id and version; it calls its capability with `context.invoke(capabilityId, input, { authorityClaims })`. | `src/agents/navigation-commit.ts:18-21, 47-70` |
| A caller is `{ actor: Principal, tenant }`, and a principal's kind is `"user"`, `"agent"`, `"service"` or `"system"`. | `node_modules/@godspeedai/cognate-kernel-api/src/types.ts:22-25`; `cognate-runtime-api/src/types.ts:183-186` |
| Horizon's acting caller is `acting.getStore() ?? caller`. | `src/app.ts:612` |
| A governed operation is either an action with a caller and a resource, or a capability request with optional claims. "Claims are assertions, never credentials: an authority may record them and must not grant on them alone." A claim key is `^[a-z][a-z0-9_]{0,63}$`; 1 to 16 claims, each at most 512 characters. | `node_modules/@godspeedai/cognate-runtime-bun/src/governed-operation.ts:20-45` |
| The delegating authority sends `on_behalf_of` only for a principal of kind `user` that is not the server principal and has a configured actor. Every other caller goes to the wrapped authority unchanged. | `src/adapters/delegating-authority.ts:26-40` |
| The decision is read back from the run: the `run.invocation` event of the capability carries `authority { operationId, decisionEnvelopeId, worldRef }`. | `src/app.ts:979-987`; `src/adapters/settlement.ts:168-172` |

### Settlement, the simple path (no obligation window)

`app.ts:945-976`, inside `settleNavigationIntent`:

1. Governance must be in `sea-forge` mode, and the invocation must carry a decision. Either missing
   gives `unavailable`.
2. RealityTrace must be configured; else `unavailable`.
3. `evidence.observe(invocation)` waits for RealityTrace to record the observation, for at most 20
   seconds. Then `evidenceFor`, `packet`, and `settlementAuthority.submitEvidence(packet)`. A
   refusal gives `refused`. Any RealityTrace error gives `unavailable`.
4. `settlementAuthority.settle(operationId, worldRef)`. `unreachable` gives `unavailable`; any
   other failure gives `refused`; success records the status.
5. It has two phases, `observe` and `rule`, or both.

There is no retry on this path. A reference that is not final stays that way until something calls
the function again.

### Settlement, the obligation path (a navigation move)

- `src/settlement/obligation.ts` is the flow for a bound operation: a RealityTrace question and
  threshold, a pending intent with a capacity reservation, the authority request, a discrimination
  run, execution, verification runs, a window, a closure that SEA-Forge records, and the settlement.
  "Horizon keeps a copy of what it was told, in the pending record, so a restart resumes the window."
  (`:1-16`).
- After execution `scheduleClose` sets an in-memory timer for the window's close (`app.ts:1129-1138`).
  At close `closeAndSettle` records the closure and settles (`:1141-1176`).
- An `unavailable` answer is recorded as not final and returned; nothing repeats it
  (`:1159-1167`). The timers live in memory, so a restart drops them.
- `settleAwaitingClosure` retries only while SEA-Forge answers `cep_settlement_pending`, with
  backoff from 50 ms to 1 s to a deadline (`src/settlement/settle-awaiting-closure.ts:1-40`).
- A reference has the statuses `settled`, `unsettled`, `rejected`, `refused`, `unavailable`,
  `not_required`, `pending`; "A part that could not be obtained is null with a reason, never
  invented." Each attempt appends an event and replaces the latest record per tenant and intent
  (`src/capabilities/navigation-settlement.ts:3-6, 33-45, 66-99`).
- The desk starts a later attempt: a person's decision on a settlement card calls
  `settleNavigationIntent(intentId, phase)`, which returns the recorded reference when it is final
  and otherwise runs the settlement again (`app.ts:915-925, 2183-2195`).

### What this means for the plan

- The desk write is a new agent and a new capability, started as a run whose idempotency key is
  the door request's id. Its caller is a principal of kind `agent`.
- The delegating authority gains one rule: for a principal of kind `agent` it sends
  `on_behalf_of` with that agent's actor and role. It does so for no other kind.
- The simple settlement path is taken out of `settleNavigationIntent` into one function that both
  the navigation commit and the desk write call. That function gains the bounded retry for
  transient failures that the owner ruled on. Nothing in it executes the operation again.
- SEA-Forge replays a repeated `authority.settle` from its correlation store after checking the
  caller's standing again, and "Nothing is re-executed"
  (`sea-forge-server/src/lib.rs:2224-2246, 2436-2462`).

## 2. Horizon: the pending confirmation

| Fact | Anchor |
|---|---|
| A pending descriptor holds `pending_id`, `tenant`, `operator`, `operation_id`, `operation_digest`, `confirmation_digest`, `created_at`, `expires_at`. | `src/capabilities/pending-confirmations.ts:32-41` |
| `operationDigest(operationId, params)` is a SHA-256 over the operation id and the parameters in a fixed key order, "so equal requests match". | `:50-53` |
| `openAwaitingProof` writes the descriptor, a head in state `pending`, and a transition record. Its time to live is two minutes by default. | `:325-356` |
| `confirmWithProof` checks the descriptor, the confirmation kind, the head, and the expiry; runs the caller's `verify`; then makes one compare-and-swap from `pending`. A second proof, a late one, or an abandon that lands first moves nothing. | `:367-389` |
| The Stage 0B interim path is a six-digit code shown on the controlling terminal and confirmed with `horizon confirm --pending <id>`. The code is never stored. | `:1-16` |
| Device enrolment uses the proof path: `authorize` takes the authorizer's device and credential ids and current controllers, and passes a `verify` that returns the proof's sign count. | `src/remote/enrollment.ts:186-226` |

## 3. Horizon: the agent door, the binder and the grammar

| Fact | Anchor |
|---|---|
| The freeze gate refuses every governed row at the agent door. | `src/app.ts:422-445` |
| The tools are listed at `AGENT_TOOLS`; the door is `agentDoor`; a bearer key alone is refused a catalogue; the catalogue returns the schema name; the freeze comment and `resolveDispatchedOperation` follow. | `src/app.ts:2595-2659` |
| A retry with the same `request_id` returns the earlier response and writes nothing. | `src/app.ts:2451` |
| `file:` sources must begin with one of six directory names. | `src/ui/surface2/grammar.ts:180` |
| The schema is `horizon.surface/3`; `/2` is still read. | `src/ui/surface2/grammar.ts:27-29, 711-713` |
| `bindFile` refuses when the route does not permit reads, when the root is not one of the six, and when the real path leaves the permitted roots. It tries the path at the root and under `.agents`. | `src/ui/surface2/binder.ts:197-222` |
| The active Project's root comes from the project registry. | `src/app.ts:568`; `src/config/projects.ts` |
| The catalogue's row resolution. | `src/contracts/identity/manifest.ts:844-863` |

## 4. Horizon: the agent door, configuration and catalog

| Fact | Anchor |
|---|---|
| The tools are `show_surface`, `ask_human`, `arrange`, `annotate`, `read_responses`, `ask.withdraw` and `answer.route`. | `src/app.ts:2595` |
| The door reads the body with a size and a time limit, takes a bearer key from the Authorization header, and finds its owner. A page agent is refused. | `src/app.ts:2596-2612` |
| The action field and the refused prefixes come from the catalog. The named tool must be in the list. The dispatched operation passes the freeze gate. Every tool but `read_responses` needs a `request_id`. Then `agentCommandNow` runs it with the key's owner id. | `src/app.ts:2636-2676` |
| Configuration is parsed by `configFromDocument` into a `HorizonConfig`. `agentPrincipal(config, agentId)` builds a principal of kind `agent`. | `src/config/load.ts:226, 348-362`; `src/config/types.ts:75` |
| The catalog file is its own manifest. Its header carries `manifest_version` (`horizon.identity.operations/2`), `contract_version`, `frozen_at`, and under `authority` a dated `owner_decision` string. That is the change protocol the brief names. | `contracts/identity/v1/operations.yaml:1-8` |
| A row has an id, a binding, a class, a `params_schema`, an executor, `caller_authentication`, an `authority_writer`, `human_evidence`, `ownership` and a note. `live_enforcement` records, per row, what is enforced and refused today and what is missing. | `contracts/identity/v1/operations.yaml:541-559, 1393-1414` |
| Parameter schemas are loaded from `params.yaml`. | `src/contracts/identity/params.ts`; `contracts/identity/v1/params.yaml` |
| The issuer loader exists and decides custody: `loadIssuerProfile`, `custodyPreference`, `issuerCustodyVerdict`, `evidenceSatisfies`. | `src/contracts/identity/issuer.ts` |
| The profile can be given on the command line. | `src/desktop.ts:76-81` |
| Horizon runs one verification recipe: `verify` runs the single-Cognate check, the checks, the tests and the boundary check. | `package.json:16` |
| Workbench's file browser refuses `.git` and says nothing about secret files. | `cwb-int/src/capabilities/workspaceFiles.ts:1-13, 132` (in the Workbench repository) |

Tests that exist and are touched: `test/desk-agent-door.test.tsx`, `test/desk-grammar-closed.test.ts`,
`test/surface-negative.test.ts`, `test/projects.test.ts`, `test/identity-contract.test.ts`,
`test/identity-defects.test.ts`, `test/identity-issuer.test.ts`, `test/pending-confirmations.test.ts`,
`test/remote-enrollment.test.ts`, `test/expectation-settlement.test.ts`, `test/desk-panels.test.tsx`,
`test/desk-conflict-surface.test.ts`, `test/config.test.ts`. Documents: `docs/agents-and-panels.md`,
`docs/gateway-runbook.md`, `docs/glossary.md`.

## 5. SEA-Forge

| Fact | Anchor |
|---|---|
| Requests are one enum; `AuthorityRequest` and `AuthoritySettle` are variants of it. | `crates/sea-forge-server/src/lib.rs:887, 920, 976` |
| Each authority verb takes `require_hardened` from the caller and records itself as pending and as an outcome. | `crates/sea-forge-server/src/lib.rs:3250-3262, 3392-3425` |
| The server wraps the engine's decision in one function: `respond` calls `service.decide(envelope, caller)` inside `with_service`. | `crates/sea-forge-server/src/cep_authority.rs:413-428` |
| The engine's `decide` parses the request, checks lineage worlds, evaluates, and commits to its ledger. It has no access to the server's ledgers. | `crates/sea-forge-authority/src/cep.rs:1131-1140` |
| A durable record is written by opening a ledger stream under the Cell root and appending one record with its kind and subject references. The delegation audit does exactly this. | `crates/sea-forge-server/src/delegation_audit.rs:115-128` |
| `content_hint` is treated as the content: the engine records `content_sha256` of those bytes beside the path. | `crates/sea-forge-authority/src/lib.rs:2139-2143` |
| The engine matches on every `AuthorityAction` variant in several places, so a new variant needs an arm in each. | `crates/sea-forge-authority/src/lib.rs:2139, 2847, 2877, 2964, 3353, 3415` |
| Integration tests live beside the crate. | `crates/sea-forge-server/tests/conformance_delegations.rs`, `cell_security_profiles.rs`; `crates/sea-forge-authority/tests/cep_settlement.rs` |

## 6. Cognate identity package

| Fact | Anchor |
|---|---|
| The package is `@godspeed/identity` 0.11.0: "pairing, WebAuthn passkey verification, durable operator identity, sessions, devices and execution posture". | `cognate-int/packages/identity/package.json:2-4` (Cognate repository, head `6aacea2e`) |
| Its modules are `cbor`, `challenges`, `pairing`, `posture`, `service` and `webauthn`; it has no issuer. | `cognate-int/packages/identity/src/` |
| Issue #141 removes "the duplicate WebAuthn, CBOR, pairing and legacy token modules" and consolidates them onto this package. | Issue #141 text, read on GitHub |

## 7. Workbench

| Fact | Anchor |
|---|---|
| `workspace.files.list` and `workspace.file.read` are one component. An operator may browse; an agent run may not. Paths are contained in the workspace root and go through the workspace's own execution world. Reads are capped at 512 KiB. "Read-only: no write capability exists here." | `src/capabilities/workspaceFiles.ts:1-22` |
| The component is registered in the server's capability list and wiring. | `src/server.ts:339, 949` |
