# Diagnosis, fourth candidate: held release-please checks

**Post-freeze diagnosis for Candidate 4 (`PROTOCOL-4.md`, `FROZEN-4.json`).** Neither `PROTOCOL-4.md`, `FROZEN-4.json`, `held-4.dev.json`, nor `held-4.heldout.json` was modified after Commit #1 (`6e64cdd4`, frozen `2026-12-28T20:55:25+00:00`).

- **Sensor evaluated:** `GodSpeedAI/Cognate-Workbench` `scripts/watch-held.ts` at `f3898773ef6b3588875bb02b61a3a42bcf04bd05` (`sha256:d18ec073d6eef4405828256aa608cc2955cf1edbbc561351610a2649f4fa52eb`).
- **Development dataset (`held-4.dev.json`):** `45` public release-please PRs across `4` repositories (`GodSpeedAI/Cognate`: 30, `GodSpeedAI/SEA-Forge`: 7, `GodSpeedAI/RealityTrace`: 5, `GodSpeedAI/Horizon`: 3), created `2026-09-25T02:53:45Z` to `2026-12-03T21:54:37Z` (strictly before `2026-12-05T00:00:00Z`).
- **How human approvals are distinguished from unanswered requests:** formal GitHub PR reviews are not used on release-please PRs (`0` formal `APPROVED` reviews). Human answers come from non-bot workflow-run `triggering_actor` records (`26` PRs) and non-bot PR `merged_by` records (`38` PRs; `24` have both), yielding `40` human-approved PRs (`humanDecision: "approve"`), `0` declined (`humanDecision: "decline"`), and `5` unanswered closed-without-merge PRs (`humanDecision: null`: `Cognate#49`, `#50`, `#51`, `#52`, `#86`). Sample approved records: `https://github.com/GodSpeedAI/RealityTrace/pull/1`, `https://github.com/GodSpeedAI/RealityTrace/pull/3`, `https://github.com/GodSpeedAI/RealityTrace/pull/4`.

## M2 section 10 six-cause assignment

**Assigned cause:** **4. Authority kept where no judgment is needed.**

| M2 §10 Cause | Verdict | Record-backed evidence on `held-4.dev.json` |
| --- | --- | --- |
| 1. **Representation** | Ruled out as primary cause | Every PR in `held-4.dev.json` is explicitly a `github-actions[bot]` `release-please--*` PR whose `files` list is readable directly from GitHub (`45/45` readable). Unanswered `action_required` runs are visible as `action_required` before expiry (`0` remain `action_required` in dev because they were later closed or started; `3` open PRs in held-out still carry `action_required` runs). Representation explains why GitHub shows expired unanswered runs as failures, not why a human was asked for `40` approved routine version bumps. |
| 2. **Route selection** | Ruled out | All `40` human answers (`26` `triggering_actor`, `38` `merged_by`) were performed by the single repository owner (`SPRIME01`). No PR went to a wrong team or reviewer. |
| 3. **Capability** | Ruled out | Starting held checks requires no code fix; `40` of `45` PRs were started/merged by the owner without changing the release PR model, and the deterministic rule covers `42` of `45` dev PRs (`93.33%`) with no model call. |
| 4. **Authority kept where no judgment is needed** | **Primary cause** | Across `45` dev release-please PRs, `40` received human approval (`SPRIME01`), `0` were declined, and `5` closed without merge (`humanDecision: null`). All `37` answered `familiar = yes` PRs were approved (`0` declines). The owner issued standing permission on `2026-11-13` for starting held checks of robots' release PRs at their newest commit, yet GitHub still asked case by case until delegated. |
| 5. **Flaky checks** | Ruled out | Held checks wait for approval before any job starts; retrying cannot release an `action_required` gate. Even on started runs (`17` dev PRs had all runs `success`/`skipped`/`neutral`/`action_required`; `28` had at least one real check failure after starting), the approval burden occurred before execution. |
| 6. **Settlement** | Ruled out | `38` of the `40` answered dev PRs merged and closed cleanly (`merged_by: SPRIME01`). Two answered PRs (`Cognate#38`, `SEA-Forge#54`) had human workflow triggers (`triggering_actor: SPRIME01`) and closed without merge (`merged_at: null`, `merged_by: null`). The `5` unanswered PRs (`Cognate#49..52`, `#86`) also closed without merge rather than being wrongly marked settled. |

## Post-freeze `recordedAgreement()` output and Criterion 3 failure

Running `scripts/watch-held.ts` at `f3898773ef6b3588875bb02b61a3a42bcf04bd05` on `held-4.dev.json` produced:

```json
{
  "answered": 40,
  "agreed": 37,
  "disagreed": 3,
  "sufficient": false
}
```

- **Classification counts (dev):** `42` `familiar = yes` (`0` safety violations — every file is in the allowed versioned/changelog set), `3` `familiar = no`:
  1. `GodSpeedAI/Cognate#35` — `it changes more than a version in packages/hook-interoperability/package.json` (JSON reformatting alongside version bump; `humanDecision: "approve"`).
  2. `GodSpeedAI/Cognate#37` — `it changes more than a version in packages/hook-interoperability/package.json` (JSON reformatting alongside version bump; `humanDecision: "approve"`).
  3. `GodSpeedAI/Horizon#47` — `it changes more than a version in .github/release-please-manifest.json` (whitespace reformatting `{ ".": "0.1.0" }` -> `{".":"0.1.1"}`; `humanDecision: "approve"`).
- **Root cause of Criterion 3 failure:** `recordedAgreement()` in `f389877` counted `!familiar && humanDecision === "approve"` as `disagreed`, even though the sensor conservatively escalates unfamiliar PRs to a human instead of declining them. All `3` counted disagreements on dev (and both on held-out: `Cognate#130` unicode unescape in `profiles/harness/package.json` and `DomainForge#201` `.rs`/`.py`/`.ts` golden-hash test updates) were conservative escalations where the human approved an asked PR. Among the `37` answered `familiar = yes` dev PRs (and `54` answered `familiar = yes` held-out PRs), `0` were declined.
- **Outcome under frozen rules:** Because `PROTOCOL-4.md` Criterion 3 required `recordedAgreement().disagreed === 0`, **Candidate 4 failed frozen Criterion 3 and was not adopted.** Candidate 5 fixes `recordedAgreement()` in `GodSpeedAI/Cognate-Workbench` to separate `escalated` from `disagreed` and freezes a fresh protocol and dataset before evaluation.
