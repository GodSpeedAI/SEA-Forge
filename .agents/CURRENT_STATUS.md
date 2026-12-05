# Current status

**Status revision:** 462

**Stage:** #158 owner decisions of 2026-12-05 recorded

**Summary:** Current state of #158: v0.6.0 is released. Merged: #177 (verifiable improvement), #179 (bump-minor-pre-major, REL-01 entry), #181 (cross-domain test race), #182 (improve settle reuses the stored evidence packet), #184 (closes #183: a retried improve open with an identical request_action replays the stored decision, while a different one returns ledger_integrity_error; its test failed before the fix and passed after), #188 (closes #152: the godspeed CLI and doctor) and #189 (#117 receipt audit and acceptance tests; 15 of 16 old-branch receipt commits were already on main, 1 superseded). Open: #180 (#168, the CLI and the server both refuse a plan with no criterion), #187 (#166 pilot support). This change records the owner's 2026-12-05 decisions in DECISION-LOG.md (OD-5-1 to OD-5-7): the #166 ceiling and pilot order, Haiku as the shadow judge, the #176 rulings on Other, Demote and SFWP routes, and REL-01's rule as ADR-018. Under ADR-018, SFWP, CEP records and the CLI (both the sea-forge and godspeed binaries) are public and keep a shim for at least one minor release; removing a shim in its announced release is not itself a break; the Rust crates are internal; 1.0.0 follows one minor release under the rule. REL-01's close step matches ADR-018 and REL-01 stays open until 1.0.0 ships under the rule. Cognate #100 renamed the identity package to @godspeedai/cognate-identity; its first npm publish is the owner's step.

**Verified:**

- docs-only change; no code touched

**Limits:**

- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.
- Worker-environment server-test failures on the remote worker (no Postgres): conformance_m16 (5), file_effect_observation (1), security_acceptance_v1 (1); CI covers them.

**Next:** In order: (1) #166: draft the 30-task contract and run the 5-task pilot, then the owner freezes the contract; (2) #137: the owner publishes @godspeedai/cognate-identity, then align Horizon and Workbench and add the exact-version gate; (3) #141: single Horizon ingress, device UV gate and bootstrap, unblocked by #188; (4) #142: CaseContext handoff and trace correlation, the joined proof; (5) #117: owner decision on a host-managed SEA service principal with peer verification, then the joined receipt proof; (6) #176: split into tickets.
