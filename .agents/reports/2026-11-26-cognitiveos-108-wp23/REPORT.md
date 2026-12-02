# CognitiveOS #108 and WP-23: interim report (2026-11-26)

The session hit its usage limit, so this work is unfinished. Every claim below has evidence in `evidence-ledger.md` next to this file.

## Done
- **WP-23 Workbench hand-off (PR #40) merged to main as d02efd60.** A person can hand an approved case assignment to a conversation, then interrupt it, resume it and report spend. Only the local operator can use these controls, and only outside a run. Hosted CI caught a menu race, which is fixed, and 9 CodeRabbit findings, which are fixed (2 were security).
- **Integration lane status revision 383** records the hosted results for both lanes and the honest limit: the joined journey proves admission only.
- **Cognate DEBT-033 (PR #91) merged.** Retries of the assignment append now back off.
- **#109: the Workbench integration passed hosted CI** at 142f7d9 (1,883 tests pass, 0 fail, 13 opt-in suites skipped). Two root causes were fixed along the way: DomainForge's new binding layout and invalid SSH keys under Bun.
- **#110 merged into the integration branch**: restoring a Team now reports when an archived member must be reactivated first.
- **#112 (Workbench recursive child runs)** is on ticket/112-workbench-rlm. Hosted CI passed (45836458373). Every refusal happens before anything is dispatched.
- **#117 replay and receipt hardening** is at 0b7a2eca: all local gates pass after two blind reviews. It is not pushed yet.
- **Cleanup (task F)** is done. Scratch files are archived in sea-rs/.tmp/evidence-archive.

## Open, in priority order
1. **Workbench main is red.** The WP-23 browser journey fails at random, 2 of 5 hosted runs. After interrupt and resume, the reconciliation card sometimes never appears. The cause is the Cognate race, where control events share the run stream. A diagnosis agent was stopped before reporting; its worktree is ~/projects/_wt/wp23-e2e-fix. Next step: gate the slow scenario so the interrupt always lands mid-call, or land the Cognate fix.
2. **Cognate PR #93 (structural control-stream fix) is not merged.** A blind Sol review found 5 high-severity issues. A redesign around one lifecycle revision was in progress when it was stopped, in ~/projects/_wt/cognate-asg-stream (uncommitted). Releasing it is authorized.
3. **#117:** Sol pass 3 on 0b7a2eca was still running. Its output is in sea-rs/.tmp/sea-117-review/pass-0b7a2eca/. Next: triage it, push, integrate and run hosted CI. Then build the peer-verifying relay, which needs a dedicated service account the owner must provision.
4. **#113 (Cognate re-invokes the provider after resume; a duplicate-spawn risk)** was stopped part-way in ~/projects/_wt/cognate-rlm113.
5. **#114 (bubblewrap contained port)** was stopped part-way in sea-rs/.tmp/cog108-114-cwb. bwrap 0.13.1 works unprivileged on this host.
6. **Not started:** #115 (metered egress), #116 (SEA allow bound to the launch-plan digest), #118–#121, and the issue comments and closure of #122.

## Update (second usage limit)
- **Main fix ready:** Workbench PR #42 makes the WP-23 interrupt land mid-call by construction, with no weakened assertions. Hosted verify passed twice on 579cfef and a third run is queued. Merge it once that run passes. It is not merged yet.
- **Cognate PR #93 (controls off the run stream):** three review passes plus a narrow delta check. The last check found 0 high and 2 medium, not yet triaged. The fallback reviews were fresh Sonnet sessions because Sol refused at OpenAI's safeguard; they count as not independent.
- **Cognate PR #94 (#113, no duplicate provider invoke):** pass 2 found 2 high. Red tests are committed (d99ac31) and the fix is in progress.
- **#117 receipts:** fixed at 38d0f79b, with every gate green and a delta check done. Not pushed.
- **#116 SEA half:** `execution_profile` binding done locally (ee0d8653), and the CEP validator accepts it. Its review was running. The Workbench host comparison is not started; it needs #114.
- **#114:** the bubblewrap port works, with every control observed from outside. Review fixes (mount pinning and others) were in progress.
- **#112:** review fixes were in progress.
- **Not started:** #115, #118–#121, and closing the issues.

## 2026-11-30 continuation

- DomainForge’s leap-second ordering fix merged in [#190](https://github.com/GodSpeedAI/DomainForge/pull/190). The 0.23.0 release PR now includes it. The refreshed goldens passed hosted cross-binding checks. A new Curve25519 advisory now blocks the release.
- The Workbench integration branch now includes the required SEA and RealityTrace CI job. It passed all three suites with zero skips. Omitting the proof binary made the required job fail. These runs cover the named suites. The full #108 investigation still needs its end-to-end proof.
- SEA-Forge’s #118 account exists on the host with the expected UID, group and directory modes. The receipt relay and live end-to-end run remain pending.

- RealityTrace’s advisory and SQLite fixes merged. The hosted workspace, clean-install and package jobs passed, including a successful macOS retry. SEA can use the verified main commit `1151d0b3361a0c839f23b4e5da705d633c64ac40`. [RealityTrace #25](https://github.com/GodSpeedAI/RealityTrace/pull/25)
- The local SEA timestamp migration passed the core suite and all 8 authority timestamp goldens with the older upstream dependencies. The final pins, fresh advisory check, workspace gates and real PostgreSQL run still need verification.
- Cognate’s hosted PostgreSQL model found a race between erasure and runtime recovery. A focused regression reproduced it locally and passed after the change on both SQLite and PostgreSQL. Hosted verification and an independent review remain open. [Cognate #94](https://github.com/GodSpeedAI/Cognate/pull/94)
- Horizon passed 8 workshop handoff tests with an in-memory workshop. Gauntlet #122 was closed as not planned under the agreed scope guard. The removal is on Workbench integration. [Issue #119](https://github.com/GodSpeedAI/SEA-Forge/issues/119) · [Issue #122](https://github.com/GodSpeedAI/SEA-Forge/issues/122)
- Workbench #115 is implementing durable cumulative egress accounting for each admitted operation and its descendants. The remaining #108 proof must observe the same committed allow, enforced Linux profile, metered traffic, independent corroboration and authentic receipt across the integrated repositories.

## 2026-12-01 continuation

- DomainForge merged the Curve25519 advisory fix after the full hosted matrix passed. Its 0.23.0 release branch was regenerated with the fix, and the reviewed cross-language digest updates were reapplied. The registry release still needs verification. [DomainForge #192](https://github.com/GodSpeedAI/DomainForge/pull/192) · [Release PR](https://github.com/GodSpeedAI/DomainForge/pull/185)
- SEA’s signing upgrade preserved the RFC 8032 vector on both versions and passed all 71 patched ledger tests. The re-exported Rust key types change dependency identity. The RealityTrace adapter compiled against the new pin and passed all four evidence contract tests. The restricted-runner SEC12 process aborted and requires a qualified rerun.
- Cognate’s exact hosted PostgreSQL verification passed after the recovery fix. The earlier reviewer exited at the usage limit. The current independent review and full local model are tracked separately. [Cognate hosted verify](https://github.com/GodSpeedAI/Cognate/actions/runs/46576403775)

- DomainForge 0.23.0 is published on crates.io and GitHub. The exact release head passed all CI jobs after the macOS retry. The npm package still needs registry verification. [DomainForge release](https://github.com/GodSpeedAI/DomainForge/releases/tag/v0.23.0)
- SEA passed its qualified SEC12 rerun and the 44-test extension suite. The new regression confirms that the stored CEP-0008 timestamp rejects leap seconds while preserving the spelling of valid values.
- Cognate’s independent review identified release and replay defects. The previous head stays open and the incomplete 2,000-case run carries no pass claim. A corrected head needs the model and hosted gates.
- Workbench proved one cumulative budget across two real Linux child processes through the normal server entry point with a fake model endpoint. The standalone SEA receipt relay passed both UID rejection controls. A real dedicated-UID success, joined RealityTrace corroboration and the final receipt in the outbox remain open.

## 2026-12-02 continuation

- SEA #133 passed the hosted workspace and platform gates. The static reviewer found two correctness issues that need changes before merge. The prescribed leap-second fold stays in place. [SEA PR #133](https://github.com/GodSpeedAI/SEA-Forge/pull/133)
- DomainForge’s GitHub, Rust and Python distributions are available. The npm release requires an identity that can create the platform packages under the organization scope. [Deploy workflow](https://github.com/GodSpeedAI/DomainForge/actions/runs/46683537128)
- Workbench moved metered egress to an attached host socketpair before launch. Its pinned local containment gate and focused close checks passed. The receipt caller passed synthetic tests and still needs the distinct-UID live proof and typed outbox delivery. [Workbench PR #46](https://github.com/GodSpeedAI/Cognate-Workbench/pull/46)
- Cognate’s earlier corrected candidate passed the large models and the one-process suite with fixture skips. Lead review uncovered a separate nested admission defect, and its new regression passed after correcting the runtime-owned history marker. The exact full checks remain open.

## Exact integration candidates, December 2

SEA’s timestamp correction is published for exact CI. Its focused tests prove that an invalid authoritative timestamp cannot silently move the settlement floor, and that the legacy duration format rejects out-of-range values. The corrected gate has to finish before integration. [SEA #133](https://github.com/GodSpeedAI/SEA-Forge/pull/133)

Cognate’s exact hosted checks passed. Independent review found that acceptance and cancellation can still disagree and that recovery can depend on erased content. The release waits on one committed owner for those decisions. The typed ledger and outbox changes are separate PRs. [Cognate #94](https://github.com/GodSpeedAI/Cognate/pull/94) · [Cognate #96](https://github.com/GodSpeedAI/Cognate/pull/96) · [Cognate #97](https://github.com/GodSpeedAI/Cognate/pull/97)

Workbench’s authority and containment jobs passed. The metering review found gaps in the inherited budget and in how early egress closes at teardown. A distinct-UID receipt transport fixture is ready to test when the binary pair is pinned. The joined proof still needs a live final receipt and independent RealityTrace corroboration. [Workbench #46](https://github.com/GodSpeedAI/Cognate-Workbench/pull/46)

## SEA migration merged

The exact corrected migration passed the hosted gate and required PostgreSQL timestamp check. A checkpoint generated by the old implementation retained its canonical bytes and digest and verified with the new signer dependency. The migration is on SEA main. The record and integration branches still need their own gates. [SEA #133](https://github.com/GodSpeedAI/SEA-Forge/pull/133)
