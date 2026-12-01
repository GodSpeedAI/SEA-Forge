# Current status

**Status revision:** 302

**Stage:** CognitiveOS #108 release and invariant review

**Summary:** DomainForge 0.23.0 is on crates.io and has an exact GitHub release. SEA’s final dependency pin is underway. The Cognate review and the first normal Workbench egress proof identified the remaining release and runtime gates.

**Verified:**

- DomainForge #185 merged as 5e77c683e044e659dd1baa9280b0eb7ae057e9f8. Exact PR head 69e63ca passed CI after an unassigned macOS build was retried. The v0.23.0 tag and published GitHub release target the merge, and cargo search returns 0.23.0.
- With RealityTrace main 1151d0b pinned, the SEA adapter passed four evidence contract tests and a qualified six-test SEC12 rerun. SEA’s stored CEP-0008 timestamp regression failed before the parser change and passed afterward. The full extension suite passed 44 tests.
- Cognate #94 on 2fbbf6a passed hosted verification including PostgreSQL. An independent static review completed with 0 critical, 3 high and 1 medium finding. Lead recon verified the atomic child start, the legacy release gap, the failure replay mismatch, and the inherited erasure propagation gap.
- Workbench normal rlm.invoke passed through the configured server and real bubblewrap 0.13.1. Two concurrent child processes used one admitted operation and one reservation. One fake localhost model dispatch succeeded and the other was refused at the cap. Exactly one egress ledger record was observed.
- The SEA receipt relay passed two local CLI tests for mismatched server UID and a configured UID equal to the caller. The wrong peer received zero request bytes and returned no receipt.

**Limits:**

- DomainForge npm publishing is pending the tagged Deploy workflow. SEA still needs exact-pin dependency, workspace, PostgreSQL and hosted gates before the migration can merge.
- Cognate #94 remains open for invariant fixes. The local 2,000-run baseline was stopped when the review identified changes that require a new head. No baseline model count is claimed. The full-packet reviewer first stopped at quota and later flagged its scope. The narrower static review produced the stated findings.
- Workbench’s normal egress proof used a SEA stand-in, a local fake model, and cached bubblewrap 0.13.1. The required pinned 0.12.0 hosted run, the dedicated SEA peer, independent RealityTrace corroboration and authentic final receipt in the outbox remain open.
- The Workbench receipt caller and Cognate ledger-entry field are isolated changes. The receipt caller still needs verification and an outbox representation for the constrained final projection.

**Next:** Verify the final SEA migration and hosted gate, correct and reverify Cognate’s state machine, and finish the dedicated receipt and joined runtime proof.
