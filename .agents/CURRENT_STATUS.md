# Current status

**Status revision:** 305

**Stage:** CognitiveOS #108 SEA migration merged

**Summary:** SEA’s timestamp and signing migration has merged. The local-records branch now includes the same main history. Cognate and Workbench lifecycle fixes remain open.

**Verified:**

- DomainForge 0.23.0 is available on GitHub, crates.io and PyPI, including the retried macOS ARM wheel. RealityTrace advisory fixes merged at 1151d0b3361a0c839f23b4e5da705d633c64ac40.
- SEA #133 exact 36d7e979 passed the hosted gate, both Ubuntu workspace shards, platform checks, P1–P4b, required pg0 timestamp golden, and scoped red-green compatibility checks. It merged as 9247a85b104240f016c7101819cfc208f6205682. The three included pull requests #128, #129 and #130 were closed with that reference.
- A synthetic checkpoint from the pre-migration base 4fd6e9f7 was read by 36d7e979. Canonical bytes and the independently recomputed domain-separated hash matched, and the historical signature verified through the current ledger verifier.
- Cognate #94 exact 615c1a6 passed hosted verify, security, package and CodeQL. All 68 prior inline threads are resolved. Earlier 6b228db local evidence remains 2,000 SQLite and 50 PostgreSQL cases, plus 455 runtime passes, 17 fixture skips and zero failures.
- Cognate typed ledger PR #96 and final receipt outbox PR #97 passed four hosted workflows apiece on ff0d839 and 7486b1f, respectively. Cognate 31d95be passed scoped terminal-ownership and reconciliation tests.
- Workbench #46 metered egress exact 72b3c79 passed hosted verify and clean-install, including containment and authority-settlement. Workbench required authority fixture CI was previously fast-forwarded at b59e547.
- Workbench receipt fixture 38562b2 passes shell syntax, ShellCheck and typecheck. Its missing-input control fails as required. The candidate uses the real server and relay once the same reviewed binary pair is pinned.

**Limits:**

- SEA delta review found no critical or high findings. The public obligation suite still lacks dedicated assertions for the exact selected UTC floor and malformed matching-evidence refusal before writing.
- Cognate exact static review reports 0 critical, 8 high and 2 medium findings. Confirmed directions concern one terminal decision owner, ordering against child stop, and erasure-safe classification. Released-format applicability and remaining findings are under review. No merge or release authorized by this verification state.
- Cognate’s scoped fix still needs exact full and real PostgreSQL re-verification. Durable replay routing and legacy provider binding remain open. The new SDK has not been released.
- Workbench static review reports 0 critical, 3 high, 9 medium and 3 low. A distinct committed ledger identifier, a shared root allowance and synchronous proxy revocation are open. The reviewed local receipt fixture covers transport and actor admission only.
- DomainForge native npm packages and the main npm package are pending scope write authorization. The NPM_TOKEN Actions metadata has not changed since 2026-11-15. Keep the token outside work records.
- Joined proof still requires real SEA authorization, bounded descendant spend, independent RealityTrace corroboration, and a final receipt in the outbox at the same integrated refs.

**Next:** Verify and land #127, then update the SEA integration branch. Finish Cognate terminal ownership and recovery, release and pin the SDK, and complete Workbench egress plus the joined proof.
