# Current Status

**Status revision:** 672
**Recorded At:** 2027-01-02T12:26:22Z
**Stage:** Three rounds, then the cause
**Summary:** The owner's rule that three failed reviews end the repairing of single findings is enforced by the merge check now. It counts the commits of a pull request on which a review found something critical or major, and from the third it asks for the class of fault, what allowed it, what makes it impossible, and a test or check in the same change that fails when it comes back. The same happened to the merge check itself: one place now turns what GitHub returns into dated words about this pull request and commit, and one rule decides over them.
**Verified:**
- test_evidence.py: 60 passed, among them 4000 made-up histories judged twice
**Limits:**
- A force push takes commits out of the count that the owner account's statuses give; comments of the bot stay counted
- Whether a named cause is the true one is for the reviewer
- an agent that holds the owner's token can technically approve the override environment; only the rule forbids it
- matrix.py check exits 1: 0/123 VERIFIED, 75 partial, 24 unverified, 21 failed, 3 missing
- 43 open rows have no next step yet
- DUR-2 open: DF-L3 is enforced by nothing and SF-L3 points at the wrong check
- Fixes merged after the recheck have not been judged again
- #149 phone passkey test over tailscale serve is NOT_RUN and needs the owner
- 3 open material defects remain in .agents/reports/2026-12-27-federation-closure/defects.json: DEF-RELEASE-PINS, DEF-LIVE-PROOFS, DEF-INDEPENDENT-RECHECKS
- Federation closure remains incomplete (never call complete until matrix.py check passes at 123/123 with 0 open material defects)
**Next:** Pin the new checker in the other repositories, publish Workbench 0.8.2 and Horizon 0.11.2, run the live journeys on them and judge the requirements again.
**Evidence:**
- `.github/actions/verified-commit/evidence.py`
- `.github/actions/verified-commit/test_evidence.py`
- `.agents/reports/2026-12-27-federation-closure/matrix.py`
**Spec:** https://github.com/GodSpeedAI/SEA-Forge/issues/305
**Ledger:** `.agents/LESSONS.md`
