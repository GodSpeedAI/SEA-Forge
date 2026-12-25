# Current status

**Status revision:** 607

**Stage:** PR #292: second independent review findings fixed

**Summary:** Automatic artifact registration needs the material digest RealityTrace recorded, not one the caller names; no producer records it yet (293). A transition whose evaluator command the policy escalates is refused instead of parked. artifact verify and the rebuild share one verified state, attestations included. Attestation and lifecycle records find their decision by ID and hash, because decision IDs repeat across runs and a refused attestation broke every later rebuild.

**Verified:**

- clippy -D warnings on sea-forge-artifact-ip and sea-forge-server tests: clean (WSL2)
- conformance_m8 57 passed, conformance_m8_artifact 9 passed, convergence_t10_criterion_settlement 12 passed (WSL2)
- CI gate passed on 3dcbbbad, macOS included, before these fixes

**Limits:**

- Automatic registration does nothing until a producer records measured_material_sha256
- Prime ACP (#121) is unqualified: the governed live gate settled rejected, turn_cap_exceeded
- OQ1 cross-OS tailscale serve WebAuthn rpId and __Host- cookie checks remain NOT_RUN (require real tailnet and multi-OS browsers)
- A cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- No separate sxr binary is published by RealityTrace (realitytrace CLI is installed; gap line notes the naming difference)

**Next:** Third independent review and CI of PR #292, then merge and close #176, #287, #288, #289.
