#!/bin/sh
# Timed clean-host acceptance for the prebuilt installer (#149, AC3).
#
# Run it on a fresh host or in a scratch HOME: it installs cold, fetches the
# two lazy tools, launches sea-forge-server on a fresh Cell twice (first
# launch, then returning launch), runs `godspeed doctor`, and writes one JSON
# evidence record. Exits non-zero when a budget is exceeded or a step fails.
#
# Usage: clean-host-acceptance.sh --out evidence.json [--label NAME] [--skip-lazy]
# Environment: the installer's GODSPEED_* variables are honored, so point
# HOME / XDG_* / GODSPEED_PREFIX / GODSPEED_BIN_DIR at a scratch dir.
# Budgets (seconds): INSTALL_BUDGET=600 SETUP_BUDGET=180 LAUNCH_BUDGET=60
set -u
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
out=; label=host; skip_lazy=0
while [ $# -gt 0 ]; do
    case $1 in
        --out) out=$2; shift ;;
        --label) label=$2; shift ;;
        --skip-lazy) skip_lazy=1 ;;
        *) echo "unknown argument $1" >&2; exit 2 ;;
    esac
    shift
done
[ -n "$out" ] || { echo "--out is required" >&2; exit 2; }
INSTALL_BUDGET=${INSTALL_BUDGET:-600}; SETUP_BUDGET=${SETUP_BUDGET:-180}; LAUNCH_BUDGET=${LAUNCH_BUDGET:-60}

now() { date +%s.%N; }
elapsed() { awk -v a="$1" -v b="$2" 'BEGIN{printf "%.2f", b-a}'; }
over() { awk -v a="$1" -v b="$2" 'BEGIN{exit !(a>b)}'; }
jstr() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g' | tr '\n' ' '; }

HOME_DIR=${HOME:?}
BIN_DIR=${GODSPEED_BIN_DIR:-$HOME_DIR/.local/bin}
work=$(mktemp -d "${TMPDIR:-/tmp}/godspeed-accept.XXXXXX")
server_pid=
cell=
cleanup() { [ -z "$server_pid" ] || { kill "$server_pid" 2>/dev/null; wait "$server_pid" 2>/dev/null; }; rm -rf "$work" "$cell"; }
trap cleanup EXIT INT TERM
failures=

# Toolchain-free: run everything with a PATH that has no cargo/rustup dirs.
clean_path=$BIN_DIR
clean_path=$clean_path:${GODSPEED_ACCEPT_SYSTEM_PATH:-/usr/bin:/bin}
tools_visible=
for t in rustc cargo uv sudo; do
    p=$(PATH=$clean_path command -v "$t" 2>/dev/null) && tools_visible="$tools_visible $t=$p"
done
# Enforce the toolchain-free precondition: sudo is merely recorded, but a
# visible compiler/uv means this is not a clean host and cannot PASS.
for t in rustc cargo uv; do
    if p=$(PATH=$clean_path command -v "$t" 2>/dev/null); then
        echo "clean-host-acceptance: not a clean host: $t is visible on the constructed PATH ($p)" >&2
        exit 2
    fi
done

# 1. cold install
t0=$(now)
PATH=$clean_path sh "$here/install.sh" > "$work/install.log" 2>&1; install_rc=$?
t1=$(now); install_s=$(elapsed "$t0" "$t1")
[ "$install_rc" -eq 0 ] || failures="$failures install_failed"
over "$install_s" "$INSTALL_BUDGET" && failures="$failures install_over_budget"

# 2. lazy tools (informational unless they fail)
lazy_json='[]'
if [ "$skip_lazy" -eq 0 ]; then
    lazy_json='['; sep=
    for t in gauntlet context-kernel; do
        l0=$(now); PATH=$clean_path "$BIN_DIR/$t" --version > "$work/$t.log" 2>&1; rc=$?; l1=$(now)
        lazy_json="$lazy_json$sep{\"tool\":\"$t\",\"exit\":$rc,\"seconds\":$(elapsed "$l0" "$l1"),\"version_line\":\"$(jstr "$(grep -v "^install.sh:" "$work/$t.log" | tail -n 1)")\"}"
        sep=,
        [ "$rc" -eq 0 ] || failures="$failures lazy_${t}_failed"
    done
    lazy_json="$lazy_json]"
fi

# 3. launch twice on a fresh Cell, doctor while it is up
# Unix socket paths are capped near 100 bytes, so keep the Cell root short.
cell=$(mktemp -d /tmp/gsa.XXXXXX); mkdir -p "$cell"
launch() { # sets LAUNCH_S (seconds to socket) and server_pid; returns 1 on failure
    LAUNCH_S=null
    s0=$(now)
    PATH=$clean_path SEA_FORGE_ROOT=$cell "$BIN_DIR/sea-forge-server" > "$work/server.out" 2> "$work/server.err" &
    server_pid=$!
    i=0
    while [ "$i" -lt $((LAUNCH_BUDGET * 5 + 50)) ]; do
        kill -0 "$server_pid" 2>/dev/null || { server_pid=; cat "$work/server.err" >&2; return 1; }
        find "$cell" -type s 2>/dev/null | grep -q . && break
        sleep 0.2; i=$((i + 1))
    done
    find "$cell" -type s 2>/dev/null | grep -q . || return 1
    LAUNCH_S=$(elapsed "$s0" "$(now)")
}
stop_server() { kill "$server_pid" 2>/dev/null; wait "$server_pid" 2>/dev/null; server_pid=; find "$cell" -type s -exec rm -f {} + 2>/dev/null; }

a0=$(now)
launch || failures="$failures first_launch_failed"
first_s=$LAUNCH_S
doctor_json=null; doctor_rc=-1; d_s=null
if [ -n "$server_pid" ]; then
    d0=$(now)
    PATH=$clean_path "$BIN_DIR/godspeed" doctor --root "$cell" --json > "$work/doctor.json" 2> "$work/doctor.err"; doctor_rc=$?
    d1=$(now); d_s=$(elapsed "$d0" "$d1")
    stop_server
fi
a1=$(now); setup_s=$(elapsed "$a0" "$a1")
# doctor exits 0 (healthy) or 1 (degraded, expected on a fresh Cell); 2 is Broken.
if [ -s "$work/doctor.json" ] && [ "$doctor_rc" -le 1 ]; then
    doctor_json=$(tr -d '\n' < "$work/doctor.json")
else
    failures="$failures doctor_failed(rc=$doctor_rc)"
fi
over "$setup_s" "$SETUP_BUDGET" && failures="$failures setup_over_budget"

launch || failures="$failures returning_launch_failed"
second_s=$LAUNCH_S
[ -z "$server_pid" ] || stop_server
case $second_s in null) ;; *) over "$second_s" "$LAUNCH_BUDGET" && failures="$failures returning_launch_over_budget" ;; esac

# 4. evidence
arch=$(uname -m); kernel=$(uname -r)
osname=$(. /etc/os-release 2>/dev/null && printf '%s' "${PRETTY_NAME:-unknown}")
wsl=false; grep -qi microsoft /proc/version 2>/dev/null && wsl=true
glibc=$(getconf GNU_LIBC_VERSION 2>/dev/null || echo unknown)
verdict=PASS; [ -z "$failures" ] || verdict=FAIL
{
printf '{\n'
printf '  "schema": "godspeed.clean-host-acceptance/1",\n'
printf '  "label": "%s", "recorded_at": "%s",\n' "$(jstr "$label")" "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
printf '  "host": {"arch": "%s", "kernel": "%s", "os": "%s", "wsl": %s, "glibc": "%s"},\n' "$arch" "$(jstr "$kernel")" "$(jstr "$osname")" "$wsl" "$glibc"
printf '  "toolchain_visible_on_clean_path": "%s",\n' "$(jstr "$tools_visible")"
printf '  "cold_install": {"exit": %s, "seconds": %s, "budget_seconds": %s},\n' "$install_rc" "$install_s" "$INSTALL_BUDGET"
printf '  "lazy_tools": %s,\n' "$lazy_json"
printf '  "active_setup": {"first_launch_seconds": %s, "doctor_seconds": %s, "total_seconds": %s, "budget_seconds": %s},\n' "$first_s" "$d_s" "$setup_s" "$SETUP_BUDGET"
printf '  "returning_launch": {"seconds": %s, "budget_seconds": %s},\n' "$second_s" "$LAUNCH_BUDGET"
printf '  "doctor": {"exit": %s, "report": %s},\n' "$doctor_rc" "$doctor_json"
printf '  "not_run": ["cross-OS tailscale serve WebAuthn rpId and __Host- cookie checks: need a real tailnet and a browser/authenticator (OQ1)"],\n'
printf '  "verdict": "%s", "failures": "%s"\n' "$verdict" "$(jstr "$failures")"
printf '}\n'
} > "$out"
cat "$out"
[ "$verdict" = PASS ]
