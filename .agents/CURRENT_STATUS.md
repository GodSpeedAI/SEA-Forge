# Current status

**Status revision:** 613

**Stage:** Artifact-IP: DomainForge models are judged by DomainForge

**Summary:** sea-forge validate read only the JSON stub, so no gate could judge a real model. It now has DomainForge read the text, and a stage gate gets the registered bytes at artifact/<n>, so a gate can test the artifact itself.

**Verified:**

- cargo test: conformance_m8_artifact 12 passed, sea-forge-artifact-ip 59 passed, sea-forge-cli lifecycle 12 passed
- cargo clippy --all-targets -D warnings on artifact-ip, server and cli: clean

**Limits:**

- A stage change that waits for approval resumes without the registered bytes, so its gate refuses.
- The rest of the workspace suite has not been run on this change; CI will run it.

**Next:** Open a pull request with the intellectual workspace branches of Cognate, Horizon and Workbench. #149, #135 and #293 are unchanged.
