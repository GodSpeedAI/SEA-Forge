# Current status

**Status revision:** 616

**Stage:** Artifact-IP: DomainForge models are judged by DomainForge

**Summary:** Artifact-IP reads hold one verified view of the ledger, so a workspace opens its recorded work in milliseconds after the first read. A gate judges only registered bytes and fails closed without them, gate files must carry their own name, and request-admission streams accept nothing else.

**Verified:**

- cargo test: conformance_m8_artifact 12 passed, sea-forge-artifact-ip 59 passed, sea-forge-cli lifecycle 12 passed
- cargo clippy --all-targets -D warnings on artifact-ip, server and cli: clean

**Limits:**

- A stage change that waits for approval resumes without the registered bytes, so its gate refuses.
- The rest of the workspace suite has not been run on this change; CI will run it.

**Next:** Review the feature pull requests for the intellectual workspace across SEA-Forge, Cognate, Horizon and Cognate-Workbench.
