# Current status

**Status revision:** 434

**Stage:** #168: refuse planning with no criterion

**Summary:** NO_CRITERION_IS_ERROR flipped on; plan validation errors (no_criterion) for non-exempt items without a criterion

**Verified:**

- cargo test -p sea-forge-planner: pass
- cli plan tests (m3,m4b,m5,m10,task17,resume,swe_seed): pass; lifecycle 1 known failure; ask_cli 3 pre-existing (missing --scope)

**Limits:**

- held until the warn-only release

**Next:** stacked PR
