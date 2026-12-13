#!/bin/sh
# Shell-level tests for scripts/install/install.sh (#149). Hermetic: fake
# release assets are served over file:// and nothing touches the real HOME.
# Usage: scripts/install/test-install.sh
set -u
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
installer=$here/install.sh
TAB=$(printf '\t')
T=$(mktemp -d "${TMPDIR:-/tmp}/godspeed-install-test.XXXXXX")
trap '[ -n "${KEEP:-}" ] || rm -rf "$T"' EXIT
pass=0; fail=0
ok()   { pass=$((pass + 1)); echo "ok   - $1"; }
nok()  { fail=$((fail + 1)); echo "FAIL - $1"; }
check() { # desc cmd...
    d=$1; shift
    if "$@" >/dev/null 2>&1; then ok "$d"; else nok "$d"; fi
}
sha() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }

# Fake release server: one core tarball (flat bins) and one lazy tarball (bin/ subdir).
srv=$T/srv; mkdir -p "$srv" "$T/b/core-1/" "$T/b/lazy-1/bin"
printf '#!/bin/sh\necho core-ok\n' > "$T/b/core-1/alpha"; cp "$T/b/core-1/alpha" "$T/b/core-1/beta"
printf '#!/bin/sh\necho lazy-ok\n' > "$T/b/lazy-1/bin/gamma"
chmod +x "$T/b/core-1/alpha" "$T/b/core-1/beta" "$T/b/lazy-1/bin/gamma"
tar -czf "$srv/core.tar.gz" -C "$T/b" core-1
tar -czf "$srv/lazy.tar.gz" -C "$T/b" lazy-1
cp "$srv/core.tar.gz" "$T/core.orig.tgz"; cp "$srv/lazy.tar.gz" "$T/lazy.orig.tgz"
core_sha=$(sha "$srv/core.tar.gz"); lazy_sha=$(sha "$srv/lazy.tar.gz")
mk_manifest() { # file core_sha
    : > "$1"
    for a in x86_64 aarch64; do
        printf 'asset\tcore\tcore\to/r\tv1\t%s\tcore.tar.gz\t%s\talpha,beta\n' "$a" "$2" >> "$1"
        printf 'asset\tgamma\tlazy\to/r\tv1\t%s\tlazy.tar.gz\t%s\tbin/gamma\n' "$a" "$lazy_sha" >> "$1"
    done
    printf 'gap\tdelta\tall\tno prebuilt asset (test)\n' >> "$1"
}
mk_manifest "$T/good.tsv" "$core_sha"
mk_manifest "$T/bad.tsv" "0000000000000000000000000000000000000000000000000000000000000000"

run() { # name manifest args... ; sets up a fresh HOME per scenario via $H
    m=$1; shift
    HOME=$H GODSPEED_PREFIX=$H/prefix GODSPEED_BIN_DIR=$H/bin GODSPEED_MANIFEST=$m \
        GODSPEED_BASE_URL=file://$srv GODSPEED_UNAME_S=Linux GODSPEED_UNAME_M=${ARCH_UNDER_TEST:-x86_64} \
        sh "$installer" "$@"
}

# 1. fresh install of core, lazy shim present, binaries run
H=$T/h1; mkdir -p "$H"
run "$T/good.tsv" >"$T/o1" 2>&1; rc=$?
[ $rc -eq 0 ] && ok "fresh install exits 0" || { nok "fresh install exits 0 (rc=$rc)"; cat "$T/o1"; }
[ "$("$H/bin/alpha")" = core-ok ] && ok "core binary runs through bin link" || nok "core binary runs through bin link"
check "bin link points into prefix" sh -c "readlink '$H/bin/alpha' | grep -q '$H/prefix/bin/'"
grep -q "GAP: delta" "$T/o1" && ok "gap is reported" || nok "gap is reported"
check "lazy shim installed, tool not yet fetched" sh -c "[ -x '$H/bin/gamma' ] && [ ! -d '$H/prefix/store/gamma-v1-'* ]"

# 2. lazy fetch on first use
[ "$(GODSPEED_BASE_URL=file://$srv "$H/bin/gamma" 2>/dev/null)" = lazy-ok ] && ok "lazy tool fetched and run on first use" || nok "lazy tool fetched and run on first use"
check "lazy tool now a real link" sh -c "[ -d '$H/prefix/store/gamma-v1-'* ] && [ -L '$H/prefix/bin/gamma' ]"

# 3. idempotent re-run (and offline: server gone, verified store reused)
mv "$srv" "$T/srv.gone"
run "$T/good.tsv" >"$T/o3" 2>&1; rc=$?
mv "$T/srv.gone" "$srv"
[ $rc -eq 0 ] && ok "re-run is idempotent and needs no network" || { nok "re-run idempotent (rc=$rc)"; cat "$T/o3"; }
grep -q "already installed" "$T/o3" && ok "re-run reuses verified store" || nok "re-run reuses verified store"
[ "$("$H/bin/gamma")" = lazy-ok ] && ok "lazy link survives re-run" || nok "lazy link survives re-run"

# 4. uninstall removes links and prefix, leaves foreign files alone
echo keep > "$H/bin/foreign"
run "$T/good.tsv" --uninstall >"$T/o4" 2>&1; rc=$?
[ $rc -eq 0 ] && ok "uninstall exits 0" || nok "uninstall exits 0 (rc=$rc)"
check "uninstall removed prefix" sh -c "[ ! -e '$H/prefix' ]"
check "uninstall removed bin links" sh -c "[ ! -e '$H/bin/alpha' ] && [ ! -L '$H/bin/alpha' ] && [ ! -L '$H/bin/gamma' ]"
check "uninstall left foreign file" sh -c "[ -f '$H/bin/foreign' ]"
run "$T/good.tsv" --uninstall >/dev/null 2>&1 && ok "uninstall twice is fine" || nok "uninstall twice is fine"

# 5. checksum mismatch: refuse, install nothing
H=$T/h5; mkdir -p "$H"
run "$T/bad.tsv" >"$T/o5" 2>&1; rc=$?
[ $rc -eq 4 ] && ok "checksum mismatch refused with exit 4" || nok "checksum mismatch refused with exit 4 (rc=$rc)"
grep -q "checksum mismatch" "$T/o5" && ok "mismatch message is explicit" || nok "mismatch message is explicit"
check "mismatch installed nothing" sh -c "[ ! -e '$H/bin/alpha' ] && [ ! -L '$H/bin/alpha' ] && [ ! -d '$H/prefix/store' ]"

# 6. unsupported architecture / OS
H=$T/h6; mkdir -p "$H"
ARCH_UNDER_TEST=riscv64 run "$T/good.tsv" >"$T/o6" 2>&1; rc=$?
[ $rc -eq 3 ] && ok "unsupported arch refused with exit 3" || nok "unsupported arch refused with exit 3 (rc=$rc)"
check "unsupported arch installed nothing" sh -c "[ ! -e '$H/prefix' ] && [ ! -e '$H/bin' ]"
HOME=$H GODSPEED_PREFIX=$H/prefix GODSPEED_BIN_DIR=$H/bin GODSPEED_MANIFEST=$T/good.tsv GODSPEED_UNAME_S=Darwin GODSPEED_UNAME_M=x86_64 sh "$installer" >/dev/null 2>&1
[ $? -eq 3 ] && ok "non-Linux refused with exit 3" || nok "non-Linux refused with exit 3"

# 7. aarch64 selects aarch64 rows; foreign binary in bin dir is not clobbered
H=$T/h7; mkdir -p "$H/bin"; echo mine > "$H/bin/alpha"
ARCH_UNDER_TEST=arm64 run "$T/good.tsv" >"$T/o7" 2>&1; rc=$?
[ $rc -eq 6 ] && ok "refuses to overwrite a foreign command (exit 6)" || nok "refuses to overwrite a foreign command (rc=$rc)"
[ "$(cat "$H/bin/alpha")" = mine ] && ok "foreign command untouched" || nok "foreign command untouched"
GODSPEED_FORCE=1 ARCH_UNDER_TEST=arm64 run "$T/good.tsv" >"$T/o7" 2>&1 && ok "GODSPEED_FORCE replaces it; arm64 maps to aarch64" || nok "GODSPEED_FORCE replaces it"

# 8. tar traversal refused even with a matching checksum
H=$T/h8; mkdir -p "$H" "$T/evil/x"
echo pwn > "$T/evil/pwn"
tar -czf "$T/evil.tar.gz" -C "$T/evil/x" --transform='s,^,../,' -P . 2>/dev/null || tar -czf "$T/evil.tar.gz" -C "$T/evil" -P --transform='s,^pwn,/tmp/pwn,' pwn 2>/dev/null
cp "$T/evil.tar.gz" "$srv/core.tar.gz"
mk_manifest "$T/evil.tsv" "$(sha "$srv/core.tar.gz")"
run "$T/evil.tsv" >"$T/o8" 2>&1; rc=$?
[ $rc -eq 5 ] && grep -q "unsafe paths" "$T/o8" && ok "unsafe archive refused (rc=$rc)" || nok "unsafe archive refused"

# 9. the checked-in manifest is well formed for both arches
m=$here/manifest.tsv
bad=$(grep -v '^#' "$m" | awk -F'\t' '$1=="asset" && ($8 !~ /^[0-9a-f]{64}$/ || NF != 9) {print NR}')
[ -z "$bad" ] && ok "manifest rows have 9 fields and 64-hex sha256" || nok "manifest malformed rows: $bad"
for a in x86_64 aarch64; do
    n=$(grep -c "^asset${TAB}[a-z-]*${TAB}[a-z]*${TAB}[^${TAB}]*${TAB}[^${TAB}]*${TAB}${a}${TAB}" "$m")
    [ "$n" -eq 4 ] && ok "manifest has 4 assets for $a" || nok "manifest has 4 assets for $a (got $n)"
done
H=$T/h9; mkdir -p "$H"
GODSPEED_MANIFEST=$m HOME=$H GODSPEED_PREFIX=$H/p GODSPEED_BIN_DIR=$H/b GODSPEED_UNAME_S=Linux GODSPEED_UNAME_M=aarch64 sh "$installer" --list 2>&1 | grep -q "GAP: sxr" \
    && ok "real manifest --list reports sxr gap" || nok "real manifest --list reports sxr gap"

# 10. review hardening (#149 / PR #247)
cp "$T/core.orig.tgz" "$srv/core.tar.gz"; cp "$T/lazy.orig.tgz" "$srv/lazy.tar.gz"
# 10a. relative GODSPEED_PREFIX is absolutised: links must resolve
H=$T/h10a; mkdir -p "$H/cwd"
( cd "$H/cwd" && HOME=$H GODSPEED_PREFIX=./rel GODSPEED_BIN_DIR=$H/bin GODSPEED_MANIFEST=$T/good.tsv GODSPEED_BASE_URL=file://$srv \
    GODSPEED_UNAME_S=Linux GODSPEED_UNAME_M=x86_64 sh "$installer" >"$T/o10a" 2>&1 )
[ "$("$H/bin/alpha" 2>/dev/null)" = core-ok ] && ok "relative prefix yields working command links" || nok "relative prefix yields working command links"

# 10b. lazy shim is valid shell and runs when the prefix contains an apostrophe
H="$T/h10b/O'Brien"; mkdir -p "$H"
HOME=$H GODSPEED_PREFIX="$H/prefix" GODSPEED_BIN_DIR="$H/bin" GODSPEED_MANIFEST=$T/good.tsv GODSPEED_BASE_URL=file://$srv \
    GODSPEED_UNAME_S=Linux GODSPEED_UNAME_M=x86_64 sh "$installer" >"$T/o10b" 2>&1
sh -n "$H/prefix/bin/gamma" 2>/dev/null && ok "shim with apostrophe prefix parses" || nok "shim with apostrophe prefix parses"
[ "$(GODSPEED_BASE_URL=file://$srv "$H/bin/gamma" 2>/dev/null)" = lazy-ok ] && ok "shim with apostrophe prefix runs" || nok "shim with apostrophe prefix runs"

# 10c. an expected binary that is a symlink to an outside file is refused, and the outside file is untouched
H=$T/h10c; mkdir -p "$H" "$T/c/core-1"
echo outside > "$T/outside.txt"; chmod 644 "$T/outside.txt"
ln -s "$T/outside.txt" "$T/c/core-1/alpha"; cp "$T/b/core-1/beta" "$T/c/core-1/beta"
tar -czf "$srv/core.tar.gz" -C "$T/c" core-1
mk_manifest "$T/c.tsv" "$(sha "$srv/core.tar.gz")"
run "$T/c.tsv" >"$T/o10c" 2>&1; rc=$?
[ $rc -eq 5 ] && ok "symlinked expected binary refused" || nok "symlinked expected binary refused (rc=$rc)"
[ "$(stat -c %a "$T/outside.txt")" = 644 ] && ok "outside file mode untouched" || nok "outside file mode untouched"
# symlinked parent directory escaping the extraction dir
rm -rf "$T/c"; mkdir -p "$T/c/core-1" "$T/outdir"
printf '#!/bin/sh\n' > "$T/outdir/gamma"; chmod 644 "$T/outdir/gamma"
ln -s "$T/outdir" "$T/c/core-1/bin"; cp "$T/b/core-1/beta" "$T/c/core-1/alpha"
tar -czf "$srv/lazy.tar.gz" -C "$T/c" core-1
printf 'asset\tgamma\tlazy\to/r\tv1\tx86_64\tlazy.tar.gz\t%s\tbin/gamma\n' "$(sha "$srv/lazy.tar.gz")" > "$T/c2.tsv"
H=$T/h10c2; mkdir -p "$H"
run "$T/c2.tsv" --lazy gamma >"$T/o10c2" 2>&1; rc=$?
[ $rc -eq 5 ] && ok "binary behind symlinked parent refused" || nok "binary behind symlinked parent refused (rc=$rc)"
[ "$(stat -c %a "$T/outdir/gamma")" = 644 ] && ok "outside dir file mode untouched" || nok "outside dir file mode untouched"
cp "$T/core.orig.tgz" "$srv/core.tar.gz"; cp "$T/lazy.orig.tgz" "$srv/lazy.tar.gz"

# 10d. a nonempty, unstamped prefix is not claimed; empty and stamped prefixes still work
H=$T/h10d; mkdir -p "$H/prefix"; echo mine > "$H/prefix/notes.txt"
run "$T/good.tsv" >"$T/o10d" 2>&1; rc=$?
[ $rc -eq 6 ] && ok "nonempty unstamped prefix refused (exit 6)" || nok "nonempty unstamped prefix refused (rc=$rc)"
check "foreign prefix has no stamp and keeps its file" sh -c "[ ! -e '$H/prefix/.godspeed-install' ] && [ -f '$H/prefix/notes.txt' ]"
run "$T/good.tsv" --uninstall >/dev/null 2>&1; [ -f "$H/prefix/notes.txt" ] && ok "uninstall leaves unstamped prefix alone" || nok "uninstall leaves unstamped prefix alone"
H=$T/h10d2; mkdir -p "$H/prefix"
run "$T/good.tsv" >/dev/null 2>&1 && run "$T/good.tsv" >/dev/null 2>&1 && ok "empty prefix installs and stamped rerun works" || nok "empty prefix installs and stamped rerun works"

# 11. clean-host acceptance enforcement (fake server + doctor, hermetic)
acc=$here/clean-host-acceptance.sh
fk=$T/fk; mkdir -p "$fk/p/s-1"
cat > "$fk/p/s-1/sea-forge-server" <<'EOS'
#!/bin/sh
exec python3 -c 'import socket,os,sys,time; s=socket.socket(socket.AF_UNIX); s.bind(os.path.join(os.environ["SEA_FORGE_ROOT"],"a.sock")); s.listen(1); time.sleep(30)'
EOS
cat > "$fk/p/s-1/godspeed" <<'EOS'
#!/bin/sh
echo '{"checks":[]}'; exit "${FAKE_DOCTOR_RC:-1}"
EOS
chmod +x "$fk/p/s-1/sea-forge-server" "$fk/p/s-1/godspeed"
tar -czf "$srv/fake.tar.gz" -C "$fk/p" s-1
fsha=$(sha "$srv/fake.tar.gz")
for a in x86_64 aarch64; do
    printf 'asset\tfake\tcore\to/r\tv1\t%s\tfake.tar.gz\t%s\tsea-forge-server,godspeed\n' "$a" "$fsha"
done > "$T/fake.tsv"
acc_run() { # doctor_rc extra_system_path
    H=$T/acc$1$$; rm -rf "$H"; mkdir -p "$H"
    HOME=$H GODSPEED_PREFIX=$H/prefix GODSPEED_BIN_DIR=$H/bin GODSPEED_MANIFEST=$T/fake.tsv GODSPEED_BASE_URL=file://$srv \
        GODSPEED_ACCEPT_SYSTEM_PATH=/usr/bin:/bin${2:+:$2} FAKE_DOCTOR_RC=$1 \
        sh "$acc" --skip-lazy --out "$H/ev.json" >"$H/out" 2>&1
}
if command -v python3 >/dev/null 2>&1; then
    acc_run 1; rc=$?
    [ $rc -eq 0 ] && ok "acceptance passes with degraded doctor (exit 1)" || { nok "acceptance passes with degraded doctor (rc=$rc)"; cat "$H/out"; }
    acc_run 2; rc=$?
    [ $rc -ne 0 ] && grep -q 'doctor_failed(rc=2)' "$H/ev.json" && ok "acceptance fails on broken doctor (exit 2)" || nok "acceptance fails on broken doctor (rc=$rc)"
else
    echo "skip - python3 missing, acceptance fakes not run"
fi
mkdir -p "$T/fakerust"; printf '#!/bin/sh\n' > "$T/fakerust/rustc"; chmod +x "$T/fakerust/rustc"
acc_run 1 "$T/fakerust"; rc=$?
[ $rc -eq 2 ] && grep -q 'not a clean host' "$H/out" && [ ! -e "$H/prefix" ] && ok "acceptance rejects a host where rustc is visible" || nok "acceptance rejects a host where rustc is visible (rc=$rc)"

echo "passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
