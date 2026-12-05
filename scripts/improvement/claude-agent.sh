#!/usr/bin/env bash
# Agent wrapper for paired_runner.py (--agent-cmd). Runs `claude -p` in the task worktree (the cwd) and
# writes {"tokens": N} to $IMPROVEMENT_USAGE_FILE: input + output + cache tokens from the JSON result.
# If claude fails or reports no usage, no usage file is written, so the runner records usage_unknown.
# Env from the runner: IMPROVEMENT_INSTRUCTION_FILE, IMPROVEMENT_USAGE_FILE, IMPROVEMENT_MODEL.
# CLAUDE_AGENT_PERMISSION_MODE overrides the permission mode (default bypassPermissions: throwaway worktree).
set -euo pipefail
MODEL="${IMPROVEMENT_MODEL:-${MODEL:?model not set}}"
prompt="$(cat "${IMPROVEMENT_INSTRUCTION_FILE:?}")"
out="$(mktemp)"
trap 'rm -f "$out"' EXIT
# `--` before the prompt: variadic flags such as --add-dir would swallow it.
claude -p --model "$MODEL" --output-format json \
  --permission-mode "${CLAUDE_AGENT_PERMISSION_MODE:-bypassPermissions}" -- "$prompt" >"$out"
python3 - "$out" "${IMPROVEMENT_USAGE_FILE:?}" <<'PY'
import json, sys
u = json.load(open(sys.argv[1]))["usage"]
keys = ("input_tokens", "output_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")
json.dump({"tokens": sum(int(u.get(k) or 0) for k in keys)}, open(sys.argv[2], "w"))
PY
