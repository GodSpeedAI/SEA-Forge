# Current status

**Status revision:** 433

**Stage:** #160 fix: planner warnings off stderr

**Summary:** no_criterion planner warnings now recorded in trace/case_created payload warnings[] instead of eprintln; stderr stays a JSON diagnostic

**Verified:**

- cargo test -p sea-forge-cli --test conformance_m10: 3 passed
- cargo test -p sea-forge-planner --test no_criterion_templates: 2 passed; clippy -D warnings sea-forge-cli --tests clean

**Limits:**

- lifecycle post_start_internal_error test still fails in this shell: sandbox crate cgroup-degrade eprintln (pre-existing, host lacks delegated cgroup) precedes the JSON line

**Next:** rerun lifecycle on a host with delegated cgroup
