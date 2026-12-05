# Current status

**Status revision:** 455

**Stage:** #168: refuse planning with no criterion (after 0.6.0)

**Summary:** v0.6.0 is published (release PR #134, merge 4086ccfe) and ships the #160 no-criterion warning, so #168 lands: planning an item that declares no criterion fails with no_criterion and allocates no run; the message says how to fix it. Fixtures that planned criterion-less items now declare require_exit_zero (process items) or require_approval (a human task). Carried forward: #177 merged (620288dc; #159-#165, #167, #169-#171 closed); make_stage_root uses a per-process counter and retries on AlreadyExists; Release Please bumps minor before 1.0 (#179); REL-01 in .agents/DEBT.md (pointer in OBSERVED_DEBT.md): interfaces break without compatibility shims; a retried improve settle replays (#182); improvement_cross_domain installs its contract once (#181); Gauntlet#47 merged: model-rung shadow verdicts and labels, judged by Claude Haiku on the verifier role (owner decision on #173); #166 token ceiling rule recorded on the issue (lowest sufficient amount).

**Verified:**

- remote job 20261205-142144-285d8c: cargo test --no-fail-fast -p sea-forge-planner -p sea-forge-cli: 32 targets ok, 0 failed

**Limits:**

- macOS staging fix verified by CI only.
- A retried improve open still conflicts on the engine's wall-clock decided_at (#183).
- No interface deprecation rule yet (REL-01).
- Postgres- and isolation-gated tests NOT_RUN on the ARM64 worker; CI runs them.

**Next:** #183; Gauntlet 0.1.4 (#49) then Haiku shadow config check; #173 waits for about 20 labelled verdicts; #166 needs the owner's contract freeze.
