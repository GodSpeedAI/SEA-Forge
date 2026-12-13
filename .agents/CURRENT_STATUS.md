# Current status

**Status revision:** 528

**Stage:** Installer and acceptance hardening from PR #247 review (#149)

**Summary:** Resolved CodeRabbit findings on the prebuilt installer: relative GODSPEED_PREFIX/GODSPEED_BIN_DIR are made absolute so links resolve; lazy shims shell-quote every embedded path; an expected binary must resolve inside the extraction directory (symlinked file or parent that escapes is refused before chmod or linking); a nonempty prefix without the install stamp is refused (exit 6) so uninstall can never delete foreign files; clean-host-acceptance now rejects a host where rustc, cargo or uv is visible and fails when godspeed doctor exits 2 (Broken). Each has a regression case in scripts/install/test-install.sh. This snapshot carries forward the still-open facts from revisions 525 and 526.

**Verified:**

- sh scripts/install/test-install.sh: 43 passed, 0 failed locally in a scratch HOME (11 of the new or strengthened cases fail against the pre-fix scripts)
- scripts/install/clean-host-acceptance.sh in a scratch HOME/prefix on WSL2 x86_64: verdict PASS, install 2.1 s, setup 0.3 s, returning launch 0.2 s; shellcheck -S warning clean

**Limits:**

- The full A/A (about 12.5 h, about 17.9M tokens) was not started
- Both pilot oracle runs recorded passed=false in about 40 s: the oracle (testcmd.sh bun install + bun test) outcome needs inspection before the full run
- Cognate Workbench rounds scheduler (#229) is a separate repo and was not wired; decide() uses evaluate_comparison with arm-run lineage, not settle_comparison (which needs criterion_decision lineage)
- Candidate arm commit does not exist yet; the candidate comparison needs the toolprune-applied branch
- sxr and swe-seed have no prebuilt Linux assets (gaps in manifest.tsv); never built from source silently
- Lazy tier uses an installer shim, not mise
- Cross-OS tailscale serve WebAuthn rpId and __Host- cookie checks are NOT_RUN (need a real tailnet and browser); godspeed doctor reports degraded on a fresh Cell (socket-peers, cognate-sdks, tailscale-origin, provider-keys)
- Hosted CI for the hardening commit is checked after push; PR #247 is not merged

**Next:** Hosted CI on PR #247, then merge when green. Carried forward: inspect the #166 pilot oracle failure and obtain owner go-ahead for the billed full A/A; bump installer manifest pins on each release; supply sxr and swe-seed release assets.

**Evidence:**

- scripts/install/install.sh
- scripts/install/manifest.tsv
- scripts/install/test-install.sh
- scripts/install/clean-host-acceptance.sh
- .github/workflows/clean-host-acceptance.yml
