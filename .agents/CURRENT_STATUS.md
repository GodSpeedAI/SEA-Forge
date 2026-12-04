# Current status

**Status revision:** 424

**Stage:** T15 (#152): the godspeed dispatcher and doctor Cell diagnostics ship with the release binaries

**Summary:** A new sea-forge-godspeed crate builds the godspeed binary; godspeed doctor reports the Cell authority profile, the authority socket path/mode/owning group and admitted peer UIDs, installed Cognate SDK versions, the Tailscale HTTPS origin and bound rpId, and provider-key presence without ever printing key material. It boots and reports every named diagnostic even when the durable store, server.sock and provider keys are unavailable, exposes human and JSON output, and separates healthy (0), degraded (1) and broken (2) in its exit status. The binary is added to the Linux, macOS and Windows packaging lists.

**Verified:**

- cargo fmt -p sea-forge-godspeed -- --check: exit 0
- cargo clippy -p sea-forge-godspeed --all-targets --locked -- -D warnings: exit 0
- cargo test -p sea-forge-godspeed --locked: 18 passed, 0 failed

**Limits:**

- Doctor reads the Cell config and lockfiles on this host; cross-OS install and run are CI's (package workflow) to prove.
- This is the dispatcher entrypoint only; pair --bootstrap (#141) and the installer (#149) add their own subcommands.

**Next:** T5 (#141) builds godspeed pair --bootstrap on this entrypoint; T11 (#147) and T13 (#149) extend the same surface.

**Evidence:** `crates/sea-forge-godspeed/`, `.github/workflows/package.yml`, `packaging/deb/build.sh`
