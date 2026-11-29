# Current status

**Status revision:** 296

**Stage:** CognitiveOS #108 continuation plan: in-progress work located and backed up

**Summary:** Before the owner restarts WSL to provision the #118 service account, recorded the three uncommitted in-progress worktrees in the continuation plan and saved them as checksummed patches in ~/projects/_backups/wip-20261129/. Stopped the leftover pg0 instances.

**Verified:**

- Patches written with SHA256SUMS; no pg0 or build processes left running.

**Limits:**

- The contracts package README wrongly placed schema/ inside the package; corrected here.
- The deja machine-local rule cache .deja/live_rules.jsonl is now gitignored; the shareable .deja/memory.jsonl is not.
- Hosted SEA lint and Security are red on main from RUSTSEC-2026-0592 (url) and RUSTSEC-2026-0543 (chrono unmaintained); the url fix and chrono migration are separate work.

**Next:** Follow .agents/plans/20261129_cognitiveos-108-continuation.md section 4 in order: DomainForge 0.23.0, RealityTrace advisories, the SEA chrono swap, Cognate #94, Workbench SEA/RealityTrace CI, the remaining #108 tickets, then merge to main and the final report.
