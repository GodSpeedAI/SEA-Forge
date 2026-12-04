# R3: Open SEA-Forge tickets ledger

Generated: 2026-12-04T16:02:27Z (recon, read-only)
Tracker: GodSpeedAI/SEA-Forge. Repo: ~/projects/sea-rs (branch main).
Sources: `gh issue list --state open` (30 open), closed issues #86, #122, #136, #138, #139, #140 (closed 2026-12-01..04), open PRs #107, #156, #157, #125, #126, #131, #132, #134, `git branch -r`, `.agents/CURRENT_STATUS.md` (rev 425) and `CURRENT_STATUS.yaml` (rev 416-425 hits), the frontier and continuation reports on `origin/docs/cog108-continuation-status` (`.agents/reports/2026-12-04-cognitiveos-108-frontier/REPORT.md`, `.agents/reports/2026-12-04-cognitiveos-108-continuation/REPORT.md`), and the desk-door design (`.agents/reports/2026-12-03-artifact-native-knowledge-work/design.md`, Overview, Goals, Non-Goals and "Decisions this plan rests on").

Status values: not started, in progress, partially done, done-but-open. "Unverified" means no evidence was found in this repo; the integration worktrees (`_wt/cog-os/*-int`) were not inspected, so their state is taken from the tracker comments and the frontier report.

## 1. Spec and parent issues

| # | Title | Parent | Status | Evidence | Deps | Relevance | Reason |
|---|---|---|---|---|---|---|---|
| 135 | Spec: GodSpeed Agent-Native Computing Environment Convergence | none (umbrella) | partially done | Closed children #136, #138, #139, #140 and merged #151 (T1a/T2 baseline, PR body). Open children listed below. | all T-tickets | substrate-critical | Defines the Cell profiles, remote ingress, escrow, trace correlation, and the retirement plan the new mission would build on. |
| 108 | CognitiveOS convergence specification: governed recursive execution in Cognate Workbench | none | partially done | Frontier: #108 joined authority-settlement proof (J-SEA-FORGE-AUTHORITY, J-SW01, J-SW02) passed against real server (in #136 criteria). Recursive operation proof (#118) not started. | #109-#121 | substrate-critical | Only spec for governed recursion, settlement and the rlm.* path. Its scope overlaps #135 and it has no closure record. |

## 2. CognitiveOS convergence children (#109-#121, parent #108)

Most of these have "Blocked by: None" and no native blocked-by edges were named in the bodies. None of #111, #113, #118, #119, #120, #121 is mentioned in the frontier or continuation reports, so their status is unverified.

| # | Title | Parent | Status | Evidence | Deps | Relevance | Reason |
|---|---|---|---|---|---|---|---|
| 109 | Verify Cognate package alignment and standalone Workbench | #108 | partially done | Version alignment to 0.11.0 landed through #137 work (Horizon #68 and Cognate-Workbench #47 merged). Clean-install gate and standalone-without-optional-products check not evidenced. | #137 | adjacent | Build hygiene for the Cognate SDK; its pin checks are superseded by #137. |
| 110 | Restore built-in Experts and the default Team | #108 | partially done | `experts.restore` exists and passes its suites (frontier: 160/160 with safe mode). #147 body says `ticket/110-experts-restore` is merged into its scope. | #147 | adjacent | Operator-only recovery of Expert/Team defaults with one-Team-Lead invariant; relevant to governed Expert roles but not the core settlement path. |
| 111 | Expose the bounded Workbench affordance field | #108 | not started (unverified) | No branch, PR or report found. | Candidate Promotion, outbox (#117) | substrate-critical | Shows which case moves are eligible under Frozen Criterion, authority and payment checks, which is the case-lifecycle gate. |
| 112 | Run one deterministic Cognate Child Run from an Expert Assignment | #108 | done-but-open (superseded by #144) | #144 body: "Bounded rlm.* Child Delegation (#112)"; #144 evidence: 57 pass, 0 fail, 12 skip on the integration branch. | #144, #154 | substrate-critical | Core of recursive child delegation; the same work is now tracked under #144. |
| 113 | Reconcile interrupted recursive invocations without duplicate effects | #108 | not started (unverified) | Not in frontier. No branch found. Overlaps #144's ceiling and idempotency concerns. | #144, #143/#153 idempotency | substrate-critical | Prevents duplicate spend and effects after restart, which a governed recursive loop needs. |
| 114 | Prove Linux contained streaming execution and effective host reach | #108 | partially done | T17 lane (#154) ran "39 passed, 0 skipped, 0 failed" on cwb-int (comment 2026-12-04). The 6A fixture and streaming reach evidence not shown. | #154 | substrate-critical | Containment of the recursive child's effective reach is the main safety claim. |
| 115 | Enforce a single model egress destination and cumulative payment | #108 | partially done | #136 claims Workbench egress completed. rlm egress and billing suites exist (#144). Single-destination proof and interruption accounting not evidenced. | #136, #114 | substrate-critical | Cumulative spend at one egress point is the budget control for recursive runs. |
| 116 | Bind the committed SEA-Forge allow to the enforced profile before spawn | #108 | unknown | Branch `origin/ticket/116-execution-profile` exists and is unmerged (121 commits ahead of main, last 2026-11-27). #151 body says #116 "carried in by the integration history"; not verified. | #114, #115, #120 | substrate-critical | The committed-allow-before-spawn check is the authority gate for every recursive spawn. |
| 117 | Project Workbench attempts and settlement receipts with provenance | #108 | partially done | Branch `origin/ticket/117-replay-access` unmerged (130 commits ahead of main). Comments: Workbench `8a18064` fixed legacy settlement replay; receipt branch "unqualified and unmerged"; Cognate has no settlement-packet transport; no SEA service principal (comment 2026-11-25). | #116 (branch), SEA service principal design | substrate-critical | Settlement receipts are the only settlement authority; the desk-door design (G5) also depends on this path. |
| 118 | Settle one governed recursive operation end to end | #108 | not started | Depends on #112 to #117 and #114, #115, #116 (its own AC). Not in frontier. | #112-#117, #114, #115, #116 | substrate-critical | Single end-to-end proof of governed recursion with a SEA-Forge receipt. This is the closest existing ticket to the recursive-improvement loop. |
| 119 | Hand off exploratory Horizon work with verifiable context provenance | #108 | not started (unverified) | Horizon forwards CaseContext/assertedBy in Workshop (frontier, `de33473`), which is part of #142; provenance rejection and WP-23 unavailability tests absent. | #142, #120 | substrate-critical | Provenance and World Reference checks on case handoff. |
| 120 | Admit evaluated Horizon work through the trusted WP-23 binding | #108 | not started (unverified) | Branch `origin/fde/wp23-delegate-verifier` exists (118 commits ahead of main, last 2026-11-26); relation to this ticket not checked. | WP-23 branch, #119 | substrate-critical | Start of evaluated work only on an issued Execution Episode and Case Assignment: an authority gate. |
| 121 | Qualify the optional Prime adapter with a live ACP invocation | #108 | not started | No evidence. Ticket itself says Prime is optional and the deterministic provider path must work without it. | none | adjacent | Optional external agent adapter; not needed for a deterministic governed loop. |
| 122 | Offer optional operator escalation to Gauntlet against a frozen reference | #108 | done-but-open? closed 2026-12-01, premise dropped | Closed. #145 correction: `ticket/122-gauntlet-escalate` was added and then deliberately dropped (`52ee3fd`), so no escalation code survives. | #145 | adjacent | Closed; its live successor is #145. Listed for completeness. |

## 3. Open T-tickets under #135 (T1b, T5 to T18)

| # | Title | Parent | Status | Evidence | Deps | Relevance | Reason |
|---|---|---|---|---|---|---|---|
| 137 | T1b: @godspeed/identity publication, 0.11.0 SDK alignment, exact version gate | #135 | partially done (blocked) | Comment 2026-12-04: Horizon #68 and CW #47 merged; identity un-privatized at 0.11.0. "Not closeable yet": merging Cognate #94 to main conflicts with Cognate #98 across 16 RLM core files. | Cognate #98 reconciliation | substrate-critical | The identity module (incl. UV=true helpers) is what the desk-door credential and per-action passkey rely on. The design needs identity 0.12.0, which goes past this ticket's 0.11.0. |
| 141 | T5: Single Horizon remote ingress, device:<id> P2 UV gate, headless bootstrap | #135 | not started (frontier) | Frontier: no single-ingress consolidation, no `pair --bootstrap`, no per-action UV gate. Blocked by #152. | #152 | substrate-critical | Per-action UV=true and P2 Decide approval are the human-approval mechanism any governed write uses. |
| 142 | T6: CaseContext handoff and end-to-end trace correlation | #135 | not started (partially in Horizon) | Horizon Workshop forwards CaseContext/assertedBy/worldCorroboration (`de33473`). SEA-Forge spans and sxr trace_id absent. Native blocked-by edge (not named in body) is why the continuation calls #142 the frontier. | native edge | substrate-critical | Trace correlation under (trace_id, case_id, assignment_id, world_ref) is required for any verifiable improvement record. |
| 143 | T7: SQLite-backed Connect RPC stream replay and idempotency | #135 | not started (blocked) | Store primitives exist (streamSequence, readStream, idempotency commit). The envelope is missing and lives in Cognate's protocol package. | #153 | adjacent | Resume and idempotent delivery for the UI stream; relevant to idempotent retries but not to the governed core. |
| 144 | T8: Bounded rlm.* child delegation (#112) | #135 | done-but-open (implemented) | Frontier: `rlmGoverned.ts` derives lineage and scope from the registered assignment; 57 pass, 0 fail, 12 skip. Skips were containment proofs, now tracked by #154 (which reports 0 skips on cwb-int). | #154 (for the skips) | substrate-critical | Recursive child runs under bounded depth, budget and tool subset: the recursive-improvement core. Needs a re-run with the containment lane. |
| 145 | T9: Governed case.escalate -> gauntlet run with atomic BillingReservation escrow | #135 | not started (from zero) | #145 correction: earlier escalation code was dropped, so escrow starts from zero. | #122 closed; #144 | substrate-critical | Gauntlet is the independent reference runner; escrow stops double-spend across parallel recursive children. Also forbids Gauntlet from emitting settlement receipts, which matches the design's settlement rule. |
| 146 | T10: Null-origin sandboxed generated apps and postMessage bridge | #135 | not started | Frontier: no sandbox, CSP or postMessage code in Horizon. | none | adjacent | Generated app surfaces with a read-only bridge; relevant only if generated artefacts are treated as proposals. The design says a generated app holds no grant (issue #146 Non-Goal). |
| 147 | T11: Outer Safe Mode self-repair, experts.restore and godspeed doctor | #135 | partially done | Inner safe mode and experts.restore green (frontier: 160/160). Outer recovery shell and `godspeed doctor` absent (doctor is #152). Blocked by #152. | #152 | substrate-critical | Recovery and self-repair when the store or authority socket is down: a required safety layer for any self-modifying loop. |
| 148 | T12: Unified 3-step /desk onboarding wizard | #135 | not started | Frontier: only an older workspace-onboarding test exists. | none | unrelated | First-run UX; no bearing on governance or recursion. |
| 149 | T13: Prebuilt 7-binary installer and clean-host acceptance | #135 | not started | Frontier: packaging is compiler-heavy only. Blocked by #152. | #152 | adjacent | Installer and doctor distribution; installer is in the flagged list but it is not on the governance path. |
| 150 | T14: BM-RTO re-baselining and legacy surface retirements | #135 | not started | Frontier: retired surfaces still present (27 crates vs 22 documented). Final gate needs #154. | #154 (plus existing edge) | adjacent | Retirement of legacy surfaces is flagged; it must wait until T10/T12 and the proof gate are settled. |
| 152 | T15: godspeed CLI dispatcher and doctor Cell diagnostics | #135 | done-but-open (in PR) | `crates/sea-forge-godspeed` on sea-int (commit `8c25b45d`, `bfcc7f99`), 18 tests pass; PR #156 is a draft, CLEAN. | PR #156 merge | substrate-critical | Doctor is the broken-Cell diagnostic and the entrypoint for pairing and installer. |
| 153 | T16: resumable idempotent Connect RPC stream envelopes | #135 | not started | Frontier: no cursor or request-token envelope in the transport package. | none | adjacent | Transport release that #143 depends on. |
| 154 | T17: real-bubblewrap containment proof lane | #135 | done-but-open (verified on cwb-int) | Comment 2026-12-04: `just setup-bubblewrap` exit 0, lane run 39 pass, 0 skipped, 0 failed, one defect fixed (`8f93219`). Continuation report also says the lane is green. | none | substrate-critical | Makes containment claims provable; skipped proofs were previously counted as passes. |
| 155 | T18: fail-fast PostgreSQL precondition in store-backed suites | #135 | done-but-open (in PR) | Comment: implemented on Cognate PR #98 at `4696e18d`; PR #98 not yet mergeable. | Cognate #98 | adjacent | Test honesty for store suites; keeps a missing database from looking like a regression. |

## 4. Closed tickets relevant to the new mission

| # | Title | Closed | Status | Note |
|---|---|---|---|---|
| 136 | T1a: Upstream gate closure | 2026-12-04 | done | Premise: Cognate #94 merged to main; "#108 joined proof" passed. Its ACs include Workbench egress control. |
| 138 | T2: Cell security profiles and hardened server.sock | 2026-12-04 | done | Merged via #151 (hardened vs rootless_dev). Desk-door design depends on this path (Horizon-mediated server.sock). |
| 139 | T3: Workbench SQLite cutover | 2026-12-04 | done | Store used by #143 and #147 persistence. |
| 140 | T4: /desk route rename and single local Cell | 2026-12-04 | done | Its "one Cell, many attached Projects" is what desk-door increment 0 builds on. |
| 86 | Settlement: SWE_SEED command can outlive a server crash | 2026-11-06 | done | Older settlement race; not re-checked. |

## 5. Open PRs and branches touching these tickets

- PR #156 (draft, CLEAN, `integration/cognitiveos-108`): T15 / #152 `godspeed` CLI. Unblocks #141, #147, #149.
- PR #157 (BLOCKED, `docs/cog108-continuation-status`): docs for CURRENT_STATUS rev 424 and the frontier and continuation reports. Not a ticket.
- PR #107 (open since 2026-11-19, `docs/cognitiveos-convergence-design`): design-only EGM package for #108 (25 files). Reads as superseded by #108 and the frontier; no owner decision recorded.
- Dependabot PRs #125, #126, #131, #132 and release PR #134: not tickets.
- Branches: `origin/integration/cognitiveos-108` (1 commit ahead of main); `origin/ticket/116-execution-profile` and `origin/ticket/117-replay-access` (unmerged, 121 and 130 commits ahead of main, both last 2026-11-27); `origin/fde/wp23-delegate-verifier` (118 ahead, 2026-11-26; relation to #120 not checked).
- CURRENT_STATUS rev 425 (artifact-native design, not a ticket): design.md approved; "increment 1 changes the active convergence architecture" and is a proposal to owners of #138, #141, #142.

## 6. Overlaps, dependencies and merge candidates

Overlaps:
- **#141 and #142 vs desk-door grant (design.md).** The desk-door grant needs a per-action desk passkey that "converges with #141", an identity issuer at `@godspeed/identity` 0.12.0 (D15) and a signed credential channel. #141 owns the identity, UV and bootstrap work and #142 owns CaseContext and world_ref lineage, which the grant's record also needs. The design says increment 1 must go to the owners of #141, #142 and #138 as a proposal, and must not change an active branch. The design also needs identity 0.12.0, while #137 stops at 0.11.0.
- **#137 vs desk-door grant.** The version mismatch (0.11.0 in #137, 0.12.0 in design) should be resolved before either lands.
- **#117 vs desk-door (G5).** Granted writes need SEA-Forge settlement receipts. #117 says the receipt path has no settlement-packet transport yet and no SEA service principal. That blocks design G5 directly.
- **#138 (closed) vs desk-door.** Increment 1 relies on Horizon mediating server.sock; that is what T2 built. The design keeps SEA-Forge as sole settlement authority.
- **#140 (closed) vs desk-door increment 0.** "Attached Projects" was delivered by T4; increment 0 should reuse it rather than add a second root list. The design's Alternatives 21/22 show this was already debated.
- **#146 vs desk-door.** The design says generated apps get no grant; #146's postMessage bridge routes actions to Decide. Compatible, but worth stating in #146.
- **#147 vs #152.** Both name `godspeed doctor`. #152 owns doctor; #147 should own only the outer safe-mode shell and self-repair.
- **#109 vs #137.** Both own Cognate SDK version alignment; #109's pin checks (0.9.2/0.10.0) are superseded.
- **#110 vs #147.** Both own experts.restore; #147 states it merges `ticket/110`.
- **#112 vs #144.** #144 explicitly carries #112's scope.
- **#119 vs #142.** Both forward CaseContext and provenance through Horizon's Workshop adapter.
- **#111 vs #117.** Both touch candidate events and the observation outbox; #111 says "coordinate with Candidate Promotion and outbox" and #117 owns the outbox.
- **#114, #115, #116 vs #118.** #118 is the umbrella joined proof and repeats their acceptance criteria.
- **#143 vs #153.** Consumer side and transport side of one envelope; #143 is blocked by #153.
- **#144 vs #154.** #144's 12 skips are containment proofs now owned by #154.
- **#145 vs #122.** #122 closed; #145 is the live escalation ticket. Its premise was corrected on the tracker.

Merge candidates (proposed, not executed):
- Merge #143 into #153 (one envelope, one ticket).
- Close #112 as superseded by #144, and #110 as folded into #147.
- Close #109 as superseded by #137, keeping only its "standalone without optional products" check.
- Merge #119 into #142 (same handoff).
- Merge #113 and #118 scope or make #113 a sub-issue of #144, because both cover recovery and spend.
- Merge #111 into #117 (candidate events and outbox).
- Make #118 the single joined-proof ticket and remove the restated criteria from #114 and #115, or keep them as prerequisites.

Candidates to drop or defer for the new mission (not for convergence as a whole):
- #121 (optional Prime live ACP): not needed for a deterministic governed loop.
- #148 (onboarding), #149 (installer), #150 (retirements), #146 (generated apps): unrelated or later; #150 must wait for #154 and T10/T12.
- #155 and #153: small and independent; keep as hygiene.

Dependency chain (from bodies and frontier):
#153 -> #143; #152 -> #141, #147, #149; #154 -> #150 (and final gate for #144 skips); #137 -> #109 (pins) and the desk grant (identity 0.12.0); #112 -> #144; #114, #115, #116, #120 -> #118; #117 and #116 -> #118; #142 -> #119; #145 needs #144 and escrow semantics.

## 7. Stale or conflicting premises found

- #145 names `ticket/122-gauntlet-escalate` as integration input; that code was dropped. The ticket is now from zero.
- #137 is marked open but its work is landed on the branch; it cannot close because Cognate #98 conflicts with main (16 files in RLM core).
- #144's "12 skips" were a blocker in its own record; #154 now reports zero skips, so #144 needs re-running.
- #136 and #140 were closed the same day as their merges; treat the closures as the tracker's record, not a fresh verification.
- #151 says #116 and #117 were "carried in by integration history" but the matching branches are unmerged on origin. Not verified.
- CURRENT_STATUS.yaml is 3 MB of JSON lines; only revisions 400+ were searched.
- #107 design package (2026-11-19) is still open with no decision record; its conclusions may be superseded by #108 and the frontier.
