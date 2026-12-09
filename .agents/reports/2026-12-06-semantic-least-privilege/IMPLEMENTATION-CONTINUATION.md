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
## Slices 3–4 — terminal integrity, establishment, and runtime-written standing (Cognate PR #107)

Branch `slp-next`, commits `8ef61849` (slice 3) and `a78fe930` (slice 4). **Merge when green.**

**Slice 3 — terminal integrity.** `append` takes an `origin` that **defaults to `agent`**, so a new internal path
fails closed (it is decided) unless it opts out; exactly one site opts out — the terminal write. A refused terminal
would have left a run active forever. `run.cancelled` and the assignment terminals already commit directly to the
store and were never inside the seam.

**Bootstrap authority — verified, no circularity.** `run.started` is not committed through `append`: `run.start` is
governed on the authenticated caller (`service.ts:60`) and the event commits via `store.commit` (`:139`), recording
`startedBy`/`startedByKind` from `caller.actor`. The emission rule therefore never authorizes the event that
establishes the identity it depends on. No second identity mechanism was introduced.

**Slice 4 — establishment and standing.** Emitting and establishing are separate questions. `event.emit` refuses the
write; `event.establish` decides whether what was emitted may establish authoritative state, and a refusal still
records the event **as a claim**. The runtime writes `standing` into metadata *after* spreading caller metadata, and
`append` **refuses** any caller-supplied `standing` outright (defence in depth: `ctx.emit(type, payload)` takes no
metadata at all, so an agent cannot supply it through the public path either).

| Situation | `metadata.standing` |
| --- | --- |
| runtime-origin (terminal) | `enforcement` |
| agent-origin, establishment allowed | `decision` |
| agent-origin, establishment refused | `claim` |
| agent-origin, enforcement off | `legacy` |

**Evidence:** 9 behavioural tests in `packages/runtime-bun/test/event-authority.test.ts`; `bun run typecheck` clean.
Covered: refused emission not committed; identity from the recorded principal, not a payload claiming another; the
terminal exemption is exact (the runtime terminal never reaches the policy); every emission refused still ends the run
`failed` with `run.failed` recorded; an agent cannot emit `run.completed` to end its own run as completed; standing is
`decision`/`claim`/`enforcement`/`legacy` as above; a caller passing `standing` still gets the runtime's value;
`runtime.eventAuthority` reports `off`/`enforce`.

## Concurrent work resolved: Cognate-Workbench #41 — CLOSED as superseded

Verified **file-by-file against current `main`**, not assumed from age. Every file #41 touched is already on `main` via
**#47** (`c73253f`): `src/workbench/safeMode.ts`, `src/ui/FragmentSlot.tsx`, `src/capabilities/capabilityRuntime.ts`,
`src/workbench/operatorGuard.ts` and all three T4a tests (`J-CAP-safemode.test.tsx`, `J-CAP-safe-boot.test.ts`,
`J-CAP-safe-control.test.ts`) are **byte-identical**. The only remaining delta was a **regression** — deleting
`workbench.escalation.intended` / `.recorded`, which `main` deliberately retains so historical escalation stays
readable. Closed with that evidence; remote branch `feat/capability-runtime-t4a` deleted. A local branch of the same
name is still checked out in the `gsr-heads/cognate-workbench` worktree (detached HEAD) and was left alone rather than
disturbing another checkout.

## The blocking dependency for the Workbench vertical

Cognate-Workbench consumes Cognate **from npm, pinned at published versions** (`package.json`: `@godspeedai/*` at
`0.10.0`). So the `sessionTaskBindings` vertical proof **cannot** be built on unreleased Cognate code. Order:

1. Merge Cognate **#107**.
2. Cut a Cognate release containing slices 1–4.
3. Bump the Workbench pin, then: supply the standing resolver (reads `metadata.standing`, never payload), make
   `sessionTaskBindings` refuse non-authoritative standings and **count** them rather than drop them, and add the
   authoritative-mode admission check (`runtime.eventAuthority === "enforce"` or refuse to start).

## Release recovery and the review-driven fixes (2026-12-08)

**The release chain was broken before this work started, and that is why 0.13.0 never reached npm.** Facts:

- The manifest on `main` already said **0.13.0** and a GitHub release `cognate: v0.13.0` existed (tag
  `cognate-v0.13.0`, 2026-12-07T01:36Z), but npm `latest` was **0.12.0**.
- `tag-components` is gated on `needs.release-please.outputs.cognate_release_created == 'true'`. On both the
  release-PR merge run (`47730092091`) and every later push it was **skipped**, so the 45 component tags were
  never minted.
- Without those tags, `scripts/require-component-tags.mjs` fails in `release-pr` — so **every push to `main`
  failed the release workflow**, and the failure was self-perpetuating.
- `NPM_TRUSTED_PUBLISHING_READY=true` is set, so publishing was never the blocker.

**Recovery:** `gh workflow run release.yml -f publish-released-version=true` (the workflow's own documented
recovery path: "publish and verify the already-released SDK version at HEAD, never bumps versions"). Result:
`tag-components` **succeeded** (45 component tags minted, public release moved onto the unified tag) and the
publish matrix ran to completion. This also unblocks `release-pr` on future pushes, because the tag requirement
is now satisfied.

⚠️ Consequence to be deliberate about: recovery publishes **HEAD as 0.13.0**, and HEAD now includes slices 1–4,
which came after the 0.13.0 release notes were generated. The notes therefore under-describe the release; the
GitHub release body should be amended to name the SLP work.

## Code review of the standing work (skill: `code-review`, two axes) — findings and fixes

The review ran as two parallel sub-agents (Standards, Spec) against the SLP design. It found one **real bug**:

- **`executor.ts:193` dropped `standing` from the paired assignment event.** The lifecycle envelope rebuilt
  metadata from the lifecycle fields alone, so `assignment.completed`/`failed` folded with **no authority context
  at all** — contradicting the standing table (runtime terminal = `enforcement`). The caller-supplied guard also
  did not inspect `lifecycle.metadata`, the one unguarded metadata carrier.
  **Fixed in Cognate PR #109** with a regression test that opens a run from a real assignment fixture and asserts
  the assignment event's standing is `enforcement`.

Also fixed (Standards axis, PR #108):
- `STANDINGS` is now the single tuple and `Standing` is derived from it — the vocabulary was duplicated in
  `types.ts`, `runner.ts` and `executor.ts`.
- The `apply` doc no longer claims standing appears only when a host configures a resolver (false after the
  default-derivation change), and now states that **`undefined` means no authority context and must not be treated

## Release recovery verified, and release integrity checked (2026-12-08)

The recovery run finished **success** including *Verify public npm publication receipts*. Verified independently,
not assumed from the green run:

| Check | Result |
| --- | --- |
| npm serves 0.13.0 | all sampled packages `latest: 0.13.0`: `runtime-bun`, `projections`, `runtime-api`, `events`, `client`, `cli`, `store-sqlite`, `profile-harness`, umbrella `cognate` |
| Package contents ↔ source revision | every published package carries `gitHead: 9fd7377d`, and **all 46 component tags** (`cognate-*-v0.13.0`) resolve to that same commit |
| Component tags | 46 minted (were 0) |
| GitHub release | `target_commitish` was **`8b00d6d3`** (the pre-recovery release-PR merge) while the tag and npm were `9fd7377d` — **corrected** via `gh release edit --target 9fd7377d` |
| Tarball integrity | `dist.integrity` present on every sampled package |
| Mixed versions | none observed across the sampled graph; publish receipts job passed |

**Notes amended.** The 0.13.0 body described `8b00d6d3` and omitted the three changes that merged after it. It now
names what actually shipped (SEA-Forge#190 proof verification, trust-file naming, and SLP slices 1–4), states the
built revision, and explains the incomplete-then-recovered publication. The already-published **version number and
contents were not touched** — only release metadata was corrected, because overwriting a published version is not an
option.

## Durability of the recovery — Cognate PR #110

The original failure was not silent in the end (every push failed), but its **diagnosis** was: job 1 reported success
while `tag-components` silently skipped, and the error surfaced three jobs later as a tag-count message. #110 adds one
step to job 1: *when no release is being created, the manifest version must already be fully tagged*, otherwise fail
immediately with the remedy (`gh workflow run release.yml -f publish-released-version=true`). It reuses the existing
`scripts/require-component-tags.mjs`, and it **passes in the current steady state** (`all 45 component tags of 0.13.0
exist`), so the happy paths — steady state and real releases — are unchanged.

## Merged

| PR | Commit | What |
| --- | --- | --- |
| Cognate **#108** | `71cf61ed` | standing read from the runtime's own record, no host callback; one `STANDINGS` tuple; contract doc corrected to say `undefined` means no authority context |
| Cognate **#109** | `fb20f6db` | paired assignment event carries its standing (the bug the two-axis review found) + regression test over a real assignment fixture |

## Authority semantics — the refinement to apply in the vertical

Standing is a **necessary classification, not a blanket authorization**. `decision`/`enforcement` says the event came
from a producer permitted to establish *something*; it does not say it may establish *this* state. So
`sessionTaskBindings` must check both:

1. **Standing** — `decision` or `enforcement`; `claim`, `legacy`, and **`undefined`** are refused (fail-closed on
   missing authority context, per the spec's "missing authority context must not produce authority expansion").
2. **Permission to establish this particular state** — the existing mechanism, i.e. the `event.establish` decision the
   runtime already made for that event type. No second authorization system: the projection consumes the decision the
   runtime recorded rather than inventing a rule.

**Runtime-owned writes outside `append`** (`run.started` at `service.ts:116`, `run.state.update`, observations, RLM
control events) carry no standing. They are legitimate runtime *facts*, not authority-critical *establishment*, and
they must stay that way — granting them authoritative standing wholesale to make projections work would be exactly the
expansive move the spec forbids. Consequence for the vertical: the `session.task.bound` path must go through `append`
(so it obtains a standing and an establishment decision) rather than through a direct `store.commit`.

## Next executable steps

1. Merge Cognate **#110** when its CI finishes (it also re-triggers release-please, whose run for the #109 merge was
   cancelled by the immediate second merge).
2. Merge the 0.13.1 release PR → publishes `#108`/`#109` to npm.
3. Bump the Cognate-Workbench pin to 0.13.1.
4. Implement the vertical with both checks above, plus admission that refuses to start unless

## 0.14.0 publication: nearly complete, one package short (2026-12-08, hand-off)

0.14.0 (carrying `#108` and `#109`) is **partly published**. Verified against the registry, package by package:

- **43 of the Workbench's 44 pinned dependencies** are live at 0.14.0, including `cognate-runtime-bun`,
  `cognate-projections`, `cognate-runtime-api`, `cognate-events`, `cognate-client`, `cognate-execution`,
  `cognate-capabilities`, `cognate-store-sqlite`.
- **`@godspeedai/cognate-store-memory` is missing at 0.14.0** (404).
- On the release run `47990861098`, the publish jobs for **`packages/a2a`**, **`packages/cognate`**,
  **`packages/domainforge`** and **`packages/events`** were **cancelled** (`events` later appeared via a second
  dispatch).
- The first `publish-released-version` recovery for 0.14.0 (`47990861098`) published the bulk; a second dispatch
  (`47992168607`) is queued/`pending` at hand-off. The workflow's *Skip packages already on the registry* step makes
  re-dispatch safe and idempotent — it only fills the gaps.

**Exact next step:** when `47992168607` (or a fresh `gh workflow run release.yml -f publish-released-version=true`)
reports, confirm `curl -o /dev/null -w '%{http_code}' https://registry.npmjs.org/@godspeedai/cognate-store-memory/0.14.0`
returns `200`. Then finish the Workbench verification:

```bash
cd ~/projects/_wt/wb-slp          # branch feat/slp-standing, commits cfa2ddc + 04590bc
bun install                        # pin + overrides already at 0.14.0
bun run typecheck
bun test test/slp-authority.test.ts
```

## Workbench vertical: implemented, NOT verified

Branch **`feat/slp-standing`** in `~/projects/_wt/wb-slp`, two commits, **not pushed, not merged, not verified** —
it cannot typecheck until `cognate-store-memory@0.14.0` exists. What is in it:

| Change | File |
| --- | --- |
| Runtime created with `eventAuthority: "enforce"` | `src/server.ts` |
| `ESTABLISHING_EVENT_TYPES` — establishment is a **per-type grant**, so the app's permissive default does not silently make every event authoritative | `src/server.ts` |
| `event.establish` decided explicitly in the action policy | `src/server.ts` |
| Projection accepts only `decision`/`enforcement`; refuses `claim`, `legacy`, **`undefined`**; **counts** refusals instead of dropping them; version `1.1.0` (forces rebuild) | `src/projections/sessionTaskBindings.ts` |

## Correction and the real state of the missing package (2026-12-08)

**I was wrong, and the record should say so.** I reported `cognate-store-memory@0.14.0` as a release-pipeline defect with
"no publish job produced". Neither part held up:

- The publish job **existed and succeeded** (`publish packages/store-memory`, started 05:14:57Z in run `47990861098`).
- Its log shows a real publish with signed provenance: `+ @godspeedai/cognate-store-memory@0.14.0`, transparency log
  entry `4293833593`, shasum `25157ffb…`.
- npm printed *"Your package is being processed and may take a few minutes to become available"*, and my `curl` against
  the version endpoint returned 404 through that window. The package answers 200 now.

My matrix queries filtered on `conclusion` and silently omitted jobs that were still queued, which is what produced the
"no job" claim. **Lesson recorded: a 404 on a version endpoint immediately after a publish is not evidence of a
pipeline defect; read the job log before concluding.**

## Workbench vertical — verified and up for review

Draft PR: **Cognate-Workbench #49**, branch `feat/slp-standing` (3 commits). Verified, not assumed:

| Check | Result |
| --- | --- |
| `bun run typecheck` | clean |
| `bun test test/slp-authority.test.ts` | **7 pass** — establishment allowed writes the row; `claim`/`legacy`/`undefined` establish nothing and are counted; refusals accumulate; replay reaches the same row; policy grants establishment for the dependent type only while emitting stays allowed |
| Resolved graph (lock + `node_modules`, not just `package.json`) | every `@godspeedai/cognate-*` at **0.14.0**; `@godspeedai/domainforge@0.22.2` is an independently-versioned optional transitive dep of `cognate-domainforge`, not a pin mismatch |
| `session.task.bound` provenance | emitted by the `agent.config` agent through `ctx.emit` → `append`, so it genuinely receives a standing and an establishment decision |

**The `overrides` trap, again:** `package.json` pins Cognate in **two** places. Bumping only `dependencies` leaves bun
installing the old version while the manifest claims the new one — `bun pm ls` is the check that catches it.

## Dependency-closure completeness as a release invariant — Cognate #112

Reused the existing gate rather than adding a system. `verify-sdk-publication.mjs` already derived the closure from the
release manifests (`loadReleaseTargets`) and checked availability plus `gitHead` ↔ release commit. Two gaps closed:

1. **Tarball integrity** — `dist.integrity` must be a valid `sha512-…` and is recorded in the receipt, so "the version
   endpoint answers" no longer passes as "published".
2. **Clean install** — `scripts/verify-closure-install.mjs` installs the whole closure into an empty directory from the
   public registry and fails unless every package resolves at the released version. Both run in the existing
   `verify-publication` job, so an incomplete closure fails **release completion**.

**Recovery needed no new mechanism:** the publish matrix already skips packages already on the registry (idempotent
recovery), and the gate now names the missing artifact.

**Tests (15 pass)** reproduce the failure instead of describing it: a missing package fails and names itself; a package
with no integrity metadata fails even though its version endpoint answers; a package built from another revision fails;
a clean install resolving a wrong or missing version is not consumable.

**Pre-existing defect found and fixed:** the target-loading test asserted **45** packages against a config with **46**
paths, so it was already failing on `main`. It now derives the expected size from the release config — the same
"no hand-kept inventory" principle this invariant applies to publication.

## Next executable steps

1. Merge Cognate **#112** when its CI passes (auto-merge is disabled in this repository — merge manually).
2. Merge the Workbench draft **#49** after review (authority code: review deliberately precedes merge).
3. Then continue the SLP chain: the remaining authority-critical projections under the same invariant, then the guards
   (G3, defaults 8 and 12), `read` joining the gate (G1), containment admission (G9) with defaults 22–24, context
   receipts (decision 18), and the security-conformance battery under effective containment.

**Settlement is unchanged: no condition is satisfied, and nothing is verified under effective containment.**

| Admission refuses to start when `runtime.eventAuthority !== "enforce"` | `src/server.ts` |
| Behavioural tests: establishment allowed writes the row; claim/legacy/undefined establish nothing and are counted; refusals accumulate; replay reaches the same row; policy grants establishment for the dependent type only while emitting stays allowed | `test/slp-authority.test.ts` |
| Dependency pins **and the `overrides` block** moved to 0.14.0 | `package.json` |

**The `overrides` trap, worth knowing:** `package.json` pins Cognate twice — `dependencies` *and* `overrides`. Bumping
only `dependencies` leaves `bun` installing the old version while the manifest claims the new one (this cost real time
here: installed 0.12.0 with `package.json` at 0.14.0). Move both together.

`session.task.bound` reaches `append` through the `agent.config` **agent** (`session.recorded` → `ctx.emit`), so it
does receive a standing and an establishment decision — the vertical is viable for the reason the owner asked to
verify, not by assumption.

   `runtime.eventAuthority === "enforce"`, and prove live fold, catch-up, retry, replay and rebuild agree.

  as authoritative** — the spec's "missing authority context must not produce authority expansion".
- Unused `export` removed; misleading test names corrected to state what they prove.

## Still open after the review

- **Projections must refuse `undefined` standing, not just `claim`/`legacy`.** The doc now says so; no projection
  does it yet. This is the first thing `sessionTaskBindings` must implement.
- **Runtime-owned writes outside `append` carry no standing at all**: `run.started` (`service.ts:116`),
  `run.cancel`, `run.state.update`, observations, and the RLM control events. By the spec's rule they must not be
  read as authoritative, and by the same rule an assignment/session event written there cannot establish a binding
  row. This is a real constraint on the vertical proof: the `session.task.bound` path must either go through
  `append` (so it gets a standing) or be explicitly treated as non-establishing.

4. Then the vertical behavioural proof: a persisted claim does not establish a binding row; live fold, catch-up,
   retry, replay and rebuild agree; ungoverned stays unchanged.

## Slice-3 notes on process

- `git worktree add` must run under a background watchdog. A foreground 30 s cap left a worktree locked in
  `initializing` with 12,555 staged deletions; `git worktree remove -f -f` cleared it. **Verify a new worktree with
  `git status --porcelain` before editing.**
- The `cognate-slp` worktree keeps `feat/slp-emission` merged and now works on `slp-next`. If a later slice needs a
  clean base, branch from `origin/main` in a fresh worktree rather than reusing this one.


## Slice 5: one establishment seam, and the operator-only guard that was not guarding

**Cognate #112 merged** (`a55e113a`) — closure completeness is a release invariant. **Workbench #49 merged**
(`3f71e356`) — the vertical.

The standing rule moved out of `session-task-bindings` into `withEstablishmentAuthority`
(`src/workbench/establishment.ts`), applied **once per projection at registration** in `PROJECTION_REGISTRY`. Nine
projections declare the event types they derive authority-critical state from, beside their registration, so the rule is
not copied into nineteen `apply` functions that a new one can forget.

**The rule now follows the design's own words** (§"Nothing is trusted for having been replayed"): `decision`/
`enforcement` establish; **`legacy` keeps its rows** so an upgraded app keeps its bindings and workspaces, marked as
qualifying for nothing; `claim` and absent standing establish nothing and are counted. The first vertical refused
`legacy`, which would have deleted every workspace, model config and plan decision written before enforcement — the
design says those rows remain. `session-task-bindings` bumped to 1.2.0, so a 1.1.0 checkpoint rebuilds.

Three conformance tests make it self-policing: every registered projection must be wrapped, deliberately
non-authoritative, or pending **with a stated reason**; no pending entry may name an unregistered projection; every
declared type must be one the policy actually grants.

**Two projections are pending, each with its reason in code** (`PENDING_AUTHORITY`): `session-assignment-bindings`
folds `run.started`, a runtime-owned write outside `append` with no standing; `workbench` needs its authority-critical
surface enumerated first.

### The finding worth carrying forward

`OPERATOR_ONLY_POLICY_IDS` **was not denying anything to an agent**. It only withheld the *explicit* grant, and the
permissive default at the end of the policy chain answered instead — so an agent run could invoke `session.task.bind`
or `task.move` and change the governing context its own execution is evaluated against. Found by asserting on the chain
that ends in a decision rather than on the set that feeds it. The refusal now happens where it denies and carries
`policyId: slp-operator-only`. **Any future "deny" added to a rule list needs the same check: does a later default
answer for it?**

**Default 12** now stamps a steer with the principal that enqueued it, read from the run context and never from the
input; a payload claiming a different origin is discarded. `J-WB-steering` enqueues with a spoofed agent origin and
asserts the stored one is the operator's.

**G3 verified by reading, not by new code:** `task.contract.update` already refuses while a task is `RUNNING`
(`workbench.ts:308`), and `J-WB-task-contract.test.ts:47` already asserts it. The guard is preserved, unchanged.

**Evidence:** `tsc` clean; `test/slp-authority.test.ts` 13 pass; `J-WB-steering` 2 pass; `J-TASK-session-scope` 5 pass
(the binding still establishes end to end through the runtime with the wrapped projection).

**Not claimed:** no settlement condition is satisfied. Nothing is verified under effective containment.

### Next executable steps

1. Merge Workbench #50 when its CI passes.
2. Default 22: refuse a workspace whose root contains the data home (`storeConfigForHome`), expressed in
   `decideContainment`'s vocabulary so it yields a determination with a reason rather than a new rule type.
3. Default 23: the projection rebuild takes the drain gate.
4. Default 24: the operator preflight before a blocked transition.
5. `read` joins the authority plane as `read.scope` (G1), decided and recorded by the gate.
6. Context receipts (decision 18), then the security-conformance battery under effective containment.

### Correction to the operator-only finding (same day)

The first fix refused **every** operator-only capability to an agent principal and carried `policyId: slp-operator-only`.
That is broader than default 8 asks for, and it preempts the fine-grained operator guard each handler already has —
`buildPolicy` says so in its own comment. It was narrowed to `GOVERNING_CONTEXT_CAPABILITIES`
(`session.task.bind`, `task.move`, `session.harness.bind`), `policyId: slp-governing-context`. Everything else in the
operator-only set keeps its previous behaviour.

The narrowing was prompted by `E2E-case-assignment-handoff` timing out. **That failure is not ours:** the same test
fails the same way on pristine `origin/main` in a clean worktree (exit 1, 65s, `waitFor: Timeout 30000ms exceeded` on
the "Record reconciliation" button), and the test references none of the guarded capabilities. It is environmental and
pre-existing, and it is recorded as such rather than fixed by weakening anything.

**Full suite:** 157 pass, 1 fail (that test). No other regression.

## Slice 6: default 22, and a guard that was too strict

A workspace whose root is, or contains, the app data home is now refused at `workspace.select`, before anything is
recorded (`workspaceSelect.ts`, `containsDataHome`). Textual path comparison, no filesystem access, so the guard cannot
itself fail open on a world whose file system is remote.

**CI caught an over-broad first attempt, and it was mine.** The first version refused overlap **in both directions**. The
converse is not a hole: a contained world binds only the workspace, so a workspace *inside* the data home but outside the
store writes nothing the store owns. The real-bubblewrap suite selects exactly that layout, and `containment (linux)`
went red — a required, fail-closed job that refuses a skipped test. The check is now one direction, and `/` is handled
explicitly. Recorded because the mistake is instructive: **a containment guard must be justified by what the sandbox
actually binds, not by symmetry.**

**Evidence:** `tsc` clean; 16 tests in `test/slp-authority.test.ts` (three for default 22, including the fixture layout
that CI rejected and the prefix case `.database` vs `.data`).

**Note on what this does and does not prove:** the guard is unit-verified at the predicate. The end-to-end refusal is
covered by the containment suite only insofar as that suite selects workspaces, so the real proof belongs with the
security-conformance battery under effective containment, not here.

## Slice 7: the checkpoint trap CI found after the guard was right

Two defects surfaced once the containment job went green and the shards ran:

1. **A wrapped projection kept its inner version.** Wrapping changes what a projection folds, but `version` was copied
   verbatim, and the runner compares versions by **string equality** (`runner.ts:140`). Every checkpoint written before
   the establishment rule would have been reused, keeping rows a rebuild would not reproduce. The wrapper now reports
   `<inner>+slp1` (`RULE_VERSION`), and a conformance test fails if any wrapped projection reports a plain version. One
   line fixes all ten, instead of ten remembered bumps.
2. **`J-CONTEXT-BUDGET` selected the app home itself as its workspace** — the exact layout default 22 forbids. The
   subject of that test is budget accounting, so the fixture now creates and selects a workspace beneath the home. This
   is a fixture correction, not a weakening: the guard's assertion is unchanged and covered in `slp-authority`.

**Evidence:** `tsc` clean; 17 tests in `test/slp-authority.test.ts`; `J-CONTEXT-BUDGET-billing` 3 pass;
`containment (linux)` green on the commit that narrowed the guard.

**What is left, precisely.** Each remaining item needs a decision or a release boundary, not more typing in this file:

| Item | Why it cannot be done inside this repository today |
| --- | --- |
| `read` joins the authority plane as `read.scope` (G1) | needs a new action in Cognate's `ActionPolicy` union → Cognate release → Workbench pin |
| Default 23, the rebuild takes the drain gate | the rebuild lives in Cognate's `ProjectionRunner` |
| Default 24, the operator preflight | a new read surface with no consumer yet; that is a product decision, not an implementation gap |
| `workbench` and `session-assignment-bindings` out of `PENDING_AUTHORITY` | enumeration of ~50 families / a standing for `run.started`, which is a `store.commit` outside `append` |
| Security-conformance battery under containment | needs the enumerated set above to assert against |

## Slice 8: G1 — reads are decided (Workbench #51)

Reads fell through `authority.check` as `not-applicable`, so the `filesystem.read` grant a task contract declares — the
same one the UI shows as the session's read scope — was **never applied**. `decideRead` now decides it under
`read.scope`, and a path that escapes is decided by the separate `outsideWorkspace` grant (`read.outside`), so a read
grant cannot widen scope. No Cognate change was needed after all: `tool.read` is a capability and the agent loop already
calls `authority.check` for every tool, so the decision is recorded like any other. The earlier note that G1 needed a
release was wrong, and this replaces it.

**Evidence:** 19 tests in `slp-authority`; an end-to-end assertion in `J-WB-protected-evidence` that a read is decided
under `read.scope`; `J-WB-steering` + `J-TASK-session-scope` 7 pass; `tsc` clean.

**Correction to the frontier table below:** `read.scope` needs no `ActionPolicy` change. The remaining items that
genuinely need a release boundary are default 23 (the rebuild lives in Cognate's `ProjectionRunner`), the two pending
projections, and the containment battery that depends on them. Default 24 remains a product decision with no consumer.

## Finding that shapes the next slice (do not lose this)

The `workbench` projection stays in `PENDING_AUTHORITY` because a type-only declaration cannot express the design's
table: the same event type may legitimately come from a recording run **or** an agent run, and the wrapper only sees
`standing`, not who produced it. `event.establish` is decided by `authorize({ caller, action, resource })`, so the
**policy already sees the producer** — which means the table belongs there, not in the projection:

* `ESTABLISHING_EVENT_TYPES: Set<string>` becomes a producer-aware rule (type → the producer classes that may establish
  it), transcribed from the design's mapping table ("The mapping. These are the only rows.").
* The wrapper then needs no change: standing becomes the encoding of that decision, exactly as it is now.
* A type with no row is never establishing. `workbench.kernel.observed.*` has no producer at all.

That is the next slice, and it is what lets `workbench` and `session-assignment-bindings` leave
`PENDING_AUTHORITY` — the latter because `run.started` is runtime-authored and would need a row naming the runtime as
producer rather than a new standing class. Sequence it before the security-conformance battery, which needs the
enumerated set to assert against.

## Stopped before the producer-aware table: the mapping has a real gap

I verified the emitters of the declared types before writing the producer rule, rather than assuming they were all
recording-run writes. The first one I checked broke the assumption:

| Type | Emitter | Line |
| --- | --- | --- |
| `plan.mode.changed` | `agent.coding` — **an agent run** | `src/agents/agentCoding.ts:580,587` |
| `plan.todos.updated` | `agent.coding` | `src/agents/agentCoding.ts:773` |
| `plan.review.requested` | `agent.coding` | `src/agents/agentCoding.ts:785` |
| `workspace.added`, `settings.changed`, `model.configured`, `execution.world.connected`, `plugin.installed` | `agent.config` — the recording agent | `src/agents/agentConfig.ts` |

**The design's mapping table has no row for the plan family.** Its last row is "Anything else — no producer may
establish", and plan mode (J-E-plan) is designed so an agent run emits `plan.mode.changed` / `plan.todos.updated` /
`plan.review.*` and the `plans` projection folds session state from them. Applying the table strictly would refuse every
plan event and plan mode would stop working. Granting agent runs the plan family without a row would be exactly the
silent widening the invariant exists to prevent.

So the producer-aware policy was **not** implemented. Nothing is broken: the type-keyed grant is unchanged, `plans` still
folds, and the two projections stay in `PENDING_AUTHORITY`. What is needed is an owner decision: the mapping table gains
a row for the plan family (agent runs may establish `plan.*`), or plan mode is reworked to record through the recording
agent. I recommend the first, on the evidence above.

**This is the concrete blocker**, and it is the one the previous entry predicted: the table, not the mechanism, is what
remains. Everything else in the frontier needs that row to be settled first, because the containment battery asserts
against the enumerated set.

## Slice 9: the producer table, transcribed and then corrected by evidence

The owner resolved the plan-family gap: `agent.coding` may establish the four plan event types **directly**, enumerated
one by one, scoped to planning context. `ESTABLISHING_PRODUCERS` now maps each type to the agents that may establish it,
and the policy compares against `request.agent` — the run's agent, which the runtime recorded and a caller cannot supply.

The plan grant is proven not to leak: a plan-mode transition writes only the session plan key and `task.review.decide`
stays refused to a run; a to-do update writes no `task/` or `review/` key and leaves the contract untouched; a review
request — and even a decided review — never touches the task review row.

**Three of my classifications were wrong, and each was caught by an event rather than by review:**

| I assumed | The evidence | Correction |
| --- | --- | --- |
| the four `plan.*` types come from the recording agent | `agentCoding.ts:580,587,773,785,791` | `agent.coding` |
| `harness.session.recorded` comes from the recording agent | `agentHarness.ts:98` | `agent.harness` |
| capability-lifecycle and grant families are recorder-only | `SLP-REFUSED workbench capability.bundle.registered claim` | the recording run writes them too → `agent.config` row |

I also classified nine types as "no emitter" from a literal pattern match; loop-driven emissions (`emit(t, …)` over
`SESSION_EVENTS`) and test helpers write them. `workbench.capability_runtime.remediation_verified` is the clearest case
— the design already records that two tests write it — and it broke `J-CAP-suspend` until it got a row. **A literal
grep is not an emitter census.**

## Slice 10: the workbench projection is gated, and the recorder is stamped

`workbench` folds 64 event types and was the last real gap. Two writers had no authority context: agent runs (now rowed)
and the **lifecycle recorder** — the one `store.commit` outside the append seam (`lifecycleRecorder.ts:62`). The recorder
now stamps `enforcement`, the same class the runtime stamps for a runtime-origin append, so the design's "system
recorder" producer has an authority context at last. The append path still throws on a caller-supplied `standing`, so
this opens no second way in.

All 64 types are declared, and the conformance test now requires every declared type to be **accounted for**: a producer
row, the recorder stamp, or an explicit no-producer entry. Anything else fails. Only the three
`workbench.kernel.observed.*` types have no producer.

**Evidence:** `slp-authority` 24 pass; `J-CAP-suspend` + `J-CAP-mcp` 34 pass; a sweep of eight suites
(`J-WB-protected-evidence`, `J-WB-review-gate`, `J-WB-task-contract`, `J-E-plan`, `J-TASK-session-scope`, `J-CAP-reload`,
`J-CAP-prerequisite`, `J-CAP-safemode`) 27 pass, 6,345 assertions; `tsc` clean.

## Slice 11: the last write without a standing (Cognate #113)

`run.started` was composed by the runtime inside `run.start` from the authenticated caller but committed outside the
seam, so `session-assignment-bindings` — the last `PENDING_AUTHORITY` entry — could not be gated without dropping every
assignment binding. It is now stamped `enforcement`, with a test asserting the stored event carries it alongside
`startedBy`. That needs a release and a pin bump before the Workbench side can be wrapped.

**Frontier after this:** merge Workbench #52 and Cognate #113; release Cognate; bump the pin; wrap
`session-assignment-bindings` (then `PENDING_AUTHORITY` is empty); default 23 needs the same release train because the
rebuild lives in `ProjectionRunner`; then the security-conformance battery under effective containment.

## Slice 12: 0.15.0, and the gate that failed on its own propagation

Workbench #52 (producer table, gated `workbench`) and Cognate #113 (`run.started` standing) merged; release-please cut
**0.15.0**; the publish matrix ran; and then **the release failed its own publication gate** on
`cognate-store-postgres` — which was published and answered `200` four minutes later.

That is the same npm propagation window I had already been burned by on `cognate-store-memory@0.14.0`, and the script I
wrote to prevent the earlier mistake repeated it. **A gate that fails on propagation is worse than no gate**, because it
teaches everyone to re-run rather than read it. **Cognate #115** gives the clean-install check a bounded retry window
(6 × 60 s), prints the mismatch per attempt so a real gap is visible while it waits, and fails only after the window
closes. Three tests: the pass case, the terminal failure with `attempts: 1`, and a package that appears on the second
attempt.

**The closure is complete and verified independently:** all **45** packages answer `200` at `0.15.0`, checked against
the manifest rather than a hand-kept list.

## Slice 13: the last projection, and `PENDING_AUTHORITY` is empty

The pin moved to 0.15.0 in **both** `dependencies` and `overrides` (59 pins), and `J-WP23-assignment-binding` passes 4/4
— the proof that the stamped `run.started` reaches the gated projection. A nine-suite sweep passes 47/47. Workbench #53
carries it.

`RUNTIME_STAMPED_EVENT_TYPES` now names the whole class of writes that commit outside the append seam and are stamped by
the runtime: the lifecycle recorder and `run.started`. That class is closed.

**One gap found in the release machinery, recorded rather than papered over:** re-dispatching `publish-released-version`
after a release is finalized fails at *Tag SDK packages*, because the tag step is not idempotent even though the publish
matrix is. Recovery therefore reports failure on a complete closure. It fails safe — it under-reports, never
over-reports — but it is wrong and should be fixed.

**Frontier now:** merge #53 and #115; then default 23 (the rebuild drain gate, which lives in Cognate's
`ProjectionRunner` and so needs the same release train); then the security-conformance battery under effective
containment, which is now unblocked because every projection declares what it establishes.

## Slice 14: default 23 needed no machinery

Reading the rebuild path settled it: `runtime.ts` rebuilds a version-mismatched projection and starts each runner
inside one loop (`:402-405`), and the recovery loop that resumes unfinished runs runs **after** it (`:408`). A resumed
run therefore cannot fold against a half-rebuilt projection, and nothing can append behind a rebuild that has not
reached the end of the log. The drain gate the design asked for is an **ordering property that already holds**, not a
mechanism to add — so Cognate #116 pins it with a test rather than introducing a gate nobody would maintain.

The test asserts the property where it is observable: with a shared store and a projection whose version changed
between two runtimes, the checkpoint already carries the new version by the time `createRuntime` returns. A regression
that deferred the rebuild to live folding, or moved recovery ahead of it, fails it.

Merged this round: Workbench **#53** (`c0ed43f3`, the last projection) and Cognate **#115** (`ci(release)` propagation
window). Open: Cognate **#116**.

## What the security-conformance battery still needs (design question, not typing)

The battery must run under effective containment and assert that a persisted `claim` establishes no authoritative
state, end to end, inside a real contained world. The blocker is a fixture question I should not improvise: a governed
Workbench has no seam for injecting a test agent that emits a producer-mismatched type, so either

1. a test-only agent registration seam is added (a real surface, needing its own review as it weakens "no test hooks in
   production builds" if done carelessly), or
2. the battery asserts at the projection and policy seam inside a contained process — weaker (no agent involved) but
   honest, or
3. the battery drives an existing agent through a capability that emits a recorder-only type, which needs one such path
   to exist and be reachable from a run.

Option 3 is the cheapest if a real path exists; option 1 is the most faithful. **This needs a decision before the
battery is written**, because the choice determines whether the claim "verified under effective containment" means
"with an agent in the loop" or not.

## Slice 15: the battery, and settlement condition 4 proven

Workbench **#54** carries both halves I can honestly prove today.

**The gate is armed under real containment** (`test/SLP-containment-conformance.test.ts`): boots a governed server inside
the contained process and asserts the runtime took `eventAuthority: enforce`, every authority-critical projection is
wrapped with an empty exemption list, and every declared type has a producer row, a runtime stamp or a stated
no-producer reason. Registered in `scripts/test-containment.sh`, where `COGNATE_REQUIRE_BWRAP=1` turns a skip into a
failure. Verified both ways locally (skips without opt-in, passes with it).

**Condition 4 is now behavioural, not structural.** An agent run may legitimately emit `authority.decision.recorded`
(the operator guard does it for every refusal) and the settled table permits it to establish that row — so the property
cannot be that the write is refused; it is what the row can reach. An approval-shaped record writes only its own
`decision/` row and touches no `grant`, `capability`, `review`, `task` or `settlement` namespace. `claim` and absent
standing are refused and counted with no decision row; `legacy` keeps its row readable and marks it as qualifying for
nothing.

**A correction to my own expectation:** I first asserted that `legacy` writes nothing. It failed, correctly — the settled
rule keeps historical rows readable and marks them. The test caught my misreading, which is the argument for writing it
against the real projection rather than a comfortable stub.

## The one gap the owner authorization named, and it is real

**SLP-CW-1, recorded in `.agents/OBSERVED_DEBT.md`.** The owner required plan establishment be *scoped to the agent's
authorized planning context*. The grant is implemented; the scoping is not. `plans.ts:40,50` build the row key from
`payload.sessionId` — the one remaining place where authority-critical state is keyed on a payload field, when
`event.scopeId` exists for exactly that purpose.

Severity, stated honestly: the legitimate emitters pass the run's own session, and the model cannot choose a session
(the emit is agent code, not a tool input), so there is **no current attacker path**. It is a violated invariant, not a
live exploit. Closing it needs a decision I should not make alone: whether `scopeId` becomes the run's session binding
for session runs, which touches the run-start path and every projection that would key on it.

## Frontier after this session

Merged: Cognate #113, #115, #116; Workbench #52, #53, #54 (pending CI). `PENDING_AUTHORITY` is empty.

Remaining, in dependency order:

1. **Merge Workbench #54** (8 checks were still running at hand-off; nothing failed).
2. **SLP-CW-1** — the plan-context scoping, pending the `scopeId`-as-session decision above.
3. **Condition 1's remaining check** — no capability derives a `runId` from its input; owed as a behavioural test
   (a capability invoked with a payload claiming another run must not affect that run).
4. **Condition 2** — system-started recording runs as confused deputies. The producer table closes the *event type* half
   (`session.task.bound`, `session.harness.bound`, `workbench.checkout.*` are recorder-only), and default 8 closes the
   capability half; the target-identity half is SLP-CW-1's shape and should be closed together with it.
5. **Condition 5** — the workspace-containment refusal (default 22) is one-directional by design; the remaining work is
   asserting it on each supported contained world.
6. **Condition 6** — evidence carries the determination of the world that *produced* it, so a replayed uncontained result
   cannot acquire trusted status under containment. Not started.

**Settlement stands exactly where it did: condition 4 is now behaviourally verified in an uncontained unit environment.
Nothing is verified under effective containment, and no condition is settled.** The battery proves the gate is armed
where containment runs; it does not prove an agent's emission is refused there, and it says so in its own header rather
than implying otherwise.

## Slice 16: the battery landed, and the one flake it met

Workbench **#54** merged (`0f07d008`). The containment job **passed with the new test inside it** under
`COGNATE_REQUIRE_BWRAP=1`, so "the producer-authority gate is armed where containment actually runs" is now a
containment-verified result rather than a local one. Note what that does and does not buy: it verifies the *gate is armed*,
not that an agent's emission is refused there — the test says so in its own header.

Shard 2 failed once on `J-CAP-t3-review-r4.test.ts:175`, an MCP handshake assertion that races a 400 ms grace/kill budget.
I did not take "probably flaky" on trust: the branch touches no MCP file and the suite passes **38/38 three times locally**,
and the rerun of that job passed. Recorded as debt rather than fixed here — it is a test-fixture race in a suite this work
does not own, and fixing it would be scope I was told not to add.

## Where settlement actually stands (do not read this as more than it is)

| # | Condition | State |
|---|---|---|
| 1 | Runtime-bound identity | Partly verified: the runtime stamps `runId`/`scopeId`/`standing` and refuses a caller-supplied `standing`; the identity the policy sees is the recorded principal, tested adversarially with a payload claiming `mallory`. **Owed:** the "no capability takes a runId from input" check. |
| 2 | Recording runs as confused deputies | **Half closed by construction:** `session.task.bound`, `session.harness.bound`, `workbench.checkout.*` are recorder-only in the producer table, and default 8 refuses `session.task.bind`/`task.move` to runs. **Open:** the target-identity half — same shape as SLP-CW-1. |
| 3 | Emitters and dynamic sites | Closed: the producer table enumerates every dynamic site, `workbench.kernel.observed.*` is a no-producer row that is **counted** (`unattributed/<family>`), and the emit-side validation stops a capability choosing a privileged type. |
| 4 | Agent-authored decisions are not authority | **Behaviourally verified (uncontained):** an approval-shaped record from an agent run writes only its `decision/` row and touches no grant, capability, review, task or settlement namespace. |
| 5 | Integrity-critical surfaces | Default 22 implemented (one-directional, so it does not break the real bubblewrap fixture). **Owed:** asserting it on each supported contained world. |
| 6 | Replayed uncontained evidence | **Not started.** |

**Nothing is settled, and no condition is verified end to end under effective containment except the armed-gate property in
condition 4's neighbourhood.** The remaining work is enumerated above with its blocker, so the next session does not have
to rediscover it.

## The decision that blocks the remaining conditions (one, not several)

Conditions 1, 2 and 6 all fail for the **same reason**, and it is worth stating once instead of three times: three facts
that authority depends on are still read from the emitter's payload instead of from something the runtime established.

| Fact | Where it is read today | What it should be |
|---|---|---|
| The session a plan event belongs to (condition 2, SLP-CW-1) | `plans.ts:40,50` — `payload.sessionId` | the run's session, established at run start |
| The harness posture a binding claims (SLP-CW-2) | `sessionHarnessBindings.ts:44` — `payload.posture` | the observation that proves the posture |
| The world that produced a piece of evidence (condition 6, SLP-CW-2) | nothing records it | stamped at production |

The runtime already has the mechanism for exactly this — `standing` is computed by the runtime and a caller-supplied one
is **refused**, not overwritten (`executor.ts:159`) — so the work is to apply that pattern to target identity and
producing world, not to invent a second one.

**The decision I need, and will not make alone:** does `scopeId` become the run's session binding for session runs? If
yes, the plan projection keys on `event.scopeId`, SLP-CW-1 closes, condition 2's target-identity half closes with it, and
condition 6 has a place to stamp the producing world. If no, each of the three needs its own runtime-established field,
which is more surface for the same property.

Everything else on the frontier is dependency-ready without that decision: condition 1's `runId` check and condition 5's
per-world assertion are test work on mechanisms that already exist.

## Slice 17: condition 1 verified, condition 5 asserted on a real world

**Condition 1 is now behaviourally verified.** Cognate **#117**: an agent puts a foreign run id, stream, scope, principal
and `standing: decision` in its payload, and none of it reaches the identity fields - `runId`, `streamId`, `scopeId`
and `metadata.standing` are the runtime's. The hostile values survive only inside `payload`, which is data rather than
identity. That separation is what makes the caller-supplied-`standing` refusal meaningful instead of cosmetic, and it is
the same distinction the remaining work turns on.

**Condition 5 is asserted where containment actually runs.** Workbench **#55** adds one assertion to the containment
conformance test: `workspace.select` on a path containing the data home is refused against a real booted server inside
the contained process, with the reason naming the event store, projections and runtime config. The refusal existed
(`workspaceSelect.ts:61`) and was unit-tested; what was missing was the world-level assertion.

Both are *tests over mechanisms that already existed* - the pattern worth noting, because it is now three conditions in a
row (1, 4, 5) where the mechanism was in place and the honest gap was that nothing proved it.

## State at this hand-off

Merged and on `main`: Cognate **#117** (`43805637`, condition 1) and Workbench **#55** (`471503f7`, condition 5). The
durable record itself rides SEA-Forge **#234**, which is armed and running the full CI set (it did not take the docs-only
fast path because `.agents/**` is not in that allowlist).

Also unblocked this session, outside SLP: SEA-Forge **#195** (release-please 0.7.1) was stuck on six workflow runs in
`action_required` — the same bot-approval gate that held #185 — and all six are now approved, so that release train moves.

### The single blocking decision

**Does `scopeId` become the run's session binding for session runs?** It closes SLP-CW-1, condition 2's target-identity
half, and gives condition 6 a place to stamp the producing world (SLP-CW-2). If the answer is no, each of those three
needs its own runtime-established field, which is more surface for the same property. The reason it is one decision and
not three: the runtime already computes and refuses-to-overwrite `standing`, so the pattern to extend is known — what is
undecided is where target identity comes from.

### Dependency-ready without that decision

Nothing material. Condition 3 is closed, and conditions 1, 4, 5 are verified as far as an uncontained unit or the
containment job's world allows. The remaining honest statement about settlement is unchanged: **no condition is settled,
and no condition is verified end to end under effective containment except the armed-gate and store-refusal properties
inside the containment job.**

## Slice 18: the three findings, resolved through established facts

The owner ruled yes on the scope question and set the framing: target identity, execution provenance and observed
posture are distinct facts with different lifetimes. All three are now derived rather than asserted.

**What the code actually said, before changing it.** `scopeId` was the kernel root fiber id for every run
(`runtime.ts:227`), read directly by memory and artifact access scopes, cognition recall documents, remote offers, and
the thread/observation events that have no run. So making it the session binding had to be **optional and defaulted** to
preserve those semantics, which is what Cognate **#118** does: a declared scope is recorded at start and stamped on the
run's events; an omitted one behaves exactly as before. Two undeclared starts provably agree with each other and
disagree with a declared one.

**Session identity.** The Workbench half does not wait for #118 to be published, because the codebase already declares a
canonical run-to-session fact: `sessions.ts:22` calls the `session:<id>` correlation "the only way to recover which
session a runId belongs to". `plans` now keys on that (or a declared run scope when the correlation is not a session one),
reads a payload `sessionId` **only for `legacy`** events, and establishes nothing when no session can be derived. So an
agent naming a foreign session writes to its own, and an unverifiable target confers nothing.

**Harness posture.** `session-harness-bindings` was trusting `payload.posture`. It now derives the label from the verified
catalog entry and mode through `postureFor` (`catalog.ts:249`), the one place the label is decided. An emitter asserting
`harness-own-sandbox` while requesting `full` gets `harness-uncontained`; an unknown harness carries no posture at all
rather than an invented one.

**Producing world.** Settlement evidence carries the world that produced it: stamped at production with the launcher argv
digest and the verified binary digest. `qualifies` accepts only a contained stamp with readable digests; unstamped,
unreadable or uncontained evidence is **verified again rather than promoted**. The stamp rides the record, so replay and
rebuild read it verbatim — which is precisely why a session moving into containment cannot retroactively qualify what was
produced outside it. A test pins that the stamp the production helper writes is itself qualifying, so production and the
check cannot drift apart.

All three projections bumped their version, so a stale checkpoint rebuilds rather than reinterprets old rows.

### Evidence

- `slp-authority` **40 pass** (was 31): adversarial cases for each of the three, plus the cross-world case.
- Ten-suite sweep **66 pass, 0 fail**; `tsc` clean.
- Cognate **#118** (declared run scope) and Workbench **#56** (the three derivations) open, CI running.

### What is still owed

1. Merge #118, cut the release, bump the pin, then have the Workbench **declare** the scope where it starts
   session-scoped runs, so `ctx.scopeId` is the session too (the owner's chosen canonical binding). Until the pin moves,
   the declared-scope branch is exercised by fixture only, while the correlation branch — the canonical fact that exists
   today — carries production traffic.
2. Condition 2's remaining half is then closed by the same change; condition 6 is implemented and unit-verified but not
   yet exercised by a real settlement run under containment.
3. The battery should be re-run on the other contained worlds.

## Slice 19: a fail-open I found in my own label, and the release train

Reviewing the posture derivation after writing it, I found a defect of my own: an unrecognised permission mode defaulted
it to `ask`. For a harness that supports approvals that reports `harness-bridged-approvals` for a binding that may have
been `full` — the security label failing open, which is the one direction it must never fail. A mode the catalog entry
does not offer now establishes **no posture at all**, the same rule the producing-world stamp applies to missing
provenance. Test added for both the bogus-mode and absent-mode cases (41 pass).

**Release mechanics, again worth recording.** The release PR (#119) arrived with its four workflows in `action_required` —
the same bot-approval gate that held #185 in SEA-Forge and #103 in Cognate earlier — so it was BLOCKED with *no checks*
rather than failing ones. Approving the runs is the whole fix. This has now happened three times in this programme; it is
worth a note in the runbook rather than re-diagnosing it each time.

**Merged:** Cognate **#118** (`7a4151f4`, declared run scope). **Open:** Workbench **#56** (the three derivations),
Cognate **#119** (release 0.16.0, runs approved).

## Slice 20: 0.16.0, the closure gate meeting a real propagation window, and the scope declared

**0.16.0 shipped, and my own new gate caught a defect in itself.** The release failed `verify-closure-install` with a bare
`Command failed: npm install` while `cognate-profile-harness@0.16.0` was still propagating — it answered `200` two minutes
later. The version check was inside the retry window; the install that produces it was **not**, so the throw escaped the
loop and ended the run on attempt one. That is the identical mistake I had just fixed one layer up in #115. Cognate
**#120** puts the install inside the loop and carries npm's stderr into the failure list, so the log names the missing
version. Two tests (fails once then resolves; keeps failing and says why), 18 pass.

Worth stating plainly: the gate **over-reports failure on a complete release**. It fails safe, which is why the invariant
still holds, but a gate that cries wolf gets ignored — the same argument I used to justify the retry window.

**Closure verified independently, against the manifests, not a hand-kept list:** all **45** packages answer `200` at
`0.16.0`, every one carries the same `gitHead` (`2fae3ca8`), and every one has `dist.integrity`.

**The scope is now declared.** Workbench **#57** moves the pin to 0.16.0 (both `dependencies` and `overrides`) and has
every session-scoped start name its session: the `agent.config` recorder sites, the assigned hand-off, the harness turn
and the remote command. So the runtime records the session on `run.started`, stamps it on every event of the run, and the
agent sees it as `ctx.scopeId` without being able to change it — which is the binding the owner asked for. It is additive
on the correlation the folds already use, not a replacement: `plans` still resolves from the canonical `session:`
correlation first, and the declared scope covers the case where that is absent. 59 pass across six suites.

### Still owed, precisely

1. **An integration assertion that a live coding turn's stored events carry the session as `scopeId`.** The resolver's
declared-scope branch is unit-tested and the correlation branch carries production traffic; the integration case is
stated as not-claimed in #57 rather than quietly assumed.
2. **Re-run the containment battery on the other contained worlds** (condition 5 is asserted on the containment job's
world only).
3. **Condition 6 has no live settlement run behind it** — the stamp and the qualification are unit-verified, not observed
on a real `settleRun` under containment.
4. SEA-Forge **#234** (this record) is open and armed; its full CI is still running.

### Settlement, unchanged in kind

No condition is settled. Conditions 1, 3 and 4 are behaviourally verified in uncontained unit environments; condition 5
is asserted inside the containment job; conditions 2 and 6 now have their mechanisms implemented and adversarially tested
but are not verified end to end under effective containment. The claim "verified under effective containment" applies
to the armed-gate and store-refusal properties and nothing else.
