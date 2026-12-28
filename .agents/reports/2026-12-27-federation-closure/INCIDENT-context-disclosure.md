# Incident: earlier sessions may have been added to model calls

Status: contained on this machine. **Not fully resolved**: what the providers kept cannot be established from here.

## What happened
Workbench's test bridge (`scripts/opencode-bridge.ts`) answers model calls through the local `opencode` program. Until
2026-12-26T23:04Z it ran with the owner's personal OpenCode settings. A plugin there (`deja.js`, installed 2026-11-20) adds
excerpts of earlier AI sessions to a request. Those requests went to outside providers.

## Extent, from OpenCode's own local records
| | Count |
| --- | --- |
| Bridge sessions before the fix (2026-12-19 to 2026-12-26) | 482 |
| of these answered by a provider | 387 |
| Providers reached | OpenRouter (free models), OpenCode (free models), NVIDIA |
| Different prompts among them (first 200 characters) | 25 |

The earlier report spoke only of the last mission's runs. The records show the same path in use since 2026-12-19.

## Confirmed, possible, excluded
- **Confirmed:** the plugin was installed and the calls ran with it; requests were larger than their own text explains.
- **Possible:** excerpts were in them. OpenCode does not store what a plugin adds, so no local record shows the exact text.
- **Replay:** the plugin's own lookup, run again locally on those 25 prompts, returned text for 10, about 500 characters on average
  over all. Categories: words of earlier assistants (9), words of the owner (3), session identifiers (1). No key, private key,
  email address or home path. The replay uses today's index, so it indicates and does not prove what was sent.

## Contained by
- The bridge gives OpenCode an empty settings folder and turns off outside rules (Workbench commit `51ad1585`, PR #127).
- Full isolation across every Workbench model path (direct OpenCode harness, governed sandbox, and bridge stripping `OPENCODE_CONFIG` / `OPENCODE_CONFIG_DIR` and disabling project config) with always-running provider capture tests and live CI SEA-Forge policy refusal (Workbench PR #142).
- See PRIV-2 and PRIV-3 in the requirements for the enforced boundary added by this mission.

## Containment chronology (UTC, from git history and local session cutoff)
| Timestamp (UTC) | Event | Verifiable source |
| --- | --- | --- |
| 2026-11-20 | Personal plugin `deja.js` installed in owner's OpenCode config | Local OpenCode config |
| 2026-12-19 to 2026-12-26T23:04Z | 482 uncontained bridge sessions (387 answered by OpenRouter, OpenCode, NVIDIA) | Local OpenCode session records |
| 2026-12-26T23:04Z | Cutoff: last uncontained bridge session before containment; zero bridge sessions ran between this cutoff and merge of containment | Local OpenCode session records |
| 2026-12-27T00:25:52Z | Bridge isolation (`ALONE`: empty `XDG_CONFIG_HOME`, `OPENCODE_DISABLE_CLAUDE_CODE=1`) merged to `GodSpeedAI/Cognate-Workbench` `main` | `Cognate-Workbench` commit `51ad15858069ec1b14fcfc4d3748b91a6e86024e` (PR #127) |
| 2026-12-27T04:13:40Z | Incident report committed and prefix policy rules added for `context.send:*` release checks | `SEA-Forge` commit `9e4889a8424045affa2828140b83c340532586ef` (PR #303) |
| 2026-12-27T12:03:16Z | First subsequent external model journey run (Run 9, on Workbench `5172634`, a descendant of `51ad1585`), 11h37m after containment merged | `GodSpeedAI/SEA-Forge#313` comment (2026-12-27T12:03:16Z) |
| 2026-12-28T12:38Z | Direct harness, governed sandbox, and bridge isolation hardened with non-skipped provider capture and live SEA-Forge CI policy checks | `Cognate-Workbench` PR #142 |

## For the owner
- Nothing found calls for changing a credential. If you ever pasted a secret into an AI session, treat it as possibly sent.
- Deletion can only be asked of the providers. Nobody has asked them.
- `deja.js` still adds excerpts to your own OpenCode sessions, whatever model you choose there. That is your setting; it was not changed.
