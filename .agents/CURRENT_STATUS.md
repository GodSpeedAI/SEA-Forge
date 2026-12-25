# Current status

**Status revision:** 611

**Stage:** Artifact-IP and Prime over ACP: PR #292 review comments

**Summary:** Four minor CodeRabbit findings fixed: transition case events carry their real run ID, the recorded executable follows the last PATH entry like the launcher, a claim on the workspace itself covers the changes in it, and the semaphore test can no longer pass through a client timeout.

**Verified:**

- cargo test: case-runner 99 passed; server 886 passed, 2 failed on this WSL host only (t04_3, t12_6: a closed port times out here)
- CI on the previous head 15a2527e: every check passed, those two tests and macOS included
- cargo clippy --all-targets -D warnings on both crates: clean

**Limits:**

- Prime is qualified only in the local posture: the user's own account, no sandbox, Jetson models.

**Next:** Merge PR #292 on green CI. #149 and #135 wait for the owner's Tailscale passkey test; #293 is the cross-repository follow-up.
