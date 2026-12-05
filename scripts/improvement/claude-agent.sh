#!/usr/bin/env bash
# Agent wrapper for paired_runner.py (--agent-cmd). Runs `claude -p` in the task worktree (the cwd) and
# writes {"tokens": N, "cache_read_tokens": R} to $IMPROVEMENT_USAGE_FILE from the JSON result's usage.
# tokens = input + output + cache-creation tokens. Cache reads are recorded separately and do not count
# toward the per-run cap: an agentic session re-reads its cached context every turn, so counting them
# would put almost every run over 150,000 and make the cap measure turn count, not work.
# If claude fails or reports no usage, no usage file is written, so the runner records usage_unknown.
# Env from the runner: IMPROVEMENT_INSTRUCTION_FILE, IMPROVEMENT_USAGE_FILE, IMPROVEMENT_MODEL.
# CLAUDE_AGENT_PERMISSION_MODE overrides the permission mode. The default, auto, lets the agent run the
# task's tests while the classifier still screens each action; bypassPermissions is an explicit opt-in.
set -euo pipefail
MODEL="${IMPROVEMENT_MODEL:-${MODEL:?model not set}}"
prompt="$(cat "${IMPROVEMENT_INSTRUCTION_FILE:?}")"
out="$(mktemp)"
trap 'rm -f "$out"' EXIT
# `--` before the prompt: variadic flags such as --add-dir would swallow it.
claude -p --model "$MODEL" --output-format json \
  --permission-mode "${CLAUDE_AGENT_PERMISSION_MODE:-auto}" -- "$prompt" >"$out"
python3 - "$out" "${IMPROVEMENT_USAGE_FILE:?}" <<'PY'
import json, sys
u = json.load(open(sys.argv[1]))["usage"]
keys = ("input_tokens", "output_tokens", "cache_creation_input_tokens")
json.dump({"tokens": sum(int(u.get(k) or 0) for k in keys),
           "cache_read_tokens": int(u.get("cache_read_input_tokens") or 0)}, open(sys.argv[2], "w"))
PY
