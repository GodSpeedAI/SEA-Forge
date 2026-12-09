# Workbench runtime qualification — Linux bubblewrap

**Qualification result:** BLOCKED for the settled Workbench journey.

The installed bubblewrap executable ran a harmless command and produced its expected marker inside a private temporary workspace. The pinned Cognate provider also completed a permitted read with the documented reviewed fixture and refused initialization when operator-reviewed provenance was absent. The provider result contained exit code, stdout, stderr and timeout status. The settled Workbench journey still requires the product's trusted containment showing for the exact verifier execution and a linked Task criterion settlement. [Design requirements](../design.md#contract-admission-and-settlement) · [Q32 and Q38](../DECISION-LOG.md)

## Host and version

| Item | Observed value |
| --- | --- |
| Host | Linux `6.18.58.1-microsoft-standard-WSL2`, `x86_64` |
| Bubblewrap used for native startup smoke | `0.13.1` |
| Native startup binary SHA-256 | `6a10c38092524d5f4ca0898b057d8b1f354fbd91d262aa993b7139f401d09381` |
| Reviewed provider validation fixture | Bubblewrap `0.12.0`, SHA-256 `44f8437bfc9a54233d765590038b497fb7a3726e797b611da29e2bc8f4d6cee1` |
| Cognate provider source tested | `7eeac555faa9b13a88f7f44008c3af26c1858416` |
| Cognate Workbench source baseline | `6a0eab15d3d56fc2ce59dbe4cef901ee50210411` |
| SEA-Forge local checkout / remote-tracking baseline | `188a823b7b1494d1d45067901fa8168606be8190` / `10c34d8ea69ea62e5a04897b4286a1d7894c90a3` |
| RealityTrace remote-tracking baseline | `1151d0b3361a0c839f23b4e5da705d633c64ac40` |

The provider fixture used its existing non-secret operator provenance. Its digest, official source commit and declared version matched the provenance record documented in Cognate Workbench at `docs/bubblewrap-fixture-provenance.md`. That record limits the fixture to temporary validation. The checkout and remote-tracking refs above are local observations. Workbench at the reviewed ref pins `cognate-execution` 0.12.0. The four provider source files executed in the smoke are byte-identical at the local `cognate-execution-v0.12.0` tag, commit `1cf7b5f0aeb490ef1b7d1ab8d170737c075b2690`. That confirms the provider source comparison. The smoke did not exercise the published package through Workbench’s verifier or settle a Task.

## Checks and limits

| Check | Result | Evidence and scope |
| --- | --- | --- |
| Native bubblewrap launch in the default tool sandbox | BLOCKED | Exit 1. Namespace startup failed while opening the loopback NETLINK_ROUTE socket. The expected workspace marker was absent. |
| Same native launch on the WSL2 host | PASS | A separately authorised host run of the same benign smoke exited 0. The child printed `SEA-FORGE-ALLOWED-SMOKE` and the host read the same marker in the bound temporary workspace. Scope is launch and permitted I/O only. |
| Pinned Cognate provider with absent operator provenance | PASS | Freshly extracted pinned provider source returned its expected precondition error, `bubblewrap requires operator-verified patched binary provenance and SHA-256`. The check exercised configuration rejection only. |
| Positive pinned Cognate provider launch with reviewed fixture | PASS | The separately reviewed temporary fixture passed provider startup and an allowed read of a synthetic file. The provider returned exit 0 and the exact expected marker. This ran the provider source directly, outside the Workbench verifier integration. |
| Verifier-execution containment showing | BLOCKED | The live pinned provider result contained only `exitCode`, `stderr`, `stdout` and `timedOut`. The reviewed provider and Workbench verifier adapter have no trusted showing bound to the measured execution. Q32 needs that evidence for the Task verifier under SLP G9. |
| Q32 settled Workbench journey | BLOCKED | No approved Task/criterion-specific verifier showing and authoritative criterion settlement were available on the examined product baseline. A host startup marker cannot establish this journey. |
| Q32 unsettled Workbench journey | BLOCKED | The missing-provenance provider check is narrower than the delivered Conversation and inspector journey. The current product path does not establish Q32's visible Task-specific outcome and provenance lookup. |

[Captured probe results and source hashes](runtime-qualification-evidence.json)

## Qualification blockers

1. Qualify the exact binary and compatible Cognate–Workbench release used for the deployed verifier. The reviewed 0.12.0 fixture covers temporary provider validation and does not establish shipping provenance.
2. The provider must produce the trusted execution-bound showing, and Workbench's separate verifier path must consume it for the exact measurement. Provider names, startup probes and process teardown labels describe different facts.
3. Bind that verifier result to the approved Task criterion and SEA-Forge decision, then exercise both Q32 journeys through normal Conversation and inspector entry points. Keep the unsettled path visible until the positive path qualifies under Q38.

The checks used temporary workspaces and an unmodified provider source snapshot. The host evidence covers permitted local I/O and the configuration guard. Filesystem, network and lifecycle enforcement remain unverified by these checks.
