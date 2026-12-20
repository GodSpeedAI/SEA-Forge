# Current status

**Status revision:** 577

**Stage:** The #166 comparison runs as randomised pairs scored by share of passes

**Summary:** sea-forge experiment run-arm runs two arms as adjacent pairs in a recomputable random order, and paired_noninferiority scores each task by the share of its repeats that passed instead of a 2-of-3 vote (owner decision 2026-12-20). An A/A check is optional. The pruned agent setup now exists and cuts the tool definitions a run loads by 47%, measured without calling a model.

**Verified:**

- Improvement runner and bridge unit tests pass, including a real closed view in which the agent finds no other checkout, session or login and leaves no process
- sea-forge-settlement experiment tests and sea-forge-cli tests pass on the build worker; clippy is clean for both crates
- Three tasks per arm through the real wrapper against a local stand-in endpoint, no model called: 30328 characters of loaded tool definitions before, 15359 after

**Limits:**

- Contracts frozen before this change have no repeats field and are refused
- No billed run has been made under the new design

**Next:** Screen the 69 listed tasks on the baseline, then freeze contract 1c with the tasks that pass.

**Evidence:**

- crates/sea-forge-settlement/src/experiment_rules.rs
- crates/sea-forge-settlement/src/experiment_task.rs
- crates/sea-forge-settlement/tests/experiment_task.rs
