# Current status

**Status revision:** 301

**Stage:** CognitiveOS 108 timestamp and signer migration in progress

**Summary:** Harden stored execution floors, chrono-compatible duration bounds and pre-epoch ULID rounding in the timestamp migration.

**Verified:**

- Core tests passed offline, including timestamp golden and formatter contract tests.
- Authority and server test targets passed offline cargo check against the prior upstream pins.
- Authority timestamp golden tests passed 8 of 8.
- The signer RFC 8032 vector passed on dalek 2 and 3; the complete ledger suite passed on dalek 3 with curve25519-dalek 5.1.0.
- RealityTrace origin main was verified at 1151d0b3361a0c839f23b4e5da705d633c64ac40 via git ls-remote.
- Combined lock resolves sxr-core 0.5.0 at verified RealityTrace revision 1151d0b3, ed25519-dalek 3.0.0 and curve25519-dalek 5.1.0; DomainForge remains 0.22.0.
- Offline cargo check of sea-forge-realitytrace test targets passed with the interim dependencies; its evidence_recorded_contract tests passed 4 of 4.
- The complete sec12_trace suite passed in a scoped unrestricted runner: 6 passed, 0 failed, 0 ignored; this is not evidence of cgroup delegation.
- CEP-0008 leap-second projection regression failed before the change and passed after switching the stored timestamp to exact parsing; the full extension suite passed 18 unit and 26 CEP tests, including preservation of non-UTC spelling.
- crates.io search confirmed domainforge-core 0.23.0; the exact registry pin and linked-version expectation were updated and Cargo resolution removed chrono from the lockfile.
- On the final DomainForge 0.23.0 registry pin, compiler-upgrade tests passed 9/9 after updating the current producer-derived world reference, and prior-identity tests passed 4/4; historical 0.21.0 fixture remains unchanged.
- cargo tree --locked --offline -i chrono found no matching package; fmt and status checks passed.
- Fresh cargo deny advisories passed, no-async-kernel passed for host and Windows graphs, and the PostgreSQL timestamp golden passed against a real local cluster with qualification required.
- Clippy with -D warnings passed after removing needless question-mark and redundant closure warnings.
- Focused regression tests demonstrated the execution-floor, duration-bound and negative-millisecond defects before fixes; focused greens include timefmt 3, execution floor 2, CEP obligation 21, authority timestamp golden 8, ULID 1 and signing vector 1.
- Scoped clippy -D warnings passed for core, authority and ledger library and test targets.

**Limits:**

- Pre-migration signed checkpoint fixture remains unverified; signer vector covers the existing raw key file and signature bytes but not historical checkpoint replay.
- Full workspace test ran to completion with one failing CLI lifecycle test: on this host the cgroup-unavailable warning precedes the expected JSON diagnostic on stderr.
- Final dependency graph, advisory, workspace, PostgreSQL and platform gates have not yet been run on the published DomainForge pin.
- The final combined workspace, advisory and platform gates have not run.
- The public Rust signing and verifying key types change identity; callers using dalek 2 must migrate.
- The #129 conformance_m16 test requires a time-compatible import and clock calls; assertions remain unchanged.
- Comparison-only leap seconds fold to 59.999999999; timestamps parsed for serialization reject leap seconds.
- Still not pinned through a public seam: case_dispatch.rs sandbox-episode approval requested_at/expires_at (no existing test drives the flow over the wire; the delegation.rs ACP path is pinned instead), the approval-window parse at postgres.rs:403 (covered only by the existing broker suite, which needs workload isolation that this host cannot provide), authority lib.rs approval-grant expiry parsing, and the case-runner, CLI, thoth, settlement, sandbox and cell stamps.
- Now-derived stamps can only be pinned by shape and arithmetic, not by fixed instants; fixed instants are pinned only where the instant is an input (obligation claims and runs).
- cargo test --workspace and just ci not run (host memory)
- Cognate/Horizon live suites not re-run
- 0.21.0 prior-identity fixtures kept deliberately: they model the older producer
- docs/how-to/upgrade-domainforge-producer.md still records a 0.21.1 check and its a71ff6 digest as history
- A detached grandchild that survives the process-group kill could append after the operator attests NotDeclared; lease safety assumes the authority call is bounded
- --declared <ref> is not checked against a ledger declaration
- A failure inside declare before the transport spawns is held for an operator, which is conservative
- The CLI builds an Operator from --actor, the same local trust model as approve
- The Horizon policy renderer and the sea-rs fixture are not tied by a test (follow-up)
- The server test covers a nonzero exit only; the timeout variant is covered at the CLI
- The world-load log is INFO level; SFWP has no way to list loaded worlds
- The liveness guard sees the recorded process group only: a process that left it (setsid/setpgid), a resolver in another pid namespace on the same boot, and the instant between fork and the ledger write are not seen
- An Unknown liveness result or a malformed launch record can be overridden only by the operator's audited --attest-command-gone; a group that is positively alive is always refused
- Exactly-once across an operator NotDeclared and a late declaration still relies on the external authority treating authorization_request_sha256 as an idempotency key (contract documented in sea-forge-settlement declaration.rs)
- Server-crash containment comes from the Horizon systemd unit (KillMode=control-group, Horizon#26); it takes effect once the owner reinstalls the unit
- An attempt with no launch record keeps the lease-only rule: NotDeclared is accepted after the lease lapses without a liveness check or --attest-command-gone. This covers claims made before launch recording existed, a transport without launch evidence, and a request with no authorization_ref. A failed launch-record write stops the command, so it does not produce such an attempt.
- Only sea-forge-capability was tested (the sole rusqlite user); full workspace tests, CI and MSRV 1.92 job not run locally; rusqlite 0.41.1 declares rust-version 1.89
- The FDE planning baseline on main is documents only; S1 implementation is on the fde/integration branches, not on main
- Owner decisions OD-1 to OD-6 are open; see .agents/reports/fde-convergence-2026-11-12/H-egm-review-record.md
- The planning baseline is draft 3 and the SOP is a v0.4.1 draft; neither is approved
- cargo test --workspace and just ci not run (host memory); Cognate/Horizon live suites not re-run
- FDE planning baseline is documents only (S1 not started); the hardening work changes product code
- Open: 24.04 fixture defect (non-gating); admission control; F17 allow-control (upstream); Milestone C on-device
- macOS ProcessGroup claim rests on a best-effort census; live egress allow-control policy shape: owner decisions pending on PR #71
- Ordering of kernel-written stamps by text remains in capability memory merge, case-runner authority views, server view sorts and the assets latest-probe key: those stamps all come from one writer in one spelling (to_rfc3339 UTC), for which text order equals time order; they are not authorization decisions.
- The artifact-ip approval sites have no dedicated red test because its transition harness cannot vary the stamps without a rewrite.
- Comparison-only sites accept a leap second (:60) as chrono does today.
- Full CI has not run on this branch.


**Next:** Review this hardening diff and rerun hosted and remaining full migration gates on the new head.

**Evidence:**

- crates/sea-forge-server/tests/timestamp_golden_postgres.rs
- crates/sea-forge-server/tests/conformance_m16.rs
- crates/sea-forge-server/tests/timestamp_golden.rs
- crates/sea-forge-authority/tests/timestamp_golden.rs
- crates/sea-forge-core/src/instant.rs
- crates/sea-forge-core/tests/approval_expiry_instants.rs
- crates/sea-forge-settlement/tests/declaration_instants.rs
- crates/sea-forge-server/tests/approval_expiry_instants.rs
- Incoming merge parent 5af38f8b2146400c54bd1434b1eb0e4bce57966a preserves its original status history.
- Cargo.lock
- Incoming merge parent bb1c9a32bcbbd9a1e37797f8deaa5af6361b4f7d preserves its original status history.
- crates/sea-forge-core/tests/timefmt_contract.rs
- crates/sea-forge-ledger/tests/signing_vector.rs
- docs/decisions/ADR-015-ledger-signing-key-version.md
- Signer commit 4460b23f
- crates/sea-forge-extension/tests/cep0008.rs
