# Current status

**Status revision:** 617

**Stage:** Artifact-IP: DomainForge models are judged by DomainForge

**Summary:** A stage change that waits for approval sets the registered bytes aside when it is asked for, and its gate judges them after a check against the ledger. Submitted work is stored under a name the cell can read back, and the submit and candidates verbs are in the method catalogue.

**Verified:**

- cargo test: conformance_m8_artifact 12 passed, conformance_sfwp 30 passed, sea-forge-artifact-ip 61 passed, CLI lifecycle 12 passed
- cargo clippy --all-targets -D warnings on artifact-ip, server and cli: clean

**Limits:**

- The rest of the workspace suite has not been run on this change; CI will run it.

**Next:** Review the feature pull requests for the intellectual workspace across SEA-Forge, Cognate, Horizon and Cognate-Workbench.
