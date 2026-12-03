# Current status

**Status revision:** 422

**Stage:** T2 (#138): the hardened-profile fixture names the gateway principal the platform uses

**Summary:** The authority_profile test bound the gateway with uid, which is the Unix spelling; on Windows the binding field is sid, so verify (windows) refused the fixture as an unknown field. The fixture is now written per platform and the assertion is unchanged.

**Verified:**

- `cargo test -p sea-forge-server --lib authority_profile_tests`: 3 passed, 0 failed (Unix spelling).
- The Windows spelling uses `sid` in both `identity.bindings` and `gateway`, which is the shape the Windows verifier parses.

**Limits:**

- The Windows run itself is verified by CI (`verify (windows)`); this host cannot execute it.

**Next:** T5 (#141) consolidates remote WebAuthn ingress in Horizon and has the gateway client pass `require_hardened` on authority and settlement calls.
