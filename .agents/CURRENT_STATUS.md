# Current status

**Status revision:** 304

**Stage:** CognitiveOS #108 corrected SEA migration and integration review

**Summary:** The SEA review correction is in hosted CI. Cognate and Workbench are addressing exact-head review findings while the receipt SDK changes run in separate PRs.

**Verified:**

- DomainForge 0.23.0 is available on GitHub, crates.io and PyPI, including the retried macOS ARM wheel. RealityTrace advisory fixes merged at 1151d0b3361a0c839f23b4e5da705d633c64ac40.
- SEA #133 correction 36d7e979 demonstrated three regressions red before the fix. Afterward, 3 time-format checks, 2 authority floor tests, 21 public obligation checks, 8 golden checks, the negative ULID rounding test and the existing-key signing vector passed. Scoped clippy, fmt and status passed.
- Cognate #94 exact 615c1a6 passed hosted verify, security, package and CodeQL. All 68 prior inline threads are resolved. Earlier 6b228db local evidence remains 2,000 SQLite and 50 PostgreSQL cases, plus 455 runtime passes, 17 fixture skips and zero failures.
- Cognate #96 typed ledger entry passed its four hosted workflows at ff0d839. The separate final receipt outbox draft #97 retains settled and rejected receipts after SQLite reopen in focused tests.
- Workbench #46 metered egress exact 72b3c79 passed hosted verify and clean-install, including containment and authority-settlement. Workbench required authority fixture CI was previously fast-forwarded at b59e547.
- Workbench receipt fixture 38562b2 passes shell syntax, ShellCheck and typecheck. Its missing-input control fails as required. The candidate uses the real server and relay once the same reviewed binary pair is pinned.

**Limits:**

- SEA correction has fresh exact hosted checks and a delta review pending. Earlier full-workspace and proof results apply to earlier migration heads. A historical signed checkpoint fixture remains unverified.
- Cognate exact static review reports 0 critical, 8 high and 2 medium findings. Confirmed directions concern one terminal decision owner, ordering against child stop, and erasure-safe classification. Released-format applicability and remaining findings are under review. No merge or release authorized by this verification state.
- Cognate #97 exact typecheck failed because a test expectation widened the verified projection literal. Fix and rerun hosted verify before including it in the planned 0.12.0 SDK release.
- Workbench static review reports 0 critical, 3 high, 9 medium and 3 low. A distinct committed ledger identifier, a shared root allowance and synchronous proxy revocation are open. The reviewed local receipt fixture covers transport and actor admission only.
- DomainForge native npm packages and the main npm package are pending scope write authorization. The NPM_TOKEN Actions metadata has not changed since 2026-11-15. Keep the token outside work records.
- Joined proof still requires real SEA authorization, bounded descendant spend, independent RealityTrace corroboration, and a final receipt in the outbox at the same integrated refs.

**Next:** Finish the exact SEA gate and merge order. Resolve Cognate terminal ownership and receipt typing, then release and pin the SDK. Complete Workbench egress and the same-reference integrated proof.
