# Current status

**Status revision:** 420

**Stage:** T2 (#138): Cell security profiles and hardened `server.sock` mediation

**Summary:** Implemented the Hardened Gateway Cell and Rootless Single-User Dev Cell profiles in sea-forge-server, with rootless_dev receipt tagging, an explicit hardened-standing requirement, and a reload refusal that keeps a running Cell's profile fixed.

**Verified:**

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy -p sea-forge-server -p sea-forge-cli --all-targets --locked -- -D warnings`: exit 0.
- `cargo test -p sea-forge-server --locked`: every suite passes, including `conformance_m16` (19 passed, 2 ignored) once the `sea-forge` CLI binary is built.
- `crates/sea-forge-server/tests/cell_security_profiles.rs`: 3 passed, 0 failed over a real Unix socket — hardened `0o660` publish with zero world bits, excluded-UID refusals leaving no side effect, the Horizon `on_behalf_of` path, `rootless_dev` tagging, and the hardened-standing refusal.
- Config unit tests: hardened default, `socket_gid`/gateway bindings keep hardened, `rootless_dev` opt-in refuses `socket_gid`, and `reload_changes_authority_profile` refuses a profile change.

**Limits:**

- Authority/settlement requests now accept a `require_hardened` flag; clients that do not set it keep their behaviour, so nothing is silently downgraded, but Horizon's gateway client does not pass it yet.
- The `0o660` publish and the excluded-UID refusals are proven over a real socket as the invoking uid; a multi-UID run with a distinct Workbench uid was not performed on this host.

**Next:** T5 (#141) consolidates remote WebAuthn ingress in Horizon and has the gateway client pass `require_hardened` on authority and settlement calls.

