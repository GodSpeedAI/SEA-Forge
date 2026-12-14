# Current status

**Status revision:** 551

**Stage:** #117 #253 second hardening pass: bind recovery to the packet's declared_by, unambiguous audit resource

**Summary:** recover_settlement_receipt now requires the winning settlement packet's own declared_by (written by both the evidence and the obligation settlement) to equal the caller, instead of inferring the settler from the nearest preceding ALLOW decision, which a concurrent settle could misattribute. An owner actor id containing ':' is never granted an audit, since the owner:request resource would be ambiguous; a collision test covers it.

**Verified:**

- Pending remote job for this commit

**Limits:**

- Postgres-gated tests not run (hosted CI)

**Next:** Rebase onto main, hosted CI, CodeRabbit.

**Evidence:**

- crates/sea-forge-authority/src/cep.rs
- crates/sea-forge-authority/src/lib.rs
- crates/sea-forge-authority/tests/request_status_audit.rs
- crates/sea-forge-authority/tests/cep_m0_ordinary_case.rs
