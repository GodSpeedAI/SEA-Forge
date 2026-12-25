# Current status

**Status revision:** 612

**Stage:** Artifact-IP: real work can be registered

**Summary:** An accepted run left no artifact evidence in the ledger, so artifact_register worked only in tests. Runs now ledger their work product under an evidence ID that names the run. artifact_submit takes an operator's own work under the artifact_lifecycle rule; artifact_candidates lists what can be registered, the rights profiles in use and the stage gates.

**Verified:**

- cargo test: conformance_m8_artifact 12 passed, sea-forge-artifact-ip 59 passed
- cargo clippy --all-targets -D warnings on artifact-ip, server and cli: clean

**Limits:**

- Only the work product with a descriptor (the generated model) is ledgered; other captured files are not.
- The rest of the workspace suite has not been run on this change; CI will run it.

**Next:** Open a pull request with the intellectual workspace branches of Cognate, Horizon and Workbench. #149, #135 and #293 are unchanged.
