# Current status

**Status revision:** 447

**Stage:** #162 follow-up: unique contract staging directory

**Summary:** make_stage_root adds a per-process counter and retries on AlreadyExists; fixes the macOS CI collision (microsecond clock, parallel tests) and a pre-created-name denial

**Verified:**

- rb.sh 20261205-043632-9a79c1: sea-forge-cli --bin sea-forge contract tests x5 at 16 threads: 7 passed each; clippy clean in sea-forge-cli

**Limits:**

- macOS verified by CI only

**Next:** CI green on #177, mark ready
