# Current status

**Status revision:** 594

**Stage:** Issue #149: prebuilt installer manifest updated for swe-seed 0.2.0, realitytrace 0.6.4, sea-forge 0.9.0, gauntlet 0.1.4

**Summary:** Closed the swe-seed prebuilt gap in scripts/install/manifest.tsv by pinning swe-seed v0.2.0 (x86_64 and aarch64), added realitytrace-v0.6.4 (core), bumped sea-forge to v0.9.0 and gauntlet to gauntlet-v0.1.4 with verified SHA-256 digests, and updated test-install.sh and README.md.

**Verified:**

- sh scripts/install/test-install.sh: 43 passed, 0 failed
- Live scripts/install/clean-host-acceptance.sh on WSL2 x86_64 (scratch HOME/XDG): verdict PASS (cold_install 3.54s, gauntlet 0.1.4 2.57s, context-kernel 0.1.0 0.73s, active_setup 0.24s, returning_launch 0.21s); swe-seed 0.2.0, realitytrace 0.6.4, sea-forge 0.9.0, gauntlet 0.1.4 verified

**Limits:**

- OQ1 cross-OS tailscale serve WebAuthn rpId and __Host- cookie checks remain NOT_RUN (require real tailnet and multi-OS browsers)
- No separate sxr binary is published by RealityTrace (realitytrace CLI is installed; gap line notes the naming difference)
- Clean-host acceptance on aarch64 runs in PR CI (.github/workflows/clean-host-acceptance.yml)
- A cell whose policy an earlier CLI run replaced keeps that policy until an operator installs another

**Next:** Review and merge the #149 installer manifest PR once CI and clean-host-acceptance pass.

**Evidence:**

- scripts/install/manifest.tsv
- scripts/install/test-install.sh
- scripts/install/README.md
