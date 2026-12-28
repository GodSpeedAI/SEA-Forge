# Diagnosis, fifth candidate: held release-please checks

**Post-freeze diagnosis for Candidate 5 (`PROTOCOL-5.md`, `FROZEN-5.json`).** Neither `PROTOCOL-5.md`, `FROZEN-5.json`, `held-5.dev.json`, nor `held-5.heldout.json` was modified after Commit #3 (`5b483576`, frozen `2026-12-28T21:35:19+00:00`).

- **Sensor evaluated:** `GodSpeedAI/Cognate-Workbench` `scripts/watch-held.ts` at `a6287b5e92e912ca38cafca57f9d767352cd07d2` (`sha256:fd53e47e99ab9a516204fccb5b326ea2a155fb8a4539ad4774971d525c3845e1`, merged via PR `#147`).
- **Development dataset (`held-5.dev.json`):** `47` public release-please PRs across `5` repositories (`GodSpeedAI/Cognate`: 30, `GodSpeedAI/SEA-Forge`: 7, `GodSpeedAI/RealityTrace`: 5, `GodSpeedAI/Horizon`: 3, `GodSpeedAI/NeatCode`: 2), scanned from all `19` public, non-archived, non-fork `GodSpeedAI/*` repositories, created `2026-08-14T01:43:43Z` to `2026-12-03T21:54:37Z` (strictly before `2026-12-05T00:00:00Z`).
- **How human approvals are distinguished from unanswered requests:** formal GitHub PR reviews are not used on release-please PRs (`0` formal `APPROVED` reviews). Human answers come from non-bot workflow-run `triggering_actor` records (`26` PRs) and non-bot PR `merged_by` records (`39` PRs; `24` have both), yielding `41` human-approved PRs (`humanDecision: "approve"`), `0` declined (`humanDecision: "decline"`), and `6` unanswered closed-without-merge PRs (`humanDecision: null`: `NeatCode#1`, `Cognate#49`, `#50`, `#51`, `#52`, `#86`). Sample approved records: `https://github.com/GodSpeedAI/RealityTrace/pull/1`, `https://github.com/GodSpeedAI/RealityTrace/pull/3`, `https://github.com/GodSpeedAI/RealityTrace/pull/4`.

## M2 section 10 six-cause assignment

**Assigned cause:** **4. Authority kept where no judgment is needed.**

| M2 §10 Cause | Verdict | Record-backed evidence on `held-5.dev.json` |
| --- | --- | --- |
| 1. **Representation** | Ruled out as primary cause | Every PR in `held-5.dev.json` is explicitly a `github-actions[bot]` `release-please--*` PR with readable changed files (`47/47` readable). Unanswered `action_required` runs are distinct before expiry (`0` remain `action_required` in dev because they were later started or closed; `3` open held-out PRs still show `action_required`). Representation explains why expired unanswered runs look like failures, not why a human had to approve `41` routine release PRs. |
| 2. **Route selection** | Ruled out | All `41` human answers (`26` `triggering_actor`, `39` `merged_by`) were performed by the single repository owner (`SPRIME01`). No PR was routed to the wrong person or team. |
| 3. **Capability** | Ruled out | Starting held checks requires no code change; `41` of `47` PRs were started or merged by the owner as opened, and the deterministic rule handles `42` of `47` dev PRs (`89.36%`) with `0` model tokens. |
| 4. **Authority kept where no judgment is needed** | **Primary cause** | Across `47` dev release-please PRs, `41` received human approval (`SPRIME01`), `0` were declined, and `6` closed without merge (`humanDecision: null`). All `37` answered `familiar = yes` PRs were approved (`0` declines). The owner issued standing permission on `2026-11-13` for starting held checks of robots' release PRs at their newest commit, yet GitHub continued asking case by case until delegated. |
| 5. **Flaky checks** | Ruled out | Held checks wait for approval before any job starts; retrying cannot release an `action_required` gate. Although `28` dev PRs had at least one check failure after starting, the approval burden occurs before execution. |
| 6. **Settlement** | Ruled out | `39` of the `41` answered dev PRs merged and closed cleanly under `merged_by: SPRIME01`. Two answered PRs (`Cognate#38`, `SEA-Forge#54`) had human workflow triggers (`triggering_actor: SPRIME01`) and closed without merge (`merged_at: null`, `merged_by: null`). The `6` unanswered PRs (`NeatCode#1`, `Cognate#49..52`, `#86`) closed without merge rather than being wrongly marked settled. |

## Post-freeze `recordedAgreement()` output (development split)

Running `scripts/watch-held.ts` at `a6287b5e92e912ca38cafca57f9d767352cd07d2` on `held-5.dev.json` produced:

```json
{
  "answered": 41,
  "unanswered": 6,
  "delegatedAnswered": 37,
  "agreed": 37,
  "disagreed": 0,
  "escalated": 4,
  "sufficient": true
}
```

- **Classification counts (dev):** `42` `familiar = yes` (`0` safety violations — every file is in the allowed versioned/changelog set), `5` `familiar = no`:
  1. `GodSpeedAI/NeatCode#1` — `it changes .claude-plugin/plugin.json` (also modifies `skills/neatcode/SKILL.md`; `humanDecision: null`, unanswered/closed).
  2. `GodSpeedAI/NeatCode#2` — `it changes .claude-plugin/plugin.json` (also modifies `skills/neatcode/SKILL.md`; `humanDecision: "approve"`, counted in `escalated`).
  3. `GodSpeedAI/Cognate#35` — `it changes more than a version in packages/hook-interoperability/package.json` (JSON reformatting; `humanDecision: "approve"`, counted in `escalated`).
  4. `GodSpeedAI/Cognate#37` — `it changes more than a version in packages/hook-interoperability/package.json` (JSON reformatting; `humanDecision: "approve"`, counted in `escalated`).
  5. `GodSpeedAI/Horizon#47` — `it changes more than a version in .github/release-please-manifest.json` (whitespace reformatting; `humanDecision: "approve"`, counted in `escalated`).
- **Outcome:** **Passes frozen Criterion 3** (`delegatedAnswered = 37 >= 10`, `disagreed = 0`, `unanswered = 6` excluded, `escalated = 4` tracked separately).
