# Current status

**Status revision:** 483

**Stage:** 190 slice 1 released; frontier reconciled (Horizon clean and synced, 0.7.0 gateway steps regenerated, stale PRs cleared)

**Summary:** Reconciliation after the 0.7.0 release. Horizon main is clean and equal to origin/main 3394453, and the gateway bundle is freshly staged (digest d58f6e93...); the two unpushed Horizon docs commits plus the uncommitted agent-skills docs are parked on backup/horizon-local-2026-12-06 rather than discarded. Owner steps were regenerated for 0.7.0 (OWNER-STEPS-gateway-0.7.0.md): the 0.7.0 server/relay sha256s, the re-staged bundle, and a --verify-only run without root that returned ok, plus the one step the installer cannot do yet - the stager does not render ledger_signing and the installer never overwrites an existing server.yaml, so the live server.yaml gains ledger_signing {key_dir /var/lib/godspeed-sea-forge/ledger-signing, key_id sea-forge-gateway-v1} by hand until slice 3 teaches the stager. Rot cleared: this revision lands #157's two genuinely missing reports (2026-12-04 cognitiveos-108 continuation and frontier, the only files that PR added); #107 is closed because it is a stale 2026-11-19 ledger snapshot that would have un-resolved conformance_m13 (resolved in 0ab02a6b) and added no report file main lacks; dependabot #132/#131/#126/#125 got rebase requests; Cognate's stale trust-file doc comment is fixed in Cognate#104 and its parked release PR #103 was approved (the same github-actions[bot] action_required gate that held SEA-Forge #185). Slice 3 of #190 is untouched.

**Verified:**

- Horizon: git status --porcelain empty and HEAD == origin/main 3394453
- Horizon: bun run scripts/gateway-setup.ts stage -> bundle digest d58f6e93775db05b3f8835d362ca9d932d4ccab87917db5642ba11bacc828582
- Horizon: install-sea-forge-gateway.sh --verify-only with the 0.7.0 server (702454ad), relay (882f8a2f) and bun (33d56b07) digests -> 'ok; stage ... runtime tree matches manifest and list, plan sources present. Nothing installed.'
- git diff --name-status origin/main refs/remotes/pr/157 -- .agents/ -> exactly 2 added files, one REPORT.md in each of the two cognitiveos-108 report directories
- git diff --name-status origin/main refs/remotes/pr/107 -- .agents/ -> 0 added report files; its ledger hunks rename a Resolved entry back to Open

**Limits:**

- REL-01 open until 1.0.0 ships under ADR-018
- ADR-018 is a rule, not enforcement: no CI check yet detects an unshimmed public break.
- Worker-environment server-test failures on the remote worker (no Postgres, no git repo): conformance_m16 (5), file_effect_observation (1), security_acceptance_v1 (1); CI covers them.
- The proof reaches the MMR peak, so a verifier also needs proof.mmr (peaks, leaf_count) to bind it to the signed checkpoint root; ledger inclusion alone does not reach mmr_root.
- Horizon publication (slice 3 of #190) is what flips sea_forge.authority_decision to published; until then a governed Horizon runtime still refuses to start.
- Without ledger_signing, authority_request answers proof_unavailable and Horizon refuses; the released 0.7.0 binary needs the installer to set it (slice 3).
- #166: A/A attempt 2 stopped fail-closed (outcome=unresolved basis=usage_unknown) at 55 of 120 runs on the 5-hour limit; another run needs owner go-ahead.
- Cognate#102 carries a byte-identical copy of the golden vector; it is unchanged through round 2.
- #166 contract is frozen as contract:7572d5e1... (2026-12-06).
- Horizon's governed start stays refused until slice 3 of #190: sea_forge.authority_decision is still specified_not_published at contracts/identity/v1/external-interfaces.json:36.
- The stager does not render ledger_signing (scripts/gateway-setup.ts:386), so the 0.7.0 reinstall needs the manual server.yaml step in OWNER-STEPS-gateway-0.7.0.md.
- Cognate does not allow GitHub auto-merge: #103 and #104 must be merged by hand once green.
- Dependabot rebases for #132/#131/#126/#125 were requested; a rebased bump that needs code changes must not be merged blind.

**Next:** Merge Cognate #104 and #103 when green; land dependabot #132/#131/#126/#125 once rebased and green; then slice 3 of #190 (Horizon D8 pinned to 7882c92c + stager ledger_signing) and the owner reinstall from OWNER-STEPS-gateway-0.7.0.md; #166 A/A still needs owner go-ahead.
