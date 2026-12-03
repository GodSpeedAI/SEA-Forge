# CognitiveOS #108 + WP-23: continuation plan

Written 2026-11-29T10:34Z by the lead session, which is running out of usage. Its job was to take the CognitiveOS #108 brief (tickets #109–#122) and the WP-23 brief to verified, proven, ship-ready.

A new agent should start here: read this file, then the evidence ledger, then act.

## 0. Read first, in this order

1. **The evidence ledger**, the full chronological record with every SHA, run ID and decision: `~/projects/sea-rs/.agents/reports/2026-11-26-cognitiveos-108-wp23/evidence-ledger.md`
2. **The interim report**, to be finished as the final deliverable: `~/projects/sea-rs/.agents/reports/2026-11-26-cognitiveos-108-wp23/REPORT.md`
3. **The chrono migration method**: `~/projects/sea-rs/.agents/reports/2026-11-26-cognitiveos-108-wp23/chrono-migration-brief.md`
4. **The #94 root-cause design**, the current spec for Cognate PR #94: `~/projects/sea-rs/.tmp/cognate-94-review/delta-6/root-cause-design.md`
5. **The memory index**, which holds the owner's standing rules: `~/.claude/projects/-home-sprime01-projects-sea-rs/memory/MEMORY.md`. The most relevant entries are root-cause-not-whack-a-mole, status-timestamps-from-clock, treat-all-code-as-own, wsl-oom-limit-cargo-parallelism, no-docker-use-pg0, disk-full-crash, codex-blind-critic, merges-need-explicit-approval and hooked-git-commands-run-sequentially.

## 1. Overall goal (owner's words, condensed)

- **#108:** a deterministic, bounded, read-only recursive investigation through a Workbench Expert Assignment and a Cognate Child Run.
  - A SEA allow is committed before the spawn, for the exact Linux execution profile.
  - Metering is cumulative.
  - RealityTrace corroboration is independent.
  - An authentic final SEA receipt is observed in the outbox.
- **Shipping bar:** "verified proven ship ready". Security is high priority. Never weaken a test or a production policy to pass. A skip, timeout, missing exit, diagnostic-only pass or different SHA does not satisfy a gate. Report no review pass without evidence.
- **Authority:** the owner granted commit, merge and publish. They treat all codebases as yours, as lead developer and product manager: decide and act, including on uncommitted work.
  - **Escalate only** missing authority, new credentials or privileges, service accounts, destructive operations, external disclosure, or substantive architecture changes.
  - **Before a new Cognate release**, show its exact scope and version.
- **Data handling:** keep raw evidence, prompts, credentials and full packets out of Workbench and RealityTrace.
- **Closing deliverable:** a report in `~/projects/sea-rs/.agents/reports/`, in simplified technical language, covering what was done.

## 2. Hard rules (learned this run)

- **Models:** subagents never use Opus or Fable. Use Haiku for recon and Sonnet for implementation. The lead designs, briefs, reviews and verifies.
- **Blind critic:** Sol 6.2 runs through the local codex CLI. The script is `scratchpad/delta-check.sh` (the scratchpad may be wiped; recreate it from the ledger's description). The command is `codex exec -s read-only --skip-git-repo-check -C <packet> -o review.final.md`. The prompt must end with `COUNTS critical=N high=N medium=N low=N`.
- **Hard stop at three reviews** of the same change, counting Sol, CodeRabbit, lead and hosted-CI failures. At that point stop symptom fixes. Name **one** design mechanism behind the findings, fix it there, and turn the findings into model or property-test cases checked at ground truth. Brief the next reviewer to break the named invariants.
- **Status timestamps:** status `recorded_at` comes from `date -u` at write time. Subagents invented future timestamps twice. Check this before any push.
- **Host limits:** 8 GB WSL host. Run `free -m` and require ≥ 2.5 GB available (≥ 3.5 GB for full-stack runs). Run one heavy job at a time. Cargo uses `RUSTC_WRAPPER= flock -o ~/projects/_wt/cargo.lock cargo … -j2`. Check `df` before cold builds, because a full disk crashed the host on 2026-11-27. `/tmp` is RAM.
- **Databases:** PostgreSQL via pg0 only (`~/projects/cognate-workbench/.tmp/pg0/pg0`), never Docker. Stop the instances you start. The Cognate postgresPg0 test starts `cognate-dev` on port 5432; stop it afterwards.
- **Git:** hooks always run. Never `--no-verify` and never force-push. Commit then push in one sequential chain. Merge with `--match-head-commit <sha>`, using squash where the repo rules require it.
  - The DomainForge pre-commit lefthook resolves to a hanging pnpm shim on this host. Set `LEFTHOOK_BIN=~/projects/domainforge/node_modules/.bin/lefthook`.
- **Never stage** the nine pre-existing PNGs in sea-rs: six under `.agents/reports/ui-production-readiness/evidence/after/` and three at `screenshots/workbench/e2e-checkout-0*.png`. Never wrap `scripts/fde-proof.sh` in an outer cargo flock.
- **Dependencies:** no new ones without a reason recorded. fast-check is already in both Cognate and Workbench.
- **Usage limits:** the five-hour usage limit stopped agents four times. Run at most three heavy agents at once. When an agent dies from the rate limit, resume it with SendMessage after the reset rather than spawning a new one. A new session cannot resume the old session's agents, so it starts fresh agents from the briefs.

## 3. State at handoff

### Finished lanes waiting for the next agent (2026-11-29)

The three worktrees that held uncommitted work are now committed and pushed. The patches in `~/projects/_backups/wip-20261129/` are **superseded**; don't apply them. Nothing here is merged. The owner asked this session to stop and hand over.

| Lane | Head | State | Next step |
|---|---|---|---|
| DomainForge leap-second fix, PR #190 | 95aec4a3 | Lead read the source diff; CLEAN | Merge (4A), then release 0.23.0 |
| Workbench `ci/required-sea-realitytrace` | b59e547d | Lead reviewed; green and red runs read | Fast-forward the integration branch (4F) |
| Cognate PR #94 | 3a7d6675 | Hosted CI green, CLEAN. **Not** lead-reviewed, **not** Sol-reviewed | Lead review, one Sol review (4D) |

### Done and merged

| Item | Evidence |
|---|---|
| Vocabulary PRs, all nine | DomainForge#187, Gauntlet#38, Context-Kernel#14, Cognate#95, CEP#4, RealityTrace#21, Horizon#60, GodSpeed-Agent#5, Workbench#44 |
| Workbench#45: criterion revisions need a user; distinct homes get distinct schemas | 50b98388 |
| DomainForge#188: chrono → time | squash 00c8740c, BREAKING footer |
| RealityTrace#23: Release Please `bump-minor-pre-major` | b9d8972e |
| RealityTrace#22: chrono → time | cda5fdf44d9bece6a35120c64d5e4098291bd773, BREAKING footer |
| Local mains of nine repos synced to origin | — |

### Workbench integration branch

`integration/cognitiveos-108` (Cognate-Workbench) is at **3a29ddc**, worktree `~/projects/_wt/cog-os/cwb-int`. It contains:

- #112: the RLM Workbench consumer;
- #114 and the #116 host half: the contained bubblewrap port, rebuilt on a LaunchGate and a SpawnScope with a fast-check lifecycle property;
- origin/main;
- the required `containment (linux)` CI job: patched bubblewrap 0.12.0 pinned to commit 2a76602a, the `COGNATE_REQUIRE_BWRAP` switch in `test/support/bwrapGate.ts`, 21 pass and 0 skip.

Hosted verify 46222686160 passed every job. The #114 ticket branch is `ticket/114-contained-port` at eed0b69, already merged into the integration branch.

### SEA-Forge (sea-rs)

- **PR #127**, `chore/commit-local-records`: commits the records, gitleaks allowlist and README fix. Check its CI and merge it if it is green.
- **PRs #128 (url), #129 (timestamp golden tests) and #130 (approval expiry compared as instants, failing closed)** are lead-reviewed and green except lint. They **cannot merge alone**: the "Protect main" ruleset requires `gate`, and `gate` includes lint, which fails on main itself until both the chrono and url advisories are gone. No waiver is allowed.
- **SEA integration branch** `integration/cognitiveos-108` lives in worktree `~/projects/_wt/cog-os/sea-int`, at status revision 415. After the SEA swap lands, merge origin/main into it and rerun hosted CI.

## 4. Remaining work, in dependency order

### A. DomainForge 0.23.0 release (critical path for the SEA swap)

> **Update 2026-11-29.** Step 1 is merged (#189). Step 2 is ready: PR **#190**, head `95aec4a31f04137f5d1a68b2825aa033d9c8533e`, OPEN and CLEAN. Lead reviewed the source diff and the red log; the agent reports 47 checks pass, 1 skipped. Not merged.
> - **Next step:** recheck CI and the head, then `gh pr merge 190 --repo GodSpeedAI/DomainForge --squash --match-head-commit 95aec4a31f04137f5d1a68b2825aa033d9c8533e`, then steps 3 and 4.
> - `wasm-pack build` was not run locally (hosted CI covers it). One local red build started at 2262 MB available, under the 2500 MB rule; it finished.

1. **Merge DomainForge#189** (`ci/release-please-minor-pre-major`, head 7d5a3096…, 46 pass and CLEAN at handoff):
   `gh pr merge 189 --repo GodSpeedAI/DomainForge --squash --match-head-commit 7d5a3096fac04376cfe935e1e1559075aedc3446`
   Without it, Release Please proposes 1.0.0. The lead decided on 0.23.0, because declaring a stable API is a separate decision.
2. **Leap-second ordering fix** (branch `fix/leap-second-order`). It may already exist, since a subagent was mid-task. Check `git ls-remote`.
   - `domainforge-core/src/timefmt.rs` `build()` must fold `:60` into `:59.999999999`, not into the next second, so ordering matches chrono. Port it from `~/projects/_wt/sxr-chrono/sxr-core/src/timefmt.rs`.
   - Write the test first and show it red on main.
   - Leave storage rejection unchanged. Document the residual: leap values with different fractions compare equal.
   - Commit as `fix(core): …`. Gates: core tests, clippy, fmt, wasm32, and the golden tests unedited. Then the PR, green CI and CodeRabbit.
3. **Merge the leap-second fix**, then check that Release Please PR **#185** now reads **0.23.0**. Review its changelog, then merge it.
4. **Confirm the release published:** crates.io has `domainforge-core` 0.23.0 (`cargo search`), plus npm and the GitHub release if the pipeline publishes them. Record the evidence.

### B. RealityTrace leftovers

On branch `fix/advisories-url-sqlite`, off main:

- Bump `url` to fix RUSTSEC-2026-0592 and `libsqlite3-sys` to fix CVE-2026-119375, using the smallest bumps that fix them.
- Make `writer_lock::tests::lock_releases_on_drop_and_blocks_until_free` deterministic, using a barrier or channel instead of sleeps, and show it stable over 500 loaded iterations.
- Get deny clean, then the PR, green CI and merge. The RealityTrace pin in SEA can then move to the merged rev.

### C. SEA chrono → time swap: the one PR that unblocks #128, #129 and #130

The subagent had just been briefed when it hit the usage limit; check whether the branch exists.

1. Branch `fix/chrono-to-time`, off origin/main, in worktree `~/projects/_wt/cog-os/sea-chrono`. Bring in, by merge commit and in this order, the branches of #129 (`test/timestamp-golden`), #130 (`fix/approval-expiry-instant-compare`) and #128 (get its name from `gh pr view 128`).
2. One `timefmt` module, using the formats in the brief. Repoint `sea_forge_core::instant` onto it.
3. Leap-second rule as refined: comparison-only parses fold `:60` into `:59.999999999`; stored values reject it.
4. Pin the sxr git dependencies to `cda5fdf44d9bece6a35120c64d5e4098291bd773` (or the merged rev from B), verified with `git ls-remote`. Use DomainForge **0.23.0** from crates.io, never a git or path override.
5. The golden tests from #129 must pass **byte-for-byte, unedited**, with no fixture diff.
6. Gates:
   - `cargo tree -i chrono` is empty, and `cargo deny check advisories` is clean;
   - the full workspace tests under the memory and flock rules;
   - clippy `-D warnings`, fmt, `just status-check`;
   - the pg0 golden test with `SEA_FORGE_REQUIRE_POSTGRES=1`.
7. The PR lists #128, #129 and #130 as included. Get `gate` green, then merge, then close the three with a comment pointing at the merge commit.
8. Then merge **PR #127**, if not already done. Merge origin/main into the SEA integration branch and rerun hosted CI there.

### D. Cognate PR #94 (RLM admission): root-cause aggregate

> **Update 2026-11-29.** The "open lead requirement" and steps 1–2 below are done by the agent's report, at head `3a7d66757c653873b18dc49f0856834ae4c74962`. The lead checked only the head, the hosted checks and the clean tree; the code is **not lead-reviewed**.
> - **#26 was a real defect:** an operator result committed the outcome and the provider stop as two transitions. `decide` now emits both in one append.
> - **Also fixed, each with a named regression:** #20, #21, #22, #23, #24 and #27. A PostgreSQL double-erasure race is fixed in `packages/store-postgres/src/index.ts` (regression in `commit-order.test.ts`).
> - **The model now fails if fast-check stops early.** An earlier 2000-run attempt had hit the 600 s cap and silently run fewer. So the earlier "2000 runs pass" claim for a61347a is not reliable; the 2000-run pass at this head confirmed every run executed (1185 s).
> - **Agent-reported gates:** one-process suite 441 pass, 17 skip, 0 fail. The skips need `CEP_REPO` and the live SEA-Forge binary, so those two blocks are **unmet, not passed**.
> - **CodeRabbit did not review this head** ("skipping"). Its two older threads were answered and resolved.
> - **Look hard at, in the lead review:** (a) `evolve` mutates the attempts map in place, so it is not pure as the design requires; (b) the I5 "no provider call in replay" line has no mutation that fails it alone, because I2 fires first; (c) SQLite still writes a second tombstone for a double erasure; PostgreSQL does not; (d) the changes to existing tests in `rlm.test.ts` and `rlm-recovery.test.ts`. The stopped agent's draft had weakened one assertion; the agent restored it.
> - **Hard stop applies:** this PR is past three reviews. If Sol breaks an invariant, find the mechanism in the aggregate; don't list fixes.
> - **Remaining:** steps 3–6 below (CodeRabbit on this head, one Sol review to break I1–I7, lead review, merge).

- **Where:** worktree `~/projects/_wt/cognate-rlm113`, branch `fix/rlm-dispatch-intent`, pushed head a61347a or later.
- **Design (implemented):** one RLM invocation aggregate in `packages/runtime-bun/src/rlm-invocation.ts`. It has pure `decide` and `evolve` functions and an `execute` function, which is the only writer of the control stream, using compare-and-set. Effects run only after a transition commits. Every entry point is a command, and there is one provider facade. The model test is `packages/runtime-bun/test/rlm-model.test.ts` (fast-check, seed 20261128); 200, 2000 and 50-on-PostgreSQL runs pass.
- **Open lead requirement.** The subagent was mid-task when the limit hit, and was debugging a model case `#26` with an outcome-accepted versus cancel-requested batch assertion. Complete invariant checking at ground truth:
  - **I3 in full:** the child's `run.started` actor id and kind equal the admitted principal, and its input equals the admitted request.
  - **I5 in full:** replay at random crash points gives the same output with zero provider invoke calls.
  - **I6 as a differential:** `decide` with and without content erasure gives identical decisions. Erasure commands are part of the model.

  Fix any defect found, keeping its counterexample as a named regression.
- **Then:**
  1. The one-process runtime-bun suite, load-gated, starting and stopping pg0 cogasg on port 5433:
     `PATH=<pg0 dir>:$PATH COGNATE_TEST_POSTGRES_URL=… bun test packages/runtime-bun`
  2. Hosted CI green, including the PostgreSQL model step.
  3. CodeRabbit resolved.
  4. **One** Sol review, briefed to **break invariants I1–I7**, not to re-audit lines.
  5. Lead review.
  6. Merge with `--match-head-commit`. PR #94 is BREAKING, and its squash body needs the footer.
- **Declared residual:** DEBT-037 (no host context-resolver port).

### E. Cognate follow-ups and release

1. **Separate PR:** expose `ledgerEntry` separately in the typed SEA decision. This is the root fix for #114's H1, which Workbench works around today by requiring `decisionRef` to be a ULID. Then remove Workbench's `TODO(cognate ledgerEntry)`.
2. **Cognate release** of #93, #94 and the ledgerEntry PR: show the exact scope and version, as the owner rule requires before a Cognate release. Then bump the Workbench Cognate pins, which are 0.11.0 today, and remove the contention retries and `test.failing` markers the bump makes unnecessary.

### F. Workbench: SEA and RealityTrace suites on CI

> **Done and lead-reviewed 2026-11-29; NOT yet moved to the integration branch.** Head `b59e547db65638a877c06ed2dd3397309a4f357d` on `ci/required-sea-realitytrace` (two commits on 3a29ddc, pushed).
> - Green run 46263940925 at that SHA: every job passed; the three suites show pass=3 skip=0.
> - Red run 46264250494 (aba3563, only SWE_SEED_BIN dropped): J-SW02 failed with "would have skipped: SWE_SEED_BIN is not set", total pass=2 skip=0 status=1.
> - It also fixed a product bug: `externalAuthorityFromEnv` built two SEA clients, so `startServer` refused every env-configured SEA governance. Lead checked the replaced client used the same socket and actor.
> - **Next step:** fast-forward the integration branch: `git push origin b59e547db65638a877c06ed2dd3397309a4f357d:refs/heads/integration/cognitiveos-108` (fast-forward only, never force).
> - Limits: Linux x86_64 only; SEA 0.5.0, RealityTrace 0.5.0 and DomainForge 0.22.0 pins must move when the SEA time swap and 0.23.0 ship; the cached SWE_SEED binary is keyed by script hash and not re-hashed on a cache hit.
> - The text below is the original brief, kept for reference.

This subagent was also mid-task.

- Branch `ci/required-sea-realitytrace`, off the integration branch at 3a29ddc.
- J-SEA-FORGE-AUTHORITY, J-SW01-SETTLEMENT, J-SW02-PROOF-CONTRACT and the other binary-gated suites are skipped on hosted CI today. They carry #108's end-to-end claims.
- Provide the binaries from pinned, verified sources, either release assets with checksums or a pinned-rev build.
- Add a required-run switch in the shared gate helper, so a skip fails.
- Add a job `authority-settlement (linux)` to the aggregate `verify` needs.
- Prove it with a green run showing 0 skips and a deliberately broken red run.
- If a suite can't run on a hosted runner for a hard reason, document the exact reason; don't fake it.
- When green, fast-forward the integration branch.

### G. Remaining #108 tickets

- **#115:** host-owned metered egress over the host-socket slot. Hand the child a pre-connected fd, then apply the seccomp socket allowlist to egress profiles too. Today only `network: none` profiles get the filter.
- **#117:** the SEA replay fixes. See the ledger for state.
- **#118–#121:** go as far as possible. **#118 needs an owner-provisioned service account**, which you must escalate and not create. Close or relabel #122.
- **End-to-end proof of the #108 goal:** run the full deterministic, bounded, read-only recursive investigation:
  - SEA allow committed before spawn, for the exact profile digest;
  - cumulative metering;
  - independent RealityTrace corroboration;
  - an authentic final SEA receipt in the outbox.

  Use real binaries on this host. Record the outputs as evidence (digests and IDs, not raw payloads).

### H. Merge to main and close

1. Open the integration branches' PRs to main in Workbench, SEA and Cognate as applicable. Get hosted CI green and resolve CodeRabbit, then merge.
2. **Branch protection (owner APPROVED 2026-11-29):** add `containment (linux)` to Workbench main's required checks, and later `authority-settlement (linux)`. Do it right **after** the integration branch merges to main. Doing it earlier blocks every PR, because main has no such job yet.
3. **#118's dedicated service account (owner step; instructions given 2026-11-29):**
   - The owner was told to create:
     - a system user `sea-forge` with home `/var/lib/sea-forge`, mode 0700, and no login;
     - a group `sea-forge-clients`, with the operator added to it;
     - `/run/sea-forge` owned by `sea-forge:sea-forge-clients`, mode 2750.
   - The owner then sends `id -u sea-forge` to the agent.
   - **Done 2026-11-29 (verified from the host at 12:34Z):** uid **993**, gid 982; group `sea-forge-clients` gid 981 contains the operator; `/run/sea-forge` is `sea-forge:sea-forge-clients` 2750; `/var/lib/sea-forge` is 0700. No `tmpfiles.d` entry yet, so `/run/sea-forge` must be recreated after each WSL restart.
   - The #117 relay then pins that uid. It checks `SO_PEERCRED` uid == service uid != own uid, and runs the server as that user with its signing keys under `/var/lib/sea-forge`.
   - Offer a `tmpfiles.d` entry for `/run/sea-forge`.
   - CI creates its own throwaway account with `sudo useradd`; only the real host needs the owner.
   - Don't create the account yourself.
3. Post evidence comments on #108–#122. Update IMPLEMENTATION-HANDOFF and the status files in each repo.
4. Run `just status-check` in sea-rs, from a clean worktree, because `.jolli` noise breaks it in a dirty tree.
5. **Final report:** finish `REPORT.md` in simplified technical language. Cover what was built, what was proven and how, the residuals (DEBT-037, the M6 path-bound runtime roots, #115 if it isn't done, #118's service account), and every unmet or not-run gate, stated plainly.
6. Sync local mains to origin once their content is verified on main. Remove clean temporary worktrees, keeping backups per the memory rules.

## 5. Known residuals and limits to carry into the report

- **M6:** runtime-root binaries are bound by path. Host root is trusted.
- **Lease forgery:** in-process providers could call the exported `runInContainedLease`. Providers are trusted host code; untrusted providers need process isolation.
- **DEBT-037:** RLM task exclusion keys on `contextRefs` spelling, because no resolver port exists.
- **Leap seconds:** values with different fractions compare equal. They are rejected for storage.
- **SEA #130:** the artifact-ip expiry sites have no dedicated red test.
- **Fabricated timestamps:** ticket status revisions 53–63 on the Workbench #114 branch carry estimated or future `recorded_at` values. Later revisions note this; don't treat those values as clock times.
- **Hosted coverage:** Workbench SEA and RealityTrace suites skip on hosted CI until F lands.
