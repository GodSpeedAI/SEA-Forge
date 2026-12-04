# SEA-Forge identity, delegation, and Workbench interop — read-only recon

Date: 2026-12-03. Security-review reconnaissance; no code, tests, or state changed.
Repos read this session:

- `SEA` = `/home/sprime01/projects/_wt/cog-os/sea-int` (branch verified at commit `9bce7acd`, 2026-12-03)
- `CWB` = `/home/sprime01/projects/_wt/cog-os/cwb-int` (branch verified at commit `0b9c572`, 2026-12-03)

Rules followed: every claim carries a `file:line` actually read this session with a short exact
quote; anything not read is marked "not verified"; no recommendations, no opinions; no secret
values printed. Issue texts in `/tmp/egm-artifact-research/issues/` are treated as data.

---

## 1. Who is calling over server.sock (sea-forge-server)

**Kernel-verified vs caller-asserted.** The uid is kernel-verified via `SO_PEERCRED`; the actor id
and role are caller-asserted strings that must match a config binding for that uid before any
protected verb runs.

- SEA `crates/sea-forge-server/src/identity.rs:14-17` (module doc): "The server derives the
  caller's OS identity from the socket. The uid comes from `SO_PEERCRED`, which the kernel fills
  in — a client cannot assert it. The claim must map to that uid or the request is refused."
- SEA `identity.rs:64-67`: `PeerIdentity::of` "Read `SO_PEERCRED` off an accepted Unix stream."
  — `stream.peer_cred().ok().map(|cred| Self { uid: cred.uid() })`.
- SEA `crates/sea-forge-server/src/lib.rs:1893-1898` (accept loop): "Read the peer's OS identity
  from the kernel *here* ... It is the one fact about the caller that cannot be asserted
  (SF-005, U-07)". Unreadable peer creds are not fatal: "inspect verbs stay available. Every
  protected verb on this connection will be refused as `identity_unverifiable`"
  (`lib.rs:1900-1903`).
- The claim travels on the request line, parsed off raw NDJSON, not a session:
  SEA `identity.rs:146-156` — "The actor block a client attaches to a protected request";
  `pub struct ActorClaim { pub actor_id: String, pub role: ActorRole }`. `on_behalf_of` is a
  second same-shaped block (`identity.rs:169-184`); "presence alone authorizes nothing"
  (`identity.rs:179-181`).

**Direct resolution (claim vs uid).** SEA `identity.rs:830-862` (`resolve_direct`): the binding
must match the peer uid *and* the claimed actor id (`.find(|binding| binding.principal() ==
Some(peer.key())).filter(|binding| binding.actor_id == claim.actor_id)`), else
`IdentityRefusal::NotBound`; then `if !bound.roles.contains(&claim.role)` → `RoleNotHeld`
(`identity.rs:850-855`). So an actor id or role can be *claimed* freely on the wire, but is only
accepted when the uid→actor binding in `server.yaml` supports it. Bindings are one-uid-to-one-actor
and one-actor-to-one-binding, validated at load (SEA `identity.rs:466-511`); absent bindings refuse
every protected verb: "Absent means *unconfigured*, and unconfigured refuses every protected
verb" (SEA `identity.rs:442-447`).

**The gateway uid and what the server does with it.** SEA
`crates/sea-forge-server/src/config.rs:46-64` (`GatewayConfig`): `uid` is "The OS uid of the
gateway process, as `SO_PEERCRED` reports it. Required on Unix." (`config.rs:49-51`); the gateway
actor id "Defaults to `\"gateway\"`" (`config.rs:56-59`); `delegable_actors` are the "End-user
actor ids the gateway may present `on_behalf_of`. Empty by default — a gateway with no allowlist
delegates nothing" (`config.rs:60-63`). Absent config refuses all delegation: "Absent (`None`)
means delegation is *unconfigured* ... a default would be a fail-open that let whatever connected
first claim the gateway's standing" (`config.rs:40-45`).

At request time (`resolve_delegated`, SEA `identity.rs:729-828`) `on_behalf_of` is honoured only
when all of: the cell configures a gateway; "the connection's uid is that principal's uid, read
from `SO_PEERCRED` — a client cannot assert it" (`identity.rs:707-708`; check at
`identity.rs:751-757` `if peer.key() != gateway.principal()`); the request's own `actor` block
names the gateway actor with a role the gateway binding declares (`identity.rs:758-782`); the
target is in the allowlist (`identity.rs:789-798`); and the target's own binding declares the
claimed role — "delegation may narrow a role, never widen one" (`identity.rs:714-715`,
check `identity.rs:799-818`). The resolved actor then carries the gateway's uid as `principal`
and a `DelegationProvenance` naming the gateway (`identity.rs:819-827`); on
`ResolvedActor::uid`: "On a delegated resolution this is the *gateway's* uid — the connection is
the gateway's, not the end user's" (`identity.rs:225-234`).

**Additional server-side checks on protected requests** (SEA `lib.rs:2575-2692`): the resolved
principal is pinned per connection — "the transport principal cannot change on an existing
connection" (`lib.rs:2603-2613`); a request `entity` differing from the resolved actor id is
refused (`lib.rs:2640-2649`); approvals look the submitter up from the ledger and refuse
self-approval (`lib.rs:2650-2681`, "the submitter behind approval `...` could not be read, so
separation of duty cannot be verified").

**Socket reachability** (who may connect at all, before identity): SEA
`crates/sea-forge-server/src/config.rs:258-265` — `socket_gid` is an "Opt-in group that may
connect to the socket ... Absent (the default), the socket is `0600`: only the gateway account
can connect. Set, the socket is published as `0660` with this group". Applied before publish:
SEA `lib.rs:1617-1634` (`0o600` / chown+`0o660`) and `lib.rs:1813-1824` (staging socket, rename
into place). Windows pipe DACL: "The DACL admits SYSTEM, this user, and each SID the cell binds"
(`lib.rs:1825-1827`).

**In-process callers have no peer.** SEA `lib.rs:3073-3084`: `handle_request` passes `None`;
"the actor is only knowable at the connection level (`SO_PEERCRED`), and every in-process caller
— the CLI-facing paths and the test suites — legitimately has none. Those callers get `None` and
the behaviour they always had". The CLI mediation path hardcodes the operator role:
SEA `crates/sea-forge-case-runner/src/case_ops/mediation.rs:214-225` —
`let binding = bundle.resolve_identity(actor_id, ActorRole::Operator);` and
`role: ActorRole::Operator` (same at `mediation.rs:47-53` in `authorize_preview`).

---

## 2. The delegation model

This repository has **three distinct mechanisms** all called "delegation". They are different
things.

**2a. Gateway delegation (`on_behalf_of`) — a human reached through a gateway process.**
Who "grants": the cell operator, statically, via `GatewayConfig` in `server.yaml` (uid, actor,
allowlist — SEA `config.rs:46-64`). There is no per-delegation grant object, budget, world, or
expiry on this path; the bounds are the allowlist plus the role bound to the target actor
(SEA `identity.rs:789-818`). What is audited: one `delegated_request` ledger record per admitted
delegated request, written **before** the request runs and fail-closed — "if this record cannot be
written, the delegated request is refused *before* it runs" (SEA
`crates/sea-forge-server/src/delegation_audit.rs:18-21`; write site SEA `lib.rs:2510-2539`,
error class `delegation_audit_unwritable`). The record names both principals:
SEA `delegation_audit.rs:39-59` — `gateway_actor_id`, `gateway_uid` ("The gateway's uid, as
`SO_PEERCRED` reported it on this connection", `delegation_audit.rs:49-51`), `effective_actor_id`
("The end user every other record from this request names", `delegation_audit.rs:55-56`),
`effective_role`. The kernel's own records keep the end user as actor: "`TraceEvent.actor_id` is
the end user, the approver comparison and separation of duty see the end user"
(`delegation_audit.rs:4-9`); subject refs let a reader "find every delegated request either of
them was involved in" (`delegation_audit.rs:119-124`).

**2b. Agent-task delegation (`delegate` verb / `Operation::AgentTask`) — a governed model
episode.** The plan authorizes an agent run of an `AgentTask` operation whose bounds are inline:
SEA `crates/sea-forge-core/src/types.rs:249-265` — `endpoint_ref`, `model`, `timeout_secs`,
`credential_ref`, `max_turns`, `token_budget`, request/response size caps, and
`instruction_sha256`. Execution bounds mirror these in `DelegationConfig`
(SEA `crates/sea-forge-agent/src/delegation.rs:17-26`: `model`, `instruction`, `max_turns`,
`token_budget`, `max_output_tokens`) and `DelegationRequest`
(SEA `crates/sea-forge-server/src/delegation.rs:36-60`: adds `criteria` (settlement), `policy_path`,
`entity`, `process`, `actor_role` — "The verified role of the principal this delegation is
attributed to", `delegation.rs:48-52` — plus `response_schema` and `transcript_retention`).
No "world" bound and no calendar expiry appear on this path; the bounds are turn cap, token
budget, timeout, size caps, retention, and settlement criteria. Termination vocabulary:
SEA `types.rs:1747-1753` (`Completed`, `TurnCapExceeded`, `Cancelled`, `EndpointError`,
`AcpDisconnect`). What is audited: `TranscriptEvidence` — "Audit record of one delegation
dialogue" with `turns_used`, `termination`, `transcript_sha256` ("SHA-256 of the redacted
canonical JSONL transcript"), structural `TranscriptSummary` (SEA `types.rs:1766-1782`).
The roster view (`delegation.list`) reports standing (`Active`/`CancellationRequested`/
`Settled`/`Unresolved`) and refuses to invent outcomes: "A delegation directory with no
settlement and no live handle ... The kernel cannot say whether that episode finished"
(SEA `crates/sea-forge-server/src/sfwp/delegations.rs:23-29`). `delegation.preview` explicitly
commits nothing and decides nothing: "It is **not** an authority decision ... A preview verdict
would be an authority claim with no record behind it" (SEA
`crates/sea-forge-server/src/sfwp/delegation_preview.rs:14-28`).

**2c. Run-level delegation inside a case (`episode_gate` → run/link records).** When an item is
executed by an agent, the run record carries the agent as `actor` and the human as
`on_behalf_of`, plus a link record: SEA `crates/sea-forge-server/src/sfwp/episode_gate.rs:747-780`
— `delegator: actor`, `delegate: agent`, `gateway_actor: input.gateway_actor`,
`ttl_secs: 8 * 3600`; `on_behalf_of = if delegate { input.actor } else { None }`
(`episode_gate.rs:757-762`). The durable record shape: SEA
`crates/sea-forge-server/src/sfwp/run_records.rs:28-52` (`RunInput.actor` is "The authenticated
principal the run executed under", `RunInput.on_behalf_of`, and `LinkInput` with `delegator`,
`gateway_actor`, `delegate`, `ttl_secs`); the run line writes
`"actor": input.actor, "on_behalf_of": input.on_behalf_of, "delegated": input.link.is_some()`
(`run_records.rs:85-91`). So an agent run is distinguished from the human by `actor` (agent id)
vs `on_behalf_of` (delegator id) plus `delegated: true` and a `link_id`.

**How a run is attributed to a role** — `Request::Delegate` etc. evaluate authority for the
verified role (`DelegationRequest.actor_role`, SEA `delegation.rs:48-52`); the default is
`ActorRole::Operator` "for in-process callers and test fixtures that never crossed the socket
identity gate; production callers set the verified role explicitly" (`delegation.rs:73-77`).
Roles in `sea-forge-core` (SEA `types.rs:379-400`): `Operator`, `Agent`, `Service`, `System`,
`R-DS` DataSteward, `R-AG` AgentGovernor, `R-LC` LifecycleCustodian, `R-SO` SecurityOfficer,
`R-RM` RiskManager, `R-DEV` Developer, `R-AA` AutomatedAgent.

Not verified this session: `crates/sea-forge-agent/src/delegation.rs` beyond lines 1-120 (loop
internals), `delegation.rs` (server) beyond lines 1-150, `episode_gate.rs` beyond the cited span.

---

## 3. Roles for artifact registration and attestation

**`requester_role` / `approver_role` are CLI flags with defaults.** SEA
`crates/sea-forge-cli/src/main.rs:378-390` (clap args for `artifact attest`):
`#[arg(long, default_value = "operator")] requester_role: String` and
`#[arg(long, default_value = "R-SO")] approver_role: String`. They flow verbatim into the
authority action parameters: SEA `crates/sea-forge-cli/src/commands/artifact.rs:259-271` —
`"requester_role": options.requester_role, "approver_role": options.approver_role` inside
`AuthorityAction::Reserved { resource_type: "attest_artifact_identity", ... }`. No second party is
involved in the attest command itself; one actor string is supplied on the command line
(`AttestOptions.actor`, `artifact.rs:241`, used at `artifact.rs:273-277`).

**What is verified about them.** In the authority engine
(SEA `crates/sea-forge-authority/src/lib.rs:3285-3302`, `matches_attestation_parameters`):
`parameter_str(parameters, "requester_role") == actor_role.as_deref()` — the *claimed*
requester_role must equal the acting `Actor`'s role — and both requester_role and approver_role
must be in the policy rule's allowlists (`rule.requester_roles` / `rule.approver_roles`,
`lib.rs:3292-3301`). On the CLI path the acting role is always `ActorRole::Operator` regardless
of the flag (SEA `case_ops/mediation.rs:214-225` and `47-53`), so a non-`operator`
requester_role cannot match a rule at all. The `approver_role` is checked only against the
policy allowlist (`lib.rs:3297-3301`); no approver principal participates in `attest`. The
policy-rule side also requires non-empty configured SOD fields: "rule.requester_role.is_empty()
|| rule.approver_role.is_empty()" is a validation error (`lib.rs:1158-1159`); canonical SOD
matching "requester role, operation kind, and optional transition_kind selector" at
`lib.rs:2866-2872` (`if rule.requester_role != actor_role { return false; }`).

**Separation of duty (approver differs from requester) is enforced on records, not on the
command line.** In `sea-forge-artifact-ip` capitalization validation
(SEA `crates/sea-forge-artifact-ip/src/lib.rs:3169-3171`): the token is rejected unless
`approval.resolved_by != token.actor_id` and `token.approver_id != token.actor_id` —
`|| approval.resolved_by.as_deref() == Some(token.actor_id.as_str())`
`|| token.approver_id.as_deref() == Some(token.actor_id.as_str())` are both failure conditions
("capitalization approval is missing, rejected, or detached", `lib.rs:3174-3177`). Strong
settlement declarations additionally require a declarer distinct from the acting entity:
`declaration.independence.acting_entity_id != token.actor_id` and
`declaration.declarer.actor_id == declaration.independence.acting_entity_id` both fail
(`lib.rs:3115-3117`). Server-side, self-approval is refused at the socket using the ledger's
record of the submitter (SEA `identity.rs:884-889`, "The ledger is the only acceptable source
here"; check at `lib.rs:2650-2680`). Artifact transitions with an external gate require a
committed approval and pending-transition record whose hashes are re-checked
(SEA `crates/sea-forge-cli/src/commands/artifact.rs:109-153`).

Not verified this session: `sea-forge-authority/src/lib.rs` test-only ranges; the registration
(non-transition) path of `artifact-ip` lines outside 3080-3190; `load_ledger_records` internals.

---

## 4. How the Workbench authenticates to SEA-Forge (as far as these repos show)

**No `wbs1`, `workshop`, or `ExecutionGrant` exists anywhere in SEA** — `rg -n
"wbs1|workshop|ExecutionGrant"` over `crates/sea-forge-server/src` and `crates/sea-forge-core/src`
returned zero hits this session. `wbs1.` exists only in CWB as the Workbench's *own* runtime
session token, not a SEA-Forge credential: CWB `src/auth/identity.ts:19`
`export const SESSION_TOKEN_PREFIX = "wbs1."` with `mintSessionToken`
(`identity.ts:69-71`) and resolution of the bearer token against a durable session ledger
("The bearer token a client presents is never trusted as an identity", `identity.ts:2-4`).

**What SEA-Forge offers a workload/client instead**, from this repo:
- Socket-path identity: nothing is presented; the uid is `SO_PEERCRED` and the `actor`/
  `on_behalf_of` blocks are the only caller-supplied identity (Section 1).
- An authority-issued **private connection** for workloads: SEA
  `crates/sea-forge-server/src/workload_connection.rs:1-5` — "Authentication by possession of an
  authority-issued private connection. The trusted launcher owns the issuer channel. Workloads
  receive only their private endpoint, never the issuer or another workload's grant." The
  connection is built from an `ActionGrant` with `expires_at`, `action_hash`, and a committed
  ledger decision (`workload_connection.rs:46-86`); it authenticates exactly one request — "This
  grants authentication for one request; the requested effect still needs its own ordinary
  authority decision" (`workload_connection.rs:18-20`) — bound to a request digest
  ("request is outside the authenticated grant", `workload_connection.rs:129-133`), single-use
  ("private connection grant consumed or expired", `workload_connection.rs:119-123`), and refuses
  delegation ("workload delegation requires a separate bounded grant",
  `workload_connection.rs:114-118`). Enabled via `run_authenticated` — "protected requests
  require an authority-issued private connection" (SEA `lib.rs:2551-2558`, `2585-2588`) — and
  each authenticated request is committed to a `workload-authentication` ledger
  (`workload_connection.rs:159-181`).
- MCP workload brokering keyed on kernel-verified uid: SEA `crates/sea-forge-server/src/mcp.rs:41`
  ("Kernel-verified (`SO_PEERCRED`) host UID of the connected workload") and `mcp.rs:512-517`
  ("Every connection must come from `workload_uid` (kernel `SO_PEERCRED`); anything else is
  refused and recorded").

**What the Workbench process actually presents**, from CWB source: with
`COGNATE_GOVERNANCE=sea-forge` the Workbench process "is the SEA-Forge gateway and speaks as the
service actor; the operator's approve/reject goes out `on_behalf_of` the operator actor"
(CWB `src/capabilities/governance.ts:1-7`). The client is constructed with an `actor` block
`{ actor_id: envActor, role: "service" }` (`governance.ts:51`), resolves the operator actor from
`COGNATE_SEA_FORGE_OPERATOR` (`governance.ts:45`), refuses service==operator ("a requester cannot
approve its own escalation", `governance.ts:47`), and resolves approvals via
`resolveApproval({ ..., onBehalfOf: a.operator, ... })` (`governance.ts:100`). A Workbench-side
guard allows only "a direct human operator, outside any run" to resolve
(`governance.ts:92-97`). The receipt relay likewise sends an `actor` block on the wire
(CWB `src/settlement/receiptRelay.ts:48`: `..., actor }) + "\n"`). On the SEA side this is
exactly the Section 1 gateway path: the connection uid must equal the configured gateway uid, and
the operator is reached only through the `on_behalf_of` allowlist.

---

## 5. How SEA-Forge interprets Horizon's identity

**There is no "Horizon" concept in sea-forge-server.** `rg -n "horizon|Horizon"` over
`crates/sea-forge-server/src` matches only `case.get_horizon` / `HorizonItem` — the case-plan
projection (SEA `crates/sea-forge-server/src/sfwp/case_views.rs:1,13,86-89,138-144`) — which is a
view over plan items, not an identity. The server's notion of an upstream multi-user client is the
generic `gateway` principal of Section 1: "Which OS uid is the multi-user gateway, and which
end-user actors it may speak for (plan T02, operator decision D-2)" (SEA `config.rs:38-39`).
Nothing in the code read this session names Horizon, and nothing restricts the gateway role to
one product; any process running as the configured uid that presents the configured gateway
actor/role can delegate, and any person is represented only as far as an allowlisted actor id in
`delegable_actors`.

**Where "request came from the gateway on behalf of a person/agent" is recorded:**
- Per admitted socket request: the `delegated_request` record in the `delegation-audit` ledger
  naming `gateway_actor_id`, `gateway_uid`, `effective_actor_id`, `effective_role`
  (SEA `delegation_audit.rs:39-59`, written at `lib.rs:2519-2538`).
- Per case run: the run record's `actor` (executor/agent) + `on_behalf_of` (delegator) +
  `delegated` + `link_id`, and the `link` record with `delegator`, `gateway_actor`, `delegate`,
  `issued_at`/`expires_at` (SEA `run_records.rs:69-91`; `episode_gate.rs:747-780`).
- On the resolved actor: `DelegationProvenance { gateway_actor_id, gateway_principal }`
  (SEA `identity.rs:211-216, 819-827`), logged as "delegated request admitted under the gateway
  principal" (`lib.rs:2632-2639`).

---

## 6. What issues #138 and #141 specify (saved texts, treated as data)

`/tmp/egm-artifact-research/issues/138.md` — "#138 T2: Cell Security Profiles & Hardened
server.sock Mediation" (state OPEN, created 2026-12-03):

- Two cell profiles: "Hardened Gateway Cell (multi-UID SO_PEERCRED isolation where Horizon
  mediates all server.sock traffic and Workbench's user UID is excluded from godspeed-sock) and
  Rootless Single-User Dev Cell (...)" (`138.md:10`).
- Provisioning: "godspeed-sea-forge (#118), godspeed-horizon, and 0o660 socket group
  godspeed-sock while keeping Workbench's user UID excluded from godspeed-sock" (`138.md:14`).
- Connectivity: "Workbench cannot directly open server.sock on a Hardened Gateway Cell (EACCES)
  and routes SEA-Forge authority and settlement traffic through Horizon; agent-spawned processes
  cannot forge on_behalf_of human approvals" (`138.md:15`).
- Rootless dev profile: receipts "tagged with authority_profile rootless_dev (ineligible for
  Hardened/Team settlement)", agent children "contained via sea-forge-sandbox", and "refuses
  non-loopback remote binding unless upgraded or explicitly overridden (--allow-rootless-remote)"
  (`138.md:16`); plus "[ ] Negative SO_PEERCRED and socket-exclusion integration tests pass"
  (`138.md:17`).

`/tmp/egm-artifact-research/issues/141.md` — "#141 T5: Single Horizon Remote Ingress, device:<id>
P2 UV Gate & Headless Bootstrap" (state OPEN, created 2026-12-03):

- Identity consolidation onto Horizon: "Consolidate all remote WebAuthn and pairing onto Horizon
  (@godspeed/identity idt1., tailscale serve HTTPS, __Host- cookies), keep Workbench loopback-only
  behind an Operator-only /workbench proxy" (`141.md:10`).
- User verification on desk routes: "device:<id> (remote_controller) phone sessions stay scoped to
  /desk (403 on /workbench), succeed on P2 Decide approvals only with a fresh per-action WebAuthn
  UV=true assertion bound to action digest and context, and fail closed (403) on P3 and
  Operational Settlement" (`141.md:17`); remote laptop operators "access /workbench through
  Horizon's authenticated reverse proxy while Workbench listens solely on loopback"
  (`141.md:18`).
- Module removal: "Duplicate WebAuthn, CBOR, pairing, and legacy wbs1 token modules and
  Workbench's independent phone-pairing endpoint are removed" (`141.md:14`); headless hosts
  "enroll via a single-use, 5-minute TTL CLI bootstrap token (godspeed pair --bootstrap) over
  tailscale serve HTTPS" (`141.md:16`).

Both issues are OPEN; nothing in this session's reading of either repo shows the Hardened Gateway
Cell provisioning, the godspeed-sock group exclusion, or Horizon WebAuthn implemented. (CWB still
contains the `wbs1.` token module the issue says should be removed — CWB
`src/auth/identity.ts:19`.)

---

## 7. The two `.sea` interaction models (actors, principals, grants)

**SEA model** — `/home/sprime01/projects/_wt/cog-os/sea-int/.sea/interaction/interaction-model.sea`
(`@namespace "sea_forge.interaction"`, `@version "0.2.0"`, lines 1-2):
- Roles declared (lines 78-86): `Operator`, `CaseOwner`, `Approver`, `DomainAuthor`,
  `AgentSponsor`, `Auditor`, `CellAdministrator`, `ExternalActor`, `AutomatedActor`. No
  `OperatorAgent`, no `Reviewer`, no `DurableIdentity`, no `AuthorityGrant` entity in this model.
- What an automated actor needs: the `Sponsorship` relation — subject `AgentSponsor`,
  "is accountable sponsor for", object `AutomatedActor` (lines 111-115) — and the product
  statement "SEA Forge lets a human or sponsored automated actor turn intent into governed work"
  (line 216). The journey step for authority says: "Resolve disclosure, policy, eligibility,
  separation of duty, and the exact grant before any effect, including read-only disclosure"
  (lines 245-249). Actor variation is a dimension, not a role:
  `dimension_actor_and_separation` recurring values "operator, author, owner, sponsor, approver,
  assignee, auditor, administrator, external actor; independent proposer, executor, settler, or
  promoter" (lines 699-706).
- Line 702 quotes the dimension evidence as "journey-grammar.md Recurring Variation Dimensions;
  canonicalization-matrix.csv" (not read this session).

**CWB model** — `/home/sprime01/projects/_wt/cog-os/cwb-int/.sea/interaction/interaction-model.sea`
(`@namespace "deepseek-harness.interaction"`, `@version "1.0.0"`, lines 1-4):
- Entities/principals declared: `User` (line 6), `OperatorAgent` (line 8), `ApprovalAuthority`
  (line 10), `ChildAgent` (line 12), `Subagent` (line 28), `AuthorityGrant` (line 72),
  `DurableIdentity` (line 99), `DurableSession` (line 101), `ChildRun` (lines 159-162: "Its
  principal and grant derive from the parent"). Roles: `Approver`, `Operator`, `HostAuthority`,
  `Reviewer`, `Orchestrator`, `Specialist`, `MemoryContributor`, `HumanSettlementAuthority`
  (lines 305-322). Notably `Reviewer` is "The human who decides a ReviewGate. Distinct from the
  Operator (agent) and from approval of a single tool call" (lines 313-314) — in this model
  `Operator` is the *agent*, while SEA's `Operator` is the human role.
- `AuthorityGrant` is "the operator's durable grant of specified powers to a responsible agent
  principal (immutable: adjustment is revoke + reissue; provenance fields are the migration
  inputs for the unified Cognate/SEA-Forge identity architecture)" (lines 61-69).
- What an automated actor must hold, per journey preconditions: capability creation requires
  "the requester holds a covering grant" (line 1103); refusal journey assumes "The agent holds a
  limited grant; the enforcement points of design §2.3 are wired" and settles that "Forged grants,
  beyond-grant capability requests, ... subagent lineage escalation, ... are all refused, each
  recorded in authority.decision.recorded" (lines 1140-1144); persistent activation — "The
  activator holds the covering authority for the level" (line 1206); harness change — "The
  orchestrator holds a harness-modification grant at the surface's level" (line 1218). T8
  comment on `DurableIdentity`: "a durable human/operator identity and its server-issued
  sessions. The session record — never the bearer token — is the durable truth" (lines 96-98).

**Same names for the same ideas?** Partially, and two collide. Shared vocabulary: `Operator`,
`Approver`, `User`(CWB entity) vs SEA's human roles, and the idea that an automated actor acts
only under a sponsor/covering grant. Collisions: (a) `Operator` means the human principal in SEA
(core `ActorRole::Operator`, SEA `types.rs:381-382`; CLI paths attribute in-process actions to it)
but the *agent* in CWB ("Distinct from the Operator (agent)", CWB lines 313-314); (b) CWB's
`AuthorityGrant` (durable operator→agent grant object) has no counterpart entity in the SEA
interaction model, whose automated actors hold standing via `AgentSponsor` sponsorship and
policy-resolved grants, while SEA's actual runtime grant object is the `ActionGrant`
(one committed authority decision, expiring — SEA `sea-forge-authority/src/lib.rs:75-101`) and
the gateway `GatewayConfig`. `Reviewer` exists only in CWB; `ExternalActor`/`AutomatedActor`
exist only in SEA. Neither model names Horizon.

Not verified this session: either `.sea` file beyond the cited line ranges; the `journey-grammar.md`
and `canonicalization-matrix.csv` the SEA model cites; CWB model lines outside 1-55, 55-175,
280-345, 1098-1223.

---

## Open observations

Things that surprised me (facts only, no recommendations):

1. "Delegation" names three unrelated mechanisms in SEA (gateway `on_behalf_of`, agent-task
   episodes, case-level run links) — and a fourth near-homonym in CWB (`ChildRun`/Assignment
   delegation). None of them is a single reusable grant object with budget+world+time+operations.
2. `requester_role`/`approver_role` in `artifact attest` are free-text CLI flags; the authority
   engine does compare `requester_role` to the acting role, but the CLI always acts as
   `ActorRole::Operator` (`case_ops/mediation.rs:214-225`), so the flag is either redundant
   ("operator") or unmatched; `approver_role` is matched only against a policy allowlist — no
   approver participates in the attest invocation. The real approver-vs-requester separation
   lives in the artifact-ip token checks (`3169-3171`) and the server's ledger-based
   self-approval refusal (`lib.rs:2650-2680`).
3. The server never learns or stores a "human principal" as such; the human exists as an
   `actor_id` string bound to a uid in `server.yaml` or reached via the gateway allowlist. There
   is no cryptographic human identity anywhere in the sea-int code read this session (WebAuthn /
   `idt1.` / `device:<id>` of issue #141 are specified only in the issue text; "not verified" as
   implemented in these two repos).
4. `wbs1.` is Workbench-internal only; SEA-Forge has no token a Workbench can present. The only
   credential-shaped SEA mechanism is the single-use, one-request-digest private connection
   (`workload_connection.rs`), and its module doc states deployment must prevent descriptor
   theft: "this module does not isolate same-UID hosts" (`workload_connection.rs:5`).
5. CWB's own guard refuses agent approvals ("Only a direct human operator may resolve a SEA-Forge
   approval", `governance.ts:96`), but that guard runs inside the same Workbench process that
   also supplies the `on_behalf_of` operator identity (`governance.ts:100`); on the SEA side the
   protection is that the connection uid must be the gateway uid and the target binding must
   declare the operator role. Issue #138's "agent-spawned processes cannot forge on_behalf_of
   human approvals" remains an acceptance criterion of an OPEN issue.
6. SEA's `horizon` hits are a case-view method (`case.get_horizon`), unrelated to the Horizon
   product of the issues and the digest; the two vocabularies share only the word.
7. The two `.sea` models use `Operator` for opposite parties (human in SEA, agent in CWB), which
   is visible in the models themselves but easy to miss in cross-repo reading.
