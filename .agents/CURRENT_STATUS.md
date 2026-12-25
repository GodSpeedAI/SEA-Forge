# Current status

**Status revision:** 608

**Stage:** PR #292: third review findings fixed; only an operator changes artifact state

**Summary:** Registration on an accepted criterion decision needs a verified operator, as every other artifact change does; a settling service cannot choose an artifact's name, rights or lineage. The registered bytes must match measured_content_sha256 as RealityTrace recorded it, which is separate from the chain's identity-and-revision digest. An escalated evaluator command is refused before a case is opened. An evidence ID that names two records registers nothing. A retired artifact cannot be pinned.

**Verified:**

- clippy -D warnings on sea-forge-artifact-ip and sea-forge-server tests: clean (WSL2)
- conformance_m8 59 passed, conformance_m8_artifact 9 passed, convergence_t10_criterion_settlement 12 passed (WSL2)
- Third review (claude-sonnet-5-6, fresh read-only session; Codex out of quota) on a4a22ce0: earlier findings fixed, no high, four medium; HOLD

**Limits:**

- The fixes for the third review have not been reviewed again
- Registration on acceptance does nothing until a producer records measured_content_sha256 (#293)
- Pins evaluate no policy rule: a verified operator may pin any digest for an active artifact
- Prime ACP (#121) is unqualified on main
- OQ1 cross-OS tailscale serve WebAuthn rpId and __Host- cookie checks remain NOT_RUN (require real tailnet and multi-OS browsers)
- A cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- No separate sxr binary is published by RealityTrace (realitytrace CLI is installed; gap line notes the naming difference)

**Next:** CI on PR #292, then merge and close #176, #287, #288, #289 and #158.
