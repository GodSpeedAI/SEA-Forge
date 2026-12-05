# Current status

**Status revision:** 456

**Stage:** #152 (T15): godspeed CLI and doctor, rebased onto main

**Summary:** Current state: v0.6.0 is released; #177, #179, #181, #182, #184 are merged; #180 (#168) and #186 (owner decisions, ADR-018) are open. This change, #156 rebased onto main 559ded64, adds crates/sea-forge-godspeed: the godspeed binary with a doctor subcommand that reports the Cell authority profile, socket path, mode, group and admitted peer UIDs, Cognate SDK versions, the Tailscale HTTPS origin and rpId, and provider-key presence only, even when the store, server.sock and keys are unavailable. Exit 0/1/2 for healthy, degraded and broken. Packaged for Linux, macOS and Windows. Cargo.lock carries the crate at the 0.6.0 workspace version. It unblocks #141, #147 and #149.

**Verified:**

- remote job on the rebased tree: cargo test -p sea-forge-godspeed --locked: 18 passed, 0 failed; cargo clippy -p sea-forge-godspeed --all-targets --locked -D warnings ran in the same job

**Limits:**

- Doctor reads this host's Cell config and lockfiles; cross-OS install and run are the package workflow's to prove. The installer (#149) and pair --bootstrap (#141) are separate tickets.

**Next:** CI green, then merge; then #141.
