# Current status

**Status revision:** 605

**Stage:** Artifact-IP (#176, #287-#289) and the installer manifest (#149) combined in PR #292: the transition lock

**Summary:** The transition lock described in revision 604 had not reached this branch; it is applied here with its race test. A transition now holds the artifact-ip ledger from its uniqueness check to its append and checks lineage against records committed since the caller read them.

**Verified:**

- cargo test -p sea-forge-artifact-ip --test conformance_m8 (WSL2): 54 passed; with both holds removed the two race tests fail
- Remote build worker 20261224-230712-05b565: conformance_m8_artifact 8 passed on the #288 lane, including resume through a symlinked cell root

**Limits:**

- OQ1 cross-OS tailscale serve WebAuthn rpId and __Host- cookie checks remain NOT_RUN (require real tailnet and multi-OS browsers)
- A cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- No separate sxr binary is published by RealityTrace (realitytrace CLI is installed; gap line notes the naming difference)

**Next:** CI and review of PR #292, then merge and close #176, #287, #288, #289.
