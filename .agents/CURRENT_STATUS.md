# Current status

**Status revision:** 303

**Stage:** CognitiveOS #108 exact hosted gates and release blockers

**Summary:** SEA #133 passed its hosted gate and is addressing static review findings. Workbench #115 entered hosted CI. DomainForge’s npm package is waiting on scope authorization.

**Verified:**

- SEA #133 exact head cc156ecd passed 21 hosted checks including the required gate, Ubuntu workspace, macOS, Windows and both socket gates. The hosted job passed the exact CLI lifecycle test that failed locally when a cgroup warning preceded JSON.
- SEA lint and P1–P4b passed on cc156ecd. The fresh advisory check, kernel dependency graphs, required pg0 golden and DomainForge compatibility tests passed on the parent migration commit.
- Redacted scans of exact SEA main and exact migration reachable history each found zero new or existing findings. The earlier local all-ref scan in a multi-branch clone remains distinct evidence.
- DomainForge 0.23.0 is confirmed on crates.io, GitHub and PyPI. The PyPI retry supplied the Mac ARM CPython 3.11 wheel, and the GitHub release has eight native packages plus checksums.
- Workbench #46 exact head 72b3c79 is a draft for metered egress. The required pinned bubblewrap gate passed 39 tests with zero skips before narrow descriptor-close hardening. After it, 13 affected tests, one attachment-cancellation control and typecheck passed.
- Cognate candidate 6b228db passed 2,000 SQLite and 50 PostgreSQL model cases with seed 20261128. Its full run recorded 455 passes, 17 fixture skips, and zero failures. A new normal recursive test reproduced a missing modern-history marker and passed after correcting it.
- Workbench receipt adapter f0641bc passed typecheck, six focused fixture tests and one scoped Unix-socket provenance test. A durable per-operation CAS pins the settlement transport before the first send.

**Limits:**

- SEA’s first static report produced zero high, three medium and three low findings. The prescribed leap-second fold is intentional. Execution-floor storage and legacy duration serialization corrections are prepared for red-first testing. The next immutable head needs fresh gates.
- DomainForge npm publishing failed with E404 when creating a scoped platform package. The main npm publish step was skipped. The repository Actions NPM_TOKEN requires appropriate scope access before retry.
- Cognate’s prior broad checks belong to 6b228db. The marker fix and exposure of final receipt provenance still require exact verification, hosted review and release gates.
- Workbench requires the exact hosted containment run, a distinct-UID SEA receipt, independent RealityTrace corroboration and receipt delivery through the joined outbox. The local Workbench proof used a SEA stand-in and fake model.
- Local available memory fell below the plan’s heavy-process threshold. New long gates are held until the host can run them safely.

**Next:** Reverify SEA and Cognate at corrected heads, continue Workbench receipt and egress integration, and retry the existing npm tag after the release identity is updated.
