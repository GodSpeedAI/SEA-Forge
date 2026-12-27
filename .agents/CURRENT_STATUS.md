# Current status

**Status revision:** 638
**Stage:** Six kinds of assurance are kept apart; the third study passed
**Summary:** The owner asked that code, deterministic tests, integration, live-model runs and human acceptance never stand in for one another. assurance.json says which each requirement needs and matrix.py refuses a verified row that lacks one; only a person can give human acceptance. The third study asks 1 question where 129 were asked; its blind judge found nothing hidden.
**Verified:**
- matrix.py check refuses a UX row without human acceptance
- held-out: 129 held release commits, 128 familiar; judge: 0 of 40 wrong, 6 of 6 planted cases caught
**Limits:**
- 0 of 123 requirements are verified.
- 21 requirements need a person to use the running products.
**Next:** Bounded real use of the third candidate; finish the four tracks.
**Evidence:**
- .agents/reports/2026-12-27-federation-closure/assurance.json
- .agents/reports/2026-12-27-federation-closure/matrix.py
**Spec:** .agents/reports/2026-12-27-federation-closure/requirements.json
**Ledger:** .agents/OBSERVED_DEBT.md
