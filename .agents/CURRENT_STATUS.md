# Current status

**Status revision:** 453

**Stage:** #158 follow-ups: state after #177

**Summary:** #177 merged (620288dc): #159-#165, #167, #169-#171 closed. Since then: make_stage_root uses a per-process counter and retries on AlreadyExists (macOS collision fix, rev 447). Release Please bumps minor before 1.0, so #134 is 0.6.0 and ships the #160 no-criterion warning (#179). REL-01 in .agents/DEBT.md (pointer in OBSERVED_DEBT.md): interfaces break without compatibility shims, which keeps the project below 1.0. A retried improve settle replays instead of conflicting (#182). improvement_cross_domain installs its contract once (this PR, the CI race 'criteria.md: missing frontmatter'). #168 is draft PR #180, rebuilt on main; #178 closed. Gauntlet#47 merged: model-rung shadow verdicts and labels feed #173.

**Verified:**

- remote job 20261205-154503-342c43: improvement_cross_domain 3 runs, 2 passed each
- #182 remote job 20261205-162733-f2a055: sea-forge-authority tests pass

**Limits:**

- macOS staging fix verified by CI only.
- A retried improve open still conflicts on the engine's wall-clock decided_at (#183).
- No interface deprecation rule yet (REL-01).
- Postgres- and isolation-gated tests NOT_RUN on the ARM64 worker; CI runs them.

**Next:** Merge this, publish 0.6.0 (#134), then take #180 out of draft and merge it. #183 next. #173 waits for about 20 labelled shadow verdicts.
