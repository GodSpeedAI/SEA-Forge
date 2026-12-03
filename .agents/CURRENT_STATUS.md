# Current status

**Status revision:** 306

**Stage:** PR #127 Cargo.lock yanked crate fix

**Summary:** Updated yanked pin-project-lite (0.2.17 -> 0.2.19) in Cargo.lock on chore/commit-local-records so cargo deny advisories and PR #127 lint gates pass.

**Verified:**

- DomainForge 0.23.0 is available on GitHub, crates.io and PyPI, including the retried macOS ARM wheel. RealityTrace advisory fixes merged at 1151d0b3361a0c839f23b4e5da705d633c64ac40.
- SEA #133 exact 36d7e979 passed the hosted gate, both Ubuntu workspace shards, platform checks, P1–P4b, required pg0 timestamp golden, and scoped red-green compatibility checks. It merged as 9247a85b104240f016c7101819cfc208f6205682.
- Cognate #94 exact 615c1a6 passed hosted verify, security, package and CodeQL. Cognate typed ledger PR #96 and final receipt outbox PR #97 passed four hosted workflows apiece on ff0d839 and 7486b1f; 31d95be passed scoped terminal-ownership and reconciliation tests.
- Workbench #46 metered egress exact 72b3c79 passed hosted verify and clean-install; receipt fixture 38562b2 passes shell syntax, ShellCheck and typecheck.
- `cargo update -p pin-project-lite` updated `Cargo.lock` from `0.2.17` to `0.2.19`; local `cargo deny check` passed (`advisories ok, bans ok, licenses ok, sources ok`).

**Limits:**

- SEA delta review found no critical or high findings. The public obligation suite still lacks dedicated assertions for the exact selected UTC floor and malformed matching-evidence refusal before writing.
- Cognate exact static review reports 0 critical, 8 high and 2 medium findings.
- Cognate’s scoped fix still needs exact full and real PostgreSQL re-verification. Durable replay routing and legacy provider binding remain open. The new SDK has not been released.
- Workbench static review reports 0 critical, 3 high, 9 medium and 3 low findings.
- DomainForge native npm packages and the main npm package are pending scope write authorization.
- Joined proof still requires real SEA authorization, bounded descendant spend, independent RealityTrace corroboration, and a final receipt in the outbox at the same integrated refs.

**Next:** Await hosted PR #127 lint/gate checks and merge #127 into main, then integrate origin/main into integration/cognitiveos-108.
