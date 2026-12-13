# Current status

**Status revision:** 526

**Stage:** Prebuilt sudo-free installer and clean-host acceptance (#149)

**Summary:** Added scripts/install: a POSIX installer driven by a checksum-pinned manifest (SEA-Forge v0.7.0 core incl. godspeed, DomainForge v0.23.0; Gauntlet 0.1.3 and Context-Kernel 0.1.0 lazy via shim) for linux x86_64/aarch64, user-prefix, idempotent, --uninstall, fail-closed on sha256 mismatch and unsafe archives; 29 hermetic shell tests (just install-test); clean-host-acceptance.sh timing script and workflow. sxr and swe-seed have no prebuilt release assets and are recorded as gaps. No Rust change.

**Verified:**

- sh scripts/install/test-install.sh: 29 passed, 0 failed; shellcheck -S warning clean
- Real cold installs from GitHub release assets in scratch HOMEs with rustc/cargo/uv off PATH: WSL2 x86_64 and Jetson aarch64 (ssh jetson, scratch dir removed afterwards) both PASS the 600/180/60 s budgets; evidence JSON in the overnight notes dir

**Limits:**

- sxr and swe-seed have no prebuilt Linux assets (gaps in manifest.tsv); never built from source silently
- Lazy tier uses an installer shim, not mise
- Cross-OS tailscale serve WebAuthn rpId and __Host- cookie checks are NOT_RUN (need a real tailnet and browser); godspeed doctor reports degraded on a fresh Cell (socket-peers, cognate-sdks, tailscale-origin, provider-keys)
- Hosted CI run of clean-host-acceptance pending at commit time

**Next:** Review PR for #149; bump manifest pins on each release; supply sxr and swe-seed release assets to close the gaps.

**Evidence:**

- scripts/install/install.sh
- scripts/install/manifest.tsv
- scripts/install/test-install.sh
- scripts/install/clean-host-acceptance.sh
- .github/workflows/clean-host-acceptance.yml
