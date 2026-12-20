# Current status

**Status revision:** 575

**Stage:** The #166 comparison runs as randomised pairs scored by share of passes

**Summary:** sea-forge experiment run-arm runs two arms as adjacent pairs in a recomputable random order, and paired_noninferiority scores each task by the share of its repeats that passed instead of a 2-of-3 vote (owner decision 2026-12-20). An A/A check is optional. The pruned agent setup now exists and cuts the tool definitions a run loads by 47%, measured without calling a model.

**Verified:**

- sea-forge-settlement tests pass on the build worker, except one golden-vector test that looks for an old snapshot path there
- 82 improvement runner tests pass
- Three tasks per arm through the real runner against a local stand-in endpoint: 31610 characters of loaded tool definitions before, 16641 after

**Limits:**

- Contracts frozen before this change have no repeats field and are refused
- No billed run has been made under the new design

**Next:** Screen the 69 listed tasks on the baseline, then freeze contract 1c with the tasks that pass.

**Evidence:**

- crates/sea-forge-settlement/src/experiment_rules.rs
- crates/sea-forge-settlement/src/experiment_task.rs
- crates/sea-forge-settlement/tests/experiment_task.rs
