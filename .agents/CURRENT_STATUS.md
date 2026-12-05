# Current status

**Status revision:** 438

**Stage:** #177 CI fixes

**Summary:** Fix CI: settlement record closed (epistemic_status moved to extension), case-guard allowlist for contract store, m13 plan fixtures declare require_exit_zero, cfg(unix) on contract tests

**Verified:**

- remote cep_validators (uv+pinned CEP): 1 passed (20261205-031316-80cf60)
- remote case_guard_writers + conformance_m13: 6 passed (20261205-031358-b60017)

**Limits:**

- clippy not runnable on aarch64 worker (sea-forge-sandbox x86 dead-code errors); Windows verified only by CI

**Next:** push and watch CI
