# Current status

**Status revision:** 591

**Stage:** PR #280: decisions on two cases at once no longer wait for each other forever

**Summary:** Keeping a stream's append lock now also takes the root's one turn (ledger-hold.lock), always first. Two guarded decisions that each kept their own ledger and read the other's could block forever (CodeRabbit on 7a9e833b).

**Verified:**

- Remote build worker 20261222-193545-a8b4eb: sea-forge-ledger all targets, sfwp_case_mutations, conformance_approvals, case_templates_live, conformance_case_episode: 148 passed, 0 failed; ledger clippy 0 warnings
- 20261222-194210-4978dc: the two-holder test passes, and times out with one turn per stream instead of per root

**Limits:**

- Guarded decisions of one cell run one after another
- macOS and Windows not run; CI not run for this revision

**Next:** CI on the pushed head, then merge (#268, #282).

**Evidence:**

- jobs 20261222-193545-a8b4eb, 20261222-194210-4978dc
