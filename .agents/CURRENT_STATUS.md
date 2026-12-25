# Current status

**Status revision:** 610

**Stage:** Prime over ACP (#121), with Artifact-IP and dependency updates in PR #292

**Summary:** A streamed ACP message costs one turn. After each ACP run the server records the executable that ran and which workspace files changed, compared with the agent's claims. A missing agent executable is refused and the cell still works. Dependency versions from #281 and #126 are included.

**Verified:**

- cargo clippy --workspace --all-targets -D warnings: clean, after a forced rebuild of every workspace crate
- cargo test on the combined code: capability 59, agent 48, sandbox 139, artifact-ip 59, server 884 passed
- t16_1_real_acp_host_release_gate (live, prime-agent 0.10.2, Jetson Qwen3.5-4B): passed

**Limits:**

- Two server tests fail on this WSL host only, where a closed loopback port times out instead of refusing: t04_3_provider_unreachable and t12_6_unreachable. CI decides them.
- Prime is qualified only in the local posture: the user's own account, no sandbox, Jetson models.
- An unreadable folder or a non-UTF-8 name makes the file comparison incomplete; mode changes and empty directories are not seen.

**Next:** Merge PR #292 on green CI. #149 and #135 wait for the owner's Tailscale passkey test; #293 is the cross-repository follow-up.
