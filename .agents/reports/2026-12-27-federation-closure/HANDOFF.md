# Handoff, 2026-12-27 01:45Z: INCOMPLETE

**0 of 123 requirements are verified.** The work stopped because the usage limit was reached. Nothing in Workbench or Horizon has been merged or pushed.
The criteria are frozen (`FROZEN.json`): do not change them.

## Where things are

| What | Where | State |
| --- | --- | --- |
| Contract, `resource_prefix` rule | SEA-Forge draft PR #303, `~/projects/_wt/fo/sea-rs` | 36 + 10 tests pass on the Jetson; CI was still running |
| Model providers decided by SEA-Forge; bridge test; check sensor | `~/projects/_wt/fo/cognate-workbench` (`feat/federation-closure`), not pushed | Own tests pass; the full suite was not run |
| A. SEA-Forge boundary between cells | `../wb-cells` (`feat/fc-cells`) | Only started: `authority.ts`, uncommitted, unreviewed |
| B. Proposed changes and conflicts | `../wb-changes` (`feat/fc-changes`) | Large part written, uncommitted, unreviewed; `service.ts` was next; no tests known to pass |
| C. Horizon experience | `../hz-desk` (`feat/fc-desk`) | Baseline walk committed (21a1067); server side started, uncommitted, unreviewed |
| D. Workbench page | `../wb-ui` (`feat/fc-ui`) | Not started |

Local copies of the mission texts, implementer brief and study records: `~/projects/sea-rs/.agents/reports/2026-12-27-federation-closure-local/` (not for committing).

## Next, in this order

1. Read the diffs of B and C before trusting them, then finish A, B, C, D by `CONTRACTS.md` and `BRIEF-COMMON.md`.
2. Study: run `study/collect.ts dev` (its cache may be partial; it goes on from there), fill in and freeze `study/PROTOCOL.md`, and only then `collect.ts heldout`. The held-out runs' job names were fetched, but nobody has looked at their outcomes or logs.
3. Jetson: `tailscale serve` works without root since 2026-12-27. Use another port and `serve --https=PORT off`, never `reset`. `~/fc-scratch-20261227` has Bun, Workbench and the ARM SEA-Forge server. Only the machine that does the work needs a door, so the Jetson can host while the laptop asks.
4. Integrate; then the seven journeys, scale, six personas, critic, reviews and releases, as the matrix asks.

## Known obstacles

- The `remote-build` worker has 2.3 GiB free and needs 3. Its key may not clean it; an admin there can remove `~/.cache/sccache` and `~/.cargo/registry`. The owner has agreed to clearing the caches.
- Windows programs cannot be started from WSL now (`accept4 failed 110`), so the laptop cannot host through Windows Tailscale.
- `gh api` refuses logs with colour codes unless given `--allow-escape-sequences`.
- `context.send:` is only enforced where the policy has the two provider rules in Workbench's `docs/sea-forge-authority.md`; a policy that allows every capability allows every provider.
