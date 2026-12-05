#!/usr/bin/env bash
# Owner wizard for the SEA-Forge insurance triage demonstration (#167).
# Run it as ONE command from anywhere:
#   bash .agents/evidence/improvement/insurance-triage-1/run-demo.sh
# It is safe to re-run: finished steps are detected and skipped.
# Options:  --bin PATH   use this sea-forge binary instead of building one (must have `contract`)
#           --help
set -euo pipefail

TOTAL=11
N=0
CONTRACT_ID=insurance-triage-1
OP=triage-1
PROPOSER=triage-agent
EVALUATOR=triage-evaluator
ACCOUNT=godspeed-contracts
CONTRACTS_ROOT=/var/lib/godspeed/contracts   # the compiled-in default; release binaries ignore overrides
BIN_OVERRIDE=""

if [[ -t 1 ]]; then B=$'\033[1m'; G=$'\033[32m'; R=$'\033[31m'; Y=$'\033[33m'; Z=$'\033[0m'; else B=""; G=""; R=""; Y=""; Z=""; fi

step() { N=$((N + 1)); printf '\n%sStep %s/%s: %s%s\n' "$B" "$N" "$TOTAL" "$1" "$Z"; }
say() { printf '  %s\n' "$*"; }
ok() { printf '  %sOK%s %s\n' "$G" "$Z" "$*"; }
warn() { printf '  %s%s%s\n' "$Y" "$*" "$Z"; }
skip() { printf '  %salready done:%s %s\n' "$G" "$Z" "$*"; }
# fail "what happened" "what to do"
fail() {
  printf '\n  %sSTOPPED: %s%s\n' "$R" "$1" "$Z" >&2
  [[ -n "${2:-}" ]] && printf '  What to do: %s\n' "$2" >&2
  printf '  Nothing is lost: fix that, then run the same command again.\n' >&2
  exit 1
}
# yesno "question" -> returns 0 only for an explicit y/Y
yesno() {
  local a
  read -r -p "  $1 [y/N] " a || a=""
  [[ "$a" == y || "$a" == Y ]]
}
pause() { read -r -p "  $1 " _ || true; }

usage() { sed -n '2,8p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; }

while [[ $# -gt 0 ]]; do
  case "$1" in
    --bin) [[ $# -ge 2 ]] || { echo "--bin needs a path" >&2; exit 2; }; BIN_OVERRIDE="$2"; shift 2 ;;
    --help | -h) usage; exit 0 ;;
    *) echo "unknown option: $1 (try --help)" >&2; exit 2 ;;
  esac
done

[[ -t 0 ]] || fail "this wizard asks you questions, so it needs a terminal" "run it directly in your terminal, not piped or from a script"

# ---- Step 1: where am I ----------------------------------------------------------------------
step "Check that this is the right checkout and that the demo files are here."
SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
REPO=$(git -C "$SCRIPT_DIR" rev-parse --show-toplevel 2>/dev/null) || fail "this script is not inside a git checkout" "run the copy that lives in the integration worktree"
cd "$REPO"
D=.agents/evidence/improvement/insurance-triage-1
say "checkout: $REPO"
say "branch:   $(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo none)  commit: $(git rev-parse --short HEAD 2>/dev/null || echo none)"
missing=()
for f in "$D/contract/criteria.md" "$D/triage-note.json" "$D/policy-document.md" \
  "$D/claim-inputs-reviewer-absent.json" "$D/claim-inputs-reviewer-present.json" \
  "$D/demo.sea" "$D/authority-policy.yaml" "$D/decision-policy-draft/decision-classes.md" \
  scripts/improvement/paired_runner.py crates/sea-forge-cli/src/commands/contract.rs; do
  [[ -e "$f" ]] || missing+=("$f")
done
if ((${#missing[@]})); then
  printf '    missing: %s\n' "${missing[@]}"
  fail "this checkout does not have the demo (it is probably 'main' before the integration branch merged)" \
    "use the integration worktree: bash ~/projects/_wt/158/integration/$D/run-demo.sh   (or any checkout of branch feat/158-verifiable-improvement)"
fi
ok "demo files present"

# ---- Step 2: tools ---------------------------------------------------------------------------
step "Check the basic tools (python3 with yaml, sudo, getent)."
for t in git python3 sudo getent stat sha256sum; do
  command -v "$t" >/dev/null || fail "$t is not installed" "install it with your package manager, then re-run"
done
python3 -c 'import yaml' 2>/dev/null || fail "python3 has no 'yaml' module (the demo runner needs it)" "run: python3 -m pip install --user pyyaml   (or: sudo apt install python3-yaml)"
ok "tools present"

# ---- Step 3: the right binary ----------------------------------------------------------------
step "Get a sea-forge binary built from THIS checkout (the one on your PATH is too old: v0.3.0 has no 'contract' command)."
if [[ -n "$BIN_OVERRIDE" ]]; then
  BIN=$(readlink -f "$BIN_OVERRIDE" 2>/dev/null || echo "$BIN_OVERRIDE")
  [[ -x "$BIN" ]] || fail "--bin $BIN_OVERRIDE is not an executable file" "give the path of a built sea-forge, or omit --bin to let the wizard build one"
  say "using the binary you named: $BIN"
else
  BIN="$REPO/target/release/sea-forge"
  head_time=$(git log -1 --format=%ct)
  if [[ -x "$BIN" && $(stat -c %Y "$BIN") -ge $head_time ]]; then
    skip "$BIN is newer than the last commit, so no rebuild"
  else
    say "Building takes several minutes (it compiles the whole CLI). Using 2 CPU jobs to stay within memory."
    avail=$(awk '/MemAvailable/ {print int($2/1024)}' /proc/meminfo)
    ((avail >= 2500)) || fail "only ${avail} MB of memory is free; the build needs at least 2500 MB" "close other programs (browsers, editors, other builds), check with 'free -m', then re-run"
    for m in / /mnt/c; do
      [[ -d "$m" ]] || continue
      gb=$(df -BG --output=avail "$m" | tail -1 | tr -dc '0-9')
      ((gb >= 40)) || fail "only ${gb} GB free on $m; at least 40 GB is needed (a full disk once crashed this machine)" "free space on $m (on Windows C: compact the WSL disk), then re-run"
    done
    ok "memory and disk are sufficient"
    CARGO_BUILD_JOBS=2 cargo build --release -p sea-forge-cli --bin sea-forge || fail "the build failed (error above)" "send the error to the engineer; do not use the PATH sea-forge as a substitute"
  fi
fi
# The binary must know the commands this demo uses.
if ! { "$BIN" contract --help && "$BIN" improve --help; } >/dev/null 2>&1; then
  v=$("$BIN" --version 2>&1 || true)
  fail "$BIN ($v) has no 'contract' or 'improve' command: it is an older release" \
    "re-run without --bin so the wizard builds the binary from this checkout, or point --bin at that build"
fi
ok "$("$BIN" --version) at $BIN"

# ---- Step 4: contract account and directory --------------------------------------------------
step "Make sure the 'godspeed-contracts' system account and its directory exist."
say "'godspeed-contracts' is NOT something you log in as or have a password for. It is a locked-down"
say "system account that owns the frozen contract files, so the improving agent cannot edit them."
say "sea-forge only prints the commands that create it; they need YOUR sudo password."
init_out=$("$BIN" contract init 2>&1) || fail "contract init refused: $init_out" "if it says sudo does not ask for a password, remove NOPASSWD for your account in /etc/sudoers.d, then re-run"
mapfile -t cmds < <(printf '%s\n' "$init_out" | sed -n 's/^  \(sudo .*\)$/\1/p')
if ((${#cmds[@]})); then
  say "These commands need to run:"
  for c in "${cmds[@]}"; do
    case "$c" in
      *useradd*) why="creates the locked system account (no home, no login shell)" ;;
      *"-o root"*) why="creates the parent folder, owned by root" ;;
      *) why="creates the contracts folder, owned by the contracts account" ;;
    esac
    printf '    %s\n      -> %s\n' "$c" "$why"
  done
  say "Choose: [r] the wizard runs them (you type your sudo password), [m] you run them yourself, [q] quit."
  read -r -p "  r/m/q: " choice || choice=q
  case "$choice" in
    r | R)
      for c in "${cmds[@]}"; do
        say "running: $c"
        read -r -a argv <<<"$c"
        # Only the two command shapes `contract init` prints are ever run.
        [[ "${argv[0]}" == sudo && ( "${argv[1]}" == useradd || "${argv[1]}" == install ) ]] \
          || fail "unexpected command from contract init: $c" "run nothing; send this output to the engineer"
        "${argv[@]}" || fail "'$c' failed" "read the message above; fix it (wrong password, name already used) and re-run"
      done ;;
    m | M) pause "Run the commands in another terminal, then press Enter here to continue." ;;
    *) fail "you chose to stop" "re-run when ready" ;;
  esac
else
  skip "$init_out"
fi
getent passwd "$ACCOUNT" >/dev/null || fail "account $ACCOUNT still does not exist" "run the 'sudo useradd ...' command shown above, then re-run"
[[ -d "$CONTRACTS_ROOT" ]] || fail "directory $CONTRACTS_ROOT still does not exist" "run the 'sudo install -d ...' commands shown above, then re-run"
owner=$(stat -c %U "$CONTRACTS_ROOT")
[[ "$owner" == "$ACCOUNT" ]] || fail "$CONTRACTS_ROOT is owned by '$owner', not '$ACCOUNT'" "run: sudo chown $ACCOUNT:$ACCOUNT $CONTRACTS_ROOT"
ok "account $ACCOUNT exists; $CONTRACTS_ROOT is owned by it ($(stat -c '%a' "$CONTRACTS_ROOT"))"

# ---- Step 5: decision-class policy -----------------------------------------------------------
step "Freeze the decision-class policy (one row saying an 'improve.open' operation is a low-risk, two-way door)."
POLICY_FILE="$CONTRACTS_ROOT/policy/decision-classes.md"
if [[ -f "$POLICY_FILE" ]]; then
  if grep -q '^| *improve\.open *|' "$POLICY_FILE"; then
    skip "$POLICY_FILE already has an improve.open row"
  else
    fail "a decision-class policy is frozen at $CONTRACTS_ROOT/policy but has no 'improve.open' row, so the demo's open would go to the owner instead of running" \
      "to replace it (this deletes the frozen policy), run: sudo -u $ACCOUNT rm -rf $CONTRACTS_ROOT/policy   then re-run. Or add an improve.open row to your policy and re-freeze it."
  fi
else
  say "This freezes $D/decision-policy-draft/decision-classes.md. It asks for your sudo password."
  yesno "Freeze it now?" || fail "you chose not to freeze the policy" "re-run when ready"
  "$BIN" contract freeze --policy "$D/decision-policy-draft" || fail "policy freeze failed (error above)" "fix the cause shown, then re-run"
  [[ -f "$POLICY_FILE" ]] || fail "the policy file is not at $POLICY_FILE after freezing" "re-run; if it repeats, report the output above"
  ok "policy frozen"
fi

# ---- Step 6: freeze and verify the contract --------------------------------------------------
step "Freeze the contract (the three claims, written before the run) and verify it."
EXPECTED=$(python3 -c "import json,sys; print(json.load(open(sys.argv[1]))['contract_sha256'])" "$D/results/report-reviewer-absent.json")
say "The dry run in results/ froze these same files; their digest is contract:$EXPECTED"
verify_out=$("$BIN" contract verify "$CONTRACT_ID" 2>&1) && have=$(printf '%s\n' "$verify_out" | grep -oE 'contract:[0-9a-f]{64}' | head -1) || have=""
if [[ -n "$have" ]]; then
  [[ "$have" == "contract:$EXPECTED" ]] || fail "a contract named $CONTRACT_ID is already frozen but with a different digest ($have)" \
    "a frozen contract is never replaced. Remove it as the contracts account (sudo -u $ACCOUNT rm -rf $CONTRACTS_ROOT/owner/$CONTRACT_ID) only if you know it is a stale attempt, then re-run."
  skip "contract $CONTRACT_ID is frozen with the expected digest"
else
  say "This asks for your sudo password."
  yesno "Freeze it now?" || fail "you chose not to freeze the contract" "re-run when ready"
  "$BIN" contract freeze "$D/contract" --id "$CONTRACT_ID" || fail "contract freeze failed (error above)" "fix the cause shown, then re-run"
  verify_out=$("$BIN" contract verify "$CONTRACT_ID" 2>&1) || fail "verify failed after freezing: $verify_out" "re-run; if it repeats, report this output"
  have=$(printf '%s\n' "$verify_out" | grep -oE 'contract:[0-9a-f]{64}' | head -1)
  [[ "$have" == "contract:$EXPECTED" ]] || fail "frozen digest $have differs from the dry-run digest contract:$EXPECTED" "the draft files changed; stop and tell the engineer"
fi
ok "frozen and verified: $have"

# ---- Step 7: open the operation --------------------------------------------------------------
step "Open the operation (a tracked record that says 'the triage agent proposes this note')."
CELL="${XDG_STATE_HOME:-$HOME/.local/state}/sea-forge-demo/$CONTRACT_ID"
mkdir -p "$CELL"
WORLD="demo=$REPO/$D/demo.sea"
POLICY_YAML="$REPO/$D/authority-policy.yaml"
RUNNER_DIGEST=$(cd scripts/improvement && python3 -c 'import paired_runner as p; print(p.verifier_sha256())')
say "cell root:     $CELL   (the demo's own state; safe to delete to start over)"
say "runner digest: $RUNNER_DIGEST   (computed from scripts/improvement/)"
improve() { "$BIN" improve --root "$CELL" --world "$WORLD" --policy "$POLICY_YAML" "$@"; }
card_outcome() { "$BIN" disposition --root "$CELL" card "$OP" 2>/dev/null | sed -n 's/^- Outcome: \*\*\([a-z]*\)\*\*.*/\1/p' | head -1 || true; }
if [[ -f "$CELL/.opened-$OP" ]]; then
  skip "operation $OP was opened earlier"
else
  open_out=$(improve open --contract "$CONTRACT_ID" --proposer "$PROPOSER" --verifier-sha256 "$RUNNER_DIGEST" --operation "$OP" 2>&1) \
    || fail "open failed: $open_out" "if it says the policy or world is wrong, report it; if it mentions the contracts account, redo steps 4-6"
  printf '%s\n' "$open_out" | grep -q '^verdict=Allow' || fail "open did not allow the operation: $open_out" "check that step 5's policy row exists, then re-run"
  touch "$CELL/.opened-$OP"
fi
ok "operation $OP is open"

RUNNER=(python3 "$REPO/scripts/improvement/paired_runner.py" --sea-forge "$BIN")
# run_case NAME CLAIM_INPUTS_FILE: score, report, submit; sets SETTLE_OUT
run_case() {
  local name=$1 inputs=$2 ev="$REPO/$D/run-$1"
  local base=(--repo "$REPO/$D" --evidence-dir "$ev" --contract "$CONTRACT_ID")
  local common=("${base[@]}" --claim-inputs "$inputs")
  # claim inputs name policy-document.md relative to the demo folder
  (cd "$D" && "${RUNNER[@]}" score "${common[@]}" --baseline A --candidate B >/dev/null) || fail "score ($name) failed (error above)" "re-run; if it repeats, report the output"
  (cd "$D" && "${RUNNER[@]}" report "${common[@]}" >/dev/null) || fail "report ($name) failed (error above)" "re-run; if it repeats, report the output"
  SETTLE_OUT=$(cd "$D" && "${RUNNER[@]}" submit "${base[@]}" --operation "$OP" --evaluator "$EVALUATOR" \
    --root "$CELL" --world "$WORLD" --policy "$POLICY_YAML" --problem-key claim-triage-note \
    --cause-hypothesis "synthetic demonstration, no hypothesis" \
    --candidate-digest "$(sha256sum "$REPO/$D/triage-note.json" | cut -d' ' -f1)" 2>&1) || fail "settle ($name) failed: $SETTLE_OUT" "if it says the operation is unknown, delete $CELL/.opened-$OP and re-run"
  printf '%s\n' "$SETTLE_OUT" | sed 's/^/    /'
}
claim_is() { printf '%s\n' "$SETTLE_OUT" | grep -qx "claim $1=$2"; }

# ---- Step 8: reviewer absent -----------------------------------------------------------------
step "Run the case where NO human reviewer has judged yet. Expected: the note is NOT accepted; it is escalated."
state=$(card_outcome)
if [[ "$state" == escalated || "$state" == accepted || "$state" == rejected ]]; then
  skip "operation $OP already settled once (outcome: $state)"
else
  run_case absent "$REPO/$D/claim-inputs-reviewer-absent.json"
  if claim_is C1 supported && claim_is C2 supported && claim_is C3 unresolved \
    && printf '%s\n' "$SETTLE_OUT" | grep -qx 'disposition=escalated' \
    && ! printf '%s\n' "$SETTLE_OUT" | grep -q '^receipt_'; then
    printf '  %sPASS%s reviewer absent: C1 supported, C2 supported, C3 unresolved, escalated, no receipt\n' "$G" "$Z"
  else
    printf '  %sFAIL%s reviewer absent did not give the expected result (see the lines above)\n' "$R" "$Z"
    fail "unexpected outcome for the reviewer-absent case" "report the output above; do not continue to your judgment"
  fi
  "$BIN" disposition --root "$CELL" card "$OP" >"$D/results/owner-run-card-reviewer-absent.md"
fi

# ---- Step 9: owner judgment ------------------------------------------------------------------
step "Your judgment on claim C3 (the only claim a machine cannot decide)."
state=$(card_outcome)
VERDICT=""
if [[ "$state" == accepted || "$state" == rejected ]]; then
  skip "operation $OP already decided (outcome: $state)"
else
  say "You are judging ONE thing: is the triage note's 'coverage_conclusion' right, given the policy?"
  say "  note:   $D/triage-note.json"
  say "  policy: $D/policy-document.md   (clause 4.1)"
  say "The note says: water damage from a burst fixed pipe is covered under clause 4.1 and the claim was"
  say "notified within five working days (loss 2026-11-02, notified 2026-11-04). Everything is synthetic."
  say "The machine already checked that the cited clause is verbatim and that every field is present."
  say "Your answer is recorded under your name as the human attestation."
  read -r -p "  Your name for the record [${USER:-owner}]: " REVIEWER || REVIEWER=""
  REVIEWER=${REVIEWER:-${USER:-owner}}
  while [[ -z "$VERDICT" ]]; do
    read -r -p "  Is the coverage conclusion acceptable? accept / reject: " a || a=quit
    case "$a" in
      accept | reject) VERDICT=$a ;;
      quit) fail "no judgment given" "re-run when you have decided" ;;
      *) warn "type exactly: accept   or   reject" ;;
    esac
  done
  python3 - "$D/claim-inputs-reviewer-present.json" "$D/owner-claim-inputs.json" "$REVIEWER" "$VERDICT" <<'PY'
import json, sys
src, dst, reviewer, verdict = sys.argv[1:5]
d = json.load(open(src))
d["C3"] = {"attestation": {"reviewer": reviewer, "verdict": verdict}}
json.dump(d, open(dst, "w"), indent=2)
PY
  ok "recorded $VERDICT by $REVIEWER in $D/owner-claim-inputs.json"
fi

# ---- Step 10: reviewer present ---------------------------------------------------------------
step "Run the case WITH your judgment. Expected for accept: accepted, with a receipt."
if [[ "$state" == accepted || "$state" == rejected ]]; then
  skip "already settled"
else
  run_case present "$REPO/$D/owner-claim-inputs.json"
  if [[ "$VERDICT" == accept ]]; then
    if claim_is C1 supported && claim_is C2 supported && claim_is C3 supported \
      && printf '%s\n' "$SETTLE_OUT" | grep -qx 'disposition=accepted' \
      && printf '%s\n' "$SETTLE_OUT" | grep -qE '^receipt_ledger_entry=.+' \
      && printf '%s\n' "$SETTLE_OUT" | grep -qE '^residue_sha256=[0-9a-f]{64}$'; then
      printf '  %sPASS%s accepted, with a receipt and residue_sha256\n' "$G" "$Z"
    else
      printf '  %sFAIL%s expected accepted + receipt + residue_sha256\n' "$R" "$Z"
      fail "unexpected outcome for the reviewer-present case" "report the output above"
    fi
  else
    if printf '%s\n' "$SETTLE_OUT" | grep -qx 'disposition=rejected'; then
      printf '  %sPASS%s you rejected the note and the system recorded it as rejected\n' "$G" "$Z"
    else
      printf '  %sFAIL%s expected disposition=rejected\n' "$R" "$Z"
      fail "unexpected outcome after a reject" "report the output above"
    fi
  fi
fi

# ---- Step 11: card ---------------------------------------------------------------------------
step "Write the one-page card for the operation."
CARD="$D/results/owner-run-card-reviewer-present.md"
"$BIN" disposition --root "$CELL" card "$OP" >"$CARD" || fail "could not read the card" "re-run; if it repeats, report the output"
sed 's/^/    /' "$CARD"
ok "card written to $CARD"
say ""
say "Done. To keep the record, commit these (git add -f is not needed):"
say "  $D/run-absent  $D/run-present  $D/owner-claim-inputs.json  $D/results/owner-run-card-*.md"
