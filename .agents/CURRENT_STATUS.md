# Current status

**Status revision:** 424

**Stage:** #160: fail closed on no criterion

**Summary:** A completed or write-only run whose criteria declare nothing settles Escalated with basis no_criterion and review required; manager and template items declare a criterion; ledger audit-no-criterion lists past blank acceptances; planner warns; run view explains.

**Verified:**

- cargo test -p sea-forge-settlement: 23+11+3+5 passed (no_criterion 3 failed pre-fix, 5 pass post-fix)
- cargo test -p sea-forge-planner: all pass incl. no_criterion_templates; sea-forge-cli --bin ledger 6 pass; sea-forge-server run_views 9 pass, conformance_case_episode 11 pass; clippy -D warnings clean on 5 crates

**Limits:**

- Stages and milestones exempt from the planner warning; stored template files in existing roots are not rewritten; only narrow tests run, not the full server suite

**Next:** S6 flips NO_CRITERION_IS_ERROR to true after a warning release
