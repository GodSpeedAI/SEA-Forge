# Current status

**Status revision:** 574

**Stage:** Release 0.8.3 is out; two tests use a port nobody can be given

**Summary:** Two tests of an unreachable agent endpoint freed a port and expected nobody to take it. On main after release 0.8.3 another test took it. Holding the port bound worked on Linux but macOS then drops the connection, so both tests now use port 1, which is never handed out and refuses connections. No product code changed.

**Verified:**

- Worker: both test files pass

**Limits:**

- A start still checks the permissions of every file, and the cell still keeps four files for each request
- Where the system has no change time (Windows), every read compares as before

**Next:** Owner applies the gateway package with 0.8.3, then the 10-run pilot of #166

**Evidence:**

- crates/sea-forge-server/tests/conformance_m12.rs
- crates/sea-forge-server/tests/conformance_authority_nonbypass.rs
