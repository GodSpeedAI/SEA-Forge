# Current status

**Status revision:** 450

**Stage:** release: 0.6.0 instead of 1.0.0; REL-01 recorded

**Summary:** Release Please bumps minor, not major, for breaking changes before 1.0 (bump-minor-pre-major), so the pending release is 0.6.0. It ships the #160 no-criterion warning that #168 waits on. REL-01 (.agents/DEBT.md, pointer in OBSERVED_DEBT.md): interfaces still break without compatibility shims, which keeps the project below 1.0.

**Verified:**

- python3 -c 'import json; json.load(open(".github/release-please-config.json"))': valid JSON
- PR #179 CI: 18 passed, 2 skipped

**Limits:**

- Release Please regenerates #134 only after this merges.
- No interface deprecation rule is written yet; that closes REL-01.

**Next:** Merge, approve the release PR's held runs, merge the 0.6.0 release, then land #178. Owner decides public surfaces and their deprecation rule before 1.0.
