# CognitiveOS #108 convergence — frontier handoff (2026-12-04)

Spec issue: #135. Tickets: T1a–T14 (#136–#150). Work spans four repositories, each with its
own `integration/cognitiveos-108` branch:

| repo | integration worktree | branch |
| --- | --- | --- |
| SEA-Forge | `/home/sprime01/projects/_wt/cog-os/sea-int` | `integration/cognitiveos-108` |
| Cognate | `/home/sprime01/projects/_wt/cog-os/cognate-int` | `integration/cognitiveos-108` |
| Cognate Workbench | `/home/sprime01/projects/_wt/cog-os/cwb-int` | `integration/cognitiveos-108` |
| Horizon | `/home/sprime01/projects/_wt/cog-os/horizon-int` | `integration/cognitiveos-108` |

Tickets live in the SEA-Forge tracker: `gh issue view <n> -R GodSpeedAI/SEA-Forge`.

## Landed and verified on the integration branches

### T1a (#136), T1b (#137) — landed before this session
`sea-int` `9bce7acd`; `cognate-int` `ae1883c1`; `cwb-int` `90658c9`; `horizon-int` `1734c58`.
T1b vendored the converged 0.11.0 Cognate SDK tarballs, switched `receiptRelay.ts` to
`buildSettleReceiptRelayRequest`, aligned `DOMAINFORGE_LOCKSTEP` to 0.23.0, and enforced the
exact-version Cognate gate in Horizon. The #108 joined authority-settlement proof
(`J-SEA-FORGE-AUTHORITY`, `J-SW01-SETTLEMENT`, `J-SW02-PROOF-CONTRACT`) passed against the real
server, DomainForge 0.23.0, RealityTrace 0.5.0, `SWE_SEED`, bwrap 0.12.0 and pg0.

### T2 (#138) — Cell security profiles and hardened `server.sock` mediation: LANDED
- SEA-Forge: `81fca95b` (feature) merged at `9b376846`, plus `7a0d25b4`, `d5aa2f53`, `8ba5e432`
  (fixture corrections for the hardened profile on this host).
- Horizon: merged on the line leading to `37e620e`; the gateway install writes a Hardened
  Gateway Cell (gateway/runtime/socket-group accounts, `0o660` `godspeed-sock`,
  `authority_profile: hardened`) and refuses a Workbench account inside that group; Rootless Dev
  Cell is explicit opt-in and fails closed on a non-loopback public URL.
- Verified this session: `cell_security_profiles` (3 pass) on SEA-Forge; `cargo fmt --check` exit 0;
  Horizon `bun test test/cell-security-profiles.test.ts` 3 pass.

### T3 (#139) — Workbench SQLite local store cutover: LANDED
`0af60ae` merged at `89371fe` (status rev 80 at `4a92e98`). Local Cell storage defaults to
`<home>/workbench.sqlite`; `COGNATE_POSTGRES_URL` stays an explicit opt-in;
`COGNATE_PG0_OPT_IN=1` keeps bundled pg0; legacy pg0 data produces a non-blocking notice naming
the location, the variable and the manual export route. Verified this session:
`store-sqlite-cutover` 11 pass, `bun run typecheck` exit 0.

### T4 (#140) — `/desk` route, one local default Cell, `environments.toml`: LANDED
`05cde36`, `4711509`, `be3da6d` merged at `37e620e`/`96cb5f4`/`ac8d001` (status rev 42 at
`eb8a515`). `/workspace*` retired, remote panel under `/desk/remote/*`, catalog and
handler-binding checks follow the new routes, and environments hold endpoint + device metadata
only. Horizon's integration record for rev 42 states: `bun run check` exit 0, route census 71
answered routes all named, boundaries ok, `bun test` 1794 pass / 0 fail. Verified this session:
`test/environments.test.ts` 47 pass; `bun run check` ok.

### ADR-0014 — provider-stop delivery (new, landed this session)
`cognate-int` `9220e5a7`, `cwb-int` `0a2b619`. A `SettleCancel` write that fails after the
provider has been told to stop no longer escapes as `failed_precondition`: the lost write is
recorded for the next reconcile pass and the capability reports `providerCancel: "pending"`.
Delivery is at-least-once; the provider effect is idempotent and sticky on the child run id, and
a conformance kit (`rlmProviderConformance`) now enforces that obligation. It resolves the
open DEBT entry about a stop delivered twice.

## Verified this session (evidence for closing tickets)

### T8 (#144) — bounded `rlm.*` child delegation: IMPLEMENTED, 57/57 green
`src/capabilities/rlmGoverned.ts` already derives parent lineage, depth and Expert Assignment
scope from the registered assignment (never the request), refuses out-of-grant and effectful
tools for a child, refuses unverified/uncontrolled egress while admitting operator-declared
host-mediated containment, and refuses when the parent's remaining ceiling cannot cover the
requested reservation.

Evidence: `bun test --timeout 60000` over `test/J-RLM-child-run.test.ts`,
`test/rlmAdmissionGuard.test.ts`, `test/rlmEgressBilling.test.ts`, `test/rlmRootBudget.test.ts`,
`test/J-RLM-contained-port.test.ts`, `test/J-RLM-contained-port-server.test.ts`,
`test/J-RLM-contained-port-seccomp.test.ts`, `test/J-RLM-egress-bwrap.test.ts`
→ **57 pass, 0 fail, 12 skip** (every skip is a real-bubblewrap containment proof; they need
`just setup-bubblewrap` and `COGNATE_REQUIRE_BWRAP=1` via `just test-containment`).
The ticket's ACs are witnessed by name: "refusals happen before dispatch", "depth reuses the
Team maxDepth semantics", "while governed admission is closed a child gets no workspace-write mode
and no mutating tool", "reservations accumulate: a second child that pushes past the ceiling is
refused".

### T11 (#147) — Safe Mode, `experts.restore`: IMPLEMENTED IN PART, 160/160 green
`src/workbench/safeMode.ts` derives safe mode from durable facts (a core violation unresolved, or
two boots with the same extension set attempted and never ready), allows only the operator-only
`workbench.safemode.cleared` lift, and restricts what may be written while safe. `experts.restore`
and its blocked and safe-mode variants are covered.

Evidence: `bun test --timeout 60000` over `test/J-CAP-safe-boot.test.ts`,
`test/J-CAP-safe-control.test.ts`, `test/J-CAP-safemode.test.tsx`,
`test/J-EXPERTS-restore.test.ts`, `test/J-EXPERTS-restore-blocked.test.ts`,
`test/J-EXPERTS-restore-safe-mode.test.ts`, `test/workbench-shellsafety.test.ts`
→ **160 pass, 0 fail**.

Gaps against the ticket text (implemented nowhere):
- `godspeed doctor` does not exist. There is no `godspeed` dispatcher binary in SEA-Forge, Horizon,
  Cognate or Workbench; `just doctor` is a SEA-Forge shell script, not the ticket's CLI command.
- The "outer" `--safe-mode` recovery shell that boots independently of `DurableStore`,
  `server.sock` and provider keys is absent. Workbench's safe mode is deliberately derived, never
  a flag, and it reads the durable store, so it cannot boot when the store fails.

## Not started (no implementation found)

- **T5 (#141)** remote ingress consolidation. Horizon serves `/desk`, `/desk/pair`, the `/m` phone
  pages, and the T2 fail-closed gates, but there is no single-ingress consolidation, no
  `godspeed pair --bootstrap` CLI, and no `device:<id>` per-action `UV=true` P2 gate.
- **T6 (#142)** trace correlation. The Horizon Workshop adapter already forwards
  `CaseContext`/`assertedBy`/`worldCorroboration` (`de33473`); SEA-Forge server span propagation,
  `(trace_id, case_id, assignment_id, world_ref)` in authority/SFWP records, and optional
  `trace_id`/`assignment_id` in sxr observation metadata are absent.
- **T7 (#143)** Connect RPC replay/idempotency. The durable store already offers the primitives
  (`streamSequence`, `readStream({afterSequence})`, `commit({idempotency:{scope,key,fingerprint}})`
  returning `{kind:"duplicate", result}`, `onCommitted`), but the envelope contract lives in
  Cognate's `packages/protocol-connect`, which Workbench consumes as a published 0.11.0 tarball.
  Implementing T7 therefore requires a Cognate protocol change plus a re-vendor of the
  Workbench and Horizon tarballs — the same loop T1b performed.
- **T9 (#145)** `case.escalate -> gauntlet run` escrow. The earlier escalation capability
  (`f26636d`, branch `ticket/122-gauntlet-escalate`) was deliberately dropped (`52ee3fd`, branch
  `cognitiveos/122-drop-gauntlet`), so atomic `BillingReservation` escrow has no implementation.
- **T10 (#146)** null-origin sandboxed generated apps. No `sandbox=`, null-origin, CSP or
  `postMessage` bridge code exists in Horizon `src/`.
- **T12 (#148)** unified 3-step `/desk` onboarding. Only the older `workspace-onboarding` test
  exists; no 3-step wizard.
- **T13 (#149)** prebuilt 7-binary installer. Packaging exists as a first-class Linux arm64 target
  (`fce99e39`, #106) and `deploy/package.yml` ships release artifacts, but the seven-binary
  x86_64/aarch64 mise and native installer, the zero-`rustc`/`uv` default Cell, and the timed
  clean-host acceptance runs are not implemented.
- **T14 (#150)** BM-RTO re-baselining and retirements. `apps/godspeed-casework-go`,
  `apps/godspeed-cognitive-ui`, the Tauri shells, `workbench/` and the legacy UI are all still
  present; the workspace has 27 crates while `AGENTS.md` still says 22.

## Ordering for the next pass

`godspeed` CLI is a shared dependency of T5 (`pair --bootstrap`), T11 (`doctor`) and T13
(installer). Build it once, then T5 → T10/T12 (Horizon, one branch at a time: all three touch
`src/app.ts`); T6 (SEA-Forge first, then the Horizon adapter); T7 (Cognate protocol release,
re-vendor, then Workbench persistence); T9 (Workbench + SEA-Forge); T13 → T14 last, since T14
deletes surfaces T10/T12 touch.

## Environment facts recorded during this session

- The host rebooted mid-session; `/tmp` is a tmpfs and lost every earlier gate log. Background
  gates must write to a durable path (`/home/sprime01/projects/_wt/cog-os/_logs/`).
- pg0 is not started automatically. `packages/runtime-bun/test/rlm-recovery.test.ts` needs
  PostgreSQL and fails 7 tests with a 5 s connect timeout until
  `cd cwb-int && ./.tmp/pg0/pg0 start --name cognate-dev` runs; with it up the suite is 10 pass.
- The team/teammate runtime in this environment fails every delegated run
  (`plugin-sandbox process exited (code=null, signal=SIGTERM)` and `plugin-sandbox call timed out
  after 3000ms: invokeHook`). Synchronous sub-agents work.
- The Cognate integration worktree carried uncommitted ADR-0014 work across the reboot
  (an untracked ADR, a report, and two new test files); it is now committed as `9220e5a7`.

## Tracker entries created for the gaps (2026-12-04)

Four tickets were added as sub-issues of #135, each unblocked, and five native blocked-by edges were set
to the tickets that genuinely gate on them:

- **#152 T15 — `godspeed` CLI dispatcher and `doctor` Cell diagnostics.** Blocks #141 (T5 bootstrap), #147
  (T11 doctor) and #149 (T13 installer entrypoint).
- **#153 T16 — resumable idempotent Connect RPC stream envelopes: runtime release and consumer
  re-vendor.** Blocks #143 (T7).
- **#154 T17 — real-bubblewrap containment proof lane; a skipped proof cannot pass.** Blocks #150 (T14
  final gate).
- **#155 T18 — fail-fast PostgreSQL precondition in store-backed suites.** No dependents; it removes the
  false-failure signal seen here as 7 × 5 s rlm-recovery timeouts.

Bodies extended with verified current state so an implementer starts from fact, not from assumption:
#141 and #143 (what already exists, what does not), #144 (implemented; 57 green, 12 containment skips),
#145 (the `ticket/122-gauntlet-escalate` premise corrected — the capability was deliberately dropped, so
escrow starts from zero), #147 (inner safe mode green at 160; outer shell and doctor absent), #149
(packaging is compiler-heavy only) and #150 (measured 27 crates against a documented 22; the final gate
needs #154). #135 was left unmodified.

The resulting frontier is #141 and #142; #152, #153, #154 and #155 are grabbable immediately.
