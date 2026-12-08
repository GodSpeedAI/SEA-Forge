# SLP implementation — continuation record (2026-12-07)

Written at a capacity stop, not a design stop. The design baseline is settled and published: PR #197,
merged `77fdd9ce`, status rev 485, package at `.agents/reports/2026-12-06-semantic-least-privilege/`.
This file is **untracked**; publish it with the next SEA-Forge change.

## Where the work stands

| Item | State |
| --- | --- |
| Cognate PR **#105** — `feat(projections): derive each event standing at the fold` | **MERGED `7eeac555`** (squash; CI green: `verify (ubuntu)`, `pack` + clean-room install, analyze, CodeQL, private-path + secret scans). Worktree `~/projects/_wt/cognate-slp` still exists but its branch is merged — branch **from fresh `origin/main`** for slice 2 |
| Review findings on #105 | both resolved. `runner.ts:172` fixed (two-argument call when no resolver; arity pinned by test). `types.ts` "do not edit" finding **skipped with evidence**: no such rule exists; `AGENTS.md:35` says "No contract is frozen yet … Change public contracts deliberately and update their proofs" |
| Design decisions 8, 12, 22–24 | **authorized** by the owner (2026-12-07); still unimplemented |
| SEA-Forge | unchanged by this workstream; `#190` slice 3 (Horizon D8) is a separate front |

## What slice 1 established (and did not)

`ProjectionRunner` takes an optional **standing resolver**, derives the standing once per event, and hands it to
`apply` — so every folding path (catch-up, retry, rebuild, live) derives it identically from what the runtime
recorded, never from age or payload. Vocabulary is RealityTrace's: `decision | enforcement | observation |
claim | legacy`. Ungoverned consumers are unchanged, including call arity.

**Not established:** no projection refuses to establish state from a `claim` yet, so **the security property does
not exist yet**. Nothing is verified under effective containment. **No settlement condition is satisfied.**

## Concurrent work — do not absorb

- **Cognate-Workbench #41** ("T4a presentation slots and safe mode") is `DIRTY` **at merge time** and touches
  `src/workbench/operatorGuard.ts`, `src/workbench/safeMode.ts`, `src/workbench/types.ts`, `src/server.ts` — the
  same files later slices need. Build off `main`, never off that branch.
- **SEA-Forge #190** (Horizon D8) and **#166** (A/A run, live) are independent; neither blocks this workstream.
- Local checkouts are stale: SEA-Forge `main` −18, Cognate −9, Cognate-Workbench −2. Always branch from
  `origin/main` in a fresh worktree (Cognate-Workbench `origin/main` = `6a0eab1`, the commit the design anchors cite).

## Exact next executable step: slice 2 — the emission seam

1. Worktree `~/projects/_wt/cognate-slp`, branch `feat/slp-enforcement` (or a new branch off updated `main`).
2. **Seam:** `append` in `packages/runtime-bun/src/executor.ts:136` (commit at `:167-182`). It already has
   `core`, and `Core` carries `governor` (`packages/runtime-bun/src/core.ts:23`); the governor is the policy's only
   caller (`governed-operation.ts:8,227`). **Extend `Governor` with one locally-decided event action** — do not add
   a second policy path, and do not send it to the external authority (constraint 1: the two new actions join the
   class decided locally, because a rebuild over a whole log cannot depend on the governor's remote call).
3. Behaviour to test first (red): with enforcement required, an append of an event type the policy refuses is
   **refused and not committed**; with the option absent, every existing append path is unchanged.
4. Then the conformance test the design requires (constraint 2, "every path"): name every append path that is
   neither behind the check nor on the runtime-written list, and fail when a new one appears.
5. Then `event.emit` / `event.establish` join `ActionPolicy`'s vocabulary (`packages/runtime-bun/src/index.ts:17-20`),
   with the one optional request field for what a caller cannot hold; `RuntimeOptions` gains one option that makes
   enforcement required, and the runtime refuses to start unless the installed policy answers both actions.

## Chain after that (settled order)

3 → Workbench policy (pure and local) → first authority-critical projection (`sessionTaskBindings`) for the
**thin end-to-end proof** the owner asked to reach early → the other seven projections from "Where else the class
exists" → rows carry standing + direct readers treat run events as claims → guards (G3, defaults 8 and 12) →
`read` joins the gate (G1) → containment admission (G9) + defaults 22/23/24 → context receipts (decision 18) →
security-conformance battery under effective containment, with blocked reporting.

Cross-repo ordering: **Cognate must release before the Workbench pins it** (decision 13).

## Settlement ledger

| # | Condition | Status |
| --- | --- | --- |
| 1 | identity runtime-bound | not exercised |
| 2 | recording runs / confused deputy | not started |
| 3 | emitters + dynamic sites | not started (mechanism available) |
| 4 | agent-authored decisions as claims | mechanism available; nothing uses it |
| 5 | integrity-critical surfaces | not started (defaults 22/23 authorized) |
| 6 | uncontained evidence not laundered | replay re-derives standing; no attribution written |

Nothing in this workstream may be described as settled until each passes **under effective containment**.


## Slice 2 — emission seam (Cognate PR #106, open; CI running at hand-off)

Branch `feat/slp-emission`, commit `afe200b9`, worktree `~/projects/_wt/cognate-slp`. Merge when the gates pass
(`gh pr merge 106 --squash`).

**Landed in the branch.** `Governor.decideEmission` asks the **existing** `ActionPolicy` for `event.emit`, resource =
event type. The guard is in `append` — the single function every run append passes through, terminal included —
and `EventEmissionRefused` throws **before** `store.commit`, so a refused event is never persisted.

**Provenance.** The caller is `recordedActor`, folded once from the run's first committed event
(`view.startedBy` + `startedByKind`) and reused for the run context; the agent rides the single optional request
field. Adversarial test: a payload claiming `mallory` does not reach the decision, which sees `operator-1`.

**Opt-in.** `RuntimeOptions.eventAuthority?: "enforce"`. Absent: nothing decided, ungoverned consumers unchanged
(tested). Present: every append decided.

**Still missing, in order:**
1. **Admission**: the runtime refuses to start when a host requires enforcement and the policy cannot answer, and
   the Workbench's authoritative-mode check refuses unless enforcement is on. Without this, optionality is a
   bypass by silence — the owner's first consideration.
2. **Structural bypass test**: the append-path conformance test must *detect a new bypass path*, not check a
   static inventory. The current single-guard shape is necessary but not yet proven structurally.
3. **`event.establish`** and the first authority-critical projection (`sessionTaskBindings`) for the thin vertical
   proof: a persisted claim must not establish state, on replay and rebuild too.

## Reconciliation note (2026-12-07, second session)

A `git worktree add` interrupted by a 30 s command cap left a worktree locked in `initializing` with 12,555 staged
deletions; `git worktree remove -f -f` cleared it. Worktrees created with `git worktree add` need a background
watchdog, not a foreground timeout.
