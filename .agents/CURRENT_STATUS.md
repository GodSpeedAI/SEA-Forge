# Current Status

**Status revision:** 669
**Recorded At:** 2027-01-01T21:30:37Z
**Stage:** Nothing is published or merged by automation without evidence for that commit (#361)
**Summary:** One checker (.github/actions/verified-commit) says yes with the evidence or no with the reason; release-please.yml tags and publishes only after it; a guard in CI refuses any job that can publish without it, or a workflow that merges by itself. The names of the checks are read from main.
**Verified:**
- test_evidence.py: 50 passed
- Reviewed by sessions that did not write it, three rounds and a check of the last fixes: 14 major findings, each closed with a test
- the guard refused release-please.yml before the change and accepts it after
- asked of real history: refuses Workbench #180, #182 and SEA-Forge #360 (no finished review or failed checks), accepts v0.14.4
**Limits:**
- the new release flow has not published anything yet; its first real run is the next release
- an agent that holds the owner's token can technically approve the override environment; only the rule forbids it
- matrix.py check exits 1: 0/123 VERIFIED, 75 partial, 24 unverified, 21 failed, 3 missing
- 43 open rows have no next step yet
- DUR-2 open: DF-L3 is enforced by nothing and SF-L3 points at the wrong check
- Fixes merged after the recheck have not been judged again
- #149 phone passkey test over tailscale serve is NOT_RUN and needs the owner
- 3 open material defects remain in .agents/reports/2026-12-27-federation-closure/defects.json: DEF-RELEASE-PINS, DEF-LIVE-PROOFS, DEF-INDEPENDENT-RECHECKS
- Federation closure remains incomplete (never call complete until matrix.py check passes at 123/123 with 0 open material defects)
**Next:** Pin the checker in the other four repositories and require their checks on main. Finish the remaining product gaps, release, then have a model that built nothing judge the final versions.
**Evidence:**
- `.github/actions/verified-commit/test_evidence.py`
- `.github/release-evidence.json`
- `.agents/reports/2026-12-27-federation-closure/matrix.py`
- `.agents/reports/2026-12-27-federation-closure/settlement.json`
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/305
**Ledger:** `.agents/LESSONS.md`
