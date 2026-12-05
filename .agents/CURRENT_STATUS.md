# Current status

**Status revision:** 455

**Stage:** #158 owner decisions of 2026-12-05 recorded

**Summary:** Current state of #158: v0.6.0 is released. #177, #179, #181, #182 and #184 are merged. #180 (#168, refuse planning with no criterion) is open with auto-merge on. This change records the owner's 2026-12-05 decisions in DECISION-LOG.md (OD-5-1 to OD-5-7): the #166 ceiling and pilot order, Haiku as the shadow judge, the #176 rulings on Other, Demote and SFWP routes, and REL-01's versioning rule as ADR-018 (SFWP, CEP records and CLI public; Rust crates internal; shim for at least one minor release; 1.0.0 after one minor release under the rule). REL-01 stays open until 1.0.0 ships under the rule.

**Verified:**

- docs-only change; no code touched

**Limits:**

- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.

**Next:** #166 pilot on 5 tasks outside the contract; blocker tickets #137, #141, #142, #117 in dependency order; #176 split into tickets.
