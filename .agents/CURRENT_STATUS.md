# Current status

**Status revision:** 462

**Stage:** #168: refuse planning with no criterion (CLI and server)

**Summary:** v0.6.0 is published (release PR #134, merge 4086ccfe) and ships the #160 no-criterion warning, so #168 lands: planning an item that declares no criterion fails with no_criterion and allocates no run, on both the CLI and the server path (the refusal now lives in the shared validate_proposal, so a criterion-less submit is refused before any case state is written or run allocated, with the same error code and message); the message says how to fix it. Fixtures that planned criterion-less items now declare require_exit_zero (process items) or require_approval (a human task). Carried forward: #177 merged (620288dc; #159-#165, #167, #169-#171 closed); make_stage_root uses a per-process counter and retries on AlreadyExists; Release Please bumps minor before 1.0 (#179); REL-01 in .agents/DEBT.md (pointer in OBSERVED_DEBT.md): interfaces break without compatibility shims; retried improve settle (#182) and retried CEP decisions including improve open (#184, closes #183) replay the stored record instead of conflicting; improvement_cross_domain installs its contract once (#181); Gauntlet 0.1.4 tagged with model-rung shadow verdicts and labels, judged by Claude Haiku on the verifier role (owner decision on #173); #166 token ceiling rule recorded on the issue (lowest sufficient amount).

**Verified:**

- remote job 20261205-142144-285d8c: cargo test -p sea-forge-planner -p sea-forge-cli: 32 targets ok (before the server-path change)
- #184 remote job 20261205-174107-47f891: sea-forge-authority and sea-forge-cli tests ok
- server-path fix, remote job 20261205-202842-f82261: cargo test --no-fail-fast -p sea-forge-planner -p sea-forge-server -p sea-forge-cli -p sea-forge-case-runner: only the seven worker-environment failures remained (conformance_m16: t16_6_portable_swe_seed_artifacts_are_hashed_and_run_correlated, t16_6_swe_seed_commit_mismatch_rejects_but_preserves_transcript, t16_8_late_swe_seed_declaration_reconciles_at_read_time, t16_8_late_swe_seed_declaration_reconciles_on_server_startup, t16_8_server_owned_swe_seed_declaration_is_refused_without_an_external_gate; file_effect_observation: file_claims_require_scoped_resource_evidence_even_with_forged_witnesses; security_acceptance_v1: security_v1_a_sec12_resource_rejection_cannot_settle_as_success), plus sfwp_supervisor which job 20261205-204243-896435 then fixed and passed with conformance_case_episode
- the seven worker-environment server-test failures (no Postgres on the worker) are the same ones that fail on main without this change; CI covers them

**Limits:**

- macOS staging fix verified by CI only.
- No interface deprecation rule yet (REL-01).
- Postgres- and isolation-gated tests NOT_RUN on the ARM64 worker; CI runs them.
- Remote clippy for sea-forge-sandbox fails on the aarch64 worker with dead-code errors in socket_policy.rs, a file this change does not touch; clippy for planner and server was not confirmed clean.

**Next:** Gauntlet 0.1.4 release build, then the Haiku shadow config check; #173 waits for about 20 labelled verdicts; #166 needs the owner's contract freeze.
