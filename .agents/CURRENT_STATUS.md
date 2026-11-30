# Current status

**Status revision:** 299

**Stage:** CognitiveOS #108 upstream gates and local migration

**Summary:** The DomainForge release goldens were regenerated and passed the focused Rust tests. RealityTrace #25 is verifying its SQLite projection follow-up in hosted CI. SEA timestamp migration and the Cognate #94 review fixes are prepared in isolated checkouts.

**Verified:**

- DomainForge #190 merged as 0a868b23d636b9f432e36938488a7891e4c84343 after hosted CI passed on 95aec4a3.
- DomainForge #185 regenerated at 5cc303f with the #190 changelog entry. Hosted run 46454025362 reproduced the cross-binding parity failure on that head.
- Workbench integration advanced from 3a29ddc to b59e547 locally and remotely. Hosted run 46263940925 had 3 passes and 0 skips for authority-settlement. The missing-binary control in run 46264250494 failed with 2 passes and 0 skips.
- The #118 service account is uid 993. The host reports the expected ownership and modes for /run/sea-forge and /var/lib/sea-forge.
- The DomainForge 0.23.0 Rust cross-binding tests passed both goldens and their producer-version checks after refreshing the digests.
- RealityTrace #25 pins url 2.5.9, rusqlite 0.41.0 and libsqlite3-sys 0.39.0. The final lock test passed 500 loaded iterations and a fresh advisory check passed before the projection follow-up.
- SEA isolated merge head cd402af2 includes #129, #130 and #128 in order. Timestamp conversion passes formatting and diff checks. Original source-branch status entries remain in the merge parents.
- Cognate prepared commit 5619818 preserves fold inputs, observes replay through a fresh provider facade and makes repeated SQLite erasure idempotent. The named model regressions and focused store tests passed.

**Limits:**

- SEA PR #127 remains blocked on the chrono and url advisories. The current integration evidence does not include the full #108 end-to-end proof.
- Cognate #94 at 3a7d6675 still needs the aggregate review and live gates. Recon found state mutation in evolve, an overlapping replay assertion, and duplicate SQLite erasure records.
- Workbench required-check protection changes are pending its main integration merge.
- DomainForge 0.23.0 is awaiting a green hosted release head and registry verification. RealityTrace #25 at 8136ad1 is awaiting its full hosted workspace checks.
- SEA source conversion still needs the upstream pins, lock update, compilation and proof gates. Two golden-test type and constructor lines required migration because they imported chrono. Expected timestamp bytes, assertions and fixture files are preserved.
- Cognate prepared commit 5619818 still needs full current-head verification and an independent review. Workbench cannot reach production settlement via these changes until the dependency and proof gates are complete.
- Workbench #115 needs explicit durable accounting for an admitted operation and its child invocation lineage. The existing session billing records cannot represent that binding.

**Next:** Run the refreshed DomainForge release gates, complete RealityTrace #25, then pin and verify SEA. Continue the Cognate review and #117 receipt adapter in parallel where independent.
