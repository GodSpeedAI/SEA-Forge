# Current status

**Status revision:** 587

**Stage:** PR #280: approve, reject, case.commit, case.add_item and human_task.complete check preconditions on one guarded path (#268, #282)

**Summary:** Review findings on 32863271 addressed. The four case write verbs go through guarded_case_write: case id valid and existing, case lock, one policy load, stale check, admission and authorization, write. A matching policy_bundle_digest pin now succeeds for approve, reject and case.commit; a pinned commit runs every episode under the one loaded policy. A case that does not exist is refused before any lock file is created.

**Verified:**

- Remote build worker: the new tests failed on the old order (4 failures) before the fix
- Remote build worker: sea-forge-server test targets in groups, sfwp_case_mutations 23 passed, conformance_m16 and conformance_sfwp 49 passed
- Remote build worker: fde_contracts 35 passed
- Remote build worker: sea-forge-case-runner and sea-forge-cli 236 passed, 0 failed, 20 ignored; clippy on server, case-runner, cli and realitytrace 0 errors, 0 warnings in them; cargo fmt check clean

**Limits:**

- file_effect_observation and one security_acceptance_v1 test fail on the build worker; CI ubuntu passed both at 32863271 and the diff does not touch their modules
- macOS and Windows not run for this revision
- The full server crate does not fit the worker disk in one job

**Next:** Push, then get CI and review on the new head.

**Evidence:**

- jobs 20261222-114437-ee0dbf (red), 20261222-123545-f194f3, 20261222-124039-5ac879, 20261222-124547-b5dd00, 20261222-125042-d57f6c, 20261222-125540-2a6fb0, 20261222-125837-f3cd63, 20261222-130832-ab0776, 20261222-131531-4e1f66, 20261222-132549-d43809, 20261222-133733-afc580
