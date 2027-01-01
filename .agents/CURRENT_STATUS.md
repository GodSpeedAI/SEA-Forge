# Current Status

**Status revision:** 666
**Recorded At:** 2027-01-01T04:06:11Z
**Stage:** Server locks released on drop (#302); installer pins at current releases (#149)
**Summary:** A child started by any thread holds a copy of the server lock file until it execs, so closing the lock on drop did not release it at once; both server locks are now unlocked explicitly on drop. Installer manifest pins sea-forge v0.14.3 and domainforge v0.25.1.
**Verified:**
- standalone flock reproduction beside spawning threads: 5095/20000 relocks failed with close only, 0/20000 with explicit unlock (Linux x86_64)
- sh scripts/install/test-install.sh (43 passed, 0 failed) and shellcheck -S warning (clean)
- real install.sh --all on Linux x86_64 in a scratch HOME (all six assets verified; sea-forge 0.14.3, domainforge 0.25.1)
- aarch64 sea-forge and domainforge archives match SHA256SUMS and contain the listed binaries
**Limits:**
- Rust tests not run before push: build worker disk guard (2.1 GiB free); PR CI is the Rust verification
- #149 phone passkey test over tailscale serve is NOT_RUN and needs the owner
- Federation closure remains incomplete (never call complete until matrix.py check passes at 123/123 with 0 open material defects)
- 3 open material defects remain in .agents/reports/2026-12-27-federation-closure/defects.json: DEF-RELEASE-PINS, DEF-LIVE-PROOFS, DEF-INDEPENDENT-RECHECKS
**Next:** Merge this PR after CI is green; free disk on the build worker.
**Evidence:**
- `crates/sea-forge-server/src/lib.rs`
- `crates/sea-forge-server/src/admission_crash_tests.rs`
- `scripts/install/manifest.tsv`
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/302
**Ledger:** `.agents/LESSONS.md`
