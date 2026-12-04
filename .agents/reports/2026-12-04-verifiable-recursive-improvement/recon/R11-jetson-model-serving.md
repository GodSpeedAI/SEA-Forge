# R11 Jetson model serving: facts

Generated: 2026-12-04 16:27 UTC (`date -u`). Read-only recon. No installs, restarts, or writes on the Jetson. No inference was run. The only HTTP calls were GETs (`/v1/models`, `/running`).

Classes: **Declared** (config or docs say so), **Implemented** (code exists), **Integrated** (wired to a caller), **Demonstrated** (observed live or measured), **Inferred**, **Unknown**.

## Summary

- The earlier "no model runtime" conclusion was wrong. It came from checking PATH only. The runtime is `llama-swap` plus `llama-server`, under `~/projects/edgeai/vendor/`, and it runs as a system service.
- `jetson-llama-swap.service` is enabled and active (MainPID 1706, since Dec 01). It listens on `127.0.0.1:18002`.
- A second runtime, `orinfer` (Qwen3.8 Flash Next, custom engine), is managed by `edgeai-orinfer-managed.service` (user unit). It is registered in llama-swap as a proxy to `127.0.0.1:8088`.
- The endpoint is reachable from WSL at `https://jetson.chronicle-porgy.ts.net/v1` through `tailscale serve`. It returned 200 with 17 model ids on a GET of `/v1/models`. No API key is needed. The tailnet is the only auth boundary.
- The WSL checkout of edgeai is stale (`dev` at `8f39b85`, Sep 9). The Jetson runs `main` at `3182b55`, and `setup-jetson` (`main` at `aa5c4d6`, Oct 19) has the orinfer work. Use the Jetson checkout as the live authority.
- No GodSpeed component found in `godspeed_agent`, `cognate`, `~/.config/agents`, or sea-rs non-tmp config references the llama-swap host, port, or model names. The one reference is `~/.agents/config/prime/settings.reference.json:8` (`jetson-llama-swap/qwen38` in a recent-models list for the pi CLI). The prime-agent template (`scripts/prime-agent/models.json.template`) points at the launcher, not llama-swap.

## 1. Repos and runtime layout

| Fact | Class | Evidence |
|---|---|---|
| `~/projects/edgeai` is the appliance repo (WSL: branch `dev`, HEAD `8f39b85`, clean). | Demonstrated | `git -C ~/projects/edgeai log --oneline -15` |
| Jetson checkout `/home/sprime01/projects/edgeai` is branch `main`, HEAD `3182b55`, 0 dirty files. | Demonstrated | ssh `git rev-parse` (read-only) |
| `~/projects/setup-jetson` is a second checkout (`main`, HEAD `aa5c4d6`, 2026-10-19). Its commits `7ca1097` (serve Qwen3.8 Flash Next via llama-swap) and `aa5c4d6` (context benchmark) are not in WSL edgeai. | Demonstrated | `git -C ~/projects/setup-jetson log`; `git cat-file -t 7ca1097` in edgeai returned "commit" (it is present as an object) |
| `~/projects/jetson-lab` is not a git repo. It holds `jetson-lab.html`, `tokens.css`, `promtp.md`. No serving config. | Demonstrated | `ls ~/projects/jetson-lab` |
| llama-swap binary: `~/projects/edgeai/vendor/llama-swap/llama-swap` (version 211). Not on PATH. | Demonstrated | `/proc/1706/cmdline`; `llama-swap --version` on Jetson |
| llama-server: `~/projects/edgeai/vendor/llama.cpp/build/bin/llama-server`. Also `vendor/llama.cpp-dflash2`, `vendor/llama.cpp-upstream`. | Demonstrated | ssh `ls vendor/` |
| `nvcc` and `trtexec` are not on PATH. `tensorrt` dir exists under `models/`. Docker present (`/usr/bin/docker`). | Demonstrated | ssh `command -v`; `ls models` |
| Repo `models/manifest.json` is marked legacy. Authoritative inventory is `models/manifests/index.json` (missing from WSL checkout, present on Jetson). | Declared | `models/manifest.json:2-3` |

## 2. llama-swap service and config

**Unit** (`deploy/jetson/systemd/jetson-llama-swap.service`, template with `__PLACEHOLDERS__`; the installed unit is in `scripts/install_llama_swap_service.sh`):
- `ExecStartPre` runs `scripts.lib.orinfer_managed cleanup`.
- `ExecStart=.../vendor/llama-swap/llama-swap --config .../vendor/llama-swap/config.yaml --listen 127.0.0.1:18002 -watch-config`.
- `User=sprime01`, `WorkingDirectory=/home/sprime01/projects/edgeai`. Restart on failure, 2 s.
- Class: Declared (template) and Demonstrated (`systemctl cat` on Jetson, `systemctl is-enabled` = enabled, `is-active` = active).

**Live config** `vendor/llama-swap/config.yaml` on Jetson: 517 lines, 37 model blocks, mode `600`. Secret-bearing lines were excluded from the read.
- Globals: `healthCheckTimeout: 600`, `startPort: 19091`, `logLevel: info`.
- Per-model defaults seen in blocks: `-c` context, `-ngl 99`, `-np 1` (one slot), `--port ${PORT}`, sampling flags such as `--temp 1.0 --top-k 20`, `-fa on`, `-ctk q8_0 -ctv q8_0`, and `--spec-*` / `-md` for MTP or DFlash draft models.
- TTL: `ttl: 1800` on the resident Gemma-4 E4B Q8 (`config.yaml:17`). `ttl: 86400` on all others (effectively no idle unload; the launcher does eviction).
- Groups: no `groups:` block. A `matrix:` block (line 447) does the co-residency work. Class: Demonstrated.
- `matrix.sets` (live config):
  - `coexist_always: m0 & m9 & m10 & m11`. Gemma E4B Q8, FastContext, Qwen3-Embedding-0.6B, Qwen3-Reranker-0.6B are always resident together.
  - `with_main`: that set combined with one of the chat models (Gemma aggressive, Qwen3.8 GSQ, Cyber, Ornith variants, FastContext SFT, prometheus, s1-mini, and some orinfer translate/ASR/embed models).
  - `heavy_solo`: Flash Next orinfer, Qwen3-Coder-Next, `uncensored38Next` and other large engines, which run alone.
  - `evict_costs`: 10 for mid models, 30 for heavy models.
- Orinfer-backed entries: `Qwen3.8-Flash-Next-Orinfer-E8P-Q2A8` and about 15 `orinfer-*` ids. Each `cmd` runs `scripts.lib.orinfer_managed start --model ...` and has `proxy: http://127.0.0.1:8088`, plus a `cmdStop`.

**Repo generator**: `scripts/generate_llama_swap_config.py` (786 lines). It builds the config from `scripts/lib/model_registry.py`. Default `ngl` is 99, default start port is 19091, and `ttl = _idle_ttl(idle_min)`. `vendor/` is not tracked in WSL, so the generated file is not in the repo. Class: Implemented.

**Port map** (`docs/endpoints.md:3-30`): launcher `18001`, llama-swap `18002`, per-model llama-server `19091+`, Hermes `9119`, NATS `4222`, Bifrost/tailnet ingress `443`.

## 3. Models

### 3a. Live (what llama-swap serves now)

`GET http://127.0.0.1:18002/v1/models` on Jetson (Demonstrated). 17 ids:

FastContext-1.0-4B-SFT.Q8_0; Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q4_K_M; Ornith-1.5-35B-Q5_K_M (+ DFlash2, DFlash4, DFlash4-fast, vision); Qwen3-Embedding-0.6B-f16; Qwen3-Reranker-0.6B-bf16_q8_0; Qwen3.8-27B-GSQ-RCO-IQ3_S; Qwen3.8-27B-Uncensored-Cyber-Q5_K_M; Qwen3.8-Flash-Next-Orinfer-E8P-Q2A8; gemma-4-E4B-it-uncensored-Q8_0; microsoft.FastContext-1.0-4B-RL.Q6_K; prometheus-7b-v2.0.Q4_K_M; s1-mini-q4_k_m; uncensored38Next.

Note: the live config is dated Nov 2. The Jetson registry is newer. It also lists `Qwen3.6-35B-A3B-AWQ-4bit`, `Qwen3.6-35B-A3B-Q5_K_M`, `Qwen3-Coder-Next-Q4_K_M`, and others that are not in `/v1/models` here. Those are served by vLLM or by the launcher path, or they are not yet regenerated into llama-swap. Class: Inferred, not verified.

**Running now** (`GET /running`, Demonstrated): only `Qwen3.8-Flash-Next-Orinfer-E8P-Q2A8`, state `ready`, proxy `127.0.0.1:8088`, ttl 86400. No llama-server child process is visible in `ps`.

### 3b. Registry (Jetson `scripts/lib/model_registry.py`, main `3182b55`, read by grep)

Main LLM roles (`role: main_llm`, `exposed: True` unless noted): uncensored38Next; Qwen3.8-Flash-Next-Orinfer-E8P-Q2A8; Qwen3.6-35B-A3B-AWQ-4bit (vLLM); Qwen3.6-27B-AWQ-INT4 (vLLM); Gemma E4B variants; Qwen3.8-27B-GSQ-RCO-IQ3_S; Qwen3.8-27B-Uncensored-Cyber-Q5_K_M; Qwen3.6-35B-A3B-GRTEAM-MTP-Q5_K_M; Qwen3.6-35B-A3B-Q5_K_M; Ornith-1.5-35B-Q5_K_M and its DFlash/vision variants; Qwen3-Coder-Next-Q4_K_M (heavy). Class: Declared.

Support roles: `repository_explorer` = microsoft.FastContext-1.0-4B-RL.Q6_K (`exposed: False`); `embedding` = Qwen3-Embedding-0.6B-f16 (dim 1024 per R10); `reranker` = Qwen3-Reranker-0.6B-bf16_q8_0. Speech: stt-moonshine, tts-kokoro. Image: comfy-openai.

**Aliases** (WSL registry, `scripts/lib/model_registry.py:41+`): `default_chat` and `aessedai_q5` and `fast_direct` point at Qwen3.6-35B-A3B-Q5_K_M. `workhorse`, `hermes`, `ornith` point at Ornith-1.5-35B-Q5_K_M. `architect`, `critic`, `hard_reasoning`, `qwen38` point at Qwen3.8-27B-GSQ-RCO-IQ3_S. `code_heavy` points at Qwen3-Coder-Next. `embedding` and `reranker` are the support aliases. Class: Declared.

**Appliance desired state** (`appliance/jetson.yaml`): `services.embedding`, `services.reranker`, and `services.repository_explorer` are `enabled: false`. Their workload roles are also disabled in `hardware_policy.workload_roles`. `main_llm`, `speech`, `diffusion`, and `ui` are enabled. Class: Declared. This conflicts with llama-swap serving the embedding and reranker (3a). The likely reading is that the appliance-level service declarations are not yet the path that actually runs them. Class: Inferred.

### 3c. Quantization and size

- Qwen3.8-27B-GSQ-RCO-IQ3_S: 10.96 GB file, IQ3_S (`artifacts/bench_models.json`).
- Qwen3.8-27B-Q4_K_M: about 16 GB (`inventory/2026-08-17_1804/models.csv`).
- Qwen3-Embedding-0.6B-f16: 1.12 GB. Qwen3-Reranker-0.6B-bf16_q8_0: 0.88 GB.
- Ornith / Qwen3.6-35B: Q5_K_M, memory floor 26-34 GB in registry.
- Memory per the registry: `estimated_memory_floor_gb` and `_peak_gb` per entry (for example GSQ IQ3_S 18 / 22 GB; Cyber Q5 26 / 31 GB; Qwen3-Coder-Next 48 / 55 GB).
- Jetson `models/` totals 450 GB.

## 4. Live health (read-only)

- Host: `jetson`, Linux 5.15.185-tegra, aarch64, L4T R36.5. Power mode `NV Power Mode: MAXN`. User `sprime01`.
- Memory: 62.8 GB total, 42.6 GB used, 19.5 GB available, swap 0 used of 31 GB.
- tegrastats (1 s sample): RAM 42742/62828 MB; SWAP 0; CPU about 0-4 % (idle at sample time).
- Listeners on loopback: `18002` llama-swap; `18001` launcher; `8088` orinfer; `8888` SearXNG; `5432`/`5433` Postgres (ruvector); `4222`/`8222` NATS; `9120` Hermes proxy. `443` on the Tailscale address `100.96.156.57`.
- Docker: `edgeai-t13-...-knowledge-db-1` (ruvector-postgres, healthy), `searxng` (healthy), `jetson-ai-nats-1` (healthy). No model containers.
- Journal (`journalctl -u jetson-llama-swap`, last lines): `GET /running` polled by `python-httpx` from the launcher, and one `POST /v1/chat/completions` 200 in 289 ms. This is real launcher traffic (Demonstrated integration). I did not cause it.

## 5. Reachability from WSL

- `docs/endpoints.md:165-187` documents `tailscale serve --bg --set-path=/v1 http://127.0.0.1:18002/v1` and the base URL `https://jetson.chronicle-porgy.ts.net/v1`.
- GET `https://jetson.chronicle-porgy.ts.net/v1/models` from WSL: HTTP 200, 17 models (Demonstrated, via a `ctx_execute` fetch).
- GET `http://100.96.156.57:443/v1/models` returned 400 "HTTP request to an HTTPS server". Use `https://`.
- Admin paths (`/ui`, `/running`, `/ws`, `/api/models/unload`) are loopback-only by design (`docs/endpoints.md:173-176`). Class: Declared.
- Auth: none on the llama-swap `/v1` surface. The docs say the tailnet is the only boundary and any tailnet device has open inference and model switching (`docs/endpoints.md:221-223`). Class: Declared.

## 6. GodSpeed integration

| Consumer | Uses llama-swap? | Evidence |
|---|---|---|
| `~/.agents/config/prime/settings.reference.json` (pi CLI recent models) | Names `jetson-llama-swap/qwen38` | `:8`. Class: Declared, a UI recent-list entry. |
| `scripts/prime-agent/models.json.template` (edgeai) | Points at launcher `__LAUNCHER_URL__` (default `127.0.0.1:18001`), not llama-swap directly | `scripts/install_prime_agent_coding.sh:20`. Class: Implemented. |
| `~/projects/godspeed_agent`, `~/projects/cognate`, `~/.config/agents`, sea-rs non-tmp config | No hits for llama-swap host, port 18002, chronicle-porgy, or model names in config | grep, excluding `.tmp` copies. Class: Unknown for runtime. |
| `sea-rs/.agents/reports/2026-09-16-godspeed-current-architecture.mmd:75-93` | Target diagram shows edgeai launcher on 18001 controlling llama-server processes | Declared (architecture doc). |
| `sea-rs/.agents/reports/.../recon/R10-ruvector-data-fabric.md:94` | edgeai uses Qwen3-Embedding-0.6B (GGUF, local, dim 1024) for the knowledge store | Declared, per R10. |

Retrieval and RAG in edgeai call the embedding and reranker through the launcher (`docs/workflows/rag_query_and_generation.md`). Class: Declared. Whether GodSpeed itself calls them is Unknown.

## 7. Measured throughput (recorded)

| Model | Setting | Figure | Source | Class |
|---|---|---|---|---|
| Qwen3.8-27B-GSQ-RCO-IQ3_S (dense) | llama.cpp, ctx 8K-32K, 3 runs each | 8.4 tok/s, flat (8.33-8.40) | `artifacts/model_benchmark_summary.json` | Demonstrated |
| Qwen3.8-27B Q4_K_M (dense) | raw decode | ~7.6 tok/s; MTP variants 11-12 tok/s | `docs/reference/jetson-qwen-inference-lessons.md:41, 59, 130-140` | Demonstrated (recorded) |
| Qwen3.6-35B-A3B Q5_K_M (MoE) | raw decode | 30-35 tok/s; with MTP n=2, 38 (story) to 47 (code) | `docs/reference/jetson-qwen-inference-lessons.md:42-43, 112-114` | Demonstrated (recorded) |
| Qwen3.8-27B-Q4 MTP/DFlash | llama.cpp perf round 5 | raw 35.4 / 35.7 tok/s | `.agents/reports/2026-08-17-qwen38-llamacpp-perf-investigation.md:22` | Demonstrated (recorded) |
| Qwen3.8 Flash Next (orinfer) | decode, ctx sweep | ~48-50 tok/s, flat to 64K; prefill ~50 tok/s; 64K with no loss | `setup-jetson/.agents/reports/2026-10-19_orinfer_context_benchmark.md` | Demonstrated (recorded) |
| Flash Next through launcher to llama-swap | short reply | ~39 tok/s | same report | Demonstrated (recorded) |
| Qwen3-Embedding-0.6B / Reranker | throughput | Unknown. No figure found. | grep | Unknown |

## 8. Implications (Inferred)

Assumptions: the open weights stay fixed and local, and the tailnet endpoint is available.

- **Cheap proposer.** The 27B-class and 35B-MoE models at 8-35 tok/s are slow for bulk proposal. The MoE at 30+ tok/s or the orinfer Flash Next at ~48 tok/s is workable for a small number of candidates per cycle. Batching is limited by `-np 1` (one slot per llama-server).
- **Leakage critic and evaluator from a different family.** Models here are mostly Qwen-family. Gemma-4 E4B (Q8 and uncensored variants), Ornith, prometheus-7b, and s1-mini give some family diversity. Gemma-4 E4B is always resident (`coexist_always`), so it is the cheapest independent critic. This reduces correlated error with a Qwen proposer. Verify the family claim before relying on it.
- **Embedding for a rebuildable index.** Qwen3-Embedding-0.6B is always resident and cheap (1.4 GB). It fits a rebuildable vector index. Its throughput is Unknown, so measure before scheduling rebuilds. Note the appliance declares embedding disabled (3b), so confirm it is on the path you use.
- **Reranker.** Qwen3-Reranker-0.6B is also always resident and could score candidates. Same caveat.
- **Adapter or activation experiments.** Open GGUF weights are not directly trainable. Activation access would need the HF or safetensors checkpoint. Only GGUF artifacts are confirmed here. Some `models/` entries (for example `Qwen3.6-35B-A3B-Abliterated-Heretic-Q4_K_M`, `orinfer-runtime`, and `loras/`, `checkpoints/`) may be HF-format. Those are Unknown without a further check. Adapter training on the Jetson is not established.
- **Operational risks.** Single-slot serving and the tailnet with no auth both limit how the endpoint can be used in an automated loop. The Jetson checkout drift (dev vs main) means reproducing a result needs a pinned commit.

## 9. Open items

1. Confirm the Jetson registry's embedding and reranker path (the appliance says disabled; llama-swap serves them).
2. Read `models/manifests/index.json` on the Jetson for exact file hashes and HF repos (not read here).
3. Measure embedding throughput for Qwen3-Embedding-0.6B and the reranker.
4. Decide whether the WSL edgeai checkout should move to `main` (`3182b55`) before any reproduction.
5. Check whether any GodSpeed component calls `https://jetson.chronicle-porgy.ts.net/v1` directly. None found in the paths searched.
