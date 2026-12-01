# Current status

**Status revision:** 300

**Stage:** CognitiveOS #108 recovery and release gates

**Summary:** RealityTrace #25 merged with all hosted package targets green. SEA timestamp goldens pass against the current dependencies. DomainForge and SEA need the newly patched signing dependency, and Cognate’s PostgreSQL model found a recovery race.

**Verified:**

- DomainForge #190 merged as 0a868b23d636b9f432e36938488a7891e4c84343. The refreshed 0.23.0 expectations on #185 head 4e800fdd passed checked cross-binding jobs in run 46460321400.
- RealityTrace #25 merged as 1151d0b3361a0c839f23b4e5da705d633c64ac40, verified as origin/main. The exact PR head passed 14 hosted checks, with a neutral CodeRabbit result and zero unresolved threads. The macOS retry completed successfully.
- SEA isolated merge head cd402af2 includes #129, #130 and #128 in order. The local migration passed core tests and all 8 authority timestamp goldens. Authority and server test targets compiled with the older upstream pins.
- Workbench integration reached b59e547. Hosted run 46263940925 had 3 passes and 0 skips for authority-settlement. The missing-binary control 46264250494 failed with 2 passes and 0 skips.
- The #118 service account is uid 993 with the expected host ownership and directory modes. The separate receipt-only relay remains an unverified draft.
- Horizon integration 14be523 passed all 8 workshop case handoff tests against an in-memory workshop. SEA #122 closed as not planned following the agreed scope decision. Removal commit 52ee3fd is on Workbench integration.

**Limits:**

- DomainForge #185 failed hosted audit on RUSTSEC-2026-0620. The patched release is not published. SEA also directly depends on the affected version and is testing the approved dalek major upgrade.
- SEA needs the upstream pins, fresh lockfile, advisory checks, workspace tests and PostgreSQL golden gate before #127 and the convergence branches can advance. Two compile-only lines changed in the authority golden test. Expected bytes, assertions and fixture files are preserved.
- Cognate #94 head 4d7e5e0 failed its PostgreSQL model when concurrent recovery and erasure tried to mark the same job complete. A local regression is red before the fix and green on both stores. Hosted CI and independent review remain pending.
- Workbench #115 durable budget and preconnected socket work is underway. Workbench main protection follows the integration merge. No same-ref end-to-end #108 proof is verified.

**Next:** Clear the DomainForge advisory and publish 0.23.0, verify the Cognate fix and review, finish the approved SEA signing upgrade and migration gates, then continue the real receipt and metered egress proof.
