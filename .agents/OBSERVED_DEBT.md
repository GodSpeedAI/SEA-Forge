# Observed Debt

## Open: Security acceptance v1 exposes workload identity and settlement trust gaps

- Observed: 2026-10-16.
- Evidence: `.agents/evidence/security-v1/initial-executable/results.json` and
  `tests/security-v1/BASELINE.md`; actual same-connection actor substitution
  changed the protected approval journal to `resolved_by=operator_b`. An actual
  filesystem write returned EACCES and preserved the original digest, while the
  public operational settlement API accepted the caller's success observation.
- Impact: the new SEC-01 and SEC-12 behavioral obligations are SECURITY-RED.
  Native PostgreSQL and MCP probes are blocked on prerequisites; broader
  credential, revocation, exposure and delegation obligations lack integrated
  observations and cannot be represented as passing security controls.
- Next move: satisfy the frozen observable obligations in
  `tests/security-v1/HANDOFF.md` without modifying v1; add separately versioned
  supplementary coverage for the explicitly inventoried harness gaps.
- Scope: this phase is contract/tests/fixtures/evidence only; production
  security mechanisms must not be implemented to make the baseline green.

## Open: The runtime has a reserved TCP-port grant path that policy cannot express

- Observed: 2026-10-23.
- Evidence: `crates/sea-forge-authority/src/lib.rs` defines
  `ActionGrant::network_tcp_ports` and `NetworkPosture::from_granted_ports`
  consumes it, but the same file's `PolicyRule` validation rejects any
  `boundary_constraints` key outside a fixed allowlist that does not include
  `network`. A minimal policy containing `boundary_constraints: { network: [] }`
  fails to load with `schema_error: unsupported boundary dimension`; removing
  that dimension loads and the demo run settles accepted.
- Impact: the runtime contains a deliberate fail-narrow projection for TCP
  ports, but no policy author can reach it in schema `0.1`. Documentation must
  describe the path as reserved, and any future networked workload has no
  honest policy surface.
- Next move: either add `network` to the accepted boundary dimensions with a
  strict numeric-port validator and a policy-schema version bump, or remove the
  dead projection until the surface is deliberately designed.
- Scope: discovered during docs reconciliation; changing the policy schema is
  a public contract change requiring its own spec, tests, and review.

Record concrete debt, gaps, risks, or defects found while working but outside
the current task. Each entry needs evidence, impact, and a next move. Remove an
entry when resolved; do not use this file as a backlog of ideas.

<!-- Entry format:
## Open: Short problem statement
- Observed: YYYY-MM-DD
- Evidence: file, line, command, or failing proof
- Impact: concrete cost or risk
- Next move: smallest credible resolution
- Scope: why it was not fixed in the discovering task
-->

## Open: Unbounded whole-file reads remain in sea-forge-server beyond SUP-09c's audited sites

- Observed: 2026-08-15
- Evidence: while capping the audit's named view-read sites (SUP-09c), a
  `rg "fs::read|read_to_string"` sweep of the same crate found more unbounded
  whole-file reads: `sfwp/correlation.rs:278` (runtime state under a run dir),
  `sfwp/assets.rs:155`, `sfwp/case.rs:157` (template/config reads), `lib.rs:329`
  and `lib.rs:427` plus `case_dispatch.rs:49` (plan files), `delegation.rs:1384`
  (canonical transcript bytes), `transcript_seal.rs:96/103` (sealed key and
  ciphertext). The SUP-09c caps landed only in `sfwp/mod.rs`
  (`MAX_RECORD_BYTES`/`MAX_JOURNAL_BYTES` via `size_within_cap`) and its view
  consumers.
- Impact: same allocation-amplification class as SUP-09c for whichever of
  these paths read child-inflatable runtime files (notably `correlation.rs`
  and `delegation.rs`); the config/template readers are lower risk but
  unbounded all the same.
- Next move: extend the `size_within_cap` guard to the runtime-file readers
  first (`correlation.rs`, `delegation.rs`, `transcript_seal.rs`), then decide
  per-site for operator-config readers whether a cap or a documented trust
  boundary is the honest answer.
- Scope: the audit remediation plan scopes SUP-09c to its five enumerated
  sites; sweeping the rest of the crate is new surface belonging to the
  hardening sweep (Batch 9) rather than this slice.

## Open: Authoring status pill keeps "Preflight passed" in the stale state

- Observed: 2026-08-15
- Evidence: `workbench/apps/desktop/src/pages/CaseCreationWorkbench.tsx`'s
  pill label ternary tests `preflight?.ok` before `state === "rejected_as_stale"`,
  so after a successful preflight the pill reads "Preflight passed" even while
  the machine is `rejected_as_stale` (alert and "Re-run preflight" button do
  render correctly). Confirmed live in the agent-browser journey evidence
  (`.agents/reports/2026-08-15-case-authoring-agent-browser-e2e/
  journey7-rejected-as-stale.png`).
- Impact: the pill understates the stale rejection — the operator's most
  glanceable status element contradicts the alert beside it.
- Next move: order the label/variant ternaries by machine state first
  (`rejected_as_stale` → "Rejected as stale"/blocked, then `preflight?.ok`),
  and pin it in `CaseCreationWorkbench.test.tsx`.
- Scope: the e2e-debt slice this was found in covers evidence harness work;
  changing component render logic with its component test belongs to its own
  focused change.

## Open: Playwright readiness fixtures fail the current ReadinessView contract

- Observed: 2026-08-15
- Evidence: `workbench/apps/desktop/e2e/tauriMock.ts`'s
  `degradedReadinessView()` omits `next_lawful_action`, which the generated
  `ReadinessItem` schema now requires (`contracts/schema/
  ReadinessItem.schema.json` required list). Validated directly:
  `validateReadinessView(readyReadinessView())` fails with
  "must have required property 'next_lawful_action'" per item, so
  `fetchReadiness` throws and the page renders "Readiness projection
  unavailable" — the ready/degraded journeys the specs assert cannot pass
  as written.
- Impact: the mocked Playwright readiness suite is red (or would be, next
  run) against the current contracts; anyone trusting it for renderer
  regression evidence gets a fail-closed page instead of the fixture view.
- Next move: add `next_lawful_action` to the fixture items and re-run
  `bunx playwright test e2e/readiness.spec.ts`; consider having the suite
  validate fixtures against the generated AJV validators so schema drift
  fails loudly at the fixture, not as a wrong-page assertion.
- Scope: discovered while building the agent-browser mock's readiness
  fixture (which validated correctly); fixing the Playwright suite is its
  own change with its own verification run.

## Open: No visual-fidelity pass exists for the case-creation screen

- Observed: 2026-07-26
- Evidence: `.agents/specs/frontend/ui_kits/app/` has no `case-creation` or
  `case-authoring` reference page (checked: only `index.html` covering
  Readiness and the Operate-route shells exist). `CaseCreationWorkbench.tsx`
  was built to the wireframe/API-spec semantics only, styled with the same
  global panel/button classes the rest of the shell uses, with no mockup to
  diff pixel geometry against.
- Impact: the skill's design-fidelity workflow (§ "For any surface with a
  checked-in mockup, treat visual fidelity as part of the settlement") cannot
  be executed for this screen — there is no reference to render side by side.
- Next move: either author a `case-creation` static reference in
  `.agents/specs/frontend/ui_kits/app/` (design-system-skill work) before the
  next visual pass, or explicitly accept semantic-fidelity-only for this
  screen and drop it from the visual-fidelity checklist.
- Scope: authoring a new static mockup is `.agents/specs/frontend/SKILL.md`'s
  domain (design-system skill), not this implementation task's.

## Open: Static Workbench kit hides Operate-route CSS in reduced-motion media

- Observed: 2026-07-25
- Evidence: `.agents/specs/frontend/ui_kits/app/styles.css:998-1067` opens
  `@media (prefers-reduced-motion: reduce)` before the Operate-route variants
  and does not close it until after those selectors. In a normal-motion browser,
  `.asset-row` computes to `display: block` even though the source later declares
  a grid; the production browser regression now asserts `display: grid`.
- Impact: rendered reference routes appear compressed in the default browser
  mode, and a source-only fidelity pass can copy a media-query parsing defect
  instead of the intended route layouts.
- Next move: correct the brace boundary in a dedicated frontend-spec revision,
  then recapture normal/reduced-motion reference screenshots and update the
  source-projection contract deliberately.
- Scope: this slice preserves the checked-in reference byte-for-byte and
  projects the intended route selectors through production CSS; editing
  preserved specification evidence is a separate review decision.

## Open: `spec-implementation-audit.md` Thoth-governance finding is stale

- Observed: 2026-07-24
- Evidence: `.agents/reports/2026-07-22-spec-implementation-audit.md` §3
  finding 2 states Thoth `ask` "bypasses governance and leaves no required
  chain." Direct inspection during SFWP grounding
  (`.agents/reports/2026-07-24-sfwp-grounding.md`, thoth family) found
  `sea_forge_thoth::service::ask` (`crates/sea-forge-thoth/src/service.rs:258-350`)
  already commits `self_disclosure_question`, `self_disclosure_plan`, decision,
  and answer to the `thoth-asks` ledger stream before returning.
- Impact: a future reader trusting the 2026-07-22 audit verbatim would
  over-distrust an already-governed code path, or re-implement a fix that has
  already landed.
- Next move: re-verify the finding against `service.rs:258-350` and, if
  confirmed resolved, update or annotate the 2026-07-22 audit report.
- Scope: correcting a prior report is outside Task 1's grounding scope for the
  Workbench plan; filed here rather than edited in place.

## Open: `cell.migrate` naming collision with `sea_forge_cell::bundle` federation exchange

- Observed: 2026-07-24
- Evidence: `.agents/specs/frontend/sea-forge-workbench-api-spec-v0.1.md`
  Appendix A defines `cell.migrate` as "append a verified migration into a new
  or existing cell without rewriting prior history." The only existing
  cell-to-cell substrate is `sea_forge_cell::bundle::{export,import}`
  (`crates/sea-forge-cell/src/bundle.rs:29,135`), explicitly documented
  (`bundle.rs:1`) as *federation* bundle export/import, whose import path
  never merges into local `capabilities.jsonl`.
- Impact: if a future implementer aliases or merges `cell.migrate` onto
  `bundle::export/import` for convenience, migration and federation-exchange
  semantics blur, risking silent evidence/history handling differences.
- Next move: when Task 1's plan successors implement the `cell` family, build
  `cell.migrate` as new, distinct surface (see grounding report decision:
  `add`) and do not alias it onto the bundle federation path.
- Scope: this is a caution for later implementation tasks, not a defect to
  fix during Task 1's grounding pass itself.

## Open: Workbench renderer has no backend bridge after the Tauri host removal

- Observed: 2026-10-13
- Evidence: the `src-tauri` desktop shell was removed (ADR-004 status update). Twelve non-test renderer modules under
  `workbench/apps/desktop/src/` still import `@tauri-apps/api/core` or `/event` (`invoke`/`listen`), for example
  `src/hooks/governedQuery.ts`, `src/hooks/useIdentity.ts`, `src/machines/caseAuthoringMachine.ts`. No HTTP or socket path exists.
- Impact: `invoke` has no native host to answer it, so the web app builds and unit-tests green but cannot load live data or run protected commands.
- Next move: replace the `invoke`/`listen` seam with a browser-reachable transport (for example a gateway over SFWP), then remove
  `@tauri-apps/api` from `workbench/apps/desktop/package.json`. The Playwright mock (`e2e/tauriMock.ts`) follows that seam.
- Scope: owner decision on the replacement transport; the removal itself did not rewrite frontend runtime code.

## Open: Historical frontend planning documents fail repository-wide diff whitespace checks

- Observed: 2026-07-24
- Evidence: `git diff --check 02ed18d..HEAD` reports trailing whitespace in
  `.agents/plans/DEV_PLAN_TEMPLATE.md` and several
  `.agents/specs/frontend/*.md` files; `git diff --check` for Task 19's own
  changes is clean.
- Impact: broad historical-range reviews produce noisy whitespace failures and
  can hide a new formatting defect in the same output.
- Next move: normalize only those documentation files in a dedicated
  formatting commit after confirming intentional Markdown hard breaks.
- Scope: the files are pre-existing committed frontend/planning work unrelated
  to Task 19's conformance claims; changing them would expand this closeout.

## Resolved (2026-07-26, Task 7): Host event-catch-up page cap is a separately hardcoded guess at the server's actual cap

**Fix.** `GET_RANGE_PAGE_CAP` was deleted rather than reconciled. The catch-up
drain in `workbench/apps/desktop/src-tauri/src/events.rs` now terminates on an
**empty** page instead of a short one, so the host encodes no assumption about
the server's page size at all — the duplication that could drift is gone rather
than documented. Cost is one extra round trip per reconnect.

A non-empty page that fails to advance the cursor would re-read forever, so that
case now returns a named error instead of spinning; a hung reconnect is harder
to diagnose than a reported one.

Proven by `catch_up_drains_until_a_page_is_empty_not_merely_short`
(`workbench/apps/desktop/src-tauri/tests/bridge.rs`), which scripts two
three-event pages before the empty one. Verified to have teeth: restoring the
short-page rule fails it with 3 of 6 events silently dropped.

Original entry follows.

## Open (superseded by the above): Host event-catch-up page cap is a separately hardcoded guess at the server's actual cap

- Observed: 2026-07-24
- Evidence: `crates/sea-forge-server/src/sfwp/events.rs` defines
  `EVENTS_REPLAY_CAP = 500` as the server's actual `events.get_range` page
  size when no `limit` is requested. `workbench/apps/desktop/src-tauri/src/events.rs`
  defines its own `GET_RANGE_PAGE_CAP = 256` as the threshold its catch-up
  loop uses to decide "backlog exhausted" (`count < GET_RANGE_PAGE_CAP`), and
  never sends an explicit `limit` on its `events_get_range` calls, so it is
  really comparing against the server's true 500-cap while assuming a smaller
  number.
- Impact: currently harmless because 256 < 500 — the host's check is
  conservative, so a backlog page between 256 and 499 events just costs one
  extra harmless round-trip before the loop correctly terminates on the next
  (short) page; no event is ever skipped. But the two constants live in
  separate Cargo workspaces with no shared source, so if a future change
  raises the host's assumed cap above the server's actual cap (or the two
  drift for any other reason), the same "conservative by construction"
  argument no longer holds and termination could become premature.
- Next move: either have the host always pass an explicit `limit` matching
  (or below) whatever the server advertises via `system.describe`/`get_schema`,
  or document the coupling with a comment linking the two constants by file:line
  so a future editor of either one notices the other. A generated-contracts
  entry for `EVENTS_REPLAY_CAP` itself (rather than a magic number on each
  side) would remove the duplication entirely.
- Scope: not a defect surfaced by Task 3's own gates (all pass); a robustness
  follow-up for whichever task next revisits the host's event-reconnect loop.

## Resolved (2026-07-26, Task 7): `scripts/check-agent-context.sh` is unrunnable on this branch

**Fix.** Converted CRLF → LF and restored the executable bit (git mode is now
`100755`). `./scripts/check-agent-context.sh` executes and emits its real
diagnostic rather than `env: 'sh\r': No such file or directory`, so
`just context-check` is a live gate again instead of a step every task worked
around.

Original entry follows.

## Open (superseded by the above): `scripts/check-agent-context.sh` is unrunnable on this branch

- Observed: 2026-07-25
- Evidence: the file is git-tracked as mode `100644` (non-executable;
  `git ls-files -s scripts/check-agent-context.sh`) and has CRLF line endings
  (`env: 'sh\r': No such file or directory` when invoked after `chmod +x`).
  `devbox run -- just check` calls it via the `context-check` recipe
  (`justfile:104`) and fails with exit 126/127 before reaching `fmt-check`,
  `lint`, or `test`. Neither issue was introduced by Task 5 (`git log -1 --
  scripts/check-agent-context.sh` shows the last change predates this work).
- Impact: `devbox run -- just check` — the composite gate the skill and
  `AGENTS.md` name as required before declaring any slice done — cannot run
  end-to-end on this branch. Task 5 worked around it by running `fmt-check`,
  `lint`, and `test` individually (all green); every other task on this branch
  since the file broke has presumably done the same or silently skipped
  `context-check`.
- Next move: fix the file's line endings (convert to LF) and restore the
  executable bit (`chmod +x` + commit), then confirm `just check` runs clean
  end-to-end again.
- Scope: unrelated to `readiness.get`/`ReadinessConsole`; fixing it would
  touch a file no reviewer would expect in this slice's diff.

## Open: Readiness Playwright journey never talks to a real `sea-forge-server`

- Observed: 2026-07-25
- Evidence: `workbench/apps/desktop/e2e/readiness.spec.ts` +
  `e2e/tauriMock.ts` mock `window.__TAURI_INTERNALS__` entirely (no native
  Tauri shell, no Unix-socket connection); `sfwp_query` resolves to a
  hardcoded `degradedReadinessView()` fixture. The plan's Task 5 Definition of
  Done reads "the journey passes against a real server on a temp root" — that
  requirement is met at the Rust level (`conformance_sfwp.rs`'s
  `readiness_get_*` tests boot a real server via `boot()`/`boot_with_endpoint()`
  on a temp root) but not by the Playwright journey itself.
- Impact: the e2e layer proves the React/query/component wiring is correct
  against a known-good fixture, but does not prove the full stack (real
  server → real Tauri host → real socket → renderer) together in one test.
  A regression in the Tauri bridge's actual wire serialization (as opposed to
  the mocked shape) would not be caught by this suite.
- Next move: a true end-to-end run needs either a packaged Tauri binary (OS
  windowing not available in this environment) or a browser-mode build of the
  desktop app pointed at a real `sea-forge-server` process via
  `SEA_FORGE_SOCKET`, with the mock swapped for a real IPC bridge. Worth
  revisiting once the Workbench has a CI environment that can launch a
  browser + a real server together.
- Scope: accepted as a disclosed, pragmatic scope reduction for Task 5 in this
  environment; flagged rather than silently presented as full e2e coverage.

## Resolved (2026-07-26, Task 7): Readiness event-invalidation is coarse (any `sfwp://event` invalidates every readiness view)

**Fix.** `workbench/apps/desktop/src/hooks/eventKinds.ts` names the three kinds
the server actually emits (`case.submitted`, `approval.approved`,
`approval.rejected`) and classifies them per surface. `useReadiness` now skips
frames known not to affect readiness; `useCases` and `useApprovals` use the same
taxonomy.

The narrowing is deliberately **asymmetric**: a kind is skipped only when known
irrelevant, and an *unrecognized* kind still invalidates. A future server event
therefore starts out over-invalidating (an extra read) rather than being
silently ignored (a stale render with no signal). The original entry's "once a
self-model event kind exists, narrow positively" plan was rejected for that
reason — an inclusion list fails closed on kinds it has never heard of.

The listener also reads `event?.payload` defensively: a throwing listener tears
down the whole subscription, so a malformed frame degrades to "invalidate
anyway" rather than to a dead stream.

Original entry follows.

## Open (superseded by the above): Readiness event-invalidation is coarse (any `sfwp://event` invalidates every readiness view)

- Observed: 2026-07-25
- Evidence: `workbench/apps/desktop/src/hooks/useReadiness.ts` invalidates
  `READINESS_QUERY_KEY` on receipt of any `sfwp://event` frame — there is no
  `self_model.changed`/`endpoint.updated`-style event kind anywhere in the
  server (verified by grep across `crates/sea-forge-server/src/sfwp/events.rs`
  and callers) to narrow against.
- Impact: harmless correctness-wise (over-invalidation just causes an extra
  refetch, never a stale render), but every case/run/approval event on a busy
  cell will also refetch readiness even when readiness genuinely didn't
  change, which won't scale well once event volume grows.
- Next move: once a self-model/endpoint-config change gets its own event
  `kind`, narrow the invalidation predicate in `useReadiness.ts` to match it.
- Scope: not fixable within Task 5 without inventing a server event taxonomy
  that doesn't exist yet — logged rather than silently narrowed by guessing.

## Open: `ReadinessView.recent_invalidations` has no real source and `overall: "stale"` is never derived

- Observed: 2026-07-25
- Evidence: `crates/sea-forge-server/src/sfwp/readiness.rs` ships
  `recent_invalidations` as an always-empty `Vec` and never constructs
  `OverallReadiness::Stale` — both are documented inline in the file's doc
  comments as intentional gaps (no cache/invalidation-record layer exists to
  source either honestly).
- Impact: the frontend correctly never implies these are populated (renders
  "No readiness invalidations recorded yet." rather than fabricating
  entries), but the spec's `ReadinessView` contract (which the frontend and
  any other future SFWP client will read) currently always has these two
  fields effectively dead, which a future consumer might not realize without
  reading this file.
- Next move: build a real invalidation-record source (likely tied to whatever
  emits the `self_model.changed`/`endpoint.updated` events from the item
  above) and a cache/freshness layer before deriving `stale` honestly.
- Scope: explicitly out of scope for Task 5 per the plan's own "ship the
  subset with explicit unknown sections" redesign-trigger guidance.

## Open: `kill_9_leaves_a_valid_jsonl_prefix_without_capability_corruption` fails on a loaded machine

- Observed: 2026-07-26
- Evidence: fails at `crates/sea-forge-cli/tests/lifecycle.rs:1147` with
  "command should start before kill timeout" on a baseline
  `cargo test --workspace --no-fail-fast` (517 passed, 1 failed) taken
  *before* any edit in the transport-hardening change, and reproducibly on a
  loaded WSL2 host. The assertion is a wall-clock startup deadline, not a
  governance property.
- Impact: the crash-durability proof this test exists to give (a `kill -9`
  leaves a valid JSONL prefix and uncorrupted capability memory) is not
  actually being exercised when the deadline trips first, so a real
  regression in that path could hide behind an assumed-flaky failure.
- Next move: replace the fixed startup deadline with a readiness signal from
  the child process (poll for the run directory or a first JSONL line) so the
  test waits on the condition it means rather than on elapsed time.
- Scope: pre-existing and in `sea-forge-cli`; out of scope for a change
  confined to `sea-forge-server` transport and `sea-forge-cell` bundle reads.
- **Re-confirmed 2026-07-26 (Task 7), with a differential measurement.** It
  failed again during a `cargo test --workspace` run on a loaded host. Because
  Task 7 touched `sea-forge-cli/src/approvals.rs`, "assumed flaky" was not good
  enough — the entry's own Impact paragraph warns that a real regression could
  hide behind that assumption. Measured instead: a clean `HEAD` worktree
  **passed** while the working tree **failed**, which initially read as a
  regression. Re-running both on an idle host resolved it: the working tree
  then passed **8/8 consecutive runs**, and the first "isolated" failure had in
  fact overlapped the tail of the workspace run. So the failure tracks host
  load, not the diff. Recording the method because the cheap conclusion
  ("known flake") and the correct one differed by one measurement, and the
  differential worktree check is what separated them.

## Open: accept-loop resilience has no executed test

- Observed: 2026-07-26
- Evidence: `crates/sea-forge-server/src/lib.rs` `run()` now logs and continues
  (with a 100ms backoff) instead of propagating a failed `accept()`, but
  `crates/sea-forge-server/tests/conformance_transport_hardening.rs` only
  covers the weaker testable property — that connection churn does not
  terminate the server. Neither `EMFILE`/`ENFILE` nor `ECONNABORTED` is
  portably reproducible from a test, so the resilience branch itself is
  verified by inspection only.
- Impact: a future edit could turn the `continue` back into a `?` and every
  test would still pass; the daemon would then exit on the first transient
  accept error under descriptor pressure.
- Next move: inject the listener behind a trait, or drive the process to its
  descriptor limit in an isolated integration test, if the branch is ever
  judged worth a real test.
- Scope: recorded rather than covered by a test that would not actually
  exercise the branch it claims to.

## Partly resolved (2026-07-26, Task 7): three workbench surfaces still render copied mockup data

**Resolved for `cases` and `inbox`.** `CasesPage` and `InboxPage` now resolve to
`CaseHorizonPage` and `ApprovalInboxPage`, which read `case.list` /
`case.get_overview` / `case.get_horizon` and `approval.list` — all five methods
implemented this pass in `crates/sea-forge-server/src/sfwp/case_views.rs` and
`sfwp/approvals.rs`, with 13 conformance tests. The horizon renders execution
and settlement as separate pills sourced from disjoint server-side enums, so a
completed command can no longer read as accepted work.

**Still open for `thoth`, `assets`, and `domain models`** — see the original
entry below; `thoth.ask` still has no response contract, and `asset.list` /
`domain_model.list` have no SFWP method at all.

- Observed: 2026-07-26
- Evidence: `workbench/apps/desktop/src/pages/SurfacesPages.tsx` — `ThothPage`,
  `AssetsPage`, and `ModelsPage` hardcode every row they display (asset names,
  validation verdicts). Their evidence buttons emit `"display": "copied
  specification projection"` rather than a real record.
- Impact: bounded but real. Each carries a "Copied specification · not live"
  freshness badge and an `unknown` header pill, so the page does disclose that
  it is not live — but the *inner* pills (`Available`, `Validated`, `Ready`)
  are fabricated `ready` states with no such disclosure, and read as governed
  standing.
- Next move: these cannot be wired from the renderer. `thoth` needs a response
  contract for the `ask` verb (the `Ask` request variant exists at
  `crates/sea-forge-server/src/lib.rs`, but its response is untyped
  `serde_json::Value`); `assets` and `domain models` have no SFWP method at
  all. Each needs a server-side schema in
  `contracts/schema/` first.
- Scope: the six surfaces that claimed a `ready`/"Active" pill over *no* data
  and *no* disclosure were replaced with `UnbackedSurface` in an earlier pass;
  `cases`/`inbox` were made real in Task 7. These three were left because
  inventing their response shapes is the failure mode the change set exists to
  remove.

## Open: `events.get_range` has no server-side tail read

- Observed: 2026-07-26
- Evidence: `crates/sea-forge-server/src/sfwp/events.rs` `get_range` applies
  `.take(cap)` after filtering, so an unpaged read of a long ledger returns the
  *earliest* 500 frames, never the most recent. The operations console
  therefore pages forward from its last cursor
  (`workbench/apps/desktop/src/hooks/useOperationsStream.ts`, `drainFrom`),
  capped at 20 pages.
- Impact: first load on a ledger with more than 10,000 events stops short of
  the tail, and the console shows a window that is behind the true head until
  a later read catches up.
- Next move: a `to_cursor`-anchored reverse read, or a `tail: bool` parameter
  on `events.get_range`, would make the first load O(1) instead of O(ledger).
- Scope: the renderer works within the method as it exists; changing the
  server's read semantics is out of scope for a frontend pass.

## Workbench surfaces outrun the kernel's method catalog

**Observed.** The workbench ships routes for eleven journeys the UX epic
defines, but `sfwp::IMPLEMENTED_METHODS` lists eleven methods total, covering
four of those journeys (negotiation, readiness, case authoring, operations).
The remaining surfaces have no method to read.

**Evidence.** `crates/sea-forge-server/src/sfwp/mod.rs:61` is the single source
of truth for `system.hello`'s `implemented_methods`. The target catalog in
`.agents/specs/frontend/sea-forge-workbench-api-spec-v0.1.md` (Appendix A)
names ~90 methods.

**Impact.** Bounded, not silent. Every surface now resolves its standing from
`system.hello` at runtime (`workbench/apps/desktop/src/hooks/useServerContract.ts`),
so an unbacked surface reports `unsupported` with the method it needs, and
`/admin` lists the whole negotiated catalog. No surface asserts availability on
the renderer's authority. The cost is reach, not honesty.

**Next move.** Implement methods server-side in journey order; the surfaces
change standing with no frontend edit.

**Update (2026-07-26, Task 7).** The catalog is now **sixteen** methods:
`case.list`, `case.get_overview`, `case.get_horizon`, `approval.list`, and
`approval.decide` were added, taking coverage to six journeys (negotiation,
readiness, case authoring, operations, case navigation, approvals). Cases and
Inbox graduated from specimen to real reads, which is the mechanism working as
designed — the surfaces changed standing because the kernel grew the verbs, and
`SURFACED_METHODS` was the only frontend edit needed.

Three specimen layouts remain (Thoth, Assets, Models) behind the
`data-specimen` watermark with every pill forced to `unknown`. They need
`thoth.ask` to gain a typed response contract, and `asset.list` /
`domain_model.list` to exist at all.

**Scope.** Frontend is complete against the kernel as it stands; the gap is
server-side method coverage.

## Resolved (2026-07-26, Task 7): `approval.decide` is reachable but not discoverable

**Observed.** `SfwpCommand::Approve` existed in the Tauri bridge, so an approval
could be *acted on*, but no method listed pending approvals — an approver had no
way to obtain the `case_id`/`approval_id` pair the command requires. The
capability was real and unreachable.

**Fix.** `approval.list` (`crates/sea-forge-server/src/sfwp/approvals.rs`) and an
`approval.decide` envelope over the existing `decide` path, both advertised
through `system.hello`/`system.describe`. `ApprovalInboxPage` renders the queue.

Notes on what the fix had to get right:

- **One owner for the fold.** The "latest record per `approval_id` wins" rule
  moved from `crates/sea-forge-cli/src/approvals.rs` into
  `sea_forge_core::approvals`; the CLI module is now a re-export. Two
  implementations of that fold could disagree about whether an approval is still
  open, and the one saying "open" would offer an operator a decision already
  made.
- **`approval.decide` forks nothing.** It routes to the same `decide` helper
  `Approve`/`Reject` use, keeping the precondition check and correlated-outcome
  recording on one path. An unrecognized verdict is refused
  (`error_class: invalid_decision`), never defaulted.
- **Expiry is reported, not hidden.** An expired approval stays listed with
  `expired: true` so a parked item remains explainable (invariant 7).
- **No optimistic removal.** A row leaves the inbox only when a re-read no longer
  returns it, so a refused decision cannot render as a successful one.

Proven by seven tests in `crates/sea-forge-server/tests/conformance_approvals.rs`
plus seven in `workbench/apps/desktop/src/pages/ApprovalInboxPage.test.tsx`.

## Run ids were displayed everywhere and resolvable nowhere

**Observed while implementing the run record (epic 12.1/12.3/12.4).**

`CaseOverview.run_ids`, `HorizonItem.run_ids`, `RunSettlement.run_id`, and every
`EventFrame.run_id` already carried run identifiers into the UI, but no SFWP
method could turn one into a record. The horizon rendered `Episodes: 2` — a
count, because a link had nowhere to point. That left epic invariant 4 (*every
important status resolves to committed source records*) unsatisfiable by
construction rather than merely unimplemented: no amount of frontend work could
have closed it.

**Fix.** `run.list`/`run.get` (`crates/sea-forge-server/src/sfwp/run_views.rs`),
a `/runs/$runId` route, and an evidence index backed by `run.list`.

Notes on what the fix had to get right:

- **The criteria pairing joins, it does not judge.** Re-evaluating settlement
  criteria in the view would have created a second settlement engine competing
  with `sea_forge_settlement::settle`. Instead the view reads the basis tokens
  that engine already writes (`exit_zero`, `required_artifact_missing:<path>`, …)
  and joins them to the declared criteria. A criterion whose deciding token is
  absent reports `unavailable`, never an assumed pass.
- **Evaluator scores stay `recorded`.** Per §10.6 a score is evidence, never
  standing, so it gets its own standing value rather than borrowing pass/fail.
- **Termination and settlement never merge.** `RunRecord.termination` is read
  from the trace, `RunRecord.settlement` from `settlement.json`, and the page
  renders them in two equal columns so neither reads as the headline fact.
- **Absence is inventoried.** `RunRecord.records` lists every canonical run file
  with whether it was present, so a missing `authority.json` reads as a missing
  record rather than as an empty panel.

Proven by nine tests in `crates/sea-forge-server/tests/conformance_run_views.rs`,
seven in `workbench/apps/desktop/src/pages/RunRecordPage.test.tsx`, one in
`CaseHorizonPage.test.tsx` (episodes link, not count), and one host-boundary
serialization test in `src-tauri/src/bridge.rs`.

### Still open after this change

- **`SCHEMA_TYPES` had drifted from the generator.** `sfwp::mod::SCHEMA_TYPES`
  claims to share its list with `gen_sfwp_schema.rs` "so they never drift", but
  the Task 7 case/approval types were only ever added to the generator, so
  `system.get_schema` under-reported by eight types. Both lists are now complete,
  but nothing *enforces* the claim — a test asserting `SCHEMA_TYPES` equals the
  generator's emitted names would.
- **The event taxonomy has no run-specific kinds.** `useRuns` reuses
  `affectsCases` because `KNOWN_EVENT_KINDS` still holds only three kinds, none
  run-scoped. Correct today (over-invalidating, never stale), but a
  `run.settled` / `run.started` kind would let run views narrow properly.
- **The operations event stream still does not link its run ids.** Each frame is
  a `<button>` opening an evidence drawer, so an anchor cannot nest inside it
  without restructuring a surface covered by a mockup-fidelity test. Deferred
  deliberately: the run record is already reachable from the horizon and the
  evidence index.

## Resolved (2026-07-27, Task 9): `SCHEMA_TYPES` had drifted from the generator with nothing enforcing it

**Observed** at the end of Task 8: `sfwp::SCHEMA_TYPES` claims to share its list
with `gen_sfwp_schema.rs` "so they never drift", but the claim was only a
comment — and it had already been broken once (eight Task 7 types reached the
generator and never `system.get_schema`).

**Fix.** `generated_schemas_are_committed_and_current` in
`crates/sea-forge-server/tests/conformance_sfwp.rs` now also asserts
`SCHEMA_TYPES` equals the generator's emitted filenames. Adding a type to one
list and not the other fails the gate instead of silently under-reporting the
contracts a client can fetch.

## Resolved (2026-07-27, Task 9): the Assets surface fabricated an availability ladder the kernel refuses to let anyone assert

**Observed.** `SurfacesPages.tsx`'s `AssetsPage` hardcoded three rows with
`Available` / `Installed` / `Declared` pills. Meanwhile
`AgentEndpointConfig::validate` rejects an endpoint whose configuration asserts
its own `status` — "status is evidence-derived" — because that ladder may only
be climbed by committed probe records. The renderer was asserting exactly the
thing the kernel refuses to accept from configuration.

**Fix.** `asset.list` (`crates/sea-forge-server/src/sfwp/assets.rs`) and
`pages/AssetCatalogPage.tsx`. Endpoint standing is now folded from the probe
runs `agent_probe::probe` writes, with the *most recent* probe deciding.

## Open: `agent_list` still reports a hardcoded `declared` status and hides misconfigured endpoints

- Observed: 2026-07-27 (while implementing `asset.list`)
- Evidence: `crates/sea-forge-server/src/agent_probe.rs` — `list()` sets
  `status: "declared"` for every endpoint unconditionally, and
  `.filter_map(|endpoint| endpoint.snapshot().ok())` drops any endpoint whose
  configuration will not snapshot.
- Impact: bounded. `declared` is the honest *floor*, so nothing is overstated —
  but a demonstrated endpoint reads the same as an unprobed one, and a
  misconfigured endpoint vanishes from the listing rather than reporting why.
  The workbench no longer uses this verb (it reads `asset.list`), so the
  exposure is CLI and any direct socket client.
- Next move: `agent_list` could delegate to `sfwp::assets::collect_endpoints`,
  which already derives both. Left alone here because changing a shipped verb's
  response shape is not additive and needs its own ADR-003 pass.

## Open: nothing ties `SURFACED_METHODS` to the methods hooks actually call

- Observed: 2026-07-27
- Evidence: `run.list` and `run.get` were implemented, wired into
  `useRuns.ts`, and rendered by `RunRecordPage`/`EvidencePage` in Task 8 — but
  were never added to `SURFACED_METHODS`
  (`workbench/apps/desktop/src/hooks/useServerContract.ts`). For a full release
  cycle `/admin` reported two live, operator-reachable methods as "implemented,
  not surfaced". Added in this pass along with `asset.list`.
- Impact: the error is one-directional and quiet. A missing entry *understates*
  reach, which is the safe direction, but it makes the admin catalog wrong and
  the mistake is invisible — exactly the drift `SURFACED_METHODS` exists to
  prevent for the *other* list.
- Next move: derive the set from the `queryGoverned` call sites (each already
  passes its dotted method name as the third argument) or assert the
  correspondence in a test that greps the hooks directory.
- Scope: recorded rather than fixed structurally; the immediate wrongness is
  corrected.

## Open: endpoint standing costs a full scan of `<root>/runs`

- Observed: 2026-07-27
- Evidence: `sfwp::assets::latest_probe_per_endpoint` reads `plan.json` for
  every run directory to find the probe episodes. `run_views::list` already
  does the same, so the cost is precedented, not new.
- Impact: none today (a cell has tens of runs). On a cell with tens of
  thousands, opening the asset catalog becomes an O(ledger) read.
- Next move: a per-endpoint index written at probe time, or a `runs` index
  keyed by operation kind. Deliberately not built now — no cell is near the
  size where it matters, and an index is a second truth to keep consistent.
- Scope: the projection is short-circuited when no endpoint is configured, so
  the scan never runs on a cell with nothing to attribute.

## Open: templates are now projected by two methods with two shapes

- Observed: 2026-07-27
- Evidence: `case.entry_options` returns `TemplateOption` (template_ref,
  description, parameters — what you need to *instantiate* one); `asset.list`
  returns an `AssetRow` for the same file (identity digest, standing, blocking
  reason — what you need to *judge* one).
- Impact: none yet. The two answer different questions and neither derives the
  other, so this is not duplication so much as two projections of one source.
  It becomes debt if a third reader appears, or if the parse rules diverge —
  note that `entry_options` silently skips an unparseable template while
  `asset.list` reports it, which is already a small divergence in *policy*
  rather than in code.
- Next move: if a third reader lands, extract one template-enumeration helper
  that both project from; do not merge the response shapes.

## Open: the asset catalog abandoned its mockup layout without a fidelity pass

- Observed: 2026-07-27
- Evidence: `pages/AssetCatalogPage.tsx` renders three kind-scoped tables. The
  checked-in kit's assets screen (`asset-catalog-table`, `asset-detail`,
  `asset-boundary` regions) is one merged table plus a detail panel.
- Impact: the departure is deliberate and load-bearing — one merged table puts
  three disjoint standing vocabularies in one column and invites reading them
  as one ladder — but it means the assets route now has no visual-fidelity
  coverage and no `data-od-id` correspondence to the kit.
- Next move: either update the kit's assets screen to the three-table shape and
  add a fidelity check, or record the divergence in
  `.agents/specs/frontend/DESIGN-spec-mapping.md`.
- Scope: correctness and a11y are covered by
  `pages/AssetCatalogPage.test.tsx`; only visual fidelity is uncovered.

## Resolved (Task 10): `delegate` ignored endpoint and cell transcript retention

- Observed: 2026-07-27 · Resolved: 2026-07-27
- Evidence: `delegate_inner` built its `DelegationRequest` with
  `..Default::default()`, so `transcript_retention` was always
  `TranscriptRetentionMode::Summarized` — despite the field's own doc comment
  ("already resolved through the full precedence chain by the caller") and
  despite `case_dispatch` resolving it correctly for planned agent tasks.
- Impact (while open): an endpoint configuring `transcript_retention: full`, or
  a cell configuring it globally, was silently overridden for every delegation
  issued over the socket. The plan item recorded `summarized`, so the record was
  internally consistent and the discrepancy left no trace.
- Fix: `delegate_inner` now calls `TranscriptRetentionMode::resolve(None,
  endpoint, agent)` — the same chain `case_dispatch` uses. Covered by
  `transcript_retention_is_resolved_through_the_endpoint_then_the_cell`.

## Open: `delegation.preview` reports authority but cannot dry-run it

- Observed: 2026-07-27
- Evidence: `sfwp::delegation_preview` names the authority action kind
  (`agent_task`) and its digest, but performs no `PolicyAuthorityEngine`
  evaluation. `delegation::execute_with_permission_broker` evaluates only after
  committing intent, plan, and criteria to the ledger.
- Impact: an operator can assemble a job contract that is fully eligible and
  still be denied the moment they commit, with no way to find out first. The
  deferral is deliberate — a verdict with no ledger entry behind it is an
  unrecorded grant, and `evaluate` needs a committed case/run/item identity the
  preview does not have — but the gap is real and will be felt as soon as
  `/delegate` grows its command half.
- Next move: if this is closed, it needs a *governed* shape — a decision the
  kernel records as a preview decision, not a verdict computed and thrown away.
  Do not add a bare `would_be_allowed: bool`.

## Open: `delegate` has no precondition field, so `contract_digest` is advisory

- Observed: 2026-07-27
- Evidence: `JobContractPreview::contract_digest` identifies the exact contract
  inspected, and `sfwp::precondition` already exists (Task 6 used it for
  `case.commit`). But `Request::Delegate` has no `preconditions` field, so
  nothing can be enforced against the digest.
- Impact: an operator can inspect a contract, have the endpoint descriptor
  change underneath them, and commit a delegation that differs from what they
  approved. The digest lets a careful operator *notice*; it cannot make the
  kernel refuse.
- Next move: when `/delegate` gains its command half, add
  `preconditions: Option<Precondition>` to `Delegate` and reject on mismatch the
  way `case.commit` does — same `rejected_as_stale` body, no forked logic.

## Open: `delegation.preview` costs a full asset-catalog build per call

- Observed: 2026-07-27
- Evidence: `delegation_preview::preview` calls `assets::list(root, agent)` and
  keeps one row. `assets::list` walks `<root>/runs/*` (already logged as an
  O(runs) scan), reads every template, and loads the extension registry.
- Impact: negligible today; a cell with thousands of runs makes an interactive
  preview slow, and the page reads it on every explicit inspect.
- Next move: the fix is *not* to re-derive standing in the preview — the whole
  point is that the two agree. Narrow `assets` to expose a single-endpoint
  projection that `list` also uses, so there stays exactly one derivation.

## Open: `delegate` cannot override transcript retention per request

- Observed: 2026-07-27
- Evidence: `Operation::AgentTask` carries a `transcript_retention` override and
  `TranscriptRetentionMode::resolve` honours it, but `Request::Delegate` has no
  field for one, so the item-override rung of the precedence chain is
  unreachable over the socket. `DelegationPreviewParams` therefore omits it too.
- Impact: an operator delegating an unusually sensitive task cannot ask for
  `summarized` against an endpoint configured `full` without editing
  `server.yaml`. `ValueSource::Requested` is consequently unreachable for
  retention (it is reachable for model).
- Next move: additive field on `Delegate` plus the matching preview param; the
  resolution call already accepts the override, so this is wiring, not logic.

## Resolved (Task 11): the frontend event taxonomy had drifted from the server

- Observed: 2026-07-27 · Resolved: 2026-07-27
- Evidence: `hooks/eventKinds.ts` declared `KNOWN_EVENT_KINDS` as three kinds
  and described them as "verified against its publish sites". The server's
  `publish_event` call sites emit five: `case.submitted`, `approval.approved`,
  `approval.rejected`, `agent_run.delegated`, `agent_run.cancellation_requested`.
- Impact (while open): none visible, and that is the point. The narrowing is
  deliberately asymmetric, so the two unlisted kinds over-invalidated every
  surface instead of being ignored. The safety property worked exactly as
  designed and therefore hid the drift — no surface could go stale, so nothing
  ever surfaced the omission.
- Fix: all five listed and classified, plus `affectsDelegations`. New
  `hooks/eventKinds.test.ts` pins the roster against a transcribed list of the
  server's publish sites and asserts the asymmetry directly.
- Residual: the test's server-side list is transcribed by hand, so it catches
  drift only when someone updates one side. A generated event-kind contract
  (the same Rust → schemars → TS path the view types already use) would make
  this structural. Logged separately below.

## Resolved (Task 11): run-directory enumeration reached a third copy

- Observed: 2026-07-27 · Resolved: 2026-07-27
- Evidence: the prior entry on this predicted it — `run_views::list`,
  `assets::latest_probe_per_endpoint`, and the new `delegations::list` all
  walked `<root>/runs/*` by hand.
- Fix: `run_views::run_dirs` and `case_index` are now `pub(crate)` and used by
  all three. Deliberately *not* parameterised: each caller keeps its own
  readability policy (`run.list` reports a run with neither trace nor
  settlement as unreadable; `assets` skips silently; `delegations` filters to
  agent tasks). The shared helper decides only what to look at.

## Resolved (Task 11): a Task 10 test assertion was vacuous

- Observed: 2026-07-27 · Resolved: 2026-07-27
- Evidence: `preview_creates_no_run_case_or_ledger_entry` asserted that
  directories named `runs`, `cases`, and `ledger` stayed empty. The kernel's
  path is `ledgers`; `ledger` never exists, so that third of the assertion
  passed unconditionally and would have passed for any implementation.
- Impact (while open): the "no ledger entry" half of the claim in that test's
  own name was never actually tested. The `runs`/`cases` halves were real.
- Fix: both that test and `listing_the_roster_creates_nothing` now capture the
  whole cell tree before and after the read and compare. A name the author did
  not think of can no longer produce a silent pass.

## Open: no event-kind contract ties the frontend taxonomy to the server

- Observed: 2026-07-27
- Evidence: `KNOWN_EVENT_KINDS` and the server's `publish_event` call sites are
  two independent hand-maintained lists. The new `eventKinds.test.ts` compares
  the frontend list against a *transcription* of the server's, not against the
  server.
- Impact: adding a kind server-side still silently over-invalidates until
  someone notices — which, as the resolved entry above shows, may be a long
  time.
- Next move: emit the kind list from Rust through the existing schemars → TS
  contract pipeline (an `EventKind` enum would be the natural shape), then
  assert against the generated constant instead of a transcription.

## Open: the kernel exposes no live turn, token, or streaming state

- Observed: 2026-07-27
- Evidence: `DelegationHandle` carries `case_id` and two `AtomicBool`s and
  nothing else; the delegation loop publishes no per-turn event. `turns_used`
  and `tool_calls` first exist when `transcript-evidence.json` is written at
  termination.
- Impact: epic 9.7 asks for bounded turn, token, streaming, permission, and
  continuation state *during* the dialogue. `delegation.list` can only report
  those after the fact, so the roster shows "not observable while running"
  against the plan's cap. This is the unsettled half of 9.7 — the control half
  (enumerate, cancel one) is done.
- Next move: kernel-side first. A per-turn `agent_run.turn` event (or a
  counter on the handle) is the prerequisite; no frontend work can close this.
  Do not synthesise a count from elapsed time or from the transcript file's
  presence — a guessed turn count against a hard cap is worse than an absent one.

## Open: an in-flight delegation is never reconciled after a server restart

- Observed: 2026-07-27
- Evidence: `recover_cancelled_delegations` runs at `ServerState::new` but only
  iterates `control_request` ledger entries — i.e. delegations someone had
  asked to cancel. A delegation that was simply running when the server stopped
  has no control request, so nothing reconciles it; it keeps a `plan.json` and
  no `settlement.json` forever.
- Impact: `delegation.list` reports it as `unresolved`, which is honest but
  permanent. The cell accumulates delegations whose outcome nobody will ever
  determine, and there is no path to settle or formally abandon one.
- Next move: extend startup recovery to settle *any* unsettled delegation run
  with a typed `interrupted` termination and a basis naming the restart. That
  is a governed settlement, not a projection change — the roster should keep
  reporting whatever the records say.

## Open: `delegation.list` walks every run directory

- Observed: 2026-07-27
- Evidence: `delegations::list` calls `run_dirs(root)` and reads `plan.json`
  for every run to find the agent tasks; `assets::list` does the same for
  probes. Both are O(runs) per call, and `/delegate` now issues both.
- Impact: negligible today; a cell with thousands of runs makes an
  event-invalidated roster expensive, and this view refetches on every
  `agent_run.*` frame.
- Next move: an index keyed by operation kind, written when a run is committed.
  Do not cache the projection itself — the roster's whole value is that it
  reflects the records rather than a remembered summary.

## Open: `useRuns` invalidates on the case predicate

- Observed: 2026-07-27
- Evidence: `hooks/useRuns.ts` passes `affectsCases` to
  `useGovernedEventInvalidation` against `RUNS_QUERY_KEY`. There is no
  `affectsRuns`.
- Impact: correct but imprecise — run views refetch on approval decisions that
  cannot change them. Harmless, and it fails in the safe direction.
- Next move: add `affectsRuns` alongside the others when a run-specific event
  kind exists to narrow against. Not worth a predicate today, since the two
  `agent_run.*` kinds are already the only runs-relevant ones and both are in
  the case set.

## Open: request-less protected mutations have no idempotency (F-25.n)

- Observed: 2026-08-23 (audit finding F-25.n; verified against the current
  correlation store)
- Evidence: `sfwp::correlation` dedupes only requests carrying `request_id`;
  `dedupe_key` returns `None` for the rest, so a replayed `submit` without an
  id creates a second case.
- Impact: latent. The machinery itself is sound (atomic per-id records,
  fail-closed hash-mismatch refusals); the gap is exactly "protected verb +
  no id".
- Next move: requiring `request_id` on all protected verbs is a wire-contract
  change needing owner approval; deriving a server-side synthetic key changes
  observable semantics. Trigger: the first external multi-client SFWP
  consumer. Until then, document "send `request_id` for exactly-once
  mutations" in client guidance.

## Open: CEP-0008 inbound envelopes carrying `causation_id` cannot deserialize

- Observed: 2026-08-23 (SUP-09i remainder)
- Evidence: `cep0008.rs` struct uses `deny_unknown_fields` and omits
  `causation_id`, while the copied schema's `ALLOWED_TOP_LEVEL` includes it.
  The adapter is outbound-only today, so nothing deserializes untrusted
  CEP-0008 input yet.
- Next move: when an inbound consumer appears, add
  `#[serde(default, skip_serializing_if = "Option::is_none")]
  causation_id: Option<String>` — that keeps serialized bytes stable.

## Open: dead CEP/extension spec surface (`Compatibility`, `ExtensionInstallRecord`)

- Observed: 2026-08-23 (SUP-09i remainder)
- Evidence: declared in `sea-forge-extension`, zero constructors repo-wide;
  version-compare enforcement therefore absent by absence of callers.
- Next move: delete-vs-implement is a public-interface decision for the owner;
  revisit with the first extension-distribution feature.

## Open: true RFC 8785 JCS compliance would shift every persisted hash

- Observed: 2026-08-23 (SUP-09d remainder)
- Evidence: the consolidated `jcs-nfc-v1` profile in
  `sea_forge_core::canonical` is deliberately *not* RFC 8785 (no UTF-16 key
  ordering, no ECMAScript number canonicalization); the label is hashed into
  committed ledger records, so renaming/re-profiling breaks verification.
- Consolidation note: pre-fix copies diverged on nested-value NFC (ledger/
  self-model normalized only top-level strings; evidence/authority recursed).
  The shared primitive now recurses at all depths. All kernel-committed data
  is ASCII today, so historical hashes are byte-stable in practice; if any old
  ledger entry ever carried decomposed non-ASCII nested strings, the F-25.q
  append-time predecessor check now refuses loudly instead of silently
  diverging.
- Next move: a real JCS profile needs a new `canonicalization` label plus a
  migration story — an owner-level spec decision.

## Open: ComposedModel overlay precedence is undefined (SUP-09e remainder)

- Observed: 2026-08-23
- Evidence: `ComposedModel::dual_declared_concepts()` now discloses the 30
  dual-declared names (allowlist-pinned test), but which constituent's
  definition wins on conflict is still unspecified.
- Next move: owner decision (precedence, merge, or rejection on divergence) in
  spec-adlc-thoth terms before any release ships diverging definitions.

## Open: rustfmt drift in committed files keeps `just check`/`just ci` red at baseline

- Observed: 2026-09-17 (GodSpeed bounded-judgment T00 gate baselining)
- Evidence: `cargo fmt --all -- --check` fails on
  `crates/sea-forge-server/examples/journey_gauntlet_bootstrap.rs` (line 65)
  and `crates/sea-forge-server/tests/convergence_t12_variation.rs` (25 diff
  sites) — both unmodified tracked files at revision 7234823, so the drift is
  committed, not worktree-local — plus the worktree-dirty
  `crates/sea-forge-domainforge/tests/conformance_m0_domainforge.rs`. Full
  diff: `.agents/evidence/godspeed-bounded-judgment/T00/gate-SEA_CHECK-fmt-drift.txt`.
- Impact: SEA_CHECK and SEA_CI (and the pre-push hook) fail before lint,
  typecheck, security, and test can run, so those composite gates are not
  currently a usable green signal for any task.
- Next move: apply `cargo fmt` to the three named files (or repo-wide) as a
  hygiene-only change, or fold into T03's gate-repair scope; then re-baseline
  SEA_CHECK.
- Scope: T00 records baselines and changes no product file; formatting repair
  is outside its contract.

## Resolved: sea-forge-cli conformance_m13 t13_1 fails at baseline (second pre-existing red test)

- Observed: 2026-09-17 (GodSpeed bounded-judgment T00 gate baselining)
- Evidence: `just test` (revision 7234823) aborts in
  `crates/sea-forge-cli/tests/conformance_m13.rs:308` —
  `t13_1_agent_task_routed_through_server_and_settles`: "sea-forge run --plan
  failed: case_state=terminated", left=Some(3) != right=Some(0). Independent
  of the known sea-forge-server `both_layouts_still_resolve_after_a_restart`
  failure (confirmed separately at
  `.agents/evidence/godspeed-bounded-judgment/T00/gate-SEA_TEST-server-crate.log`).
- Impact: the workspace test gate is red for at least two distinct pre-existing
  causes; suites ordered after conformance_m13 were never executed (cargo
  aborts at first failure), so the full extent of baseline red is unknown.
- Next move: diagnose alongside the known server failure (T03 scope); run
  suites after conformance_m13 individually before attributing any of their
  results to plan work.
- Scope: T00 only classifies baselines; repair belongs to the gate-repair task.
- Resolved in `0ab02a6b` on `fde/integration`. The synthetic loopback fixture returned `bad request: missing field case_id`. The CLI now sends the current case ID through the existing request field. The original conformance test passed after the fix.

## Open: grant.authorize failure after a committed Allow strands a run allowed-but-unsettled

- Observed: 2026-09-17 (T04 independent adversarial confirmation, verifier note)
- Evidence: crates/sea-forge-server/src/agent_probe.rs — after the authority
  Allow is committed, a `grant.authorize` failure propagates `Err` without
  writing any settlement, leaving the run allowed-but-unsettled (the inverse
  direction of the authority non-bypass claim; no unjustified ALLOW is
  produced).
- Impact: a stranded run has an Allow on record with no terminal settlement;
  SUP-06's registration-failure path handles the analogous case by settling
  Rejected.
- Next move: route grant.authorize failures through finish_rejected with a
  typed class (e.g. grant_authorization_failed) like SUP-06 does.
- Scope: outside T04's declared claim; recorded during independent confirmation.

## Open: `run --plan` settlement ledger refs still cite per-run decision_id labels

- Observed: 2026-09-17 (T05 independent adversarial confirmation)
- Evidence: crates/sea-forge-cli/src/plan_pipeline.rs:802 — the settlement_event
  commit on the `--plan` pipeline passes `decision_id` labels ("auth_NN") as
  authority_refs, the same defect class T05 repaired in the mainline pipeline
  (pipeline.rs now cites committed decision entry ULIDs).
- Impact: settlement -> authority-decision hops are not ledger-joinable on the
  `--plan` path; this is also the path of the known failing t13_1 test.
- Next move: apply the same one-line committed_decisions citation when T03/T13
  work next touches the plan pipeline; verify with the T05 joinability harness
  pointed at a `--plan` run.
- Scope: outside T05's frozen preregistered delta (mainline pipeline only);
  recorded during independent confirmation.

## Open: local UI e2e ladder deterministically red at J1 (focus identity/state) at plan baseline HEAD

- Observed: 2026-09-23 (casework-live-wiring T00 baseline; two independent runs)
- Evidence: `bun e2e/run.ts` at 44ffadd with no code changes by this effort —
  J0 PASS, J1 "Focus substrate" FAIL at step "focus again: identity and state
  survive" (both runs; logs under
  .agents/evidence/casework-live-wiring/T00/baseline/gate-e2e-ladder*.log),
  J2+ blocked by dependency. The 11/11 PASS evidence committed IN 44ffadd
  (.agents/evidence/godspeed-casework-cognitive-environment/ui-journeys/latest/)
  is stale relative to that commit's own UI rework.
- Impact: the plan's regression gate for T08/T09 has a red floor; committing
  evidence that does not match the shipped code state is an honesty hazard.
- Next move: T09 (UI journey wiring) owns restoring the ladder to green and
  regenerating its evidence; until then every global-gate run must treat
  "J1 red, J2+ blocked" as the recorded baseline, not a new regression.
- Scope: outside T00 (scaffolding-only changes); recorded during baseline
  capture.

## Open: pre-existing Go coordinator idempotency flake makes the global race gate intermittently red

- Observed: 2026-09-23 (casework-live-wiring T01 independent confirmation; reproduces with zero
  local modifications to the package)
- Evidence: `TestIdempotencyReplayAndConflict` in apps/godspeed-casework-go/internal/coordinator
  fails roughly 1 in 5 runs even in isolation (go test -race -count=1 -run
  TestIdempotencyReplayAndConflict ./internal/coordinator/...); transcript in
  .agents/evidence/casework-live-wiring/T01/confirmation.md.
- Impact: `go test -race ./...` (a plan global gate) is intermittently red for reasons unrelated
  to any task's delta; reruns hide it.
- Next move: stabilize the test's timing/concurrency assumptions (or the coordinator's lease/idempotency
  window) when T06 replaces the coordinator's fixture core; until then, gate runners must rerun a
  red coordinator suite once in isolation before treating it as a task regression.
- Scope: pre-existing at T01; not introduced or worsened by this plan's changes.

## Open: pre-existing untyped mid-handler commit error can leave a partial case directory

- Observed: 2026-09-24 (independent T02 critic, finding F-9; pre-existing, not introduced by T02).
- Evidence: a mid-handler failure during case.commit leaves a partial `cases/case-*` directory with
  no correlated terminal state; the error surfaces untyped. Probe transcript in
  .agents/evidence/casework-live-wiring/T02/critic/.
- Impact: client retry semantics and T11's operational hardening must account for partially
  created case directories; typed error class would make recovery deterministic.
- Next move: T11 (operational hardening) adds a typed commit failure class + scratch-directory
  reconciliation; T05's get_status recovery already avoids double-committing.

## RESOLVED 2026-09-25: sea-forge-server cannot execute write_file plan items (episode dispatch routes every operation through the command sandbox)

- Observed: 2026-09-24 (casework-live-wiring T05 live wiring; reproduced on fresh temp cells).
- Evidence: item.execute / case.advance on the E2E templates settles `rejected` with durable basis
  `["episode_dispatch_error","input_error"]` and no CommandFinished/ArtifactCaptured trace
  (.agents/evidence/casework-live-wiring/T05/gates/go-test-race-live-sfwp.log,
  TestLiveExecutionProducesAcceptedArtifacts skip transcript). Root cause:
  crates/sea-forge-server/src/case_dispatch.rs `execute_sandbox` sends every operation through
  sea_forge_runtime::execute -> sandbox `execute`, which accepts only execute_command
  (crates/sea-forge-sandbox/src/{local,jail}.rs return input_error for WriteFile), while the CLI
  routes WriteFile through sea_forge_sandbox::materialize (crates/sea-forge-cli/src/pipeline.rs:519).
  The T04 Rust tests never hit this because their plans use execute_command against a trusted
  self-executable; the T03 E2E templates use write_file.
- Impact: T05's accepted-episode proof (artifact.get happy path, sentry unlocking, advance to
  completion) is encoded as documented skips that assert the failure shape; plan T10 ladder step L4
  (execute -> ItemCompleted -> downstream unlock) cannot pass until this is fixed.
- Next move: smallest fix is in execute_sandbox - route `Operation::WriteFile` through
  `sea_forge_sandbox::materialize` exactly as the CLI does (authority grant is already evaluated
  there), then re-capture goldens (`GOLDEN_CAPTURE=testdata go test -tags live -run TestGoldenCapture
  ./internal/adapters/sfwp/`) and the two skips disappear on their own.
- Scope: kernel-side, pre-existing since T04; discovered by T05's live proof. T05 was forbidden from
  touching crates/ so the fix is deliberately left to a kernel-scoped task.
- RESOLVED 2026-09-25 (orchestrator): execute_sandbox routes Operation::WriteFile through
  sea_forge_sandbox::materialize, captures the written file as a content-addressed artifact, and
  settles with the honest write_only basis (F-10). Goldens re-captured; both T05 skips
  self-resolved. Evidence: .agents/evidence/casework-live-wiring/T05/kernel-fix/summary.md.

## RESOLVED 2026-09-25: server publishes case.trace event kinds in concatenated-lowercase, not snake_case

- Observed: 2026-09-24 (casework-live-wiring T05 subscription proof).
- Evidence: the events ledger carries `case.trace.itemactivated`, `case.trace.planmutated`,
  `case.trace.humantaskcompleted` - but crates/sea-forge-server/src/sfwp/case_mutations.rs:122's
  `trace_kind_snake` doc comment claims `PlanMutated` -> `plan_mutated`. The implementation is
  `format!("{kind:?}").to_lowercase()`, which never inserts underscores. Recorded verbatim in
  testdata/frames.json and asserted in the T05 subscription test.
- Impact: T06 (SSE relay), T09 (ExecutionPill matching) and T10 (ladder TraceKind waits) must match
  the real spelling. Anyone "fixing" the doc or the helper later changes the wire contract for
  subscribers (ADR-003 additive rule: treat a spelling change as a breaking change to consumers).
- Next move: either align the helper with its doc (snake_case) behind an additive dual-publish, or
  correct the doc; decide before T06 wires SSE, and record the choice in the decision log.
- Scope: kernel-side naming inconsistency, pre-existing since T04.
- RESOLVED 2026-09-25 (orchestrator): aligned the helper with its doc — trace_kind_snake now emits
  real snake_case (item_activated). No dual-publish needed: the only subscriber-side consumer of
  these names (the Go sfwp adapter, uncommitted at fix time) was updated and its goldens
  re-captured; tests/sfwp_case_mutations.rs literals corrected. Decision recorded: the wire
  spelling for case.trace.<kind> events is snake_case going forward (decision log D-3-followups).

## RESOLVED 2026-09-25: SFWP client pool had no idle hygiene (first request after >10s idle failed)

- Observed: 2026-09-24 (independent T06 critic, finding F6; controlled reproduction captured).
- Root cause: the server's per-connection request-line timeout (10s) closes idle pooled
  connections; the client handed them out without a liveness check, so the first request after
  an idle gap failed (honest typed refusal, no side effects, but an avoidable one).
- RESOLVED (T06 fixes): Client.IdleTTL (default 8s, below the server threshold with margin)
  retires stale pooled connections at acquire; the acquire redials fresh. Recovery contract
  unchanged (get_status for mutations, never blind re-send).

## Open: pre-existing order-dependent flake in the Go fixture-tag coordinator suite

- Observed: 2026-09-25 (independent T06 round-2 critic; flaked once at HEAD b5fd2c3 and once at
  pre-fix a1129f1 with a DIFFERENT test — not introduced by either change; attribution in
  .agents/evidence/casework-live-wiring/T06/critic2/gates/fixture-tag-flake-note.md).
- Scope: `go test -tags casework_fixture ./internal/coordinator/` only; the default-build
  coordinator suite has its own recorded idempotency flake entry above.
- Next move: stabilize when the fixture stack next changes (T13 at the earliest); live gates are
  unaffected (-p 1, default build).

## Open: F15 block-tally guard is best-effort under libtest's default parallelism

- Observed: 2026-10-26 (W1 capability-harvest bite proof; one-off demo, reverted).
- Scope: the `no_blocked_scenarios_in_required_mode` guard tests in
  sea-forge-sandbox/tests/conformance_m1.rs, sea-forge-sandbox/tests/safe_write_windows.rs,
  sea-forge-changeset/tests/changeset_windows.rs. Under default (multi-thread) libtest, the
  guard can finish before a blocked scenario's tally lands, so a required lane with exactly
  one blocked scenario may show the guard green while the scenario's own REQUIRE-env panic
  still fails the suite (the deterministic signal). Demonstrated: with
  `SEA_FORGE_REQUIRE_LANDLOCK_NET=1` and `--test-threads` default, the guard passed while the
  panicking demo failed; with `--test-threads=1` both failed deterministically.
- Not a false-green: any blocked scenario in a required lane panics its own test
  (`blocked_or_require` / `blocked` / `make_junction` REQUIRE branches), so the lane is red
  either way; the guard is the second, machine-greppable net (and the only net for a future
  helper that tallies but forgets the REQUIRE check).
- Next move: if a guard miss is ever observed on a lane, run the affected suite with
  `--test-threads=1` there, or move the tally check into a post-suite harness step.

## Open: Windows-target cross-check of sea-forge-server is blocked on Linux by ring's build script (pre-existing)

- Observed: 2026-10-26 (W5 capability-harvest F33 adapter move).
- Evidence: `cargo check --target x86_64-pc-windows-msvc -p sea-forge-server` on
  the Linux workstation fails in `ring v0.17.14`'s build script (cc-rs: "failed
  to find tool lib.exe"; with CC/AR overrides to clang-cl it fails on missing
  MSVC/Windows-SDK headers, e.g. `assert.h`). `ring 0.17.14` is in HEAD's
  Cargo.lock, pulled reqwest ← sea-forge-agent ← sea-forge-server — edges
  untouched by the F33 change. `cargo check --target x86_64-pc-windows-msvc -p
  sea-forge-os` (and the F33 `pipe_edge.rs` adapter compiled in a scratch crate
  against real tokio 1.53.3) both pass on this host.
- Impact: the W5 design's local Windows-cfg compile check covers sea-forge-os
  and the moved adapter, but not the whole server crate; the full Windows
  compile of the server (incl. `Acceptor`, `pipe_transport_tests`) is first
  proven on the portability.yml windows lane.
- Next move: if local Windows cross-checks become routine, fetch MSVC
  headers/libs via `xwin` (or a cross CI image) and document the setup; until
  then rely on the windows lane and the per-crate os check.
- Scope: tooling only; no product behavior. Also noted (not debt): the
  no-async-kernel gate comment (justfile ~:440) still cites
  `sea-forge-os/tokio-pipes` as its motivating example — historical context,
  owned by W1's file.

## Open: F08 cgroup Active-path verification deferred to the ci.yml lane (no local delegation)

- Observed: 2026-10-26 (W3 capability-harvest F08 Linux).
- Scope: crates/sea-forge-sandbox/src/cgroup.rs,
  crates/sea-forge-sandbox/tests/setsid_lifecycle.rs.
- Evidence: WSL2 workstation mounts cgroup2 at /sys/fs/cgroup (kernel 6.18)
  but the root is root-owned and `sudo -n` requires interactive auth, so no
  user-delegated root exists locally (`/sys/fs/cgroup/non-systemd` probe
  mkdir → EACCES, honestly reported by `cgroup::containment()`). Local runs
  verified: the Unavailable/forced paths, the REQUIRE=1 bite (5 scenarios
  panic with `SEA_FORGE_REQUIRE_CGROUP=1 but ... is unavailable` and fail
  the lane), and the hazard scenario (setsid descendant survives a bare
  group kill and writes late.txt after the completion boundary — the F08
  finding, reproduced deterministically).
- Impact: the Active-path assertions (pre-exec join, `cgroup.kill` reaches
  the setsid descendant, verified-empty teardown, destroy sweep) have never
  executed against a real delegated cgroup; they are first proven in the
  ci.yml F08 lane (preflight exports SEA_FORGE_CGROUP_ROOT +
  SEA_FORGE_REQUIRE_CGROUP=1). A logic error that only manifests on a real
  cgroupfs (e.g. `cgroup.kill` write semantics, procs read-back timing)
  would surface there, not locally.
- Next move: green-light the ci.yml lane run; if the preflight falls back to
  REQUIRE_CGROUP=0, treat the lane as BLOCKED-tallied, not proven, until a
  delegated runner (or local sudo setup per the test module docs) exists.
- Round-3 update (2026-10-26, capability-harvest): the round-2 ci.yml run
  proved the pre-exec join works under the root-level cgroup.procs delegation,
  but the teardown `cgroup.kill` write returned EACCES — kernel delegation
  containment applies to the kill file beyond what the directory/procs
  delegation grants. `kill_verified` now degrades the *mechanism* on any
  `cgroup.kill` write failure (one-line stderr notice naming file+errno) and
  drains via the existing membership-scoped pidfd sweep; the verified-empty
  contract is unchanged. The lane must re-run to prove the sweep drains a real
  delegated leaf within the deadline.

## Resolved (2026-10-26, W3b): containment outcome carried in ExecutionResult

- Observed: 2026-10-26 (W3 capability-harvest F08 Linux).
- Scope: crates/sea-forge-sandbox/src/{local.rs,jail.rs} teardown paths,
  crates/sea-forge-sandbox/src/cgroup.rs (`acquire_spawn_lease`/
  `attach_lease`/`report_degrade`).
- Behavior as landed: when containment is unavailable (non-required lane)
  the run proceeds with the process-group kill only, the typed reason is
  printed on stderr via `report_degrade`, and the typed value is queryable
  via `cgroup::containment()` — but `ExecutionResult` (sea-forge-core) has
  no field to *claim* `CgroupLeaf`/`ProcessGroup`, so execute/destroy cannot
  return the containment outcome to settlement. Also, a teardown failure on
  the completion path now fails the whole `execute()` call (the pre-F08
  `let _ =` discard is gone); W3b may prefer to fold that into the
  `LifecycleContainment` result field instead of an Err.
- Next move: W3b composite adds `ExecutionResult.lifecycle_containment:
  LifecycleContainment { CgroupLeaf { kill_verified }, ProcessGroup,
  SandboxCagePersists }`, populates it from the lease state in
  local.rs/jail.rs, and decides Err-vs-field for teardown failures; the
  capability map must fail closed (report ProcessGroup, never CgroupLeaf,
  when containment was unavailable).
- Resolved: 2026-10-26 (W3b composite). `sea-forge-core/types.rs` gains the
  public `LifecycleContainment` enum (serde externally-tagged snake_case:
  `CgroupLeaf { kill_verified }`, `JobObject`, `ProcessGroup`, `PidNamespace`,
  `ExternalSandbox`, `SandboxCagePersists { survivor_count }`, `NoProcess`)
  and the required `ExecutionResult.lifecycle_containment` field; every
  constructor sets it explicitly (local/jail/isolated/openshell via the
  shared `local::execution_result` helper, cli plan_pipeline write-only
  item, test fixtures). Teardown failures remain `Err` (the field only ever
  carries verified claims: a lease run that returns Ok always reports
  `kill_verified: true`). Wire shape pinned by
  `lifecycle_containment_uses_tagged_snake_case_json` (sea-forge-core);
  Active-lane assertions (`CgroupLeaf`/`JobObject`/`SandboxCagePersists`)
  are compile-gated and deferred to the cgroup/windows/macOS CI lanes.

## Pending: sea-forge-sandbox/src/lib.rs `pin_error` needs three match arms for the new PinError variants (W6 F05)

- Observed: 2026-10-26 (W6 capability-harvest F05). `sea_forge_os::PinError` gained
  `WriteShareHeld(PathBuf)`, `IdentityChanged(PathBuf)`, `FinalPathMismatch(PathBuf)`; the
  exhaustive `match` in `pin_error` (crates/sea-forge-sandbox/src/lib.rs:709) no longer
  compiles. The file is owned by another subagent, so the arms were NOT applied here.
- Evidence: `cargo check --target x86_64-pc-windows-msvc -p sea-forge-sandbox --tests` fails
  with exactly E0004 naming the three variants; with the arms below applied (validated in a
  throwaway copy of the tree, not this worktree) the crate and all windows-gated test files
  (`safe_write_windows.rs`, `windows_local_job.rs`) check and clippy clean for the windows
  target. The arms to insert before the `PinError::Io` arm:
  `PinError::WriteShareHeld(_) => ForgeError::UnsafePath(format!("parent is held by another writer; exclusive pin refused: {}", path.display()))`,
  `PinError::IdentityChanged(_) => ForgeError::UnsafePath(format!("parent was substituted after its pin was validated: {}", path.display()))`,
  `PinError::FinalPathMismatch(_) => ForgeError::UnsafePath(format!("parent resolves to a different object than the path given: {}", path.display()))`.
- Impact: until sequenced, the portability.yml windows lane cannot compile sea-forge-sandbox;
  sea-forge-os itself is green (`cargo check --offline --target x86_64-pc-windows-msvc -p
  sea-forge-os --locked --all-targets` and windows-target clippy `-D warnings` pass).
- Next move: owner of sandbox/src/lib.rs applies the three arms (wording may be adjusted to
  house style; variants and payload shapes are fixed by sea-forge-os).

## Open: F05 behavior changes to watch on the windows lane (W6)

- Observed: 2026-10-26 (W6 F05). Three deliberate, fail-closed changes whose runtime behavior
  is only attested on the windows lane, not locally (WSL cannot run NTFS semantics):
  1. Exclusive pin: `PinnedDir::open` now uses share mode `FILE_SHARE_READ` only. A concurrent
     materialization write into the SAME parent directory fails loud (`WriteShareHeld`);
     analysis says materialization is sequential (no concurrent same-dir writes today). Any
     external process holding a write/delete handle on a workspace dir being materialized now
     fails the write loud instead of pinning alongside it.
  2. Final-path confirm: `PinnedDir::open` refuses (FinalPathMismatch) when the opened
     handle's final path does not name the requested path, so a parent chain that resolves
     through an alias/junction is refused in `safe_write` (no-root variant) instead of
     silently writing to the real location.
  3. D6 spike: production create moved to RootDirectory-anchored `NtCreateFile`;
     the replace rename moved to `NtSetInformationFile(FileRenameInformationEx,
     FILE_RENAME_FLAG_REPLACE_IF_EXISTS)` with an ABSOLUTE `\??\` target and no
     `RootDirectory` (round-2 verdict: Server 2025 x64 rejects BOTH
     RootDirectory-relative forms — class-10 Win32 `FileRenameInformation` and
     class-65 NT `FileRenameInformationEx` — with ERROR_INVALID_PARAMETER, so
     the relative-target rename is unsupported on the upstream platform). The
     F05 invariant is intact on the absolute form: the SOURCE is identified by
     handle (nothing can substitute it by name) and the TARGET's directory is
     the exclusively pinned, per-use-revalidated `PinnedDir` (revalidated again
     immediately before the rename, so nothing can substitute the target's
     directory during the write+rename window). The relative forms are
     re-probed (verdict recorded, not asserted) by
     `relative_target_rename_platform_verdict_spike` (`#[ignore]`; lane must
     run `cargo test -p sea-forge-os --lib -- --include-ignored`).
- Impact: residual risk = none identified beyond the pin itself (which
  revalidates identity and reparse state before every child op, including
  immediately before the rename). If the absolute form were ever refused
  (ERROR_INVALID_PARAMETER again), the failure is loud and the returned error
  prints the raw NTSTATUS plus the exact FILE_RENAME_INFO fields sent
  (Flags/RootDirectory/FileNameLength/InputBufferLength/target), making a
  recurrence byte-for-byte diagnosable.
- Next move: portability.yml windows lane runs the spike plus
  `pinned_dir_open_fails_loud_when_a_writer_holds_the_directory`,
  `revalidation_refuses_a_swapped_directory_identity`,
  `junction_planting_in_a_pinned_directory_is_refused_and_the_target_stays_empty`,
  `job_list_attribute_places_the_child_in_the_job_at_creation`,
  `breakaway_from_job_is_refused_when_the_job_forbids_it`,
  `completion_job_close_kills_a_running_grandchild`, `breakaway_from_job_attempt_is_refused`.

## Open: F08 macOS teardown behavior attested only by the portability macos lane (W7)

- Observed: 2026-10-26 (W7 capability-harvest F08 macOS).
- Scope: crates/sea-forge-sandbox/src/jail.rs (macOS module only),
  crates/sea-forge-sandbox/src/local.rs (one line: `TEARDOWN_DEADLINE`
  narrowed from `cfg(unix)` to `cfg(target_os = "linux")` — it was dead code
  on macOS and failed a `-D warnings` macos build; content unchanged),
  crates/sea-forge-sandbox/tests/macos_app_sandbox_jail.rs.
- Landed: verified macOS teardown — completion-path group kill is no longer
  discarded (`teardown_verified` propagates real kill errors); after the
  group kill, survivors are classified from a descendant census sampled
  while the workload ran (ppid-tree walk via libproc, 100 ms interval;
  possible because a setsid descendant keeps its parent link and the
  workload's death reparents everything to launchd, so the census must be
  recorded BEFORE cancellation). Survivors are typed
  `MacTeardown::CagePersists` (crate-private, jail.rs macos module), reported
  loudly on stderr mirroring `cgroup::report_degrade`, and are NOT errors.
  `destroy` (macOS arm) sweeps the per-process `LIVE_RUNS` registry (runs
  whose execute aborted between spawn and teardown): zombie-leader reaping
  (waitpid WNOHANG), pid-recycle-guarded group kill, census survivor check,
  verified-empty group readback; failed sweeps stay registered for retry.
- Evidence: local verification is compile-and-lint only — `cargo check
  --offline --target aarch64-apple-darwin -p sea-forge-sandbox --lib
  --all-targets --locked` green; `cargo clippy --offline --target
  aarch64-apple-darwin -p sea-forge-sandbox --all-targets --locked -- -D
  warnings` green; `cargo check` (host linux) green; no macOS hardware.
  Every runtime assertion (setsid-inside-App-Sandbox works at all, the
  cage denies the survivor's outside write, libproc enumeration semantics
  under the sandbox, `/bin/kill -0` liveness timing) is first proven by the
  portability.yml macOS lane running macos_app_sandbox_jail.rs.
- Impact: three residual windows documented in-code and asserted by
  `setsid_descendant_survives_the_sweep_but_stays_sandbox_caged`
  (survivor-alive / outside-denied / inside-expected): (a) the census race
  window — a descendant forked+setsid'd in the last census interval before
  workload exit is invisible (bounded by CENSUS_INTERVAL = 100 ms); (b) pid
  reuse has no pidfd — identity is pid + kernel start time, so a recycled
  pid is excluded rather than pinned; (c) an execute that fails between
  spawn and teardown leaves only the registry+group (setsid escapees of an
  aborted run are enumerated only as far as the last published census).
- Next move: portability.yml macOS lane runs macos_app_sandbox_jail.rs
  (9 tests incl. cage-persists); if the helper-exec-inside-sandbox shape
  fails there (test binary copied into the granted workspace, run with
  `--exact cage_persists_helper`), the failure names itself in stderr.txt.
  W3b lifts `macos::MacTeardown` into the public
  `LifecycleContainment::{ProcessGroup, SandboxCagePersists}` mapping
  documented on the enum.
- W3b update (2026-10-26): the mapping half is landed — `macos::execute`
  sets `LifecycleContainment::ProcessGroup` on `FullyTerminated` and
  `SandboxCagePersists { survivor_count }` on `CagePersists`
  (crates/sea-forge-sandbox/src/jail.rs); the macOS-lane runtime proof of
  this entry (and the new `lifecycle_containment` assertions in
  macos_app_sandbox_jail.rs) remains open until that lane runs.
- Round-3 update (2026-10-26, capability-harvest): the round-2 macOS lane
  named the cage-persists failure the instrumentation was built for — the
  copied test-binary helper links the runner's nix libiconv, which the App
  Sandbox cage correctly refused to load (`dyld: Library not loaded ...
  sandbox blocked open()`), so the helper never ran. The helper is now a
  tiny generated C program compiled at test setup with `cc -O1` against
  `/usr/lib/libSystem.B.dylib` only and gated by `otool -L` in the test
  (any foreign dependency fails loudly); the protocol, markers, and every
  assertion are unchanged.

## Open: cgroupfs denies rmdir of drained delegated leaves on kernel 6.17-azure, so teardown leaves linger

- Observed: 2026-10-26 (capability-harvest round 3/4).
- Evidence: the round-3 Linux lane's `rmdir failed after 3 attempts` error
  names a leaf whose `remaining members: []` (the verified empty read-back),
  and the same error's parent probe reads
  `/sys/fs/cgroup/sea-forge: mode 755 uid 1001 gid 1001` — runner-owned, the
  same uid as the deleting process, so the VFS permission check was
  satisfied and the denial is cgroupfs-specific. The same probe window shows
  the leaf's `cgroup.procs` writes and the root's `mkdir` succeeding while
  the `cgroup.kill` write and the leaf `rmdir` are denied.
- Impact: on such kernels an otherwise-clean teardown cannot delete its
  leaf; without a degrade the settled run fails on pure hygiene. Leaves
  linger under `/sys/fs/cgroup/sea-forge/` until `destroy_process_leaves`
  re-attempts them (or the kernel releases them).
- Next move: landed in round 4 (crates/sea-forge-sandbox/src/cgroup.rs):
  an EMPTY leaf whose rmdir fails EACCES/EPERM/EBUSY after the bounded
  retries is printed on stderr, recorded for `destroy_process_leaves` (the
  owner-prefix scan re-adopts and re-attempts it under the same degrade
  rule), and teardown succeeds; a non-empty leaf remains
  `KillError`/error. Candidate root causes: cgroupfs delegation propagation
  limits on this kernel denying control operations the file modes appear to
  grant; candidate upstream note against cgroup-v2 §2-5-2 delegation
  semantics. Close this entry when a kernel upgrade (or an upstream
  explanation naming the required operation) lets the sweep's rmdir succeed
  on the lane.
- Scope: kernel-side behavior, not fixable from this repository; the
  degrade keeps containment claims independent of removal hygiene.

## Open: lifecycle admission control for cgroup-degraded backends (review pass 1, High-3/High-5 partials)

- **Evidence**: codex review pass 1 (`review-pass-1` in this session's log, severity Critical 0 / High 5 / Medium 10 / Low 1): without delegated cgroups and without `SEA_FORGE_REQUIRE_CGROUP=1`, Local/Jail/Linux execution continues with process-group-only cleanup, and a setsid/double-fork escapee survives (Local is trusted-host by contract; Jail degrades with a typed `ProcessGroup` claim). The macOS census cannot observe a double-fork daemon that reparents before any sample (group teardown verified; descendant completeness best-effort).
- **Impact**: on such hosts, a workload's detached descendants outlive the run and can write inside granted trees after completion. This is the documented capability boundary, honestly labeled — not a silent downgrade — but it is a real boundary.
- **Next move**: an admission-level lifecycle requirement: a workload/plan flag requiring verified descendant containment that makes `execute` fail closed (`lifecycle_containment_unavailable`) when the backend cannot provide it, instead of degrading. Owner: sea-forge-runtime admission + the sandbox capability declarations; spec change required (public contract).

## Open: F15/F17 tally-vs-pass design dispute stands (pass-2 review R7/R8) — BLOCKED is not PASS

- **Evidence**: adversarial review pass 2 (2026-10-27, `c81f6307..2e83e508` + pass-2 fixes), findings R7 (F15) and R8 (F17). R7: outside REQUIRE lanes, a scenario whose enforcement prerequisite is unavailable prints `BLOCKED`, increments an atomic, and returns — libtest counts it as a passed test, and the guard only fires when the matching `SEA_FORGE_REQUIRE_*` variable is set; passing-test output may also be captured. R8: the F17 deny probe accepts non-arrival (`NO_PROXY_DISCOVERABLE`/`PROXY_UNREACHABLE`/`PROXY_NO_RESPONSE`) with an unchanged arrival log, and its listener control proves host-loopback reachability, not the guest→proxy→target path, so the deny claim stays narrowed to non-attribution. Both duplicate disputes already accepted in pass 1.
- **Decision (design, unchanged)**: BLOCKED is not PASS and never reads as one: every BLOCKED scenario prints its tally line on the suite output, the `no_blocked_scenarios_in_required_mode` guards fail any required lane (`SEA_FORGE_REQUIRE_LANDLOCK_NET=1`, `SEA_FORGE_REQUIRE_CGROUP=1`, `SEA_FORGE_REQUIRE_LINK_PRIVILEGE=1`, `SEA_FORGE_REQUIRE_WORKLOAD_ISOLATION=1`) that finished with a nonzero tally, and CI sets those REQUIRE variables so the lanes cannot silently skip. What the dispute leaves open is the harness shape: the counts are in suite output, not a machine-readable result format that excludes BLOCKED scenarios from pass totals.
- **Next move**: only if the dispute is re-raised: move optional prerequisite-dependent scenarios to a result harness that reports BLOCKED separately and excludes them from libtest pass counts, or fail unavailable prerequisites in ordinary security tests outright. Owner: sea-forge-sandbox/case-runner test harnesses.

## Open: `post_start_internal_error_is_run_correlated_and_traced` fails on the WSL2 workstation

- The full workspace gate reproduced the failure on `0ab02a6b`. The equivalent local fixture confirmed that the sandbox warning about an undelegated `/sys/fs/cgroup/non-systemd` precedes the JSON `internal_error` diagnostic on stderr.
- The lifecycle test expects stderr to contain a single JSON document. It stops at parsing and leaves the run-correlated trace assertion unverified on this host.
- Rerun with an operator-provisioned, writable cgroup-v2 delegation through `SEA_FORGE_CGROUP_ROOT` or on the existing cgroup-enabled CI lane.

## Open: Request ids are cell-global, so one identity-bound actor can squat another's id

- Observed: 2026-11-26 (pass-3 review M3 of the replay-ownership branch).
- Evidence: per-verb policy authorization runs inside each handler, after
  `dispatch_admitted`; only the identity gate precedes admission. Any identity-bound actor therefore
  creates the admission claim and the correlation record for a caller-chosen `request_id`, and a
  later request with that id from another actor is refused `idempotency_unverifiable`
  (`reason_code` `orphan_claim` or `legacy_unclaimed`). Measured with strace on the claim unit test:
  each first-seen protected request adds one directory under `ledgers/` with three files
  (`entries.jsonl`, `mmr.json`, `stream.lock`), one rename and two fsyncs, plus one
  `requests/<id>.json` correlation record; neither has a retention bound.
- Impact: a trusted-but-misbehaving principal can make another principal's chosen ids unusable, and
  ledger directory count grows with distinct request ids. Namespacing only the claim by owner does
  not close it, because the correlation record is also keyed by the bare id and the id is persisted
  unscoped in case-level records and read back by the Go client and the Workbench.
- Next move: scope the request id by the verified owner at the dispatch boundary (claims,
  correlation and `request.get_status` together), give `request_status_audit` grants an owner
  qualifier, move claims into one indexed stream per owner, and add retention. This is a
  contract change to the status request and its schema, so it needs its own work packet.
- Scope: deliberately not done in the receipt hardening branch; the existing owner binding still
  refuses any cross-actor reuse, which is fail-closed.

## Open: Interfaces still break without compatibility shims (blocks 1.0)

- Observed: 2026-12-05.
- Details and close condition: `.agents/DEBT.md` REL-01. The owner asked for the full entry to live there.
- Impact: releases stay below 1.0 (`bump-minor-pre-major`, PR #179) until the public surfaces have a deprecation rule.

### J-CAP-suspend: resume-while-draining asserts a race it does not await
- Date: 2026-12-08
- Location: `test/J-CAP-suspend.test.ts:113` (resume while a graceful stop is still draining)
- Debt: the test suspends 100 ms into a 300 ms in-flight MCP call and then asserts `respawned` immediately. Under CI
  scheduling the in-flight call has not necessarily reached the server when the suspend commits, so the drain produces no
  terminal record and `resume` legitimately returns `respawned: []`. It fails intermittently (observed on Workbench #51
  at commit 9dd76d6 and again on #52 at 0c192aa) and passed on every local run and on re-run. The test name states the
  behaviour it wants (resume waits for the terminal record), so a retry around the assertion would hide a real
  regression; the fixture needs a deterministic "the call is in flight" signal before the suspend.
- Evidence: `J-CAP-suspend.test.ts:113` annotation diff on `"respawned"`; 34 pass locally for J-CAP-suspend + J-CAP-mcp;
  passes 7/7 twice standalone.
- Confidence: high
- Closure: add a deterministic in-flight signal to the stub before suspending (or have `installAndStart` return one), then
  assert without retry. `test/J-CAP-suspend.test.ts` and the mcp stub helper. Size S.

### SLP-CW-1: `plans` keys authoritative state on a payload field, and agent runs may establish its events
- Date: 2026-12-08
- Location: `cognate-workbench/src/projections/plans.ts:40,50` (key = `${event.tenant}/${payload.sessionId}`); the grant is `ESTABLISHING_PRODUCERS["plan.*"] = ["agent.coding"]` in `src/server.ts:484` area
- Debt: The owner authorized `agent.coding` to establish the four enumerated `plan.*` types *scoped to the agent's authorized planning context*. The grant is implemented; the scoping is not. The projection derives its row key from `payload.sessionId`, which the emitter chooses, so a coding run that emitted a plan event naming a different session would write that session's plan row. That is the one place left where authority-critical state is keyed on a payload field rather than on a runtime-established fact (`event.scopeId` exists for exactly this, and nothing else in the SLP work trusts a payload).
- Evidence: `plans.ts:40` and `:50` both build the key from `payload.sessionId`; `src/agents/agentCoding.ts:580,587,773,785,791` emit with the run's own `sessionId`, so the legitimate path is correct. Exploiting it needs *agent code* to choose a foreign session — the model cannot, because no tool exposes an emit with a caller-supplied `sessionId`. So it is a violated invariant with no current attacker path, not a live exploit.
- Confidence: high (code read, both lines).
- Closure: bind the run to its session at start (`scopeId` = session id, the runtime's existing notion of a run's scope) and key authoritative plan events on `event.scopeId`, keeping `payload.sessionId` only as the legacy fallback so history stays readable. Needs a decision on whether `scopeId` becomes the session binding for session runs. Files: `src/projections/plans.ts`, the session run-start path, `test/slp-authority.test.ts`. Size M.

### J-CAP-t3-review-r4 handshake assertion is timing-flaky in CI
- Date: 2026-12-08
- Location: `cognate-workbench/test/J-CAP-t3-review-r4.test.ts:175` — `expect(client.invoke("capability.mcp.start", …)).rejects.toThrow(/handshake/)`
- Debt: The assertion depends on a handshake failing before `graceMs`/`killMs` (both 400 ms in the test) elapse. In CI shard 2 it resolved instead of rejecting, failing the shard on a branch that does not touch MCP: `mcpManage.ts:326-335` only rejects after `McpClient.connect` throws. A test that can pass by winning a 400 ms race will keep failing unrelated PRs, and the usual response (rerun) hides real regressions in the same shard.
- Evidence: failed on Workbench #54 (`verify` run 48169833712, `Expected promise that rejects` / `Received promise that resolved`). Same test passes **38/38 three times locally** on the failing branch, and the branch touches no MCP file. Rerun of the failed job was the only remedy available.
- Confidence: high (log line plus three local runs).
- Closure: make the junk server's handshake failure deterministic (an unresponsive stub with a shorter, injected timeout) instead of racing the supervisor's grace/kill budget. Test-only change; files: `test/J-CAP-t3-review-r4.test.ts` and whatever fixture provides the junk server. Size S.

### SLP-CW-2: nothing records which world produced a piece of evidence
- Date: 2026-12-08
- Location: `cognate-workbench/src/projections/sessionHarnessBindings.ts:44` (`posture` read from `payload.posture`); the settlement path `src/settlement/realitytrace.ts:105` + `orchestrator.ts:138` run a verifier under a containment config and derive evidence, but no evidence row records that world's determination
- Debt: Settlement condition 6 — evidence produced during uncontained execution must not acquire trusted status by being replayed or rebuilt under containment — has no implementation. The fact that would close it (the producing world's containment determination) is not written anywhere: the harness binding takes `posture` from the emitter's payload, and the settlement path knows the containment config at verification time but stamps nothing on the result. So a rebuild under containment stamps the record with the wrong world, which is precisely the laundering path.
- Evidence: `sessionHarnessBindings.ts:44` takes the value from the payload; `grep` for `posture` across `src/projections/` finds no other site and there is no evidence-side equivalent.
- Confidence: high for "not implemented"; medium for the exact closure shape.
- Closure: stamp the producing world's determination on the record at production (the runtime's `standing`/metadata mechanism already does this for authority — evidence needs the equivalent), and have consumers read that stamped fact rather than re-deriving it at fold. This is the same *pattern* as SLP-CW-1: a fact that must be runtime-established rather than payload-supplied, which is why the two should be decided together. Size M.
