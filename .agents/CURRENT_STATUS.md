# Current status

**Status revision:** 609

**Stage:** Artifact-IP (#176, #287, #288, #289)

**Summary:** PR #292: six CodeRabbit findings fixed. Registering and pinning an artifact now need an artifact_lifecycle policy rule; a derivation cannot overwrite an artifact that already has a stage; a parent named twice is refused; an evaluator command the policy escalates is refused before a case is parked; transition cases record item and settlement events; crate-test builds the CLI for server tests.

**Verified:**

- cargo test: artifact-ip conformance_m8 59, server conformance_m8_artifact 9, cli conformance_m8_artifact 2, convergence_t10 12, all passed
- cargo clippy --all-targets -D warnings on the three crates: clean
- CI on the previous head 7c0a7e8f: passed, macOS and Windows included

**Limits:**

- These six fixes had no further independent model review; the three-review limit was already reached.
- A cell policy without an artifact_lifecycle rule now denies register and pin.

**Next:** Add #121 and the dependency updates to the same PR, then merge on green CI.
