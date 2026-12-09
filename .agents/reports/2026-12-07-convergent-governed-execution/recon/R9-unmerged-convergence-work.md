# R9 - Unmerged convergence work (not on origin/main)

Recorded: 2026-12-07T21:48Z. Read-only recon. No checkout, reset, commit, push, stash, or repo edits were made.

Lifecycle stages used in the relevance column: I = intention, G = governing context, A = authorized execution, O = observation, E = evaluation and settlement, U = UI, C = continuation.

Caveat on "ahead" counts: the repos use squash merges, so `origin/main..<branch>` counts and `git cherry` counts overstate what is unmerged. Status below uses PR state, merge-base, and content spot-checks. Anything marked "verify" needs a content check before a branch is deleted.

## Cognate (~/projects/cognate)

| repo | branch/worktree | last commit date | PR | what it adds | relevance to the lifecycle | status |
|---|---|---|---|---|---|---|
| cognate | integration/cognitiveos-108 | 2026-12-04 | #98 MERGED (identity and SDK exports, T1a/T1b) | 69 commits ahead by SHA. Carries ADR-0014 at-least-once provider-stop delivery (ADR is on main), RLM model tests, and a PostgreSQL precondition for store suites (T18, #155). Status rev 101. | E, A (RLM stop/settlement delivery) | stale, likely superseded by squash merges. Verify the residual delta (e.g. #155 test precondition) before any deletion. |
| cognate | feat/t1a-cognate-review-closure | 2026-12-03 | none | T1a review closure: RLM static review findings H1-H7, M9, M10; aggregate and legacy-safety fixes; store-postgres erasure fence lock order; `buildSettleReceiptRelayRequest` export. Status rev 99. | E (settle receipt relay), O (RealityTrace observation) | superseded in part. `sea-settlement-receipt.ts` is already on main. Verify the H1-H7 fixes and the export. |
| cognate | feat/t1b-identity-and-sdk-pack | 2026-12-03 | none | Un-privatizes `@godspeed/identity` at 0.11.0 with a release manifest. | G (identity and authority) | superseded. Main has `@godspeedai/cognate-identity` at 0.13.0 (commit f5704596, #100). |
| cognate | fix/rlm-dispatch-intent | 2026-11-29 | #94 MERGED | RLM invocation aggregate that owns the lifecycle: one aggregate per parent run, pure `evolve`/`decide`, CAS append, effects after commit. Worktree `_wt/cognate-rlm113` is clean. | A (authorized dispatch), C (re-entry) | superseded. PR merged. Keep the branch until the last commit is confirmed on main. |
| cognate | feat/wp23-verified-assignment-start | 2026-11-26 | none | Assigned starts admitted through verified SEA delegation: `assignment-admission.ts` ports, `sea-admission.ts`, live SEA admission suite, deadline enforced in store admission. Hosted-green on the lane (run 45538335916). Not an ancestor of main. Worktree `_wt/cognate-wp23-delegate` is clean. | G and A (governing context, authorized execution, the delegate-only admission gate) | active, unmerged. Main is not an ancestor. Highest-relevance Cognate item. Needs an owner merge decision. |
| cognate | fix/assignment-controls-off-run-stream | 2026-11-27 | #93 MERGED (DEBT-033) | Assignment lifecycle controls move to `run-assignment-<id>` stream. Deltas 3-6 (review passes, legacy crash states, terminal continuation cleanup, attribution fallback) are 15 commits after the merged PR. Worktree `_wt/cog-os`-adjacent `cognate-asg-stream` is clean. | A, C (continuation after terminal runs) | partly unmerged. Verify whether deltas 4-6 are on main. |

## Cognate Workbench (~/projects/cognate-workbench)

Ref window was the last 25 refs. "Behind" is commits on origin/main not in the branch.

| repo | branch/worktree | last commit date | PR | what it adds | relevance to the lifecycle | status |
|---|---|---|---|---|---|---|
| cognate-workbench | feat/t1a-workbench-egress-receipt (`_wt/cog-os/t1a-workbench`, clean) | 2026-12-03 | none | T1a consolidation: egress receipt, H1/M1-M9 verification, status rev 78. 120 ahead, 2 behind. | O (egress observation), E | active, unmerged. |
| cognate-workbench | feat/t1b-workbench-sdk-proof (`_wt/cog-os/t1b-workbench`, clean) | 2026-12-03 | none | Vendors the 0.11.0 Cognate SDK and verifies the #108 authority-settlement proof. | E (authority settlement proof), G | partly superseded. #47 squash-merged "0.11.0 sdk alignment (T1b, T3)" on main. Verify the proof harness. |
| cognate-workbench | feat/t3-sqlite-store-cutover (`_wt/cog-os/t3-workbench`, **10 dirty files**) | 2026-12-03 | none | Default local Cell storage to SQLite. Also mentions legacy pg0. | U and store (local persistence) | superseded by #47 for the store change. The worktree has uncommitted screenshot and evidence changes (`ui-production-readiness/evidence/after/t4`, `screenshots/workbench/e2e-wp23-*`). Do not clean it without a backup. |
| cognate-workbench | feat/t7-connect-replay (`_wt/cog-os/t7-workbench`, clean) | 2026-12-03 | none | Test change: waits for provider dispatch before the cancel assertion (RLM). | A, C (cancel and replay) | active, small, unmerged. |
| cognate-workbench | cognitiveos/122-drop-gauntlet | 2026-11-20 | none | Drops unqualified Gauntlet escalation. 25 ahead. | G, A (escalation path) | stale. Last touched three weeks ago. Gauntlet escalation was dropped in favor of the convergence path. |
| cognate-workbench | ticket/122-gauntlet-escalate (`_wt/cog-os/122-gauntlet-escalate`, clean) | 2026-11-20 | none | Same #122 line, 22 ahead, merges integration/cognitiveos-108. | same | stale. |
| cognate-workbench | ci/required-sea-realitytrace | 2026-11-29 | none | Authority client decides admission and contained launch. 108 ahead. | G, A (admission and contained launch) | stale or superseded. Check against #46/#45 merged. |
| cognate-workbench | ci/required-bwrap-containment | 2026-11-28 | none | Real-bubblewrap proof as a required verify job. 106 ahead. | A (containment evidence) | stale. Verify the job exists on main. |
| cognate-workbench | ticket/114-contained-port | 2026-11-28 | none | Contained port lifetime on a launch gate and spawn scope. 84 ahead, 7 behind. | A | stale. |
| cognate-workbench | ticket/112-workbench-rlm | 2026-11-27 | none | Closes #112 review findings for RLM. 49 ahead, 7 behind. | A, C | stale. Main has moved on. |
| cognate-workbench | vocab2-wb | 2026-11-27 | none | Terminology corrections (binding, manifest, home, secret, authority). 3 ahead, 4 behind. | G (vocabulary) | superseded by #44 (domain vocabulary consolidation, on main). |
| cognate-workbench | origin/feat/contained-metered-egress | 2026-12-01 | #46 MERGED | Meters contained model egress. | O, E | superseded. |
| cognate-workbench | fix/137-identity-npm | 2026-12-05 | #48 MERGED | Pin Cognate 0.12.0 from npm. | G | superseded. |
| cognate-workbench | fix/criterion-authority-and-schema-names | 2026-11-27 | #45 MERGED | Criterion revisions need a human. | E (criteria authority) | superseded. |
| cognate-workbench | fix/authority-index-fold-wait | 2026-11-26 | #43 MERGED | Test wait fix for replay equality. | E | superseded. |

Also in `_wt/cog-os`: `t1b-horizon`, `t2-horizon`, `t2-sea`, `t1a-sea`, and `t4-horizon` are worktrees (clean) for the sea-rs convergence increments. These are listed under the SEA and Horizon section below.

## Other worktrees (~/projects/_wt)

| repo | branch/worktree | last commit date | PR | what it adds | relevance to the lifecycle | status |
|---|---|---|---|---|---|---|
| cognate | `_wt/cognate-wp23-delegate` (feat/wp23-verified-assignment-start) | 2026-11-26 | none | See the Cognate table above. | G, A | active, unmerged. |
| cognate | `_wt/cognate-rlm113` (fix/rlm-dispatch-intent) | 2026-11-29 | #94 MERGED | See the Cognate table above. | A | superseded. |
| cognate | `_wt/cognate-asg-stream` (fix/assignment-controls-off-run-stream) | 2026-11-27 | #93 MERGED | See the Cognate table above. | A, C | partly unmerged. |
| cognate | `_wt/cognate-debt033` (detached) | 2026-11-26 | (#91 per status log) | Bounded backoff for assignment append retries. | A | verify, likely merged via #91. |
| cognate | `_wt/cog-117` (feat/117-verified-receipts) | 2026-12-05 | not checked | Verified receipts, CodeRabbit follow-up. | O, E | active, very recent. |
| cognate | `_wt/cog-190` (feat/190-verify-authority-decision) | 2026-12-06 | not checked | Verifies the authority decision proof, SEA-Forge#190. | E | active. Main already has db85ed66 (#102), so verify the follow-up. |
| cognate | `_wt/cog-97` (feat/sea-settlement-observation-rebase) | 2026-12-02 | not checked | Rebased settlement observation. | O | verify against #97 merged. |
| cognate | `_wt/cognate-trust-doc` (docs/190-trust-file-name) | 2026-12-06 | not checked | Gateway trust file naming docs. Main has it via #104. | G | likely superseded. |
| cognate | `_wt/cog-identity` (fix/identity-package-scope) | 2026-12-05 | not checked | Release identity component. | G | likely superseded by main's `@godspeedai/cognate-identity`. |
| cognate | `_wt/cog-os/expiry-fix` (fix/approval-expiry-instant-compare) | 2026-11-27 | not checked | Compares approval and criteria stamps as instants, failing closed. | E (criteria expiry) | active or verify. |
| cognate-workbench | `_wt/cwb-t4b` (feat/capability-runtime-t4b, **3 dirty files**) | 2026-11-17 | none | Capability runtime T3 and executables. Uncommitted: `src/workbench/authorityIndex.ts`, `reducer.ts`, and a new `authorityFold.ts`. | G, E (authority index fold) | active, dirty. Preserve the uncommitted work. |
| cognate-workbench | `_wt/cwb-t4a` (feat/capability-runtime-t4a) | 2026-11-20 | none | Shows recorded bundle actions. | O, U | stale or verify. |
| cognate-workbench | `_wt/cwb-t3` (feat/capability-runtime-t3) | 2026-11-17 | none | MCP host.call refusal recording. | A, O | stale. |

## SEA-Forge (~/projects/sea-rs)

| item | state |
|---|---|
| Local `main` | 188a823b, 18 commits behind origin/main (77fdd9ce). 188a823b is on origin/main. |
| Uncommitted | `.agents/CURRENT_STATUS.md` and `.yaml` at rev 425 (artifact-native knowledge work). Five untracked report dirs (2026-12-03 to 2026-12-07). |
| origin/main CURRENT_STATUS | rev 485. Stage: Semantic Least Privilege design published, grilling settled 2026-12-07. Five defaults (rows 8, 12, 22, 23, 24) await owner ruling. Six settlement conditions unrun. No code. |
| Convergence increments in 188a823b (#151) | T1a: Increment 0 baseline (#136), authenticated receipt exchange via `receipt-relay`. T2: Cell security profiles and hardened `server.sock` (#138), spec SEA-Forge#135. Also carries #127, #133, #116, #117. |
| FDE STATUS (`.agents/reports/fde-convergence-2026-11-12/STATUS.md`) | Exists. Entries run through 2026-11-26. WP-23 closed out (SEA 45538331379, Cognate 45538335916, Workbench 142f7d9 qualified). Phases B/C/D/E/F/G were still open at the head of the file. |

Convergence tickets relevant to Cognate, Workbench, and Horizon:
- T1a (#136): increment 0 baseline. Relates to all three repos (`t1a-cognate`, `t1a-workbench`, `t1a-sea`, `t1a-horizon` naming).
- T1b (#108 line): identity and SDK pack. Relates to Cognate (identity), Workbench (SDK proof), and Horizon (`t1b-horizon`, SDK gate).
- T2 (#138): Cell security profiles. Horizon (`t2-horizon`, `feat/t2-gateway-cell-profiles`) and SEA (`t2-sea`, `feat/t2-cell-security-profiles`). Both clean.
- T3 (#139): SQLite store cutover. Workbench.
- T4 (#140): desk default Cell. Horizon (`t4-horizon`).
- T5 (#141): remote ingress. Horizon (`t5-horizon`).
- T6 (#142): trace correlation. SEA (`t6-sea`).
- T7: connect replay. Workbench (`t7-workbench`).
- WP-23: assigned starts via verified delegation. Cognate (`feat/wp23-verified-assignment-start`), SEA (`de8f76d1`, `fde/wp23-delegate-verifier`), Workbench (`9824735`).
- #190 (authority decision proof): Horizon publication (slice 3) is the gate. `cog-190` is active.

Horizon worktrees in `_wt/cog-os` (`t1b-horizon`, `t2-horizon`, `t4-horizon`, `t5-horizon`) are all clean. Their branch heads are dated 2026-12-03.

## Summary for the study

Active and unmerged, highest relevance to the lifecycle:
1. cognate `feat/wp23-verified-assignment-start` (G and A): no PR, hosted-green, not on main.
2. cognate-workbench `feat/t1a-workbench-egress-receipt` (O and E): no PR, 2026-12-03.
3. cognate `feat/t1a-cognate-review-closure` (E and O): no PR, partly on main.
4. cognate-workbench `_wt/cwb-t4b` uncommitted authority-index fold (G and E): dirty, preserve.
5. cognate `_wt/cog-117` and `_wt/cog-190` (E): active, recent, PR state not checked.

Stale or superseded: all the `ticket/122-*` and `cognitiveos/122-*` branches, `ci/required-*`, `ticket/114`, `ticket/112`, `vocab2-wb`, and every branch whose PR (#43, #45, #46, #48, #93, #94, #98) is merged.

Not checked: PR state for `_wt/cog-*` branches (`gh` lookup was limited to the branches above).
