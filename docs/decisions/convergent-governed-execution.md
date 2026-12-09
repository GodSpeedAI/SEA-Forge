# ADR: Convergent governed execution — bind the approved criterion at allow

Status: accepted, 2026-12-09 (convergent governed execution, ticket #210; settlement-side criterion decision added by ticket #212). Additive under ADR-018.

## Context

A consequential operation on a Workbench Task is decided today by a CEP `authority_request` that names an
operation but not the approved Task criterion it is meant to satisfy. The allow records the settlement
criteria in force and any frozen contract, but nothing ties the operation to one approved criterion
revision, so a later settlement cannot tell which criterion the attempt was admitted to satisfy, and an
unapproved or mismatched criterion can reach authority. The Task criterion's approval lives in Workbench;
SEA Forge owns admission and settlement. The evidence-chain contracts froze the cross-language shapes
(`cge.admission-binding.v1`, `cge.criterion-decision.v1`) in #203; #210 binds them at allow.

## Decision

Bind the approved criterion to the allow, additively, reusing the existing criteria- and contract-binding
seam and changing no existing record.

* **One carrier.** When a Workbench request is on the evidence-eligible path, it carries the **admission
  binding** (`cge.admission-binding.v1`) under `extensions.godspeed.authority_request.admission_binding`:
  workspace, Task and criterion references, approval reference, criterion and instrument digests, admitted
  invocation and attempt, authenticated principal and governing context. A request that carries none is
  unchanged.
* **Validate before effects.** Before the allow stands, SEA Forge validates the binding against the frozen
  contract, checks that its `principal` is the authenticated caller, and resolves its `approval_ref` to a
  committed, approved approval for the operation. The decider owns these checks; the caller cannot pick a
  different Task, criterion or approval after the request.
* **Record beside the existing bindings.** An allow records `criterion-binding:<sha256>` in the decision's
  policy references, beside `settlement-criteria:<sha256>` and `contract:<sha256>`, and the decision
  envelope exposes the binding it recorded.
* **Refuse before any governed effect.** A missing, mismatched or unapproved required binding, or a
  principal that is not the caller, is a committed deny with a distinct reason
  (`admission_binding_invalid`, `admission_binding_principal_mismatch`, `admission_binding_unapproved`),
  and nothing but that refusal is appended.
* **Settlement keeps the scope.** A criterion digest that changes after the allow makes settlement refuse
  (`criterion_digest_mismatch`). The same operation identifier replays the recorded decision (with its
  binding); a retry is a fresh attempt and authority record in the same approved revision. A binding for one
  Task or criterion never authorises another.
* **Nothing else moves.** Operations without an admission binding, the existing no-criterion escalation and
  unrelated callers are unchanged. The minimal settlement receipt's export allowlist (ADR-016) is not
  extended: the criterion binding is not a receipt field.

The governing specification is updated in the same change (`.agents/specs/spec-full.md` §7.2.2).

### Settlement-side criterion decision (ticket #212)

Settlement now qualifies the observation and writes the criterion decision the allow-side binding made
possible, reusing the frozen `cge.criterion-decision.v1` shape rather than a new one.

* **One evaluator.** The criterion decision is evaluated in `sea-forge-settlement` (which already depends on
  `sea-forge-authority`), preserving the `settlement → authority → core` direction. The server passes it the
  admission binding the allow recorded and the observation's evidence chain; neither the settlement crate
  nor the decision record depends on the server.
* **A separate record.** The decision is persisted in the existing settlement ledger under its own record
  kind, linked to the operation receipts and the qualifying observation. The minimal settlement receipt
  (ADR-016) is unchanged and its export allowlist is not extended.
* **Fail closed.** A fully linked observation with an agreeing completed check is `accepted`; a completed
  check that disagrees is `contradicted`; a failed execution is `failed`; an incomplete check is
  `inconclusive`. Every broken link (missing containment showing, stale evidence, mismatched instrument,
  unsupported producer, missing verifier, attempt mismatch) is an unsettled decision with a distinct reason
  and no accepted decision. Exit zero, a completed status or a partial attestation alone settles nothing.
* **Idempotent per attempt.** The commitment is keyed on the attempt, so a restart or a duplicate delivery
  preserves one logical decision and a conflicting re-evaluation is refused. An operation with no admission
  binding writes no criterion decision; it remains inspectable.

The governing specification records it in `.agents/specs/spec-full.md` §7.2.3.

## Consequences

- An evidence-eligible operation is admitted against one approved criterion revision, and the allow names
  it, so verification and settlement can join on the same criterion.
- SEA Forge validates what it can see: the frozen shape, the authenticated principal and a real approved
  approval. The approved snapshot bytes live in Workbench; SEA Forge binds the digest the admission
  binding presents and refuses a source that disagrees with the criterion reference.
- The settlement-side criterion decision (#212) and the run-view projection (#216) build on this binding;
  they are separate records and do not extend the receipt.
- Operations that never carry an admission binding keep their bytes and behaviour, so existing ledgers and
  callers are unaffected.
