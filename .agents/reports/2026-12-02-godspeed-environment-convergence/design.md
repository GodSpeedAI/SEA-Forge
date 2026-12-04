# GodSpeed Agent-Native Computing Environment Convergence

*   **Author:** GodSpeed Engineering (EGM Design Draft)
*   **Status:** Proposed
*   **Date:** 2026-12-02

--------------------------------------------------------------------------------

## Overview

GodSpeed currently splits daily operator work across more than a dozen repositories, four languages (Rust, TypeScript/Bun, Python, and Go), five overlapping web or terminal consoles, two separate Tauri desktop wrappers, three WebAuthn and device-pairing implementations, and several incomplete cross-repository handoffs.

This design converges those pieces into one portable, identity-bound agent-native environment for single-user and team-isolated cells on Linux, Ubuntu WSL2, Linux servers, and Jetson ARM64, accessible from a local browser or a remote phone or laptop over Tailscale and Connect RPC. Rather than writing a new monolith or desktop shell, the design keeps only **Horizon** (human desk), **Cognate Workbench** (technical orchestration cockpit), and **SEA-Forge** (`sea-forge-server` for authority, containment, and settlement) on two core runtimes (prebuilt Rust binaries plus Bun), removes duplicate UIs, wrappers, and auth stacks, migrates local Workbench persistence from bundled `pg0` PostgreSQL to SQLite, and settles the open `#122` Gauntlet and `#112` `rlm.*` escalation wiring.

## The Problem

1. **Fragmented operator surfaces and duplicate wrappers:** Five separate UIs (`Horizon`, `Cognate Workbench`, `sea-rs/workbench`, `sea-rs/apps/godspeed-cognitive-ui`, and `gs-term`) overlap on case inspection, approvals, terminals, and steering, while `Horizon` and `Cognate Workbench` maintain two separate Tauri 2 wrappers with `linuxdeploy` ELF packaging workarounds despite `Cognate Workbench` already shipping a zero-dependency Chromium `--app` launcher and `sea-rs/workbench` already retiring Tauri.
2. **Broken SDK and identity continuity across the human desk and agent runtime:** Both `Horizon` and `Cognate Workbench` still hold `0.8.0` Cognate packages in `node_modules` despite declaring `0.10.0` against `0.11.0` sources on `main`, `@godspeed/identity` is still `"private": true`, `Horizon/src/adapters/workshop.ts` drops `Caller` and `CaseContext`, and phone remote access is split across three incompatible implementations—including a `cognate-workbench` path that binds phones to root `operatorIdentityId`, revokes all devices on every restart, and stores pairing state only in memory, alongside a `Horizon` path that deadlocks first-phone enrollment.
3. **Heavy install prerequisites, fragile local storage, and incomplete recovery:** Cold installation (`Horizon/docs/IGNITION.md`) takes around 20 minutes because it requires `rustc`, `uv`, `just`, `gh`, `cargo install realitytrace`, and `sudo` gateway setup; `Cognate Workbench` starts a bundled `pg0` PostgreSQL process per local home; `seedExperts` permanently locks team restoration once `state.receipts["seed:v1"]` is written; and `safeMode.ts` on an unmerged branch cannot recover when `DurableStore`, `server.sock`, or provider keys fail at boot.
4. **Unresolved escalation spend and observability gaps:** `cognate-workbench` has conflicting `#122` branches (`cognitiveos/122-drop-gauntlet` vs `ticket/122-gauntlet-escalate`) and `ticket/112-workbench-rlm`, lacks inherited `BillingReservation` spend ceilings across `case.escalate -> gauntlet run`, and emits no shared `(trace_id, case_id, assignment_id, world_ref)` correlation across `Horizon`, `Workbench`, `Cognate`, `sea-forge-server` (which currently sets `.with_current_span(false)`), and `sxr`.

## Goals

*   **G1 — Converged Two-Surface, Two-Runtime Baseline:** Operate daily human work through **Horizon** (`/desk`) and technical orchestration through **Cognate Workbench** (`/workbench`), backed by **SEA-Forge** (`sea-forge-server`) and prebuilt on-demand Rust CLIs (`DomainForge`, `sxr`, `SWE_SEED`, `Context_Kernel`, and `Gauntlet`) using only **Rust binaries + Bun** in the core default install.
*   **G2 — Single Identity Core and Preserved `SO_PEERCRED` Isolation:** Standardize both Horizon and Workbench onto un-privatized `@godspeed/identity` (`idt1.`), enforce `device:<id>` (`remote_controller`) phone scoping with persistent pairing, local desk passkey bootstrap, `tailscale serve` HTTPS, and Connect RPC sequence cursors, while keeping Horizon (`godspeed-horizon` UID) and Workbench OS-isolated so agent-spawned tools cannot forge `on_behalf_of` human approvals.
*   **G3 — SQLite Local Storage Convergence:** Migrate Workbench's default local Cell `DurableStore` from bundled `pg0` PostgreSQL to `cognate-store-sqlite` (retaining `COGNATE_POSTGRES_URL` as an opt-in server backend) while preserving OS process isolation between Horizon and Workbench.
*   **G4 — Governed Escalation and Bounded Child Delegation:** Include both `case.escalate -> gauntlet run` (`ticket/122-gauntlet-escalate`) and governed `rlm.*` (`ticket/112-workbench-rlm`, gated on Cognate PR `#94`), enforcing inherited parent `BillingReservation` spend ceilings and `CaseContext` (`world_ref`) before external dispatch.
*   **G5 — Fast Install, Fail-Closed Offline Policy, and Outer Recovery:** Meet `<=10 min` cold install, `<=3 min` active setup (`<=5` decisions), and `<=60 s` returning launch on Linux, WSL2, and Jetson ARM64 using prebuilt binaries and one 3-step setup flow; enforce strict fail-closed `P2/P3` behavior when `sea-forge-server` is unreachable (zero cached offline write grants); ship outer Safe Mode, `experts.restore`, and `godspeed doctor` with end-to-end trace correlation.
*   **G6 — Clean Deletions and Provenance Preservation:** Retire `gs-term`, `sea-rs/workbench`, `sea-rs/apps/godspeed-cognitive-ui`, `Horizon/src-tauri`, `cognate-workbench/src-tauri`, duplicate `src/remote/*` and `auth/identity.ts`, and `sea-rs/apps/godspeed-casework-go` (after re-baselining `godspeed-readiness/budgets.yaml` `BM-RTO`).

## Non-Goals

*   **NG1 — No Unified Tauri 2 Shell or Embedded Unkernel:** Do not build a new combined Tauri wrapper or bundle `GPL-2.0-only` emulated-`aarch64` `unkernel.wasm` inside desktop installers or core Linux packages.
*   **NG2 — No Single-Process Horizon/Workbench Collapse in This Phase:** Do not merge Horizon and Workbench into one OS process/UID or rewrite Workbench spawning into `sea-forge-workload-exec` as part of this design.
*   **NG3 — No Offline `P2/P3` Authority Grants:** Do not cache or honor offline write/approval grants when `sea-forge-server` (`server.sock`) is unreachable.
*   **NG4 — No Non-Core Language Stacks in Default Installs:** Do not require Python ML + NATS (`godspeed_agent`), Python `scipy` calibration, `SWE_SEED` Python `baml-py`, or Node `>=22` `@godspeedai/cep-attestation` (BBS+) in default Cell installations.
*   **NG5 — No Per-App Bun Web Servers or Cross-Cell Replication:** Do not run per-app Bun server/database runtimes inside `bundleStore.ts` (baseline generated apps are null-origin sandboxed static HTML/JS `<=5 MiB` or declarative workflows/skills) and do not add distributed CRDT state replication across isolated Cells.

## Open Questions

*   **OQ1 — `tailscale serve` MagicDNS WebAuthn `rpId` Behavior:** Verify cross-OS WebAuthn `rpId` and `__Host-` cookie behavior under `tailscale serve` TLS across native Linux, WSL2, Jetson ARM64, and mobile Safari/Chrome before locking remote pairing E2E checks.
*   **OQ2 — External Dependents on Retired Surfaces:** Confirm via repository/org search whether any script outside `sea-rs` and `godspeed-readiness` invokes `apps/godspeed-casework-go` or `gs-term` before deleting those directories.
*   **OQ3 — `0.8.0 -> 0.11.0` Upgrade Surface in `Horizon` and `cognate-workbench`:** Verify runtime and test breakage when refreshing both consumers from vendored `0.8.0` to aligned `0.11.0` Cognate packages during `Increment 0`.
*   **OQ4 — Legacy `pg0` Local Data Continuity:** Decide during implementation planning whether existing developer `pg0` homes require an explicit one-time `pg0 -> sqlite` export command or start cleanly on a new SQLite Cell store with `COGNATE_POSTGRES_URL` fallback.

## Critical User Journeys (CUJs)

### CUJ 1: Cold Install and First Task on Linux / WSL2 / Jetson
*   **Given**: A clean Ubuntu Linux, Ubuntu WSL2, or Jetson ARM64 machine without `rustc`, `uv`, or source checkouts, and an operator starting setup.
*   **When**: The operator runs the unified native package + `mise` installer and completes the single 3-step onboarding flow (`<=5` decisions), or runs privileged gateway setup separately on a shared Linux host.
*   **Then**: Prebuilt `sea-forge`, `sea-forge-server`, `sxr`, and `swe-seed` binaries and Bun services start with SQLite stores in `<=10 min` install / `<=3 min` active setup (`<=60 s` on subsequent starts), while missing `server.yaml` in governed mode refuses silent fallback.

### CUJ 2: Daily Desk Steering and Technical Escalation (`Horizon` <-> `Workbench` <-> `Gauntlet`)
*   **Given**: An operator working on a `Case` pinned to a `World` (`world_ref`) in Horizon (`/desk`), with aligned `0.11.0` Cognate SDKs and OS-isolated Horizon/Workbench services.
*   **When**: The operator launches an Expert conversation (`expert.converse`), dispatches a bounded `Assignment` (`rlm.invoke`), or triggers `case.escalate` into `gauntlet run` with a parent `BillingReservation` ceiling.
*   **Then**: `Caller`, `CaseContext` (`caseId`, `worldRef`), `assertedBy`, and `trace_id` propagate across every hop; `rlm.invoke` and `gauntlet run` enforce the inherited `BillingReservation` ceiling before execution; and uncatalogued operations (`PX`) or exhausted budgets fail closed without altering `Case` settlement.

### CUJ 3: Governed Authority, Evidence, and Settlement (`SEA-Forge` + `sxr`)
*   **Given**: An active Cell with `sea-forge-server` listening on `server.sock` (`0600`) under service account `#118` and Horizon running under `godspeed-horizon`.
*   **When**: An agent attempts a `P2/P3` side effect or settlement against a `Case`.
*   **Then**: `sea-forge-server` verifies `SO_PEERCRED` UID for `on_behalf_of` human approvals, corroborates `sxr` ledger entries and `.sea` digests, records `(trace_id, case_id, assignment_id, world_ref)`, and rejects any forged agent `on_behalf_of`, tampered `.sea` file, or uncorroborated settlement.

### CUJ 4: Cross-Device Steering and Phone Pairing (`Connect RPC` + `Tailscale`)
*   **Given**: A running Cell exposed locally or over `tailscale serve` MagicDNS HTTPS, using `@godspeed/identity` (`idt1.`) with persistent pairing storage.
*   **When**: The operator enrolls a local desk passkey first, pairs a phone over `tailscale serve` HTTPS, restarts the Workbench/Horizon daemons, and resumes steering over a transient Tailscale DERP disconnect.
*   **Then**: The phone stays scoped strictly to `device:<id>` (`remote_controller`), survives daemon restarts, resumes streams via sequence cursors / idempotency tokens (or reports explicit terminal state), and rejects non-TLS non-loopback pairing.

### CUJ 5: Sandboxed Generated Applications Lifecycle
*   **Given**: An operator or Expert registers a generated static HTML/JS app (`<=5 MiB`, `<=200` files) or declarative workflow/skill via `bundleStore.ts` and opens it from Horizon `Explore`/`Today`/`Work`.
*   **When**: The generated app renders in Horizon or attempts to exceed bundle limits or read parent cookies/tokens.
*   **Then**: Static HTML/JS executes inside a null-origin sandboxed frame isolated from Horizon WebAuthn/Connect tokens, declarative workflows route through `Work`/`Decide`, and oversized or unauthorized executable bundles are refused.

### CUJ 6: Safe Mode, Team Restoration, and Fail-Closed Offline Recovery
*   **Given**: A broken extension, corrupted Expert Team customization, invalid provider API key, or unreachable `sea-forge-server` (`server.sock` stopped).
*   **When**: The operator starts the environment with `--safe-mode` (or after two boot crashes), runs `experts.restore`, or executes `godspeed doctor`.
*   **Then**: Outer boot recovery and `godspeed doctor` launch even when `DurableStore`, `server.sock`, or provider keys fail; `experts.restore` restores baseline experts without clobbering intentional customizations; all `P2/P3` writes fail closed while `P0` inspection and repair remain usable.

### CUJ 7: Clean Retirements and Boundary Hygiene
*   **Given**: Deprecated surfaces (`gs-term`, `sea-rs/workbench`, `godspeed-cognitive-ui`, `Horizon/src-tauri`, `cognate-workbench/src-tauri`, `godspeed-casework-go`) and duplicate auth code (`src/remote/*`, `auth/identity.ts`) scheduled for deletion.
*   **When**: `BM-RTO` in `godspeed-readiness/budgets.yaml` is re-baselined onto Horizon + Workbench + `sea-forge-server` and retired paths are removed.
*   **Then**: `just check`, `Horizon` `check-boundaries.ts` and `check-single-cognate.ts` (asserting exact SDK version match), and `godspeed-readiness` budgets pass with `crates/sea-forge-case-runner` intact.

--------------------------------------------------------------------------------

## Technical Plan (Architecture)

### 1. Canonical Entity and Ownership Model

The converged environment freezes seven operator-facing nouns across Horizon, Cognate Workbench, Cognate, DomainForge, and SEA-Forge, and retires `Workspace` as an overloaded term (renaming Horizon's `/workspace` route to `/desk`):

| Term | Canonical Meaning | Storage & Authority Owner | Boundary Rule |
|---|---|---|---|
| **Cell** | Isolated host/trust boundary holding policy, `server.sock`, ledger, and local SQLite stores (`~/.local/share/godspeed/cells/<name>`). | `sea-forge-server` + local store | Never shares secrets, `server.sock`, or authority tokens across Cells. |
| **Environment** | Client-side endpoint record pointing to a local or remote Cell (`~/.config/godspeed/environments.toml`). | Operator client config | Connection metadata and device credentials only; holds no Cell policy. |
| **World** | Pinned `.sea` semantic rulebook governing a Cell (`world:<name>@sha256:<64hex>`). | `DomainForge` + `sea-forge-server` | Referenced via `scope.world_ref`; replaces manifest-only `worldHash`. |
| **Project** | Code repository or working directory attached to a Cell. | Filesystem + Cell registry | Replaces the "directory" meaning of `Workspace`. |
| **Case** | Primary human work objective, decisions, plan items, and settlement lineage. | `Horizon` / `sea-forge-server` | Horizon `/workspace` route is renamed to `/desk`. |
| **Session** | Interactive conversation thread inside a Case/Project (`agent.coding` or `expert.converse`). | `Cognate` / `Workbench` | Carries optional `CaseContext` (`caseId`, `worldRef`). |
| **Assignment** | Bounded Expert or Team execution unit (`assign:<caseId>:<stepId>`). | `Cognate Workbench` (`src/experts/`) | Only recursion identity (`rlm.invoke` / child delegation binds to Assignment). |

### 2. Process Topology and Authority Separation

Horizon and Cognate Workbench remain **two OS-isolated Connect services** so agent-spawned processes in Workbench (`wb-agent:<expertId>`) cannot inherit Horizon's `SO_PEERCRED` human-delegation UID (`godspeed-horizon`) when calling `sea-forge-server` (`#118` / `godspeed-sea-forge`).

```text
+-------------------------------------------------------------------------+
| Operator Client (System Browser / PWA / Chromium --app / Mobile Safari) |
+-------------------+-----------------------------------+-----------------+
                    | Local loopback or                 | Connect RPC +
                    | tailscale serve MagicDNS HTTPS    | sequence cursor
                    v                                   v
+-----------------------------------+   +---------------------------------+
| Horizon Server (UID: godspeed-    |   | Cognate Workbench (User UID)    |
| horizon, Bun, /desk)              |   | Bun, /workbench                 |
| - Store: cognate-store-sqlite     |   | - Store: cognate-store-sqlite   |
| - Auth: @godspeed/identity (idt1.)|   |   (default) or Postgres opt-in  |
| - Desk passkey + device:<id>      |   | - Auth: @godspeed/identity      |
| - P0-P3/PX manifest + null-origin |   | - Experts, Teams, billing.ts,   |
|   sandboxed app iframe            |   |   escalate.ts, rlmGoverned.ts   |
+--------+-----------------+--------+   +--------+---------------+--------+
         |                 |                     |               |
         | Connect RPC     | Unix socket         | On-demand     | On-demand
         | (workshop.ts:   | server.sock (0600)  | Rust CLIs     | Rust CLIs
         | Caller +        | SO_PEERCRED         |               |
         | CaseContext +   | (on_behalf_of)      |               |
         | traceparent)    |                     |               |
         +--------+--------+---------------------+-------+-------+--------+
                  |                                      |
                  v                                      v
+-----------------------------------+   +---------------------------------+
| sea-forge-server (UID: #118)      |   | On-Demand Rust Capabilities     |
| - Case/Plan/World registry        |   | - DomainForge (world_ref)       |
| - CEP authority & settlement      |   | - sxr (RealityTrace ledger)     |
| - sea-forge-sandbox (jail/Landlock|   | - swe-seed (proof contracts)    |
|   /bwrap/OpenShell)               |   | - Context_Kernel (context)      |
| - Trace span propagation enabled  |   | - gauntlet run (frozen ref +    |
+-----------------------------------+   |   inherited BillingReservation) |
                                        +---------------------------------+
```

### 3. Increment 0 Prerequisite Gate and SDK Alignment

All convergence edits gate behind `Increment 0`:
1. Close the open `CognitiveOS #108` static review items (`8` high on Cognate, `3` high on Workbench) and live joined proof (`sea-rs/.agents/CURRENT_STATUS.yaml` rev 305).
2. Remove `"private": true` from `cognate/packages/identity/package.json` (`@godspeed/identity`) and release/vendor aligned `0.11.0` `@godspeedai/cognate-*` packages (building on `cognate-workbench` commit `eec0f4a`).
3. Refresh `Horizon/node_modules` and `cognate-workbench/node_modules` off `0.8.0` to `0.11.0`, and extend `Horizon/scripts/check-single-cognate.ts` to assert exact version equality between `package.json` declarations and resolved `node_modules/@godspeedai/cognate-*` versions.

### 4. Unified Identity, Phone Scoping, and Remote Stream Replay

1. **Single Identity Core:** Delete `Horizon/src/remote/{webauthn,cbor,pairing}.ts`, `cognate-workbench/src/remote/{webauthn,cbor,pairing}.ts`, and `cognate-workbench/src/auth/identity.ts` (`wbs1.`). Route both Horizon and Workbench through `@godspeed/identity` (`idt1.`), which already exports `cbor.ts`, `challenges.ts`, `pairing.ts`, `posture.ts`, `service.ts`, and `webauthn.ts`, backed by each service's `DurableStore` so pairing registrations survive restarts.
2. **Scoped Phone Principal & Desk Passkey Bootstrap:** Remove `cognate-workbench/src/remote/mobile.ts` binding to `this.host.operatorIdentityId` and its `revokeDevices("remote: restarted")` call on `start()`. Enforce Horizon's `device:<id>` actor with `remote_controller` scope (`Horizon/src/remote/server.ts`), and add local desk WebAuthn passkey enrollment in Horizon so operators can register a first phone without deadlocking on an existing controller.
3. **Tailscale HTTPS & Connect Replay Cursors:** Require `tailscale serve` MagicDNS HTTPS for remote WebAuthn `rpId` and `__Host-` cookies (failing closed on non-TLS non-loopback pairing). Add a monotonic sequence cursor and `requestId` idempotency token to remote Connect RPC streams across `Horizon/src/adapters/workshop.ts` and `@godspeedai/cognate-protocol-connect-bun` so transient Tailscale DERP drops resume without silent 15-second `maybe_done` ambiguity.

### 5. SQLite Local Store Cutover and `CaseContext` Forwarding

1. **Workbench Local Store Cutover (`pg0` -> SQLite):** Update `cognate-workbench/src/store.ts` (`storeConfigFor` / `storeConfigForHome`) to default local Cell paths to `{ sqlite: { path: join(dataPath, "workbench.sqlite") } }` via `@godspeedai/cognate-store-sqlite` (already supported by `RuntimeStoreConfig` in `@godspeedai/cognate-runtime-bun`). Retain `{ postgres: { url, schema } }` strictly as an opt-in backend when `COGNATE_POSTGRES_URL` is set, and remove bundled `pg0Launch.ts` execution from the default local Cell boot path.
2. **Horizon -> Workbench Context Forwarding:** Update `Horizon/src/adapters/workshop.ts` (`AssignRequest` and `assign` calling `expert.converse`) to forward `caseContext` (`caseId`, `worldRef`, `episodeRef`), `assertedBy`, `worldCorroboration`, and `traceparent` alongside `Caller`, aligning Horizon with `cognate-workbench` branch `ticket/119-case-context`.

### 6. Governed Escalation (`#122`) and Bounded `rlm.*` (`#112`)

1. **Branch Integration:** Merge `ticket/122-gauntlet-escalate` (`src/capabilities/escalate.ts`) and `ticket/112-workbench-rlm` (`src/capabilities/rlmGoverned.ts`, once Cognate PR `#94` closes the `test.failing` provider re-entry case).
2. **Inherited `BillingReservation` Ceilings:** Extend `cognate-workbench/src/experts/billing.ts` (`BillingKind` adding `"escalation-gauntlet"`, plus `reserveEscalationCeiling`) and `src/capabilities/escalate.ts` so `case.escalate` requires an active `SpendingCeilings` budget derived from the parent `Assignment` or `Session`, writes the clamped `budget` ceiling into the generated Gauntlet config before spawning `gauntlet run --config <path>`, and refuses dispatch (`EscalationRefusedError`) when ceilings are absent or unpriced activity blocks verification. Gauntlet remains prohibited from emitting `world.settled` or SEA-Forge settlement receipts.

### 7. Generated Apps, Outer Recovery, Observability, and Native Packaging

1. **Null-Origin Sandboxed Generated Apps:** Extend `bundleStore.ts` (`<=5 MiB` / `<=200` files) and `plugins.ts` with an optional `app` surface descriptor (`static-html` or `workflow`/`skill`) surfaced in Horizon `Explore`/`Today`/`Work`. Serve static app entries on an isolated origin or `<iframe sandbox="allow-scripts">` with strict CSP so generated scripts cannot read Horizon WebAuthn/Connect credentials; defer executable Bun app servers until `sea-forge-workload-exec` containment is wired.
2. **Outer Safe Mode, `experts.restore`, and Fail-Closed Offline Policy:** Merge `ticket/110-experts-restore` (replacing the permanent `state.receipts["seed:v1"]` lock) and `feat/capability-runtime-t4a` (`safeMode.ts`). Add a lightweight pre-store boot shell (`--safe-mode` / `godspeed doctor`) that renders even when `DurableStore`, `server.sock`, or provider API keys fail. When `server.sock` is unreachable, enforce strict fail-closed `P2/P3` refusal (zero cached offline write grants) while permitting `P0` read-only diagnosis and local repair.
3. **End-to-End Trace Correlation:** Propagate `(trace_id, case_id, assignment_id, world_ref)` headers/fields across Horizon (`workshop.ts`), Workbench (`server.ts`), Cognate, `sea-forge-server` (removing `.with_current_span(false)` / `.with_span_list(false)` in `sea-rs/crates/sea-forge-server/src/main.rs`), and `sxr` observation metadata.
4. **Unified Installer and Retirements:** Ship prebuilt native binaries (`sea-forge`, `sea-forge-server`, `sxr`, `swe-seed`) via one `mise` + `.deb`/tarball bootstrapper (`<=10 min` install, zero `rustc`/`uv` requirements), separate single-user local Cell setup from `sudo install-sea-forge-gateway.sh`, replace dual onboarding modals with one 3-step setup wizard, re-baseline `godspeed-readiness/budgets.yaml` `BM-RTO` onto Horizon + Workbench + `sea-forge-server`, and delete `Horizon/src-tauri`, `cognate-workbench/src-tauri`, `Horizon/scripts/build-sidecar.ts`, `gs-term`, `sea-rs/workbench`, `sea-rs/apps/godspeed-cognitive-ui`, and `sea-rs/apps/godspeed-casework-go`.

--------------------------------------------------------------------------------

## Alternatives Considered

### Alternative A: Unified Tauri 2 Desktop Shell
*   **Pros:** Single native window binary with OS tray integration and bundled web assets.
*   **Cons:** `Horizon/src-tauri` already required `flate2` gzip workarounds for `linuxdeploy`, `cognate-workbench/src-tauri` exposes zero Tauri IPC to the webview, WebKitGTK adds WebAuthn and WebAssembly JSPI compatibility risks, and maintaining a combined Rust/Tauri build duplicates `cognate-workbench/src/desktopWindow.ts` (`--app` Chromium launcher).
*   **Reason for Rejection:** `sea-rs/workbench` already retired Tauri for browser-served Bun+React, and `desktopWindow.ts` provides standalone app-window framing with zero WebView packaging overhead.

### Alternative B: Embedding `unkernel` Inside Tauri or Core Native Packages
*   **Pros:** Runs a Linux 7.x Wasm kernel (`unkernel.wasm`) in JS environments without native Linux provisioning on macOS/Windows.
*   **Cons:** Introduces `GPL-2.0-only` licensing friction against `sea-rs`'s Sustainable Use License, runs emulated `aarch64` user space (`~250–300 MIPS` interpreted) that cannot support Rust compilation or Jetson CUDA inference, enforces a fixed `1000 ms` `9p` metadata cache timeout (stale reads), lacks UDP and TCP half-close in `wispBackend`, and targets Node `>=24` JSPI rather than WebKitGTK.
*   **Reason for Rejection:** Unsuitable as a primary execution or settlement substrate; kept strictly out of Tauri and core installers (available only for an optional external Node/Bun sandbox evaluation later).

### Alternative C: Immediate Single-Process Horizon/Workbench Collapse
*   **Pros:** Eliminates inter-process Connect RPC (`workshop.ts`) and bearer key management (`workbench.key`) by serving `/desk` and `/workbench` from one Bun daemon.
*   **Cons:** Merging both processes into one OS UID allows Workbench-spawned shells, harnesses, and MCP tools to inherit Horizon's `godspeed-horizon` `SO_PEERCRED` UID and forge `on_behalf_of` human approvals unless all spawning is first moved out-of-process to `sea-forge-workload-exec`, and mixes `zod`/`ajv` validator boundaries tracked by `Horizon/scripts/check-boundaries.ts`.
*   **Reason for Rejection:** Deferred past this convergence design; keeping two OS-isolated services preserves `SO_PEERCRED` authority separation without blocking on `sea-forge-workload-exec` extraction.

### Alternative D: Keeping Bundled `pg0` PostgreSQL as Default Local Cell Store
*   **Pros:** Zero storage-engine migration in `cognate-workbench/src/store.ts` and multi-writer concurrency out of the box.
*   **Cons:** Forces every single-user local Cell to manage `pg0` subprocess startup, `instance.json` `0644` permission tightening (`pg0Launch.ts`), `MANIFEST.json` SHA256 verification, and version-pin lockfiles alongside Horizon's SQLite store, hurting cold-install and `<60 s` launch targets.
*   **Reason for Rejection:** Replaced by `cognate-store-sqlite` as the local Cell default (already supported by `RuntimeStoreConfig`), keeping `COGNATE_POSTGRES_URL` opt-in for multi-writer server Cells.

### Alternative E: Cached "Bounded Offline Grants" for `P2/P3` Actions
*   **Pros:** Allows limited mutating approvals when `sea-forge-server` (`server.sock`) is temporarily unreachable.
*   **Cons:** Zero offline-grant schema or verification logic exists in `sea-forge-server` or `sea-forge-authority`, and `cep_authority.rs` / `authoritySelection.ts` intentionally re-verify policy and `.sea` digests on every call so revoked rules cannot execute.
*   **Reason for Rejection:** Bypassing `server.sock` violates fail-closed authority invariants; offline mode allows only `P0` inspection, diagnostics, and Safe Mode repair (or running a local single-writer `sea-forge-server` Cell).

### Alternative F: Per-App Bun Web Servers and Stores Inside `bundleStore.ts`
*   **Pros:** Lets generated apps host custom backend routes and dedicated databases immediately.
*   **Cons:** Exceeds `bundleStore.ts` limits (`5 MiB`, `200` files, no executables on `main`) and exposes Horizon WebAuthn/Connect session credentials to generated app scripts if served on the same origin.
*   **Reason for Rejection:** Baseline generated apps are constrained to null-origin sandboxed static HTML/JS or declarative workflows/skills until `sea-forge-workload-exec` out-of-process containment is wired.

### Alternative G: Bundling Python ML/NATS (`godspeed_agent`), Python `scipy`, and Node `>=22` BBS+
*   **Pros:** Ships adaptive developmental scoring (`godspeed_agent`), Rasch proficiency fitting (`RFC-0001`), and selective-disclosure BBS+ signatures (`@godspeedai/cep-attestation`) in every default Cell.
*   **Cons:** Pulls Python `>=3.11` (`numpy`/`pandas`/`lightgbm`/`scipy`/`baml-py`), a NATS broker, and Node `>=22` into single-user installs even though `RFC-0001` explicitly grants no CEP capability or authority.
*   **Reason for Rejection:** Excluded from default core installs to keep the runtime surface strictly **Rust binaries + Bun**; `Context_Kernel`, `DomainForge`, `sxr`, `SWE_SEED`, and `Gauntlet` run strictly on demand as Rust CLIs.

### Alternative H: Dropping `case.escalate` (`cognitiveos/122-drop-gauntlet`) or Deferring `rlm.*`
*   **Pros:** Reduces `#108` convergence scope and avoids gating on Cognate PR `#94` or cross-process `BillingReservation` plumbing into `gauntlet run`.
*   **Cons:** Leaves `Case` escalation to `gauntlet` manual outside Horizon/Workbench and removes bounded recursive child assignments from Phase 1.
*   **Reason for Rejection:** Owner selected shipping both `ticket/122-gauntlet-escalate` and `ticket/112-workbench-rlm` in Phase 1 with mandatory inherited `BillingReservation` ceilings and Cognate PR `#94` closure.

--------------------------------------------------------------------------------

## Non-Functional Requirements

*   **Security and Privacy:**
    *   `SO_PEERCRED` UID isolation must hold between `godspeed-horizon`, `godspeed-sea-forge` (`#118`), and the user account running `Cognate Workbench` (`server.sock` mode `0600`; `workshop.key_path` mode `0600`).
    *   Phone controllers authenticate solely under `device:<id>` with `remote_controller` permission via `@godspeed/identity` (`idt1.`), never root `operatorIdentityId`, and remote pairing requires `tailscale serve` MagicDNS HTTPS (`__Host-` cookies, bound `rpId`).
    *   Generated static HTML/JS apps run inside null-origin sandboxed frames with strict CSP (`no-same-origin`) so Horizon/Workbench tokens cannot be read.
    *   `case.escalate` and `rlm.invoke` fail closed when `SpendingCeilings` or pricing metadata is missing; `sea-forge-server` unreachable fails closed on all `P2/P3` writes.
*   **Performance and Latency:**
    *   Cold install to first task: `<=10 min` on clean Linux/WSL2/Jetson ARM64 with zero compiler prerequisites (`rustc`, `uv`).
    *   Active human onboarding: `<=3 min` and `<=5` interactive decisions in one unified 3-step setup flow.
    *   Returning launch latency: `<=60 s` without bundled `pg0` startup overhead.
    *   `BM-RTO` recovery budget (`<=20_000 ms`) re-baselined in `godspeed-readiness/budgets.yaml` against Horizon + Workbench + `sea-forge-server`.
*   **Rollout and Rollback:**
    *   Staged strictly behind `Increment 0` (`#108` closure + `0.11.0` SDK release + `check-single-cognate.ts` exact-version enforcement) and Cognate PR `#94` (for `rlm.*`).
    *   `COGNATE_POSTGRES_URL` remains an opt-in override in `cognate-workbench/src/store.ts` for teams or operators needing PostgreSQL compatibility during SQLite transition.
    *   `--safe-mode`, two-crash auto-quarantine, `experts.restore`, and `godspeed doctor` remain independent of `DurableStore`, `server.sock`, and provider keys for non-destructive recovery.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

### Target Files to Create, Modify, or Delete

All implementation items are organized in one ordered execution list covering **Increment 0** through **Retirements**.

#### 1. `cognate/packages/identity/package.json` ([cognate/packages/identity/package.json](file:///home/sprime01/projects/cognate/packages/identity/package.json)) (Modify)
*   **Type / Scope:** Package Manifest (`Increment 0`)
*   **Proposed Changes:** Remove `"private": true`, align version metadata with the `0.11.0` Cognate release train, and verify exports cover `cbor.ts`, `challenges.ts`, `pairing.ts`, `posture.ts`, `service.ts`, and `webauthn.ts` so both `Horizon` and `cognate-workbench` consume `@godspeed/identity` directly instead of vendored copies or re-implementations.

#### 2. `cognate/packages/protocol-connect-bun/src/index.ts` and `cognate/packages/protocol-connect-bun/src/EGM.md` ([cognate/packages/protocol-connect-bun/src/index.ts](file:///home/sprime01/projects/cognate/packages/protocol-connect-bun/src/index.ts)) (Modify)
*   **Type / Scope:** Connect Transport / Stream Replay Contract
*   **Proposed Changes:** Add optional `sequenceCursor` and `requestId` idempotency fields to Connect RPC request/stream envelopes plus W3C `traceparent` header forwarding, and document the updated contract in `EGM.md` so remote streams over Tailscale DERP resume or report explicit terminal status instead of silent 15-second `maybe_done` timeouts. Close Cognate `#108` static review items (`#94`, `#96`, `#97`) before publishing `0.11.0`.

#### 3. `Horizon/package.json`, `Horizon/bun.lock`, and `cognate-workbench/package.json` / `cognate-workbench/bun.lock` (Modify)
*   **Type / Scope:** Consumer SDK Alignment (`Increment 0`)
*   **Proposed Changes:** Pin all `@godspeedai/cognate-*` dependencies to aligned `0.11.0` (incorporating `cognate-workbench` commit `eec0f4a`), add `@godspeed/identity`, remove `.cognate/vendor/godspeed-identity-0.1.0.tgz` stale vendoring, and refresh `node_modules` off `0.8.0`.

#### 4. `Horizon/scripts/check-single-cognate.ts` ([Horizon/scripts/check-single-cognate.ts](file:///home/sprime01/projects/Horizon/scripts/check-single-cognate.ts)) (Modify)
*   **Type / Scope:** Repository Gate Script
*   **Proposed Changes:** Extend the duplicate-package check to assert exact version equality between `Horizon/package.json` and every resolved `node_modules/@godspeedai/cognate-*` and `@godspeed/identity` manifest so `0.8.0`-vs-`0.10.0` silent skew fails CI immediately.

#### 5. `Horizon/src/remote/{webauthn.ts,cbor.ts,pairing.ts}` and `cognate-workbench/src/remote/{webauthn.ts,cbor.ts,pairing.ts}` and `cognate-workbench/src/auth/identity.ts` (Delete)
*   **Type / Scope:** Duplicate Auth & Phone-Remote Removal
*   **Proposed Changes:** Delete all seven duplicate WebAuthn, CBOR, pairing, and `wbs1.` token files (plus `cognate-workbench/src/auth/README.md` or update it to point to `@godspeed/identity`) so every WebAuthn ceremony, CBOR parse, challenge, and session token (`idt1.`) passes through `@godspeed/identity`.

#### 6. `Horizon/src/remote/{server.ts,enrollment.ts,identity-store.ts,panel.ts,sessions.ts,EGM.md}` ([Horizon/src/remote/server.ts](file:///home/sprime01/projects/Horizon/src/remote/server.ts)) (Modify)
*   **Type / Scope:** Horizon Remote Auth, Desk Passkey Bootstrap & Route Rename
*   **Proposed Changes:** Re-wire `enrollment.ts`, `identity-store.ts`, and `sessions.ts` onto `@godspeed/identity` backed by Horizon's SQLite `DurableStore`; add local desk passkey enrollment in `panel.ts` / `server.ts` so a first phone (`device:<id>`, `remote_controller`) can pair without deadlocking on an existing controller; require `tailscale serve` MagicDNS HTTPS (`__Host-` cookies, `rpId` validation) for non-loopback origin binding; update `/workspace/remote/*` routes in `panel.ts` and `EGM.md` to `/desk/remote/*`.

#### 7. `cognate-workbench/src/remote/{mobile.ts,state.ts}` ([cognate-workbench/src/remote/mobile.ts](file:///home/sprime01/projects/cognate-workbench/src/remote/mobile.ts)) (Modify)
*   **Type / Scope:** Workbench Phone Principal Scoping & Persistence
*   **Proposed Changes:** Replace `this.host.operatorIdentityId` binding with `@godspeed/identity` scoped `device:<id>` (`remote_controller`) principals; remove `revokeDevices("remote: restarted")` from `start()`; persist device pairings and generations in Workbench's `DurableStore` (`state.ts`) instead of memory-only pairing maps; enforce `tailscale serve` HTTPS origin rules for non-loopback access.

#### 8. `cognate-workbench/src/store.ts`, `cognate-workbench/src/pg0Launch.ts`, and `cognate-workbench/src/capabilities/authorityGrants.ts` ([cognate-workbench/src/store.ts](file:///home/sprime01/projects/cognate-workbench/src/store.ts)) (Modify)
*   **Type / Scope:** Local Cell SQLite Default Cutover
*   **Proposed Changes:** Update `storeConfigFor` and `storeConfigForHome` in `store.ts` to default local Cell storage to `{ sqlite: { path: join(dataPath, "workbench.sqlite") } }` via `@godspeedai/cognate-store-sqlite`, retaining `{ postgres: { url, schema } }` solely when `COGNATE_POSTGRES_URL` is explicitly set. Bypass `pg0Launch.ts` at default local Cell boot (keeping `pg0` only behind explicit opt-in or removing it once Postgres-only tests migrate), and add `"sqlite"` to `storeKind` in `authorityGrants.ts`.

#### 9. `Horizon/src/adapters/workshop.ts` and `Horizon/src/app.ts` and `Horizon/src/ui/workspace/*` ([Horizon/src/adapters/workshop.ts](file:///home/sprime01/projects/Horizon/src/adapters/workshop.ts)) (Modify)
*   **Type / Scope:** `CaseContext`, `traceparent`, Replay Cursor & `/desk` Route Migration
*   **Proposed Changes:** Extend `AssignRequest` and `assign` in `workshop.ts` to forward `caseContext` (`caseId`, `worldRef`, `episodeRef`), `assertedBy`, `worldCorroboration`, `traceparent`, and `sequenceCursor` over `expert.converse` (`Caller` already passed via `connectWorkshop`); update `app.ts` and `ui/workspace/*` route handlers/links from `/workspace` to `/desk` (providing a temporary redirect only if existing bookmarks need it, while removing `/workspace` from the active route census); update `Horizon/scripts/check-route-census.ts` and `Horizon/scripts/check-boundaries.ts` expectations.

#### 10. `cognate-workbench/src/capabilities/escalate.ts`, `cognate-workbench/src/capabilities/rlmGoverned.ts`, `cognate-workbench/src/experts/billing.ts`, and `cognate-workbench/src/server.ts` ([cognate-workbench/src/experts/billing.ts](file:///home/sprime01/projects/cognate-workbench/src/experts/billing.ts)) (Create / Merge / Modify)
*   **Type / Scope:** `#122` Escalation + `#112` RLM + Inherited `BillingReservation` Ceilings
*   **Proposed Changes:** Merge `ticket/119-case-context`, `ticket/122-gauntlet-escalate` (`escalate.ts`), and `ticket/112-workbench-rlm` (`rlmGoverned.ts`, after Cognate PR `#94` closes). Extend `BillingKind` in `billing.ts` with `"escalation-gauntlet"` and add `reserveEscalationCeiling(assignmentId, sessionId, ceilings)` so `escalate.ts` refuses dispatch (`EscalationRefusedError`) unless a parent `SpendingCeilings` budget is reserved and written into Gauntlet's `budget` config before spawning `gauntlet run --config <path>`. Preserve the invariant that `case.escalate` never emits `world.settled` or SEA-Forge receipts, and wire `traceparent` logging in `server.ts`.

#### 11. `cognate-workbench/src/capabilities/{bundleStore.ts,pluginInstall.ts,capabilityRuntime.ts}`, `cognate-workbench/src/plugins.ts`, and Horizon `Explore`/`Today`/`Work` UI ([cognate-workbench/src/capabilities/bundleStore.ts](file:///home/sprime01/projects/cognate-workbench/src/capabilities/bundleStore.ts)) (Modify)
*   **Type / Scope:** Sandboxed Generated Apps & Surface Registration
*   **Proposed Changes:** Add an `app` descriptor schema (`kind: "static-html" | "workflow" | "skill"`) to `bundleStore.ts` / `plugins.ts` within the existing `5 MiB` / `200`-file limits (`execSpawn` remains disabled for untrusted bundles); expose registered apps to Horizon `Explore`/`Today`/`Work` over Connect RPC and render `static-html` entries inside a null-origin `<iframe sandbox="allow-scripts">` with strict CSP (`no-same-origin`) isolated from Horizon auth cookies and tokens.

#### 12. `cognate-workbench/src/experts/state.ts`, `cognate-workbench/src/workbench/safeMode.ts`, `Horizon/src/main.ts`, and New `godspeed doctor` CLI / Boot Recovery Screen (Create / Merge / Modify)
*   **Type / Scope:** `experts.restore`, Outer Safe Mode, Fail-Closed Offline Policy & Diagnostics
*   **Proposed Changes:** Merge `ticket/110-experts-restore` (removing the permanent `state.receipts["seed:v1"]` lock in `state.ts`) and `feat/capability-runtime-t4a` (`safeMode.ts`). Add a pre-store outer recovery shell and `godspeed doctor` command (inspecting `server.sock`, `SO_PEERCRED` UIDs, `workbench.key` permissions, Cognate SDK versions, Tailscale HTTPS origin, and provider keys) that boots even when `DurableStore`, `server.sock`, or provider keys fail. Enforce strict fail-closed `P2/P3` refusal when `server.sock` is unreachable (`P0` inspection/repair only).

#### 13. `sea-rs/crates/sea-forge-server/src/main.rs` and `sxr/sxr-core/src/envelope.rs` / `sxr/sxr-core/src/types.rs` ([sea-rs/crates/sea-forge-server/src/main.rs](file:///home/sprime01/projects/sea-rs/crates/sea-forge-server/src/main.rs)) (Modify)
*   **Type / Scope:** Cross-Process Trace Correlation (`trace_id`, `case_id`, `assignment_id`, `world_ref`)
*   **Proposed Changes:** Remove `.with_current_span(false)` and `.with_span_list(false)` in `sea-forge-server/src/main.rs` and extract/propagate `trace_id` alongside `case_id`, `assignment_id`, and `world_ref` in SFWP/authority logs; add optional `trace_id` and `assignment_id` correlation fields to `sxr-core` observation metadata (`envelope.rs` / `types.rs`) without breaking hash-chain verification on historical records.

#### 14. `Horizon/scripts/ignite.ts`, `Horizon/docs/IGNITION.md`, `sea-rs/packaging/`, `setup-jetson/`, and `homelab/` (Modify / Create)
*   **Type / Scope:** Unified Prebuilt Native Bootstrapper & 3-Step Onboarding
*   **Proposed Changes:** Replace `cargo install realitytrace` and `rustc`/`uv` prerequisites in `ignite.ts` and `IGNITION.md` with prebuilt native binary distribution (`sea-forge`, `sea-forge-server`, `sxr`, `swe-seed` via `.deb`/tarball + `mise`), decouple local single-user Cell bootstrap from `sudo install-sea-forge-gateway.sh` (`Horizon/scripts/gateway-setup.ts`), and replace dual Horizon/Workbench onboarding modals with one unified 3-step setup flow (`<=5` decisions, `<=3 min` active setup).

#### 15. `godspeed-readiness/budgets.yaml`, Retired Tauri/Prototype Directories, and Repo Docs (`sea-rs/AGENTS.md`, `A-actual-state.md`) (Modify / Delete)
*   **Type / Scope:** Benchmark Re-Baselining & Surface Retirement
*   **Proposed Changes:** Re-baseline `BM-RTO` (`20_000 ms`) in `godspeed-readiness/budgets.yaml` against Horizon + Workbench + `sea-forge-server` (updating its `provenance:` field off `apps/godspeed-casework-go`) and verify zero external callers outside `sea-rs`/`godspeed-readiness`. Delete `Horizon/src-tauri/`, `Horizon/scripts/build-sidecar.ts`, `cognate-workbench/src-tauri/`, `gs-term/`, `sea-rs/workbench/`, `sea-rs/apps/godspeed-cognitive-ui/`, and `sea-rs/apps/godspeed-casework-go/` (retaining `crates/sea-forge-case-runner`). Update `sea-rs/AGENTS.md` (`22` -> `25` crates) and `.agents/reports/2026-11-19-cognitiveos-convergence/A-actual-state.md` / `.agents/CURRENT_STATUS.yaml`.

#### 16. Test Suites Across `Horizon`, `cognate-workbench`, `cognate`, `sea-rs`, and `sxr` (Create / Modify)
*   **Type / Scope:** Unit, Integration, Security, and Cold-Install Tests
*   **Proposed Changes:**
    *   `Horizon/test/` & `cognate-workbench/test/`: Add tests for `check-single-cognate.ts` version-mismatch failure, `@godspeed/identity` `device:<id>` persistence across restart, desk passkey first-controller bootstrap, `tailscale serve` HTTPS `rpId` enforcement, Connect RPC sequence-cursor replay, SQLite default Cell store boot/concurrency, `workshop.ts` `CaseContext`/`traceparent` forwarding, `escalate.ts` inherited `BillingReservation` refusal/acceptance, null-origin iframe CSP/origin isolation, and `experts.restore` + outer Safe Mode fault injection (`2` crashes, bad API key, stopped `server.sock`).
    *   `sea-rs/crates/sea-forge-server/tests/` & `sxr/`: Add trace-span propagation and `SO_PEERCRED` negative tests (`wb-agent` cannot forge `on_behalf_of`).

### Verification Plan

*   **Compilation / Build:**
    *   `cargo build --workspace` in `sea-rs` and `sxr`; `bun install --frozen-lockfile` + `bun run typecheck` in `cognate`, `Horizon`, and `cognate-workbench`.
*   **Unit & Contract Tests:**
    *   `just check` and `just test` in `sea-rs`; `cargo test` in `sxr`; `bun test` in `cognate`, `Horizon`, and `cognate-workbench` (including `J-GAUNTLET-escalate.test.ts`, `J-RLM-child-run.test.ts`, `J-HANDOFF-case-context.test.ts`, `J-CAP-safe-boot.test.ts`, and `J-CAP-safemode.test.tsx`).
*   **Static Analysis & Boundary Gates:**
    *   `Horizon`: `check-boundaries.ts`, `check-route-census.ts`, `check-single-cognate.ts` (with exact version check), `check-design-contract-consistency.ts`.
    *   `sea-rs`: `just ci`, `just no-async-kernel`, `just status-check`.
*   **E2E / Integration & Clean-VM Acceptance Gates:**
    *   `sea-rs`: `just proof` (P1–P4b) + `#108` joined proof (`DomainForge -> Horizon -> Workbench -> SEA-Forge -> sxr`).
    *   Clean Ubuntu / WSL2 / Jetson container timed test (no `rustc`/`uv` installed): verify `<=10 min` cold install, `<=3 min` / `<=5` decision setup, `<=60 s` returning launch, `godspeed doctor` pass, and re-baselined `godspeed-readiness` `BM-RTO` benchmark pass.

--------------------------------------------------------------------------------

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
