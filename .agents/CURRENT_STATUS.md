# Current status

**Status revision:** 527

**Stage:** Installer test fix for aarch64 runner (#149)

**Summary:** Fixed scripts/install/test-install.sh lazy-store assertions that hard-coded the x86_64 store directory; hosted ubuntu-24.04-arm run failed 1 of 29 checks for that reason. Installer unchanged.

**Verified:**

- sh scripts/install/test-install.sh: 29 passed, 0 failed locally (x86_64); hosted x86_64 acceptance job passed on the prior commit

**Limits:**

- Hosted aarch64 acceptance result pending re-run after this fix

**Next:** Re-check PR #247 hosted acceptance (aarch64).

**Evidence:**

- scripts/install/test-install.sh
