# Current status

**Status revision:** 614

**Stage:** Artifact-IP: DomainForge models are judged by DomainForge

**Summary:** Artifact-IP transitions report the settlement basis when a gate refuses and name their case in words. The operator journey registers a DomainForge model and moves it from cognitive to intellectual through a real gate.

**Verified:**

- cargo test: conformance_m8_artifact 12 passed, sea-forge-artifact-ip 59 passed, sea-forge-cli lifecycle 12 passed
- cargo clippy --all-targets -D warnings on artifact-ip, server and cli: clean

**Limits:**

- A stage change that waits for approval resumes without the registered bytes, so its gate refuses.
- The rest of the workspace suite has not been run on this change; CI will run it.

**Next:** Open the feature pull requests for the intellectual workspace across SEA-Forge, Cognate, Horizon and Cognate-Workbench.
