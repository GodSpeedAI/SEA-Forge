# Current status

**Status revision:** 458

**Stage:** #158 owner decisions of 2026-12-05 recorded

**Summary:** Current state of #158: v0.6.0 is released. Merged: #177 (verifiable improvement), #179 (bump-minor-pre-major, REL-01 entry), #181 (cross-domain test race), #182 (improve settle reuses the stored evidence packet), #184 (closes #183: a retried improve open with an identical request_action replays the stored decision, while a different one returns ledger_integrity_error; its test failed before the fix and passed after; the worker-environment server failures conformance_m16 (5), file_effect_observation (1) and security_acceptance_v1 (1) were not rerun there, since CI covers them), and #188 (godspeed CLI). Open: #180 (#168), #187 (#166 pilot support), #189 (#117 receipt tests). This change records the owner's 2026-12-05 decisions in DECISION-LOG.md (OD-5-1 to OD-5-7): the #166 ceiling and pilot order, Haiku as the shadow judge, the #176 rulings on Other, Demote and SFWP routes, and REL-01's rule as ADR-018. Under ADR-018, SFWP, CEP records and the CLI are public and keep a shim for at least one minor release; removing a shim in its announced release is not itself a break; the Rust crates are internal; 1.0.0 follows one minor release under the rule. REL-01's close step now matches ADR-018. REL-01 stays open until 1.0.0 ships under the rule.

**Verified:**

- docs-only change; no code touched

**Limits:**

- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.

**Next:** #166 pilot results and freeze; #137 identity publish as @godspeedai/cognate-identity (Cognate #100); #176 split into tickets.
