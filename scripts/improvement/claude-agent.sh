#!/usr/bin/env bash
# Agent wrapper for paired_runner.py (--agent-cmd). Runs `claude -p` in the task worktree (the cwd) and
# writes {"tokens": N, "cache_read_tokens": R} to $IMPROVEMENT_USAGE_FILE from the JSON result's modelUsage.
# modelUsage covers every model call, sub-agents included; the top-level `usage` excludes sub-agent calls
# and is never used as a fallback. tokens = sum over all models of input + output + cache-creation tokens;
# cache_read_tokens = sum of cache reads. Cache reads are recorded separately and do not count
# toward the per-run cap: an agentic session re-reads its cached context every turn, so counting them
# would put almost every run over 150,000 and make the cap measure turn count, not work.
# If claude fails or modelUsage is missing or empty, no usage file is written, so the runner records usage_unknown.
# Env from the runner: IMPROVEMENT_INSTRUCTION_FILE, IMPROVEMENT_USAGE_FILE, IMPROVEMENT_MODEL.
# CLAUDE_AGENT_PERMISSION_MODE overrides the permission mode. The default, auto, lets the agent run the
# task's tests while the classifier still screens each action; bypassPermissions is an explicit opt-in.
set -euo pipefail
MODEL="${IMPROVEMENT_MODEL:-${MODEL:?model not set}}"
prompt="$(cat "${IMPROVEMENT_INSTRUCTION_FILE:?}")"
rm -f "${IMPROVEMENT_USAGE_FILE:?}"  # a usage file must belong to this attempt
out="$(mktemp)"
# The agent gets the system's programs, its own workspace, Claude Code's setup and the toolchains. Nothing
# else on the machine is present, because it can hold the finished change: other checkouts, installed
# copies, and the sessions, memory and indexes of every agent used here. Its processes end with it. Its transcript goes beside the
# usage file, so a run can be audited. Tests of this wrapper switch it off.
closed=()
if [ "${CLAUDE_AGENT_ISOLATE:-1}" = 1 ]; then
  command -v bwrap >/dev/null || { echo "claude-agent: bwrap is needed to hide the finished change" >&2; exit 1; }
  transcripts="${IMPROVEMENT_USAGE_FILE%.json}.transcripts"; mkdir -p "$transcripts"
  closed=(bwrap --die-with-parent --unshare-pid --proc /proc --dev /dev --tmpfs /tmp --tmpfs "$HOME")
  for p in /usr /bin /sbin /lib /lib32 /lib64 /etc /nix /sys /run/systemd/resolve /mnt/wsl/resolv.conf; do
    closed+=(--ro-bind-try "$p" "$p")
  done
  for p in .claude .claude.json .local/bin .local/share/claude .local/share/mise .local/share/uv .local/share/nub \
           .bun .cargo .rustup .cache/nub .cache/uv .agents/skills .config/agents .config/mise .bashrc .profile; do
    if [ -e "$HOME/$p" ]; then closed+=(--bind "$HOME/$p" "$HOME/$p"); fi
  done
  for p in projects file-history paste-cache plans jobs session-env shell-snapshots backups downloads; do
    if [ -d "$HOME/.claude/$p" ]; then closed+=(--tmpfs "$HOME/.claude/$p"); fi
  done
  if [ -f "$HOME/.claude/history.jsonl" ]; then closed+=(--bind /dev/null "$HOME/.claude/history.jsonl"); fi
  if [ -f "$HOME/projects/CLAUDE.md" ]; then closed+=(--ro-bind "$HOME/projects/CLAUDE.md" "$HOME/projects/CLAUDE.md"); fi
  closed+=(--bind "$transcripts" "$HOME/.claude/projects" --bind "$PWD" "$PWD" --chdir "$PWD")
fi
trap 'rm -f "$out"' EXIT
# `--` before the prompt: variadic flags such as --add-dir would swallow it.
${closed[@]+"${closed[@]}"} claude -p --model "$MODEL" --output-format json \
  --permission-mode "${CLAUDE_AGENT_PERMISSION_MODE:-auto}" -- "$prompt" >"$out"
python3 - "$out" "${IMPROVEMENT_USAGE_FILE:?}" <<'PY'
import json, sys
mu = json.load(open(sys.argv[1])).get("modelUsage")
if not isinstance(mu, dict) or not mu:
    sys.exit("no modelUsage in the claude result: usage unknown")
def n(m, k):
    return int(m.get(k) or 0)
tokens = sum(n(m, "inputTokens") + n(m, "outputTokens") + n(m, "cacheCreationInputTokens") for m in mu.values())
reads = sum(n(m, "cacheReadInputTokens") for m in mu.values())
json.dump({"tokens": tokens, "cache_read_tokens": reads}, open(sys.argv[2], "w"))
PY
