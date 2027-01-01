# Subsystem: Authority and Policy

> **One deterministic decision engine for CLI, server, and protected Workbench actions.**
> Governed crate: `sea-forge-authority`

---

## 1. Purpose

The authority engine answers one question before workload effects: may this actor perform this exact action in this context? It evaluates the action against a loaded policy bundle, combines any semantic candidate verdicts, and returns a decision. Only an `Allow` decision can be turned into an `ActionGrant`, and only the runtime can consume a grant to spawn a process.

The engine is deliberately synchronous and deterministic. It has no network client, no async runtime, and no clock-dependent branching except the recorded timestamp and grant expiry.

---

## 2. Responsibilities

* Match an `AuthorityAction`, actor, and context against policy rules.
* Apply policy surface gates for external APIs, Git commits, and GitHub pull requests.
* Combine the local disposition with candidate verdicts from DomainForge and optionally OPA.
* Enforce role permissions and separation-of-duties rules.
* Produce an `AuthorityDecision` with reasons, evidence references, boundaries, and compensating controls.
* Mint a move-only `ActionGrant` from a committed `Allow` decision.

It does not spawn processes, enforce jails, settle outcomes, or authenticate users. Those belong to runtime, sandbox, settlement, and the server's identity layer.

---

## 3. The Decision Path

```mermaid
flowchart TB
    A["AuthorityAction + actor + binding + context"] --> B{"Surface gate"}
    B -->|Protected external API, Git, or PR| C["Deny or Escalate"]
    B -->|No gate| D{"First matching policy rule"}
    D -->|None| E["Deny with default_deny"]
    D -->|Match| F{"Role permission and SoD"}
    F -->|Missing permission| G["Deny"]
    F -->|Approval or SoD required| H["Escalate"]
    F -->|Clear| I["Rule verdict"]
    I --> J{"Candidate verdicts"}
    J --> K["Resolve: strongest restrictive outcome"]
    K --> L["AuthorityDecision"]
    L -->|Allow| M["ActionGrant"]
    L -->|Deny or Escalate| N["No grant"]
```

Surface gates run before ordinary rule matching. For example, an external API host outside `policy_surfaces.external_api.allow_hosts` is escalated if it is a known host, denied if it is unknown. A protected Git path is denied regardless of a matching allow rule.

Ordinary rules are evaluated with `find`, so the **first matching rule wins**. This is not a deny-overrides precedence. A broad allow placed before a narrow deny will allow. Policy authors must order rules deliberately and test them.

A matching rule can still be denied by a missing role permission and escalated by `requires_approval` or a separation-of-duties rule. With no matching rule, the result is `Deny` with reason `default_deny`.

---

## 4. Core Types

### `ActionGrant`

```rust
pub struct ActionGrant {
    action: AuthorityAction,
    run_id: String,
    plan_item_id: String,
    workspace_root: PathBuf,
    artifacts_root: Option<PathBuf>,
    timeout_secs: Option<u64>,
    env_keys: BTreeSet<String>,
    _assurance_ref: Option<String>,
    sandbox_class: String,
    boundaries: BTreeMap<String, Vec<String>>,
    compensating_controls: Vec<String>,
    expires_at: DateTime<Utc>,
    memory_scope: Option<String>,
    _resolved_executable: Option<PathBuf>,
    action_hash: String,
    committed_decision: CommittedRecordRef,
}
```

The grant is not `Clone`, `Copy`, `Serialize`, or `Deserialize`. It carries:

* the exact action and its canonical hash;
* the run, case item, workspace, and artifact roots;
* timeout, environment keys, sandbox class, and boundaries;
* compensating controls and expiry;
* the committed decision reference;
* the canonical executable path resolved at decision time.

The reference to the committed decision matters: a grant cannot be minted from an uncommitted decision.

### `AuthorityEvaluation`

The input context includes actor, `IdentityBinding`, run and case identity, sequence, action, workspace root, evidence references, artifact root, timeout, environment keys, optional DomainForge candidate, optional OPA candidate, and an optional plan-item environment.

### `GovernanceDisposition` and `Verdict`

`Verdict` is the enforced decision: `Allow`, `Deny`, or `Escalate`. `GovernanceDisposition` adds `Boundary` and `Degraded` for resolution and reporting. `Degraded` only survives resolution when `allow_degraded` is set and compensating controls are present; otherwise it becomes `Deny`.

---

## 5. Executable Identity

The engine records the canonical path of `argv[0]` in the grant. The runtime re-resolves `argv[0]` immediately before spawn and requires exact canonical-path equality with that recorded path.

There is no stored SHA-256 of the executable in the grant and no hash comparison at spawn. A binary replaced at the same path between decision and spawn is not detected by this check. Artifact SHA-256 values are evidence about outputs, not executable identity. Do not describe this as TOCTOU-proof binary hashing.

---

## 5a. Execution Profile Binding (`execution_profile`)

A `cognate_capability` allow can be bound to one execution profile: the stable part of how a contained
process will be launched. The policy author lists the permitted execution-profile digests; the requester
claims the one it intends to use; the decision records which one matched.

* **Rule.** A `cognate_capability` rule may carry the boundary dimension `execution_profile`: 1 to 8
  distinct values, each `sha256:` plus 64 lowercase hex digits. The bundle loader refuses the dimension on
  any other operation kind, on a rule that is not `verdict: allow` with `disposition: boundary`, and any
  empty, malformed or duplicated value.
* **Request.** The CEP request carries `claims.execution_profile_digest`. SEA-Forge does not know how the host
  computes it. The host defines the execution profile (launcher and executable digests, restriction spec,
  flag template, mount roles, environment names) and hashes it. This digest is stable across launches, so it
  can be a policy value. The per-launch plan digest (run ids, workspace inode, per-port environment HMACs)
  can never be one and is not what SEA binds.
* **Matching.** A rule with `execution_profile` matches only when the claimed digest is well formed and
  equal to one of its values. A request is *governed* when some profile rule would match it but for the
  digest (same role, subject, resource, exposure). A governed request can be allowed only by a profile rule
  whose digests include the claim: allow rules without a profile are skipped for it, whatever their order,
  while an earlier deny or escalate rule still applies. If nothing matches, the decision is `deny` with
  reason code `execution_profile_mismatch` (a missing or malformed claim included). Resources that no
  profile rule governs are decided as before.
* **Decision.** The allow is a `boundary` decision whose `boundary_constraints.execution_profile` holds only
  the matched digest, not the rule's list. The envelope exports it as a constraint of type
  `execution_profile` whose description is that digest. The claims are echoed into the committed
  `authority_decision` record, so the ledger shows what was asked. Approval floors, escalation, and
  world-transition rules are unchanged; an escalation exports no constraints.

* **Approvals.** An approval on a profile rule is bound to the digest of the request that was escalated.
  Revalidation succeeds only when its `claims.execution_profile_digest` equals the escalated one (both absent also
  counts as equal); otherwise it is refused and the approval is not consumed. The approved allow is a
  `boundary` decision carrying that one digest, and the envelope exports it.
* **Scope.** Governance is per rule scope. A profile rule limited by `subjects`, `resources` or exposure does
  not govern requests outside that scope, so such a request can fall through to a broader allow whose
  decision carries no `execution_profile` constraint. The Workbench host must therefore refuse any spawn
  whose decision lacks an exact `execution_profile` constraint; a broad allow can never authorize a contained
  spawn. Reason code `execution_profile_mismatch` is emitted only when a profile rule applied to the request
  and the digest missed; unrelated denies keep `default_deny`.
* **Hashing.** The digest list is hashed with the bundle in the order the policy author wrote it; it is not
  re-sorted, so reordering a list changes the bundle hash.

What this proves: the committed decision says that, under this policy bundle, SEA-Forge allowed a request
that claimed exactly this digest. What it does not prove: SEA-Forge never sees the launch plan, so the host
must recompute the execution-profile digest, compare it with the digest in the decision envelope, check that
the per-launch plan embeds it, and refuse on any difference before it spawns. There is no read-back verb for a decision by id, so the host
compares against the envelope it received; one-shot use and the five-minute expiry apply to grants minted
from `ActionGrant`, not to this CEP envelope.

## 6. Ledger Commitments

Before execution, the CLI commits:

1. `authority_request`, carrying the actor, action, and context.
2. `authority_decision`, carrying the verdict, matched rule, reasons, policy bundle hash, action hash, and identity binding hash.
3. `authority_evidence`, when evidence is prepared for the decision.

### The `authority_preview` verb (SFWP, #111)

`authority_preview` is a read-only SFWP verb that answers what `authority_request` would decide now, for the same envelope and the same verified caller. It is **not an authority claim**: no verb accepts a preview as authority input, and the real decision is still made and recorded by `authority_request`.

- **Request.** `{"verb": "authority_preview", "envelope": <authority_request envelope>, "require_hardened": false}`, with the same actor (and optional `on_behalf_of`) block as `authority_request`. There is no `request_id`: nothing is recorded, so nothing is replayed, and a stray `request_id` binds no admission claim.
- **Response.** `{"authority_preview": {"outcome": "would_allow" | "would_deny" | "requires_approval" | "indeterminate", "reasons": [<stable codes>], "authority_claim": false, "committed": false}}`.
- **Dispositions.** `would_allow` only for an unconditional allow that a fresh evaluation still supports; boundary and degraded dispositions are `indeterminate` because their constraints are not shown. `would_deny` is a deny. `requires_approval` is an approvable escalation. An approval-bearing request, an unknown world, a malformed envelope or lineage, an unreadable or unverifiable ledger or hold stream, a decision recorded for another actor or that a fresh evaluation no longer supports, and any other failure are `indeterminate`, never `would_allow`.
- **Read-only on the authority ledger.** No authority-ledger entry, no directory creation, no `issued_decisions` entry on the live engine, no approval use. Transport authentication is still audited for every protected verb by design, so a delegated preview appends its delegation audit record; a preview over a direct verified socket appends nothing.
- **Identity.** The identity gate is the one `authority_request` uses: a missing verified identity is `identity_required`, and a disabled cell is `cep_authority_disabled`. The outcome is revealed to the verified actor only.
- **Workload connections.** A workload-authenticated connection is refused with `authority_preview_refused_for_workload` before its single-use grant is consumed, so the grant stays usable for a real request. Direct and delegated actors are the intended callers.
- **Older servers.** An older server answers `unknown verb`; clients treat that as `indeterminate`.


`authority.json` is a materialized view of the run's committed decisions. `authority/decisions.jsonl` and `authority/active-policy.json` are rebuildable mirrors, not source truth.

---

## 5b. Device Enrolment (`device_enrollment`)

A desk asks with this operation kind before it enrols a device, such as a phone, that can then act for a person.

* **A kind of its own.** A rule for `cognate_capability` or `cognate_action` never matches it, however broad the
  rule is. Without a rule for it the answer is a deny.
* **Rule.** An allow rule names `subjects` and `resources` and carries no other condition. The bundle loader refuses one
  that leaves either out, and one with any further field (an approval, controls, constraints, a disposition, an
  expiry), because the desk is told only yes or no and could not carry a condition out.
* **Request.** The CEP request carries `claims.operation_digest`, `sha256:` plus 64 lowercase hex digits over exactly
  what would be enrolled. A request without a well-formed digest is refused, so a decision is always about one device.
* **No approvals.** A rule allows or denies. A request that carries an approval is refused, because an approval is kept
  for an operation and a resource and would fit any other device. The person confirms the device at the desk's side.
* **Older servers.** A SEA-Forge that does not know the kind refuses the whole policy file that names it. Update
  the server before the policy.

```yaml
- name: my-phone
  verdict: allow
  actor_role: service
  operation_kind: device_enrollment
  subjects: ["actor:<tenant>/<operator>"]
  resources: ["horizon:desk"]
```

---

## 7. Invariants and Failure Modes

* **AUTH-01, authority before workload effects.** No child process and no workload payload without `Allow`. Control-plane directories for an intent run are created before evaluation; that exception is documented in [Architecture](../architecture.md).
* **AUTH-02, one fabric.** CLI, server, and protected paths use the same engine and vocabulary.
* **Fail closed.** No matching rule denies. Missing signing material for required assurance denies. An unresolved identity fails.
* **First match wins.** Rule order is part of policy behavior, not a cosmetic detail.
* **No silent fallback.** A configured candidate engine that is required and unavailable must not be treated as `Allow`.

---

## 8. Source Trail

* [`crates/sea-forge-authority/src/lib.rs`](../../crates/sea-forge-authority/src/lib.rs) — bundle, engine, `evaluate_at`, grant minting.
* [`crates/sea-forge-authority/src/cep.rs`](../../crates/sea-forge-authority/src/cep.rs) — CEP authority transitions.
* [`crates/sea-forge-core/src/types.rs`](../../crates/sea-forge-core/src/types.rs) — `AuthorityRequest`, `AuthorityDecision`, `IdentityBinding`, `Verdict`.
* [`crates/sea-forge-authority/tests/conformance_m0_authority.rs`](../../crates/sea-forge-authority/tests/conformance_m0_authority.rs) — authority conformance.
* [`crates/sea-forge-authority/tests/policy_yaml_strictness.rs`](../../crates/sea-forge-authority/tests/policy_yaml_strictness.rs) — strict policy parsing.
* [`docs/decisions/ADR-017-execution-profile-boundary.md`](../decisions/ADR-017-execution-profile-boundary.md) — the `execution_profile` decision.
