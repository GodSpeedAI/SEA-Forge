# Current status

**Status revision:** 448

**Stage:** release: 0.6.0 instead of 1.0.0

**Summary:** Release Please bumps minor, not major, for breaking changes before 1.0 (bump-minor-pre-major), so the pending release is 0.6.0. It ships the #160 no-criterion warning that #168 waits on.

**Verified:**

- python3 -c 'import json; json.load(open(".github/release-please-config.json"))': valid JSON

**Limits:**

- Release Please regenerates #134 only after this merges.

**Next:** Merge, approve the release PR's held runs, merge the 0.6.0 release, then land #178.
