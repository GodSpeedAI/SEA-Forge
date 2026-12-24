# Current status

**Status revision:** 606

**Stage:** PR #292: independent review findings on the artifact verbs fixed

**Summary:** An independent Codex review found seven defects. State-changing artifact verbs now need a verified operator; automatic registration accepts only the material an accepted criterion decision measured, and a supported comparison no longer registers automatically; one artifact registers once; a transition token ID names one transition; the ignored artifact --policy flag is gone.

**Verified:**

- cargo test -p sea-forge-artifact-ip --test conformance_m8 (WSL2): 56 passed
- conformance_m8_artifact 9 passed and convergence_t10_criterion_settlement 11 passed (WSL2)

**Limits:**

- Prime ACP (#121) is unqualified: the governed live gate settled rejected, turn_cap_exceeded
- OQ1 cross-OS tailscale serve WebAuthn rpId and __Host- cookie checks remain NOT_RUN (require real tailnet and multi-OS browsers)
- A cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- No separate sxr binary is published by RealityTrace (realitytrace CLI is installed; gap line notes the naming difference)

**Next:** Second independent review and CI of PR #292, then merge and close #176, #287, #288, #289.
