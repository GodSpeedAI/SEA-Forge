# #117 identity-boundary hardening review (post-merge)

Date: 2026-12-13. Packet: review-117/ (kept outside the repository) (pass 1) and review-117/pass2/ (pass 2).
Frozen SHAs: SEA-Forge 7234c486, Cognate b10ee59e (PR #101 ba3eaa8e), Horizon c8335b80 (PRs #71, #72, #74 = 5fb1b6e). Read-only worktrees: ~/projects/_wt/rv117-sea, rv117-cog, rv117-hor.
SEA introduced the code in squash PR #151 (188a823b, 1174 files), so the SEA diff is path-scoped to the named files (plus #177 scoped, #189).

## Passes
| Pass | Reviewer | Model | Exit | Counts (crit/high/med/low) | Notes |
|---|---|---|---|---|---|
| 0 | codex exec -s read-only | gpt-6.3-astra | 1 | n/a | usage limit ("try again Dec 13 2:14 AM"), not a cyber refusal. Incomplete, not counted. Log: review-pass-0-codex-usage-limit.log |
| 1 | claude -p --model opus (fallback; same vendor family as builder, fresh session, Read/Grep/Glob only) | opus | 0 | 0 / 2 / 7 / 10 | review-pass-1.out, review-findings.md. NOT Codex: labelled "fresh session, different model tier", not fully independent |
| 2 | codex exec -s read-only (after limit reset), packet = original diffs + fix-branch diffs + current files | gpt-6.3-astra | 0 | 2 / 15 / 10 / 2 | pass2/review-pass-2.out. Reviewer also reached into the large #177 scoped diff and Horizon installer, so many findings are outside the #117 receipt claims |
Pass 3 not run: no code change since pass 2, and the remaining high/medium items need owner decisions or are out of scope. The three-pass stop condition is therefore NOT met with zero high/medium; findings remain open as listed.

## Pass 1 findings and resolution
- H1 first-call-only receipt lost on timeout: PARTIAL FIX. Cognate's relay exchange had the 5 s general timeout, killing the relay (120 s) after the server committed. Now its own 125 s deadline (receiptRelay.timeoutMs). The first-call-only receipt itself is owner-approved design (replay/status never return it); not changed. Residual: crash/restart after send still loses the receipt (pass-2 H10 repeats this; server 10 s request deadline untouched). Needs owner decision on authenticated reconciliation.
- H2 uid 997 also runs server-spawned SWE_SEED commands: OPEN, design. Same-uid child can rebind the socket and pass the uid check. Fix needs a ledger-signed receipt verified against a pinned key, or a separate workload uid. Owner decision.
- M1 refusals collapsed to "ambiguous": FIXED. Relay now emits allowlisted {ok:false,error_class,reason_code,no_side_effect} (only when no_side_effect is boolean); Cognate maps it to errorClass + noSideEffect, with its own message text.
- M2 13th key residue_sha256 rejected after commit: FIXED in relay and Cognate (optional, 64 hex). The rootless authority_profile tag half is by documented design (tests/cell_security_profiles.rs): rootless receipts are tagged and refused by the relay; the relay's 4-key request cannot send require_hardened. OPEN (design; also pass-2 H9). A server-side default would contradict that tested contract.
- M3 Horizon trust-anchor uid from unprivileged PATH `id`, unverified by root: OPEN, not fixed. Needs a root-side render/verify of COGNATE_SEA_FORGE_SERVER_UID in install-sea-forge-gateway.sh (apply and --check) and has heavy installer-test fakery; also pass-2 H1. Fix branch for Horizon has no commits.
- M4 global request-id namespace / existence oracle / squatting: OPEN. Needs key = sha256(owner||id) and a persisted-layout change (claim ledger lookup, correlation filenames). Also pass-2 M1.
- M5 auditor receives stored settlement packets without standing check: OPEN, owner decision. The exact-request audit grant was owner-approved for status; two independent reviewers flag disclosure of packets. Recommendation: withhold settle/closure outcomes from non-owners (status+method only). Not implemented: no cheap socket test harness for a second actor over a settlement outcome.
- M6 relay success path untested: FIXED. exchange_over() split out and covered over a socketpair (success, refusal, ambiguous), plus canonical request test.
- M7 uid probe via predictable /tmp file: FIXED. current_uid removes then create_new()s the probe (O_EXCL, never follows a link, fails closed); test current_uid_probe.rs. Pass-2 M3 notes file ownership still is not literally euid (e.g. setgid/odd tmp dirs); not changed.
- L1 relay forwarded raw input: FIXED (request rebuilt from validated fields). L2 envelope suffix looser than Cognate: FIXED (12 hex or "obligation"). L3 server uid 0 accepted: FIXED in Cognate parseServerUid (uid >= 1). L4-L10: OPEN/recorded (no_side_effect byte-length basis, audit dedupe cap, role-keyed audit grant, correlation not fsynced, test weaknesses, spec/code mismatches).

## Pass 2 (codex) triage
Critical C1/C2 (Horizon installer self-authentication and root traversal of gateway-owned dirs), H12 (runtime staging), H13-H15 (improvement settlement, owner_when, frozen contract publication), M5-M9 (improvement/audit tooling) are in code from PRs outside the receipt/identity claims or in the installer: OUT OF SCOPE for this ticket, recorded for separate tickets, not verified by me. In-scope pass-2 items already covered: H1 (=pass-1 M3), H2/H3 (Cognate direct-socket evidence/legacy settle still unauthenticated; spec.md design deliberately moves only the receipt exchange), H4/H5/H6 (correlation cache trust, TOCTOU between claim check and check(), tmp-file alias and no fsync: OPEN, not reproduced), H7 (=pass-1 M5), H8 (malformed on_behalf_of becomes direct service identity: OPEN, not verified), H9 (OPEN design, above), H10 (above), H11 (OPEN). M4 (refusal distinction) FIXED by pass-1 M1 fix. I did not dispute any finding with a reproduction; none was refuted.

## Fix branches (pushed, no PR)
| Repo | Branch | SHA | Verification |
|---|---|---|---|
| SEA-Forge | fix/117-hardening-sea | 5446792b | Red: job 20261213-033830-dfa07c (4 of 7 relay unit tests fail), job 20261213-040422-0127e9 (current_uid_probe fails on old identity.rs). Green: job 20261213-035809-5fe008, 10 passed (7 relay unit, 2 relay integration, 1 probe), 0 failed. clippy -D warnings job 20261213-125445-59159c FAILS only on pre-existing dead-code errors in sea-forge-sandbox socket_policy.rs (aarch64 worker); none in changed files. No --check-current run. Full workspace gates not run. CURRENT_STATUS rev 524 appended. |
| Cognate | fix/117-hardening-cognate | ad301e51 | Red (local): 5 failures before the fix. Green (local, bun test): receipt-relay.test.ts 35 pass 0 fail, governance-env tests pass (46/47 before the R7 test fix, then receipt-relay 35/0); `bun run typecheck` clean. Remote bun run NOT possible: the worker's snapshot ancestors fail the relay-path trust check (job 20261213-034829-527d9a, 25 failures incl. pre-existing tests). Full `just verify` not run. |
| Horizon | fix/117-hardening-horizon | (no commits; worktree ~/projects/_wt/fix117-hor) | nothing pushed |
Gotcha: rb.sh remote cargo can reuse a stale build when only mtime precedes the dep-info; `touch` changed files before resubmitting (cost me one false-red re-run, job 20261213-034829-272bc3).
Fix branches' worktrees: ~/projects/_wt/fix117-sea, fix117-cog, fix117-hor. Packets/logs: review-117/ (review-pass-0..2 logs, run scripts, prompt.md, spec.md).
