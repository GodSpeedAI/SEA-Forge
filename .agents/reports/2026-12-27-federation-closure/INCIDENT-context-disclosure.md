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
- The bridge gives OpenCode an empty settings folder and turns off outside rules (commit in Workbench #127).
- See PRIV-2 and PRIV-3 in the requirements for the enforced boundary added by this mission.

## For the owner
- Nothing found calls for changing a credential. If you ever pasted a secret into an AI session, treat it as possibly sent.
- Deletion can only be asked of the providers. Nobody has asked them.
- `deja.js` still adds excerpts to your own OpenCode sessions, whatever model you choose there. That is your setting; it was not changed.
