# Goldfish report: egm-codebase-details (Observability and Operational SRE Debuggability)

Date: 2026-12-03. Mode: BRAINSTORM. Dispatched directly from the main context because this
harness cannot nest subagents. Fresh context; persona
`/home/sprime01/projects/elephant-goldfish-model/agents/codebase_details.md`. Report text as
returned, unchanged. The lead investigator's reconciliation is in `review-record.md`.

---

**What the code has today, before requiring more.** Correlation is Horizon-local only. Panel records carry `owner_key` and `expectedVersion` (`hz-int/src/capabilities/panel-records.ts:30,57`); conversation rows carry `panel_id`, `agent_name`, `case_id` (`hz-int/src/app.ts:2510-2514`, branch `integration/cognitiveos-108` @ `14be523`). No `traceparent` or `trace_id` exists anywhere in Horizon or Workbench sources (grep over `hz-int/src` and `cwb-int/src` at the pinned revisions returns nothing); sea-forge-server disables span capture (`sea-int/crates/sea-forge-server/src/main.rs:34-35`, branch @ `9bce7acd`); #142 is entirely unchecked (`/tmp/egm-artifact-research/issues/142.md:14-17`). SEA-Forge ledger registration records do carry `owner`, `source_run_ids`, `case_id` (H14.1, `lib.rs:98-121`), but no producer writes them outside tests (H14.2).

**1. Severity: Blocker. Dimension: Observability & Operational SRE Debuggability.**
Operational Risk: A refused or lost edit is invisible as one event. Today the same failure surfaces as desk refusal prose, a Horizon-store record, a future Workbench 409, nothing at all in a native editor, and per-run evidence JSONL, with no shared identifier. The planned key `(trace_id, case_id, assignment_id, world_ref)` (#142) covers the Workshop adapter, server authority and SFWP logs, and sxr observations; it does not cover the records A2, A3 and A6 create. Horizon-store records are outside T6's acceptance criteria (`issues/142.md:14-17`).
Mitigation Requirement: The concepts brief must name the correlation key carried by every new record and refusal event in A2, A3 and A6, and state that Horizon-store records carry it independently of T6, not only at the Workshop boundary.

**2. Severity: Blocker. Dimension: Observability & Operational SRE Debuggability.**
Operational Risk: "Who changed this revision and on whose behalf" is unanswerable at 3 AM in three of the four write paths. The panel record keeps only the first publishing key (`panels-model.ts:26-27`); there is no per-update actor. The conversation log is best-effort by design, "Never fails the move it describes" (`app.ts:3199-3208`), so attribution rows can be missing exactly during an incident. Uncommitted files have no attribution (synthesis section 6 concedes this). A6 leaves "what stands in for `run_id` when a person wrote the file" undecided, so `source_run_ids` is an unfillable field for human edits.
Mitigation Requirement: Every content write (person, agent, externally detected) appends actor, on-behalf-of principal, and prior and new digest to a durable per-artifact history. A6 must settle person-authored attribution before increment C.

**3. Severity: Major. Dimension: Observability & Operational SRE Debuggability.**
Operational Risk: A registration that does not match the file is detected only at registration time (`evidence.sha256 != descriptor.content_sha256` is an error, H14.1 `lib.rs:1400`). After registration nothing compares the registered digest to the file at the handle; a path handle stays stable while content moves on, so consumers have no freshness check. DomainForge's recompute-and-compare `verify_identity` (H15) is an existing pattern, unused here.
Mitigation Requirement: A verify operation beside the A6 verb that recomputes the digest at the handle and compares it to the registration record, plus digest-on-open checks in A3.

**4. Severity: Major. Dimension: Observability & Operational SRE Debuggability.**
Operational Risk: Invariant 11 and A3's acceptance require "changed outside GodSpeed, digest A to B", which presupposes a durable last-seen digest. No store, scope, or first-open behavior is specified, and it is unstated whether an agent-run read updates it. Without this, the native-editor leg of edit tracing is undetectable.
Mitigation Requirement: Name the store and scope of last-seen digests, the update rule, and the first-open behavior, in A3.

**5. Severity: Major. Dimension: Observability & Operational SRE Debuggability.**
Operational Risk: Stale or proliferating panels have a cap but no signal. `MAX_OPEN_PANELS = 8` (H9.4) enforces a bound; it reports nothing. HC6 (lifetime) is deferred, and A1's rule that an agent removes its own unpinned panel first is self-discipline with no telemetry to verify compliance or detect a publish-and-remove loop.
Mitigation Requirement: Per-desk counters (publishes, removals, ownership refusals, age of unanswered panels) and an operator-visible staleness indicator before A1 ships.

**6. Severity: Major. Dimension: Observability & Operational SRE Debuggability.**
Operational Risk: The audit trail is best-effort. A failed conversation-row write is logged only by error kind to console (`app.ts:3203-3206`), and `deskSaveNote` classifies version conflicts by regex over error text (`app.ts:3248`). Refusal events, the exact events triage needs, are the least durable records in the system.
Mitigation Requirement: Refusal events durable or counted as metrics; structured refusal codes on all A2 and A3 write paths instead of prose.

**7. Severity: Major. Dimension: Observability & Operational SRE Debuggability.**
Operational Risk: Recovery (journey 7) is untriageable: a crash between A3's atomic rename and the record write has no reconciliation rule, stream replay is #143 (no code), and the store cutover is #139 (no code, H11.6).
Mitigation Requirement: A3 must define the ordering and the idempotent re-detection on open that reconciles a file written without its record.

**8. Severity: Major. Dimension: Observability & Operational SRE Debuggability.**
Operational Risk: The package defines no actionable signal anywhere. The convergence ledger's evidence column holds correctness tests only (HZ-10's traceparent aside); no metric, alert or dashboard exists for the artifact path, so success by journeys is unverifiable in operation.
Mitigation Requirement: The concepts brief must define the minimal signal set: stale-digest refusals, registration evidence mismatches, external-change detections, panel churn per agent, lost conversation rows.

**9. Severity: Nit. Dimension: Observability & Operational SRE Debuggability.**
Operational Risk: The only registration door today, the CLI, also disables span capture (`sea-int/crates/sea-forge-cli/src/main.rs:1028-1029`), so P3 registrations emit no trace context until A6's server verb exists.
Mitigation Requirement: Carry T6's four-tuple into the CLI door too, or state it is out of scope until A6.

**10. Severity: Nit. Dimension: Observability.**
Observation: the reviewer verified the package's observability-related code claims against the pinned worktrees and found no false statements: no `traceparent` in Horizon (synthesis 1.8 correct), Workbench file access read-only (H11.4 correct), T6 unbuilt (correct). The defect is omission, not misstatement.

**Strongest counter-argument.** The FeatureConcept makes Project files the canonical working artifact while declining to extend every store that already attributes writes. Outside Git commits, a file has no actor, no delegation and no change record; the concept's own counter-argument section admits that until commit, "who changed this" is known only for changes made through GodSpeed. The compensation, invariants 10 and 11, depends on an unbuilt ticket (#142), an unspecified store (last-seen digests), and a log design that drops rows under failure (`app.ts:3199-3208`). The hypothesis thus trades the environment's strongest triage property, write-path attribution in governed stores, for continuity with the one medium that has none, and defers the repair to tickets this concept does not own. Evidence that would overturn it: a demonstration that a file edited concurrently by a native editor and an agent run can be fully attributed and ordered after the fact without Git, specifically, last-seen-digest state surviving across Horizon, Workbench and an agent run, with the #142 four-tuple present in all four logs, showing the compensation holds in practice and the window of unattributable change is short.
