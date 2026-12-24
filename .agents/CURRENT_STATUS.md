# Current status

**Status revision:** 604

**Stage:** Artifact-IP (#176, #287-#289) and the installer manifest (#149) combined in PR #292

**Summary:** Combined PRs #290, #291, #292 and #286 so they need one CI round. Fixed on the way: a transition holds the artifact-ip ledger from its uniqueness check to its append, an activation pin holds it from compare to swap, the server mints transition workspaces under the canonical cell root as the CLI does (resume refused a cell reached through a symlink, which is every macOS temp path), and the package workflow retries a busy hdiutil attach, which had failed the v0.9.1 macOS package.

**Verified:**

- cargo fmt --all --check: clean

**Limits:**

- The new race and symlink tests had not finished when this entry was written; CI of PR #292 is the evidence
- OQ1 cross-OS tailscale serve WebAuthn rpId and __Host- cookie checks remain NOT_RUN (require real tailnet and multi-OS browsers)
- A cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another
- No separate sxr binary is published by RealityTrace (realitytrace CLI is installed; gap line notes the naming difference)

**Next:** CI and review of PR #292, then merge and close #176, #287, #288, #289.
