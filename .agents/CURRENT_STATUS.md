# Current status

**Status revision:** 290

**Stage:** Agent Machine: native network qualification

**Summary:** Add isolated native CGNAT transport qualification using pinned unkernel-rs, two synthetic endpoints and positive/negative TCP controls. Keep production launcher offline pending proof.

**Verified:**

- workbench-contracts-gate failed in CI with the README present (generated TS/AJV contracts drifted); the file is removed and its links repaired
- Release tags and ARM64 asset names inspected through GitHub; no guest execution performed in the authoring environment.
- Run 46789653141: pinned artifact downloads, SWE_SEED ARM64 compilation, initial guest boot and disk resize passed; provisioning timed out at 30000 ms.
- Inspected unkernel-rs v0.8.0 src/main.rs and src/net.rs: explicit command timeout and CGNAT blocking; no embedded Tailscale mode established.
- Added host lifecycle regression tests and retained fresh offline smoke gate; new CI not yet observed.
- Run 46805873623 passed deployment checks, installed guest dependencies and GodSpeed Python packages, then native provisioning process aborted with exit 134 before offline smoke.
- Native net.rs confirms CGNAT block, explicit allow_lan bypass, and DNS-resolved IP allowlist.

**Limits:**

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
- Agent Machine CI must run before an image or smoke success can be claimed. No host bridge or browser qualification. No production database or model credentials. Debian and transitive dependency resolution are not fully locked.
- Host Tailscale enrollment is not guest networking, cell authentication or remote capability readiness. Connected profiles refuse normal launch pending the governed bridge.
- Guest bootstrap establishes only a local descriptor and tool inventory; product-specific configuration, actual authority, Jetson model binding, browser runtime and live federation remain unqualified.
- Launcher requires a private Linux host directory, Python 3.11+ and native required sandbox support. No cross-platform or Jetson proof.
- Synthetic CGNAT test does not establish real Tailscale routing, per-port filtering, guest identity or authority. Native runtime abort root cause is undetermined.

**Next:** Inspect independent network qualification CI. Fix native provisioning abort separately; only enable a connected profile after transport and authority controls are qualified.

**Evidence:**

- .agents/reports/fde-convergence-2026-11-12/STATUS.md
- .agents/reports/fde-convergence-2026-11-12/H-egm-review-record.md
- .agents/reports/fde-convergence-2026-11-12/F-implementation-plan.md
- .agents/plans/2026-10-28-consolidated-final-report.md
- .agents/plans/2026-10-27-arm64-jetson-packaging.md
- .agents/plans/2026-10-26-capability-harvest.md
- packaging/agent-machine/README.md
- .github/workflows/agent-machine.yml
- packaging/agent-machine/agent-machine.py
- packaging/agent-machine/guest-bootstrap.py
- packaging/agent-machine/test_deploy.py
- https://github.com/GodSpeedAI/SEA-Forge/actions/runs/46789653141
- .github/workflows/agent-machine-network.yml
- https://github.com/GodSpeedAI/SEA-Forge/actions/runs/46805873623
