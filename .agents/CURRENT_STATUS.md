# Current Status

**Status revision:** 670
**Recorded At:** 2027-01-01T23:02:16Z
**Stage:** SEA-Forge can decide whether a phone may be enrolled (Horizon #184)
**Summary:** A new operation kind, device_enrollment: no rule about capabilities or actions matches it, an allow rule names subjects and resources and can carry nothing else (an independent review found that conditions were dropped silently), and a request must carry the digest of the exact device. The release checker now refuses when an open review thread cannot be read to its end. One link in old evidence pointed at a path on one machine, which kept GitHub from unpacking this repository as an action; it is relative now and a test refuses such links. The commit a caller expects is now checked however it asks; it was ignored when a tag was named. No approval can enrol a device: the loader refuses such rules and a request that carries one is refused.
**Verified:**
- cargo test -p sea-forge-authority: every test binary passed (cep_authority: 43)
- test_evidence.py: 54 passed
- Horizon's client against this server: 5 live tests passed, among them a real yes replayed for another phone (refused)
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
**Next:** Release this, then the Horizon side (#184), then the owner repeats the phone test (#149). Pin the checker in the other four repositories and require their checks on main.
**Evidence:**
- `.github/actions/verified-commit/test_evidence.py`
- `.github/release-evidence.json`
- `.agents/reports/2026-12-27-federation-closure/matrix.py`
- `.agents/reports/2026-12-27-federation-closure/settlement.json`
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/305
**Ledger:** `.agents/LESSONS.md`
