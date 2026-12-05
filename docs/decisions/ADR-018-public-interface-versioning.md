# ADR-018: Which interfaces are public, and how they may break

Status: accepted, 2026-12-05 (owner decision, closes the rule part of `.agents/DEBT.md` REL-01).

## Context

Public interfaces have changed with no compatibility shim or deprecation period. The owner addendum of
2026-11-16 allowed this ("break interfaces freely"). Two examples: #133 moved the public Rust timestamp types
from chrono to time, and #158 closed the CEP settlement record. A 1.0.0 release would promise a stability the
project does not keep, so Release Please runs with `bump-minor-pre-major` (#179) and breaking changes bump
the minor version.

## Decision

**Public interfaces.** These are versioned and follow the deprecation rule:

| Interface | What counts |
|---|---|
| SFWP | Every HTTP route, request and response body, and error code the server exposes. |
| CEP records | Every record shape written to the ledger or exchanged with another component, read and write. |
| CLI | Every `sea-forge` and `godspeed` subcommand, flag, exit code, and machine-readable (`--json`) output. Both binaries ship in the release packages. Human-readable text is not covered. |

**Internal interfaces.** The Rust crates are internal. Every workspace crate has `publish = false`, and
nothing outside this repository builds against them. They may change in any release without a shim.

**Deprecation rule.** A breaking change to a public interface ships with a compatibility shim. The shim
keeps the old form working for at least one minor release and warns each time the old form is used.
It is removed in a later minor release. The change's commit names the shim and the release that removes
it. Removing a shim in the release its commit named, or later, is not itself a breaking change that needs
another shim: the compatibility period is what the rule promises. Stored evidence is never broken: a record shape that has been written keeps a reader forever,
even after writers stop producing it (for example `ArtifactType::Other`, #176).

**1.0.0.** Release 1.0.0 (a `Release-As: 1.0.0` footer) after one minor release has shipped under this
rule with no public break that lacked a shim. Until then, versions stay below 1.0.

## Consequences

- The "break interfaces freely" allowance of 2026-11-16 now covers only internal interfaces.
- Reviews of SFWP, CEP-record and CLI changes check for the shim and its removal release.
- REL-01 stays open until 1.0.0 ships under this rule.
