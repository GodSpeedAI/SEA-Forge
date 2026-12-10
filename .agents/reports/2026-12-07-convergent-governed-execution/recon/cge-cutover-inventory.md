# CGE cutover inventory — fingerprint epochs + event standing (distilled)

> Distilled 2026-12-10 from the Round-10 inventory lane's report (original
> `/tmp/opencode/cge-cutover-inventory.md` lost in a server restart). Findings
> implemented by Cognate PR #128 (Q50/Q51); WP-23 audit verdict in §3.

## 1. Fingerprint epoch (chosen mechanism: scope namespace + existence guard)

- Only the bound-`run.start` fingerprint was affected by #124
  (`canonicalApprovedBinding` term, `service.ts:191-195` on 0.18.0); cancel /
  updateState / thread / observe fingerprints untouched.
- No read-only idempotency lookup existed (`DurableStore` commit-only), so
  `getIdempotency?` was added (events types + memory/sqlite/postgres +
  conformance kit).
- Bound starts commit under `${tenant}:${actor}:run.start.v2`; existence-only
  cross-scope guard → typed `failed_precondition` /
  `legacy_idempotency_replay_rejected`; stores lacking the lookup fail closed.
- Rejected: stored epoch field (disproportionate migrations for one callsite);
  fingerprint-input tag (stored fingerprint is opaque sha256 — distinguishing
  legacy would require forbidden dual matching). Downstream (SEA
  `commit_typed_once` per attempt, Workbench receipt pin) needs no wire epoch.

## 2. Standing classification

| Class | Event types | Action taken (#128) |
|---|---|---|
| Already `enforcement` | `run.started`, `assignment.*`, service `state.changed` ×3, `run.cancelled`, terminals, `erasure.recorded` ×3 stores | Keep |
| Stamp `enforcement` at owner | modern `rlm.*` (12) at `buildControlEvents`; continuation opened/resumed/cancelled/expired/blocked/redacted | Stamped |
| Observational | `observation.recorded` | `standing: "observation"` at emission |
| `claim` by design | agent thread `state.changed`, refused-establishment seam events | Keep (evidence-only via `record()`) |
| Obsolete emissions removed | `commitment.*` (service kept record/outbox-only), `continuation.failed`/`fail()`, RLM legacy import/release (new legacy-parent starts refuse typed; historical rows still fold) | Removed |

## 3. WP-23 audit verdict

No operation on Cognate main required `verified_assignment` (optional
`RecordRef`, shape-checked only when present; SEA mirror likewise). Absent ⇒
proceeds; malformed/unqualified ⇒ refused. Nothing substituted unverified
assignment metadata for verified admission; the dependency remains the host
resolver's deferred input (Q52).
