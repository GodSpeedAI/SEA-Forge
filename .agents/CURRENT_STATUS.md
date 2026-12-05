# Current status

**Status revision:** 448

**Stage:** #168: refuse planning with no criterion

**Summary:** NO_CRITERION_IS_ERROR is on: planning an item that declares no criterion fails with no_criterion and allocates no run. The refusal message says how to fix it. Test fixtures that planned criterion-less items now declare require_exit_zero (process items) or require_approval (human task), as the design asks of producers.

**Verified:**

- remote job 20261205-142144-285d8c: cargo test --no-fail-fast -p sea-forge-planner -p sea-forge-cli: 32 targets ok, 0 failed
- remote job (sfmain) on origin/main: conformance_m16 (5), file_effect_observation (1), security_acceptance_v1 (1) fail identically without this change (worker environment); CI covers them

**Limits:**

- Must not merge before a release containing the #160 warning ships (0.6.0).

**Next:** Merge after the 0.6.0 release is published.
