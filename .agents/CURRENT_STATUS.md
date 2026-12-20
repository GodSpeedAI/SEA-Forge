# Current status

**Status revision:** 573

**Stage:** Release 0.8.3 is out; two tests hold the port they need closed

**Summary:** Two tests of an unreachable agent endpoint freed a port and expected nobody to take it. On main after release 0.8.3 another test took it, and the probe reached that one. Both tests now keep the port bound without listening. No product code changed.

**Verified:**

- Worker: both test files pass

**Limits:**

- A start still checks the permissions of every file, and the cell still keeps four files for each request
- Where the system has no change time (Windows), every read compares as before

**Next:** Owner applies the gateway package with 0.8.3, then the 10-run pilot of #166

**Evidence:**

- crates/sea-forge-server/tests/conformance_m12.rs
- crates/sea-forge-server/tests/conformance_authority_nonbypass.rs
