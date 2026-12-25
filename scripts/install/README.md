# GodSpeed prebuilt installer (scripts/install)

Sudo-free installer for the prebuilt GodSpeed binaries on Linux x86_64 and
aarch64. No rustc, uv, or package manager is needed; `curl` (or `wget`), `tar`
and `sha256sum` (or `shasum`) are enough.

## Use
    scripts/install/install.sh              # core tools
    scripts/install/install.sh --all        # core and lazy tools
    scripts/install/install.sh --lazy gauntlet
    scripts/install/install.sh --list       # print the pinned plan for this host
    scripts/install/install.sh --uninstall

Core (always installed): `sea-forge`, `sea-forge-server`, `godspeed`,
`sea-forge-mcp-connect`, `sea-forge-workload-exec` (SEA-Forge release),
`domainforge`, `swe-seed`, and `realitytrace`. Lazy (fetched on first run
through a shim, or with `--lazy`): `gauntlet` (plus `gauntlet-workbench`) and
`context-kernel`.

The install root defaults to `${XDG_DATA_HOME:-~/.local/share}/godspeed`
(`GODSPEED_PREFIX`); command symlinks go to `~/.local/bin`
(`GODSPEED_BIN_DIR`). Re-running is idempotent and offline-safe once an asset
is verified. `--uninstall` removes only the links that point into the prefix
and the prefix itself (guarded by an install stamp).

## Integrity
`manifest.tsv` pins repo, tag, per-arch asset name and sha256 for every
download. A mismatch exits 4 and installs nothing; archives with absolute or
`..` paths are refused. Update the manifest with the release's published
`SHA256SUMS` when bumping a tag, and cross-check against a local download.

## Gaps (no prebuilt asset exists, never built from source silently)
- `sxr`: RealityTrace releases ship the `realitytrace` CLI (installed above) rather than a separate `sxr` binary.
The installer prints remaining gaps on every run. The lazy tier uses an on-demand shim
inside the installer rather than mise, so a clean host needs no extra tool.

## Verification
- `just install-test` runs `test-install.sh` (checksum refusal, unsupported
  arch/OS refusal, idempotency, lazy fetch, uninstall, traversal refusal,
  manifest shape) against a local `file://` asset server.
- `clean-host-acceptance.sh --out evidence.json` times a cold install, lazy
  fetches, first launch plus `godspeed doctor`, and a returning launch against
  budgets of 600 s / 180 s / 60 s, with rustc/cargo/uv off PATH. CI runs it on
  both architectures (`.github/workflows/clean-host-acceptance.yml`); run it by
  hand in a scratch HOME on WSL2 and Jetson.
- Not run by this script: cross-OS `tailscale serve` WebAuthn rpId and
  `__Host-` cookie checks need a real tailnet and browser (recorded NOT_RUN).
