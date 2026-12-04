# GodSpeed Agent-Native Computing Environment

* **Author:** EGM Synthesizer (6-lens Goldfish brainstorm over Elephant working proposal)
* **Date:** 2026-12-02
* **Mode:** BRAINSTORM (upstream concept brief for Step 3 user refinement prior to `/egm-draft`)
* **Grounding Sources:** [recon-findings.md](file:///home/sprime01/projects/sea-rs/.agents/reports/2026-12-02-godspeed-environment-convergence/recon-findings.md), [elephant-proposal.md](file:///home/sprime01/projects/sea-rs/.agents/reports/2026-12-02-godspeed-environment-convergence/elephant-proposal.md), [design.md](file:///home/sprime01/projects/sea-rs/.agents/reports/2026-11-19-cognitiveos-convergence/design.md), [A-actual-state.md](file:///home/sprime01/projects/sea-rs/.agents/reports/2026-11-19-cognitiveos-convergence/A-actual-state.md), and direct read-only inspection across `~/projects/*`.

---

## Overview

The GodSpeed ecosystem currently spans more than a dozen repositories, four implementation languages (Rust, TypeScript/Bun, Python, Go), five overlapping web or terminal UIs, two separate Tauri desktop wrappers, three WebAuthn/pairing implementations, and multiple incomplete cross-repo handoffs. The target environment is the smallest coherent, portable, identity-bound agent-native workspace built by deleting duplicates and wiring existing mechanisms together rather than building a new platform.

Target operator: a builder or engineer running a single-user or team-isolated environment cell on Linux, Ubuntu WSL2, a Linux server, or Jetson ARM64, steering work from a local desktop browser or a remote phone/laptop over Tailscale and Connect RPC.

After six independent Goldfish reviews (`egm-design`, `egm-codebase-details`, `egm-zoom-out`, `egm-comprehension`, `egm-implementation-readiness`, `egm-structural`), the core conclusion is subtractive and staged:

1. **Keep two user-facing surfaces and one authority daemon:** **Horizon** (default human desk) and **Cognate Workbench** (technical orchestration cockpit), backed by **SEA-Forge** (`sea-forge-server`) for authority, containment, and settlement.
2. **Reject Tauri unification and Unkernel-inside-Tauri from the core baseline:** Both `Horizon` and `cognate-workbench` already carry separate `src-tauri/` wrappers with `linuxdeploy` ELF workarounds, while `sea-rs/workbench` already removed Tauri and `cognate-workbench` already ships a zero-dependency Chromium `--app` launcher. Packaging a `GPL-2.0-only` emulated-`aarch64` Linux Wasm kernel (`unkernel`) inside a WebKitGTK/Tauri wrapper introduces licensing, JSPI, `9p` stale-cache, missing-UDP, and CPU-speed blocks.
3. **Keep Horizon and Workbench OS-isolated in Phase 1 while fixing the real blockers first:** Upgrade stale `0.8.0` Cognate `node_modules` to aligned `0.10.0`/`0.11.0` packages (`Increment 0`), close `CognitiveOS #108` static review items, consolidate all auth/pairing onto `@godspeed/identity`, and preserve `SO_PEERCRED` UID separation between the Horizon human gateway and Workbench agent execution.
4. **Trim the runtime footprint to two core runtimes (Rust binaries + Bun):** Keep `Context_Kernel`, `DomainForge`, `RealityTrace (sxr)`, `SWE_SEED`, and `Gauntlet` as on-demand capabilities/CLIs, and keep `GodSpeed-Agent` (Python ML + NATS), `CEP RFC-0001` Python calibration, `@godspeedai/cep-attestation` (Node `>=22` BBS+), and `Unkernel` out of the core install.

---

## Analysis

### 1. Grounded Reality & Premise Corrections

Six Goldfish checks against disk surfaced critical facts that revise both the recon baseline and the Elephant working proposal:

1. **Both Horizon and Cognate Workbench already have separate Tauri 2 shells, and Workbench already has a browser `--app` launcher:**
   * `[Observed Implementation]` [Horizon/src-tauri/Cargo.toml](file:///home/sprime01/projects/Horizon/src-tauri/Cargo.toml#L5-L24) defines `horizon-desktop` (`tauri = "=2.12.5"`) and uses `flate2` on Linux because `linuxdeploy` fails inspecting compiled Bun sidecars (`Horizon/scripts/build-sidecar.ts:77-83` gzips `horizon-server`). Meanwhile [cognate-workbench/src-tauri/Cargo.toml](file:///home/sprime01/projects/cognate-workbench/src-tauri/Cargo.toml#L15-L24) defines `cognate-workbench-shell` bundling `pg0` and native bindings.
   * `[Observed Implementation]` [cognate-workbench/src-tauri/src/lib.rs](file:///home/sprime01/projects/cognate-workbench/src-tauri/src/lib.rs#L1-L12) exposes zero Tauri IPC to the webview and only opens `http://127.0.0.1:<port>`. Meanwhile [cognate-workbench/src/desktopWindow.ts](file:///home/sprime01/projects/cognate-workbench/src/desktopWindow.ts#L1-L18) already implements `launchAppWindow` using Chrome/Chromium/Edge/Brave `--app` mode with an isolated profile directory (`"No dependency, no webview"`), and [sea-rs/workbench/AGENTS.md](file:///home/sprime01/projects/sea-rs/workbench/AGENTS.md#L5-L12) records that `sea-rs/workbench` already removed Tauri on 2026-10-13.
2. **Collapsing Horizon and Workbench into one OS process breaks `SO_PEERCRED` human-delegation security:**
   * `[Observed Implementation]` [sea-rs/crates/sea-forge-server/src/identity.rs](file:///home/sprime01/projects/sea-rs/crates/sea-forge-server/src/identity.rs#L58-L72) and `:702-715` authenticate `on_behalf_of` human delegation exclusively by checking Unix socket `SO_PEERCRED` UID against the allowlisted gateway UID. [Horizon/scripts/install-sea-forge-gateway.sh](file:///home/sprime01/projects/Horizon/scripts/install-sea-forge-gateway.sh#L1-L46) isolates `godspeed-sea-forge` and `godspeed-horizon` from the user login account where agents execute.
   * `[Observed Implementation]` Conversely, `cognate-workbench` spawns local shells, harnesses, and MCP tools from its own Bun process and maps `"user"` inside runs to `wb-agent:coding` ([cognate-workbench/src/workbench/authoritySelection.ts](file:///home/sprime01/projects/cognate-workbench/src/workbench/authoritySelection.ts#L16-L21)). Merging both into one process/UID lets any agent-triggered execution inside Workbench forge `on_behalf_of` approvals unless all Workbench tool spawning is moved out-of-process to `sea-forge-workload-exec`.
3. **The two phone-remote stacks conflict on privilege, persistence, and TLS:**
   * `[Observed Implementation]` [cognate-workbench/src/remote/mobile.ts](file:///home/sprime01/projects/cognate-workbench/src/remote/mobile.ts#L133-L155) binds paired phone passkeys directly to `this.host.operatorIdentityId` and calls `revokeDevices("remote: restarted")` on every `start()`. [cognate-workbench/src/remote/pairing.ts](file:///home/sprime01/projects/cognate-workbench/src/remote/pairing.ts#L3-L8) stores pairing challenges in memory only.
   * `[Observed Implementation]` [Horizon/src/remote/server.ts](file:///home/sprime01/projects/Horizon/src/remote/server.ts#L37-L64) scopes enrolled phones to `device:<id>` with `remote_controller` permission, but blocks first-phone enrollment when no phone controller already exists ("A first controller needs the desk's own passkey, which this build does not yet provide").
   * `[Observed Implementation]` `cognate-workbench` uses a separate `wbs1.` token store ([cognate-workbench/src/auth/identity.ts](file:///home/sprime01/projects/cognate-workbench/src/auth/identity.ts#L18-L21)) and has zero dependency on `@godspeed/identity` (`idt1.`, marked `"private": true` in [cognate/packages/identity/package.json](file:///home/sprime01/projects/cognate/packages/identity/package.json#L1-L6)). Horizon imports `@godspeed/identity` via `.cognate/vendor/godspeed-identity-0.1.0.tgz` yet still keeps local `src/remote/{webauthn,pairing,cbor}.ts`.
4. **Cognate SDK skew (`0.8.0` installed vs `0.10.0` declared vs `0.11.0` source) and `#108` open findings block wiring:**
   * `[Observed Implementation]` Both `Horizon/package.json` and `cognate-workbench/package.json` declare `@godspeedai/cognate-*` `0.10.0` (updating `A-actual-state.md`'s older `0.9.2` note), while `node_modules/@godspeedai/cognate-runtime-api/package.json` in both repos is `0.8.0` and `cognate/packages/runtime-api/package.json` on `main` is `0.11.0`. [Horizon/scripts/check-single-cognate.ts](file:///home/sprime01/projects/Horizon/scripts/check-single-cognate.ts#L1-L56) checks duplicate copies, not manifest-vs-installed version match.
   * `[Observed Implementation]` [sea-rs/.agents/CURRENT_STATUS.yaml](file:///home/sprime01/projects/sea-rs/.agents/CURRENT_STATUS.yaml) is at rev `305` (`CURRENT_STATUS.md` records `"The new SDK has not been released"`, `8` high static findings on Cognate, `3` high on Workbench, and a pending joined proof).
5. **Horizon and Workbench differ in DurableStore engines and schema validators:**
   * `[Observed Implementation]` `Horizon` uses `@godspeedai/cognate-store-sqlite` and `zod`, whereas `cognate-workbench` uses `@godspeedai/cognate-store-postgres` with bundled `pg0` (`MANIFEST.json` SHA256 check in `src/cli.ts:118-132`) and `ajv`.
6. **Existing integrations and branches contradict parts of the recon summary:**
   * `[Observed Implementation]` `Horizon` already integrates `Context_Kernel` ([Horizon/src/adapters/context-kernel.ts](file:///home/sprime01/projects/Horizon/src/adapters/context-kernel.ts#L1-L36)), `cognate-workbench` already wires `SWE_SEED` (`COGNATE_PROOF_SOURCE=swe_seed` in `src/server.ts:547-550`), and `cognate-workbench` branch `ticket/110-experts-restore` (`ae43820`) already implements `experts.restore`.
   * `[Observed Implementation]` `sea-rs/apps/godspeed-casework-go` is not completely unreferenced: [godspeed-readiness/budgets.yaml](file:///home/sprime01/projects/godspeed-readiness/budgets.yaml#L6-L12) inherits `BM-RTO` (`rto.first_success_ms.max: 20000`) from `apps/godspeed-casework-go/internal/loadtest/budgets_test.go`, and `crates/sea-forge-case-runner` is a live `sea-rs` workspace crate used in `justfile` and `scripts/openshell/live-proof.sh` (must stay).
   * `[Observed Implementation]` `sea-rs/Cargo.toml` lists 25 workspace crates (versus 22 noted in `sea-rs/AGENTS.md:26`), and [sea-rs/LICENSE](file:///home/sprime01/projects/sea-rs/LICENSE#L1-L15) is source-available (`SEA-Forge Sustainable Use License`), creating licensing constraints if bundled with `GPL-2.0-only` `unkernel.wasm`.
7. **Current cold install and trace correlation violate the owner's targets:**
   * `[Observed Implementation]` [Horizon/docs/IGNITION.md](file:///home/sprime01/projects/Horizon/docs/IGNITION.md#L5-L125) documents a ~20-minute cold setup compiling `realitytrace` via `cargo install`, requiring `rustc`, `bun`, `uv`, `just`, `gh` private repo access, and `sudo install-sea-forge-gateway.sh`. [Horizon/scripts/ignite.ts](file:///home/sprime01/projects/Horizon/scripts/ignite.ts#L82-L83) hard-exits on non-Linux.
   * `[Observed Implementation]` End-to-end distributed tracing (`traceparent`) across Horizon -> Workbench -> Cognate -> `sea-forge-server` -> `sxr` is absent; `sea-forge-server` sets `.with_current_span(false)` and `.with_span_list(false)` ([sea-rs/crates/sea-forge-server/src/main.rs](file:///home/sprime01/projects/sea-rs/crates/sea-forge-server/src/main.rs#L29-L37)).

---

### 2. Canonical Entity & Ownership Model

To remove the eight-noun overlap observed across `Horizon`, `cognate-workbench`, and `elephant-proposal.md`, the converged environment freezes one operator-facing vocabulary:

| Term | Canonical Meaning | Storage & Authority Owner | Boundary Rule |
|---|---|---|---|
| **Cell** | Isolated host/trust boundary holding policy, `server.sock`, ledger, and local store (e.g., `~/.local/share/godspeed/cells/<name>`). | `sea-forge-server` (authority) + local store | Never shares secrets, `server.sock`, or authority tokens across Cells. |
| **Environment** | Client-side endpoint record pointing to a local or remote Cell over Tailscale/Connect RPC (`environments.toml`). | Operator client config (`~/.config/godspeed/`) | Purely connection metadata + device credentials; holds no Cell policy. |
| **World** | Pinned `.sea` semantic rulebook governing a Cell (`world:<name>@sha256:<64hex>`). | `DomainForge` (author) + `sea-forge-server` (registry) | Referenced via `scope.world_ref`; replaces Workbench manifest-only `worldHash`. |
| **Project** | A code repository or working directory attached to a Cell. | Filesystem + Cell registry | Replaces the "directory" meaning of Workspace. |
| **Case** | Primary human work objective, decisions, plan items, and settlement lineage. | `Horizon` / `sea-forge-server` | Horizon `/workspace` route is renamed to `/desk` so "Workspace" has one or zero meanings. |
| **Session** | Interactive conversation thread inside a Case/Project (`agent.coding` or `expert.converse`). | `Cognate` / `Workbench` | Carries optional `CaseContext` (`caseId`, `worldRef`). |
| **Assignment** | Bounded Expert or Team execution unit dispatched from a Case or Orchestrator (`assign:<caseId>:<stepId>`). | `Cognate Workbench` (`src/experts/`) | Only recursion identity (`rlm.invoke` / child delegation binds to Assignment). |

---

### 3. Component & Boundary Disposition Matrix

| Component | Local Path / Ref | Disposition | Runtime / Language | Auth / Authority Owner | Blocking Gap / Action |
|---|---|---|---|---|---|
| **SEA-Forge** | `~/projects/sea-rs` (`CURRENT_STATUS` rev 305) | **Keep (Core Daemon)** | Rust (`sea-forge-server`, `sea-forge-sandbox`, `sea-forge-case-runner`) | Authority, `SO_PEERCRED`, settlement, `server.sock` | Close `#108` joined proof; enable span logging (`with_current_span(true)`); add single-user prebuilt installer alongside `#118` gateway mode. |
| **Horizon** | `~/projects/Horizon` (`main@cdf8066`) | **Keep (Default Desk UI)** | Bun `1.4.0` + React 19 | `@godspeed/identity` + `P0-P3/PX` manifest + `on_behalf_of` | Upgrade `0.8.0 -> 0.11.0`; delete `src/remote/{webauthn,pairing,cbor}.ts`; pass `Caller` + `CaseContext` to Workbench; retire `src-tauri/` & `build-sidecar.ts`. |
| **Cognate SDK** | `~/projects/cognate` (`main@86fb45d1`, `0.11.0`) | **Keep (Core Runtime Lib)** | Bun / TS (`46` packages) | `@godspeed/identity` + `SeaForgeAuthority` | Clear `8` high static findings (`#108`); un-privatize/publish `@godspeed/identity`; align release with Horizon & Workbench. |
| **Cognate Workbench** | `~/projects/cognate-workbench` (`main@eab0dc2`) | **Keep (Cockpit & Expert Engine)** | Bun `1.4.0` + React 19 + Astryx | Migrates from `wbs1.` / in-memory remote to `@godspeed/identity` | Upgrade `0.8.0 -> 0.11.0`; clear `3` high findings (`#108`); merge `ticket/110-experts-restore` & `feat/capability-runtime-t4a`; retire `src-tauri/` & `pg0` default; resolve `#122`. |
| **DomainForge** | `~/projects/domainforge` (`main`, `0.23.0`) | **Keep (On-Demand CLI)** | Rust / Python | None (emits `.sea` + CEP `world_ref`) | Update stale CEP commit pin (`ae9b73b` noted in `A-actual-state.md:148`). |
| **RealityTrace (`sxr`)** | `~/projects/sxr` (`main`) | **Keep (On-Demand CLI/Lib)** | Rust (`sxr`, `sxr-ledger`) | None (corroborated ledger) | Prebuild binary for installers; add trace/correlation ID field to observation metadata. |
| **CEP** | `~/projects/cep` (`main` + `origin/rfc/capability-calibration`) | **Keep Schemas; Defer BBS/Python** | JSON Schemas (`1.0.0`) | None (RFC-0001 grants no authority) | Keep 7 profiles + `world-transition.v1`. Exclude Node `>=22` `@digitalbazaar/bbs-signatures` and Python `scipy` calibration from core install. |
| **Gauntlet** | `~/projects/gauntlet` (`main`) | **Optional On-Demand CLI (Resolve `#122`)** | Rust + TS | Own invocation frozen reference only | Resolve conflict between `cognitiveos/122-drop-gauntlet` and `case.escalate -> gauntlet run`; unify `BillingReservation` ceiling before spawn. |
| **Context_Kernel** | `~/projects/Context_Kernel` (21 crates) | **Optional CLI/MCP Only (Do Not Run as Daemon)** | Rust | None | Already called via `Horizon/src/adapters/context-kernel.ts`; do not mandate as a persistent background server. |
| **SWE_SEED** | `~/projects/SWE_SEED` | **Keep Rust CLI On-Demand** | Rust (`swe-seed`) | None | Already wired via `COGNATE_PROOF_SOURCE=swe_seed`; keep Python `baml-py` package out of core install. |
| **GodSpeed-Agent** | `~/projects/godspeed_agent` | **Exclude from Core Runtime** | Python `>=3.11` (`numpy`/`pandas`/`lightgbm` + NATS) | None | Do not install Python ML + NATS stack in user environments; fold any needed scoring into Cognate TS `cognitive-*` packages. |
| **Tauri Shells** | `Horizon/src-tauri`, `cognate-workbench/src-tauri` | **Retire (Proposed Deletion)** | Rust + Tauri 2 (`WebKitGTK`) | None | Replace with `browser-over-daemon` + `cognate-workbench/src/desktopWindow.ts` (`--app` Chromium launcher) or installable PWA. |
| **Unkernel** | `github.com/pithings/unkernel` | **Reject from Tauri/Core; Optional External Plugin** | Wasm (`GPL-2.0-only` Linux + MIT SDK + JSPI) | JS `policyBackend` | Never bundle in Tauri or `sea-rs` installers; if evaluated later, run strictly as an optional Node/Bun ephemeral sandbox with `9p` off settlement paths. |
| **Retired Surfaces** | `gs-term`, `sea-rs/workbench`, `godspeed-cognitive-ui`, `godspeed-casework-go` | **Retire / Archive** | TS / React / Go `1.27` | N/A | Re-baseline `godspeed-readiness/budgets.yaml` (`BM-RTO`) off `godspeed-casework-go` before deletion. Keep `crates/sea-forge-case-runner`. |
| **Infra / Bootstrap** | `homelab`, `setup-jetson`, `godspeed-readiness`, `ignite.ts` | **Converge Installer** | `mise` + native `.deb`/tarball + Ansible/Tailscale | Service account `#118` / local user cell | Unify on prebuilt native packages + `mise` (drop `devbox`, `cargo install`, and `node=22.22.2` pin in `setup-jetson` unless needed). |

---

### 4. Prioritized Risks & Goldfish Objections (Blockers -> Majors -> Nits)

#### Blockers

1. **SDK Skew (`0.8.0` installed vs `0.10.0` declared vs `0.11.0` source) & Unclosed `#108` Review Items**
   * `[Observed Implementation]` `Horizon/package.json` and `cognate-workbench/package.json` declare `0.10.0`, installed `node_modules/@godspeedai/cognate-*` are `0.8.0`, `cognate` `main` is `0.11.0`, `@godspeed/identity` is `"private": true`, and `CURRENT_STATUS.md` (rev 305) reports `8` high findings on Cognate, `3` high on Workbench, and an open joined proof. `Horizon/scripts/check-single-cognate.ts` does not catch version mismatches against `package.json`.
   * *Requirement:* Gate all convergence implementation on `Increment 0`: close `#108`, publish/vendor aligned `0.11.0` Cognate packages + `@godspeed/identity`, refresh both consumers, and strengthen `check-single-cognate.ts` to assert exact version match.
2. **Process-Collapse vs `SO_PEERCRED` Authority Separation & Store Mismatch**
   * `[Observed Implementation]` `sea-forge-server/src/identity.rs:58-72,702-715` enforces `on_behalf_of` via `SO_PEERCRED` UID, while `Horizon/scripts/install-sea-forge-gateway.sh` isolates the gateway UID from the user UID. `Horizon` uses `cognate-store-sqlite` + `zod` + `P0-P3/PX`, whereas `cognate-workbench` uses `cognate-store-postgres` + `pg0` + `ajv`, and `Horizon/src/adapters/workshop.ts:68,174` drops `Caller` and `CaseContext`.
   * *Requirement:* Do not merge Horizon and Workbench into one OS UID unless Workbench outsources all shell/MCP/bundle spawning to `sea-forge-workload-exec`. Keep them OS-isolated in Phase 1, upgrade `expert.converse` to carry authenticated `Caller` + `CaseContext` + `assertedBy`, and decide explicitly whether Phase 2 converges onto SQLite everywhere (dropping `pg0` default).
3. **Triplicated Phone-Remote Auth With Privilege Escalation, Wipe-on-Restart, and Deadlocks**
   * `[Observed Implementation]` `cognate-workbench/src/remote/mobile.ts:133-155` binds phones to `operatorIdentityId` and revokes all devices on every restart; `pairing.ts` is memory-only; `auth/identity.ts` duplicates `@godspeed/identity` with `wbs1.`; `Horizon/src/remote/server.ts:42-64` restricts devices to `device:<id>` (`remote_controller`) yet deadlocks first-device enrollment; both bind `127.0.0.1` with strict `Host`/`Origin` checks.
   * *Requirement:* Delete `src/remote/{webauthn,pairing,cbor}.ts` in both repos and `cognate-workbench/src/auth/identity.ts`; migrate both to `@godspeed/identity` (`idt1.`); enforce Horizon's scoped `device:<id>` principal (never root `operatorIdentityId`); add local desk passkey enrollment; and require `tailscale serve` MagicDNS HTTPS for valid WebAuthn `rpId` and `__Host-` cookies.
4. **Unkernel-Inside-Tauri Fails on Licensing, WebKitGTK JSPI, `9p` Stale Reads, Missing UDP, and CPU Speed**
   * `[Observed Implementation]` `cognate-workbench/src-tauri/tauri.conf.json:12` sets CSP `script-src 'self'` with no COOP/COEP headers; `Horizon/src-tauri/Cargo.toml` and `cognate-workbench/src-tauri` already hit `linuxdeploy`/Bun sidecar friction; `sea-rs/LICENSE` is source-available Sustainable Use License.
   * `[Declared Intent]` / `[Unverified/Proposed]` `pithings/unkernel` (not on disk locally) uses a `GPL-2.0-only` Linux 7.x kernel Wasm image, emulated `aarch64` (`~250-300 MIPS` interpreted), fixed `1000ms` `9p` metadata cache, `wispBackend` without UDP or TCP half-close, and Node `>=24` JSPI (`WebAssembly.Suspending`) untested in WebKitGTK.
   * *Requirement:* Drop Unkernel-inside-Tauri and drop unified Tauri packaging. Use native Linux/WSL2/Jetson packages + system browser/PWA (or `desktopWindow.ts` `--app` mode). Keep Unkernel strictly external and optional under Node/Bun if evaluated later.
5. **No "Bounded Offline Grants" Exist for Unreachable SEA-Forge — Caching `P2/P3` Grants Creates an Authority Bypass**
   * `[Observed Implementation]` Zero offline-grant primitives exist in `sea-forge-server` or `sea-forge-authority`; `cep_authority.rs:95-102` and `authoritySelection.ts:68-69` explicitly re-verify policy and `.sea` digests on every call so stale grants are never honored.
   * *Requirement:* Reject offline cached `P2/P3` approvals. When `server.sock` is unreachable, fail closed on all consequential actions and allow only `P0` read-only inspection, safe-mode repair, and diagnostics.
6. **Onboarding Targets (`<=10 min` Cold Install, `<=3 min` Setup, `<=5` Decisions) Contradicted by Current Reality**
   * `[Observed Implementation]` `Horizon/docs/IGNITION.md` requires ~20 min, `rustc`/`bun`/`uv`/`just`/`gh`, `cargo install realitytrace`, and `sudo install-sea-forge-gateway.sh`; `ignite.ts:82` hard-fails on non-Linux; `cognate-workbench` adds `pg0` startup and two modal dismissals (`notice`, `apikey`).
   * *Requirement:* Ship prebuilt native binaries (`sea-forge`, `sea-forge-server`, `sxr`) in one package with zero compiler prerequisites, replace dual UI onboarding with one 3-step setup flow, and separate local single-user setup (`<=10 min`) from privileged Linux gateway setup (`sudo useradd`).
7. **Zero End-to-End Trace Correlation Across Five Hops**
   * `[Observed Implementation]` `workshop.ts:174` sends no `traceparent`; `sea-forge-server/src/main.rs:29-37` drops span context (`with_current_span(false)`); `cognate-workbench/src/server.ts` logs unstructured `console.warn`; `sxr` has no tracing spans.
   * *Requirement:* Propagate one `(trace_id, case_id, assignment_id, world_ref)` tuple across all Connect/SFWP/SXR boundaries and unify triage under one `godspeed doctor` command.

#### Majors

8. **Eight Overlapping Container Nouns (`Case`, `Project`, `Assignment`, `Session`, `Workspace`, `Environment`, `Cell`, `World`)** — Freeze the canonical noun table in §2 and rename Horizon's `/workspace` route to `/desk`.
9. **Generated Apps Exceed `bundleStore.ts` Limits & Risk Origin-Shared XSS** — `[Observed Implementation]` `bundleStore.ts:15-20` caps bundles at `5 MiB` / `200` files and `main` refuses executables (`execSpawn.ts` is unmerged on `feat/capability-runtime-t4a`). Hosting generated apps on Horizon's origin exposes cookies/tokens. Restrict baseline generated apps to sandboxed null-origin static HTML/JS (`<=5 MiB`) or declarative workflows/skills; defer per-app Bun servers until out-of-process `sea-forge-workload-exec` containment is wired.
10. **Gauntlet Contradiction (`#122` Dropped vs `case.escalate`) & Unbounded Token Spend** — `[Observed Implementation]` `cognitiveos/122-drop-gauntlet` removed `src/capabilities/escalate.ts` while `ticket/112-workbench-rlm` and `design.md` keep it; `cognate-workbench/src/experts/billing.ts` reserves pre-dispatch ceilings for local Expert calls, not external `rlm.invoke` / `gauntlet run`. Resolve `#122` explicitly and require inherited parent `BillingReservation` ceilings on any escalated run.
11. **`seed:v1` Lock & Single-Layer `safeMode.ts` Cannot Recover Broken Startup/Auth/Teams** — `[Observed Implementation]` `state.ts:57-59` locks `seedExperts` permanently; `safeMode.ts` on `feat/capability-runtime-t4a` requires `DurableStore` and only disables extensions. Merge `ticket/110-experts-restore` + `feat/capability-runtime-t4a`, and add an outer boot/CLI recovery screen that works when `pg0`, `server.sock`, or provider keys fail.
12. **Polyglot Runtime Bloat (`GodSpeed-Agent` Python/NATS, `Context_Kernel` 21 Crates, `cep-attestation` Node `>=22` BBS+)** — Exclude Python ML + NATS (`godspeed_agent`), Node `>=22` BBS+ (`attestation/`), and `scipy` calibration from core installs; keep `Context_Kernel` and `SWE_SEED` strictly as on-demand Rust CLIs already wired by Horizon/Workbench.
13. **Retiring `godspeed-casework-go` Breaks `godspeed-readiness/budgets.yaml` Provenance** — `[Observed Implementation]` `BM-RTO` (`20_000 ms`) points to `apps/godspeed-casework-go/internal/loadtest/budgets_test.go`. Re-baseline `BM-RTO` against Horizon + Workbench + `sea-forge-server` before deleting `godspeed-casework-go`. Keep `crates/sea-forge-case-runner`.
14. **Connect RPC Over Tailscale DERP Lacks Replay Cursors & `wispBackend` Lacks Half-Close** — `[Observed Implementation]` `workshop.ts:112` times out at `15_000 ms` with `maybe_done: true`; `[Declared Intent]` Unkernel `wispBackend` lacks TCP half-close. Add sequence cursors/idempotency tokens on remote Connect RPC streams before relying on Tailscale mobile/cross-machine steering.

#### Nits

15. **Frontend & Validator Stack Skew (`zod 4` + `react 19.3.1` vs `ajv 8` + `react 19.3.0`)** — Pin shared UI/Bun types if sharing workspace packages; evaluate dropping `@opentui/react` from Horizon if browser + plain CLI suffice.
16. **Recon Baseline Drift** — Update baseline docs (`A-actual-state.md` `0.9.2` -> `0.10.0`; `recon-findings.md` rev `304` -> `305`; `sea-rs/AGENTS.md` `22` -> `25` crates; record existing `Horizon/src-tauri/`, `Context_Kernel`, `SWE_SEED`, and `ticket/110-experts-restore` implementations).

---

### 5. Acceptance Journeys (A–I) Gap Matrix

| ID | Operator Journey | Observed State on Disk | Missing Wiring / Blockers | Negative Failure Case (Must Fail Closed) | Target Verification Gate |
|---|---|---|---|---|---|
| **A** | **Cold Install & First Task** (`<=10 min` install, `<=3 min` setup, `<=5` decisions, `<=60s` launch) | `IGNITION.md` takes ~20 min compiling `realitytrace`; `ignite.ts` Linux-only; `pg0` + dual UI onboarding modals. | Prebuilt native binaries, single installer (`mise` + `.deb`/tarball), unified 3-step setup wizard, separate privileged gateway mode. | Missing `server.yaml` in governed mode refuses silent fallback; non-Linux host refuses local `ignite` clearly. | Timed clean-VM/WSL2 install + launch test without `rustc`/`uv`. |
| **B** | **Daily Desk & Case Steering (`Horizon`)** | 5 desk views (`Today`, `Conversation`, `Explore`, `Decide`, `Work`), `P0-P3/PX`, `Context_Kernel` adapter, `0.8.0` `node_modules`. | Rename `/workspace` -> `/desk`; align Cognate `0.11.0`; propagate `CaseContext` (`world_ref`) and `trace_id`. | Uncatalogued route fails closed as `PX`; missing `server.sock` blocks `P2/P3`. | `Horizon` boundary gates (`check-boundaries.ts`, `check-single-cognate.ts` v2) + desk E2E. |
| **C** | **Expert/Team Orchestration & Escalation (`Workbench` / `Gauntlet`)** | `assertTeamInvariant` + authority intersection + `BillingReservation` + `SWE_SEED` work; `#122` dropped Gauntlet; `ticket/112-workbench-rlm` unmerged. | Resolve `#122` vs `case.escalate`; forward `Caller` + `CaseContext` in `expert.converse`; pass billing ceiling to `gauntlet run`. | Escalated run with unknown pricing or exhausted ceiling refuses dispatch; Gauntlet cannot mark a case settled. | `#108` joined proof + `BillingReservation` negative test + frozen-ref tamper test. |
| **D** | **Governed Authority, Evidence & Settlement (`SEA-Forge` + `sxr`)** | `SO_PEERCRED` + `on_behalf_of`, 11 evidence checks, `sxr` corroboration exist; no CEP envelope crosses into Workbench/Horizon yet. | Close `#108` static findings; carry `world_ref` end-to-end; enable `sea-forge-server` span logging. | Altered `.sea` file or uncorroborated evidence fails settlement; agent UID cannot forge `on_behalf_of`. | `just proof` + `just ci` + cross-repo `DomainForge -> SEA-Forge -> sxr` fixture. |
| **E** | **Generated Applications Lifecycle** | `bundleStore.ts` (`5 MiB` / `200` files) exists; `main` refuses executables (`execSpawn.ts` on unmerged `t4a`); no Horizon app surface. | Merge `t4a` if executables needed; null-origin iframe sandbox for HTML/JS; `Explore`/`Work`/`Decide` split. | Generated app attempting cookie/origin read or `server.sock` access is blocked; oversized bundle rejected. | Sandbox origin-isolation + CSP + size-limit test. |
| **F** | **Cross-Device Steering & Phone Pairing (`Connect` + `Tailscale`)** | Two duplicate remote stacks; Workbench binds phones to `operatorIdentityId` & wipes on restart; Horizon deadlocks first phone; raw `127.0.0.1` binding. | Consolidate on `@godspeed/identity`; enforce `device:<id>` scope; desktop passkey bootstrap; `tailscale serve` TLS + Connect replay cursors. | Restart or lost phone cannot lock out desk recovery; raw HTTP non-loopback pairing fails closed; un-resumed stream reports explicit state. | Multi-device pairing persistence + `tailscale serve` WebAuthn origin test. |
| **G** | **Safe Mode, `experts.restore`, Auth & Offline Recovery** | `ticket/110-experts-restore` exists on branch; `safeMode.ts` on unmerged `t4a` (extensions only); zero offline grants in `sea-rs`. | Merge `ticket/110` + `t4a`; build outer boot/doctor UI independent of `pg0`/`server.sock`; drop offline `P2/P3` grant idea. | Broken extension, missing provider key, or down `sea-forge-server` boots diagnostic UI while locking `P2/P3` writes; `experts.restore` preserves custom Experts. | Fault-injected boot (`2` crashes, invalid key, stopped `server.sock`) + `experts.restore` test. |
| **H** | **Portable Linux / WSL2 / Jetson / Optional Unkernel** | `sea-rs` `.deb`/tarball (`amd64`/`arm64` GLIBC <= 2.35) + `setup-jetson` + `homelab` exist; `unkernel` not installed locally. | Unified `mise` + native package bootstrap; explicit WSL2/remote-cell story for macOS/Windows; optional external Node/Bun Unkernel spike only if needed. | Unkernel `9p` mount disallowed on settlement/evidence paths; non-Linux host refuses native `sea-forge` jail cleanly. | Clean Ubuntu/WSL2/Jetson container bootstrap verification. |
| **I** | **Retirement & Dependency Hygiene** | `gs-term`, `sea-rs/workbench`, `godspeed-cognitive-ui`, `godspeed-casework-go`, dual `src-tauri/`, dual `src/remote/` still present; `BM-RTO` uses `casework-go`. | Re-baseline `godspeed-readiness` `BM-RTO`; archive/delete retired surfaces and duplicate auth/Tauri code; keep `sea-forge-case-runner`. | `check-single-cognate.ts` fails on any version skew or duplicate package; `check-boundaries.ts` blocks unauthorized socket imports. | `just check` + `Horizon` boundary gates + `godspeed-readiness` benchmark pass. |

---

### 6. Disagreements & Open Tensions Across Reviewers

1. **One Bun Process vs Two OS-Isolated Bun Processes (Goldfish vs Goldfish & Elephant):**
   * `egm-zoom-out` and `egm-comprehension` recommend collapsing Horizon and Cognate Workbench into **one converged Bun runtime** over SQLite (dropping `pg0`, `workshop.ts` bearer keys, and dual ports).
   * `egm-design`, `egm-codebase-details`, `egm-implementation-readiness`, and `egm-structural` warn against an immediate single-process merge because: (a) Horizon holds `godspeed-horizon` `SO_PEERCRED` delegation standing that Workbench's agent-spawning runtime must not inherit unless all spawning moves to `sea-forge-workload-exec`, (b) they use conflicting stores (`sqlite` vs `postgres`/`pg0`) and validators (`zod` vs `ajv`), and (c) Horizon's `check-boundaries.ts` and `0.8.0` -> `0.11.0` upgrade are not yet settled.
   * **Synthesis for Step 3:** Treat two OS-isolated Connect services sharing `@godspeed/identity` and `0.11.0` SDK as the safe Phase 1 cutover, and decide in Step 3 whether Phase 2 collapses them into one Bun daemon (with `sea-forge-workload-exec` handling all agent execution out-of-process and SQLite replacing `pg0`).
2. **Unified Tauri Shell & Unkernel-Inside-Tauri (All 6 Goldfishes vs Owner Preferences):**
   * All 6 Goldfishes independently challenge both owner preferences: drop Tauri unification (use system browser/PWA + `desktopWindow.ts` `--app` mode) and reject embedding `GPL-2.0-only` emulated-`aarch64` `unkernel` inside Tauri.
3. **"Bounded Offline Grants" When SEA-Forge Is Unreachable (Design/Impl/Structural vs Owner Preference):**
   * `egm-design` and `egm-implementation-readiness` reject cached `P2/P3` offline grants as an authority/revocation bypass, recommending strict fail-closed `P2/P3` with `P0` local repair/diagnostics (or running a local single-writer `sea-forge-server` cell directly on the laptop).
4. **Gauntlet Escalation vs `#122` Removal & `rlm.*` Timing:**
   * `egm-zoom-out` recommends cutting `rlm.*` and keeping `gauntlet run` solely as an operator CLI until core plumbing works; `egm-codebase-details` and `egm-comprehension` require an explicit decision resolving `cognitiveos/122-drop-gauntlet` vs `ticket/112-workbench-rlm` / `case.escalate`.
5. **Generated Apps Scope:**
   * `egm-zoom-out`, `egm-codebase-details`, and `egm-design` push back against per-app "Bun web app + store" lifecycles inside `bundleStore.ts` (`5 MiB` cap), restricting baseline generated apps to sandboxed null-origin static HTML/JS or workflows/skills.

---

### 7. Verified vs. Unverified Claims Register

* **Verified (`[Observed Implementation]` on disk during 2026-12-02 review):**
  * `Horizon` (`main@cdf8066`) and `cognate-workbench` (`main@eab0dc2`) declare `@godspeedai/cognate-*` `0.10.0` while `node_modules` holds `0.8.0`; `cognate` `main` (`86fb45d1`) is `0.11.0` with `"private": true` on `@godspeed/identity`.
  * `sea-rs` `CURRENT_STATUS.yaml` rev `305` (`8` high Cognate, `3` high Workbench static findings, open joined proof), `25` crates in `Cargo.toml`, `SEA-Forge Sustainable Use License` in `LICENSE`, `SO_PEERCRED` 5-point delegation in `sea-forge-server/src/identity.rs:58-72,702-715`, `with_current_span(false)` in `main.rs:29-37`, zero `offline` grant code in `sea-forge-server`/`sea-forge-authority`.
  * Separate `Horizon/src-tauri/` (`tauri = "=2.12.5"`, `flate2` gzipped sidecar) and `cognate-workbench/src-tauri/` (zero Tauri IPC, wraps loopback HTTP), plus `cognate-workbench/src/desktopWindow.ts` `--app` launcher and `sea-rs/workbench/AGENTS.md` Tauri deletion record.
  * Duplicate `src/remote/{webauthn,cbor,pairing}.ts` in Horizon and Workbench; `cognate-workbench/src/remote/mobile.ts:133-155` binding to `operatorIdentityId` + `revokeDevices("remote: restarted")`; `Horizon/src/remote/server.ts:37-64` `device:<id>` scope + first-controller deadlock; `cognate-workbench/src/auth/identity.ts` `wbs1.` store.
  * `Horizon` uses `cognate-store-sqlite` + `zod` + `Context_Kernel` adapter (`src/adapters/context-kernel.ts`); `cognate-workbench` uses `cognate-store-postgres` + `pg0` + `ajv` + `SWE_SEED` (`COGNATE_PROOF_SOURCE=swe_seed`), `bundleStore.ts` `5 MiB`/`200` file caps, `seed:v1` lock in `state.ts:57-59`, `ticket/110-experts-restore`, `feat/capability-runtime-t4a` (`safeMode.ts`), and `cognitiveos/122-drop-gauntlet`.
  * `cep` `origin/rfc/capability-calibration` adds Python `numpy`/`scipy` + private Node `>=22` `@digitalbazaar/bbs-signatures@3.0.0`; `godspeed_agent` pulls `numpy`/`pandas`/`datasets`/`lightgbm` + NATS; `Context_Kernel` is 21 Rust crates; `godspeed-readiness/budgets.yaml` `BM-RTO` references `apps/godspeed-casework-go`.
* **Unverified (`[Unverified/Proposed]` — requires spike or execution before `/egm-draft`):**
  * `github.com/pithings/unkernel` source, license files, MIPS/JIT benchmarks, `9p` `metatimeout=1000`, `wispBackend` limits, WebKitGTK JSPI/COOP-COEP behavior, and Bun `1.4.0` `WebAssembly.Suspending` compatibility (`unkernel` is not present on disk locally).
  * Runtime behavior and test breakage when upgrading Horizon and Workbench `node_modules` from `0.8.0` to `0.10.0`/`0.11.0`.
  * Tailscale Serve / MagicDNS HTTPS `rpId` behavior across Linux, WSL2, Jetson ARM64, and mobile WebAuthn browsers.
  * External scripts outside `sea-rs/` and `godspeed-readiness/` that might invoke `godspeed-casework-go` or `gs-term`.

---

## Goals vs. Non-Goals

### In-Scope Goals
* Converge daily human and technical UX onto two browser-served surfaces (**Horizon** `/desk` + **Cognate Workbench** `/workbench`) backed by **SEA-Forge** (`sea-forge-server`) and prebuilt on-demand Rust CLIs (`DomainForge`, `sxr`, `SWE_SEED`, optional `Context_Kernel` / `Gauntlet`).
* Enforce one identity core (`@godspeed/identity`), scoped `device:<id>` remote controllers, persisted pairing state, and `SO_PEERCRED` / explicit `Caller` + `CaseContext` propagation end-to-end.
* Eliminate duplicated remote auth stacks, stale `0.8.0` Cognate SDK skew, retired console prototypes (`gs-term`, `sea-rs/workbench`, `godspeed-cognitive-ui`, `godspeed-casework-go`), and dual Tauri wrappers.
* Provide a prebuilt Linux/WSL2/Jetson native bootstrap (`mise` + `.deb`/tarball) plus a unified graphical/CLI Safe Mode (`experts.restore`, extension quarantine, provider re-auth, and fail-closed `P0` SEA-Forge diagnostics).
* Add cross-process trace correlation (`trace_id`, `case_id`, `assignment_id`, `world_ref`) and a unified `godspeed doctor` command.

### Out-of-Scope Non-Goals
* No new unified Tauri 2 shell and no `GPL-2.0-only` `unkernel.wasm` inside desktop installers or core Linux packages.
* No cached offline `P2/P3` authority grants when `sea-forge-server` is unreachable.
* No Python ML + NATS (`godspeed_agent`), Python `scipy` calibration, or Node `>=22` BBS+ (`@godspeedai/cep-attestation`) inside the default core runtime install.
* No per-app Bun web server / database runtime inside `bundleStore.ts` in the baseline (sandboxed static HTML/JS + workflows/skills only).
* No cross-cell distributed CRDT state replication; client deployments remain isolated cells accessed via Connect RPC over Tailscale.

---

## Alternatives Weighed

| Decision Area | Option Chosen / Preferred by Review | Alternative Rejected / Deferred | Reason for Challenge or Rejection |
|---|---|---|---|
| **Desktop Packaging** | **Daemon + System Browser / PWA / Chromium `--app` (`desktopWindow.ts`)** | Unified Tauri 2 shell merging `Horizon/src-tauri` + `cognate-workbench/src-tauri` | `sea-rs/workbench` already removed Tauri; `cognate-workbench/src-tauri` exposes zero IPC; `Horizon` already needed `flate2` gzip hacks for `linuxdeploy`; WebKitGTK adds WebAuthn/JSPI risk. |
| **Portable Substrate** | **Native Linux / WSL2 / Jetson `.deb`/tarball + `mise` (remote Tailscale cells for macOS/Windows)** | Unkernel-inside-Tauri (Option B) or core Unkernel dependency | `GPL-2.0-only` kernel + `sea-rs` source-available license friction, emulated `aarch64` CPU (~250–300 MIPS), no CUDA/raw `/dev`, `1000ms` `9p` stale cache, missing UDP/half-close, WebKitGTK JSPI risk. Optional external Node/Bun sandbox only. |
| **Horizon vs Workbench Process Split** | **Phase 1: Two OS-isolated Connect services (`Caller` + `CaseContext` forwarded); evaluate Phase 2 collapse after `workload-exec` extraction** | Immediate collapse into one Bun process & one SQLite/Postgres store | Merging into one OS UID lets Workbench-spawned agents inherit Horizon's `SO_PEERCRED` gateway standing; incompatible stores (`sqlite` vs `pg0`) and validators (`zod` vs `ajv`); breaks Horizon `check-boundaries.ts`. |
| **Offline SEA-Forge Behavior** | **Fail closed on `P2/P3`; `P0` diagnostics + Safe Mode + optional local single-writer Cell** | Cached "bounded offline grants" for `P2/P3` | Zero offline grant schema exists in `sea-rs`; cached grants bypass revocation and `.sea` digest checks (`cep_authority.rs`). |
| **Local Database Engine** | **Converge personal Cells onto SQLite (`pg0` optional/server-only)** | Mandatory bundled `pg0` PostgreSQL for every local install | Bundled `pg0` adds startup latency, lockfiles, SHA256 manifest overhead, and split-brain state beside Horizon's SQLite store. |
| **Generated Apps** | **Sandboxed null-origin static HTML/JS (`<= 5 MiB`) + declarative workflows/skills** | Full per-app Bun server + store inside `bundleStore.ts` | `bundleStore.ts` enforces `5 MiB` / `200` files; `main` refuses executables; same-origin serving leaks cookies/WebAuthn/Connect tokens. |
| **Intelligence & Attestation Extras** | **Core Rust + Bun only; `Context_Kernel` / `SWE_SEED` on-demand CLIs; defer `godspeed_agent` & BBS+** | Bundling Python ML/NATS (`godspeed_agent`), `scipy`, Node `>=22` BBS+ | Adds 3 extra language/crypto stacks and NATS for zero Phase 1 single-cell operator utility; RFC-0001 grants no authority. |

---

## Key Decisions & Staging for Next Steps

### Decisions Required from User in Step 3 Refinement
1. **Desktop Wrapper:** Confirm dropping `Horizon/src-tauri` and `cognate-workbench/src-tauri` in favor of daemon + browser/PWA + `desktopWindow.ts` (`--app` mode), or justify why a native Tauri binary is still mandatory.
2. **Unkernel Scope:** Confirm rejecting Unkernel from Tauri and core installers (keeping only native Linux/WSL2/Jetson bootstrap, with Unkernel deferred to an optional external Node/Bun spike if desired).
3. **Process & Store Boundary:** Confirm keeping Horizon (gateway UID) and Workbench (agent runtime) OS-isolated in Phase 1 while fixing `Caller`/`CaseContext`/`@godspeed/identity`, and decide whether Phase 2 should move Workbench spawning to `sea-forge-workload-exec` and drop bundled `pg0` in favor of SQLite.
4. **Gauntlet & `rlm.*` Disposition:** Resolve `cognitiveos/122-drop-gauntlet` vs `case.escalate -> gauntlet run` + `ticket/112-workbench-rlm`, and decide whether `rlm.*` is deferred past Phase 1.
5. **Offline Authority & Generated Apps:** Confirm strict fail-closed `P2/P3` when `sea-forge-server` is unreachable (dropping offline write grants) and scoping baseline generated apps to null-origin static HTML/JS + workflows/skills.
6. **Runtime Deletions:** Confirm excluding `godspeed_agent` (Python/NATS) and Node `>=22` `@godspeedai/cep-attestation` (BBS+) from the converged runtime, and re-baselining `godspeed-readiness` `BM-RTO` before deleting `godspeed-casework-go`.

### Staging for `/egm-draft` (Strict Prerequisite Order)
* **Gate I0 (Must Complete Before Any Convergence Code):** Close `CognitiveOS #108` static review items (`8` high Cognate, `3` high Workbench) and joined proof; align and publish/vendor `@godspeedai/cognate-*` (`0.11.0`) and `@godspeed/identity`; refresh `Horizon` and `cognate-workbench` off `0.8.0` `node_modules` and update `check-single-cognate.ts`.
* **Slice 1 (Identity, Wire & Recovery Foundation):** Delete duplicate `src/remote/*` and `auth/identity.ts`; migrate both UIs onto `@godspeed/identity` with `device:<id>` scope, desktop passkey bootstrap, and `tailscale serve` origin rules; propagate `Caller`, `CaseContext`, and `trace_id` over `expert.converse`; merge `ticket/110-experts-restore` + `feat/capability-runtime-t4a` + outer Safe Mode / `godspeed doctor`.
* **Slice 2 (Packaging & Retirements):** Rename `/workspace` -> `/desk`, ship unified prebuilt Linux/WSL2/Jetson `mise` + `.deb`/tarball installer, re-baseline `BM-RTO`, and archive retired surfaces (`gs-term`, `sea-rs/workbench`, `godspeed-cognitive-ui`, `godspeed-casework-go`, Tauri wrappers).
* **Slice 3 (Conditional Capabilities):** Wire null-origin generated app launcher (if approved) and resolved Gauntlet / `rlm.*` contract with parent `BillingReservation` ceilings.
