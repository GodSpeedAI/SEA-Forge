#!/bin/sh
# GodSpeed prebuilt, sudo-free installer (#149).
#
# Installs the prebuilt SEA-Forge / DomainForge release binaries (and, on
# demand, the lazy Gauntlet and Context-Kernel binaries) into a user prefix.
# No rustc, uv, sudo, or package manager is required. Every download is
# verified against the pinned sha256 in manifest.tsv and the install fails
# closed on any mismatch: nothing is extracted or linked from an unverified
# archive.
#
# Usage:
#   install.sh                  install the core tools (idempotent)
#   install.sh --all            install core and lazy tools
#   install.sh --lazy TOOL      install one lazy tool now (gauntlet, context-kernel)
#   install.sh --list           print the pinned plan for this host and exit
#   install.sh --uninstall      remove everything this installer put down
#
# Environment:
#   GODSPEED_PREFIX    install root (default ${XDG_DATA_HOME:-$HOME/.local/share}/godspeed)
#   GODSPEED_BIN_DIR   where command symlinks go (default $HOME/.local/bin)
#   GODSPEED_MANIFEST  manifest path (default: manifest.tsv beside this script)
#   GODSPEED_BASE_URL  fetch <base>/<asset> instead of the GitHub release URL
#                      (mirrors, tests; the sha256 check still applies)
#   GODSPEED_FORCE=1   replace pre-existing command links this installer does not own
#   GODSPEED_UNAME_M / GODSPEED_UNAME_S  override host detection (tests)
#
# Exit codes: 0 ok, 2 usage, 3 unsupported host, 4 checksum mismatch,
#             5 download/extract failure, 6 refused to overwrite foreign file.
set -eu

die() { code=$1; shift; echo "install.sh: error: $*" >&2; exit "$code"; }
say() { echo "install.sh: $*"; }

here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
HOME_DIR=${HOME:-}
[ -n "$HOME_DIR" ] || die 2 "HOME is not set"
PREFIX=${GODSPEED_PREFIX:-${XDG_DATA_HOME:-$HOME_DIR/.local/share}/godspeed}
BIN_DIR=${GODSPEED_BIN_DIR:-$HOME_DIR/.local/bin}
MANIFEST=${GODSPEED_MANIFEST:-$here/manifest.tsv}
TAB=$(printf '\t')

# Symbolic links resolve relative targets from the link's own directory, so
# every derived path must be absolute.
case $PREFIX in /*|"") ;; *) PREFIX=$(pwd)/${PREFIX#./} ;; esac
case $BIN_DIR in /*|"") ;; *) BIN_DIR=$(pwd)/${BIN_DIR#./} ;; esac
STAMP=$PREFIX/.godspeed-install

case $PREFIX in /|""|"$HOME_DIR"|"$HOME_DIR"/) die 2 "refusing unsafe prefix '$PREFIX'" ;; esac

mode=install
lazy_tool=
while [ $# -gt 0 ]; do
    case $1 in
        --uninstall) mode=uninstall ;;
        --all) mode=all ;;
        --list) mode=list ;;
        --lazy) [ $# -ge 2 ] || die 2 "--lazy needs a tool name"; mode=lazy; lazy_tool=$2; shift ;;
        -h|--help) sed -n '2,29p' "$0"; exit 0 ;;
        *) die 2 "unknown argument '$1' (try --help)" ;;
    esac
    shift
done

# ---- uninstall (needs no manifest and no network) ---------------------------
if [ "$mode" = uninstall ]; then
    if [ -d "$BIN_DIR" ]; then
        for l in "$BIN_DIR"/*; do
            [ -L "$l" ] || continue
            t=$(readlink "$l")
            case $t in "$PREFIX"/bin/*) rm -f "$l"; say "removed link $l" ;; esac
        done
    fi
    if [ -d "$PREFIX" ]; then
        [ -f "$STAMP" ] || die 6 "'$PREFIX' has no install stamp; refusing to delete it"
        rm -rf "$PREFIX"
        say "removed $PREFIX"
    else
        say "nothing to remove at $PREFIX"
    fi
    exit 0
fi

# ---- host detection ---------------------------------------------------------
os=${GODSPEED_UNAME_S:-$(uname -s)}
[ "$os" = Linux ] || die 3 "unsupported OS '$os' (Linux only; macOS/Windows use the native packages)"
case ${GODSPEED_UNAME_M:-$(uname -m)} in
    x86_64|amd64) ARCH=x86_64 ;;
    aarch64|arm64) ARCH=aarch64 ;;
    *) die 3 "unsupported architecture '${GODSPEED_UNAME_M:-$(uname -m)}' (x86_64 and aarch64 only)" ;;
esac
[ -f "$MANIFEST" ] || die 2 "manifest not found: $MANIFEST"

# ---- helpers ----------------------------------------------------------------
sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
    elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | cut -d' ' -f1
    else die 5 "need sha256sum or shasum to verify downloads"; fi
}

fetch() { # url dest
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --retry 3 --retry-delay 2 -o "$2" "$1" || return 1
    elif command -v wget >/dev/null 2>&1; then
        wget -q -O "$2" "$1" || return 1
    else
        die 5 "need curl or wget to download"
    fi
}

# Print manifest rows of kind asset for this arch: tool tier repo tag asset sha bins
plan_rows() {
    while IFS=$TAB read -r kind tool tier repo tag arch asset sha bins; do
        [ "$kind" = asset ] && [ "$arch" = "$ARCH" ] || continue
        printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$tool" "$tier" "$repo" "$tag" "$asset" "$sha" "$bins"
    done < "$MANIFEST"
}

report_gaps() {
    while IFS=$TAB read -r kind tool garch reason; do
        [ "$kind" = gap ] || continue
        case $garch in all|"$ARCH") say "GAP: $tool has no prebuilt binary for $ARCH: $reason" ;; esac
    done < "$MANIFEST"
}

if [ "$mode" = list ]; then
    say "host: Linux $ARCH; prefix: $PREFIX; bin dir: $BIN_DIR"
    plan_rows | while IFS=$TAB read -r tool tier repo tag asset sha bins; do
        say "$tier $tool $tag $asset sha256=$sha bins=$bins"
    done
    report_gaps
    exit 0
fi

link_cmd() { # target base
    target=$1; base=$2
    mkdir -p "$PREFIX/bin" "$BIN_DIR"
    rm -f "$PREFIX/bin/$base"
    ln -s "$target" "$PREFIX/bin/$base"
    cmd=$BIN_DIR/$base
    if [ -e "$cmd" ] || [ -L "$cmd" ]; then
        if [ -L "$cmd" ]; then
            case $(readlink "$cmd") in
                "$PREFIX"/bin/*) ;;
                *) [ "${GODSPEED_FORCE:-}" = 1 ] || die 6 "$cmd is a link GodSpeed does not own (set GODSPEED_FORCE=1 to replace)" ;;
            esac
        elif [ "${GODSPEED_FORCE:-}" != 1 ]; then
            die 6 "$cmd exists and is not a GodSpeed link (set GODSPEED_FORCE=1 to replace)"
        fi
        rm -f "$cmd"
    fi
    ln -s "$PREFIX/bin/$base" "$cmd"
}

# Quote a value for safe embedding in a POSIX shell script: 'a'\''b'.
shq() { printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"; }

write_shim() { # tool base
    shim=$PREFIX/bin/$2
    rm -f "$shim"
    q_prefix=$(shq "$PREFIX"); q_bindir=$(shq "$BIN_DIR"); q_tool=$(shq "$1")
    q_mf=$(shq "$PREFIX/libexec/manifest.tsv"); q_inst=$(shq "$PREFIX/libexec/install.sh")
    q_link=$(shq "$PREFIX/bin/$2"); q_msg=$(shq "godspeed: lazy install of $1 did not provide $2")
    cat > "$shim" <<EOF
#!/bin/sh
# GodSpeed lazy shim: fetches a lazy tool (checksum-verified) on first use.
GODSPEED_PREFIX=$q_prefix GODSPEED_BIN_DIR=$q_bindir GODSPEED_MANIFEST=$q_mf \\
    $q_inst --lazy $q_tool >&2 || exit 1
[ -L $q_link ] || { echo $q_msg >&2; exit 1; }
exec $q_link "\$@"
EOF
    chmod 755 "$shim"
    cmd=$BIN_DIR/$2
    if [ -e "$cmd" ] || [ -L "$cmd" ]; then
        [ -L "$cmd" ] && case $(readlink "$cmd") in "$PREFIX"/bin/*) rm -f "$cmd" ;; esac
        [ ! -e "$cmd" ] && [ ! -L "$cmd" ] || [ "${GODSPEED_FORCE:-}" = 1 ] || die 6 "$cmd exists and is not a GodSpeed link (set GODSPEED_FORCE=1 to replace)"
        rm -f "$cmd"
    fi
    ln -s "$PREFIX/bin/$2" "$cmd"
}

install_tool() { # tool tier repo tag asset sha bins
    tool=$1; repo=$3; tag=$4; asset=$5; sha=$6; bins=$7
    store=$PREFIX/store/$tool-$tag-$ARCH
    if [ -f "$store/.sha256" ] && [ "$(cat "$store/.sha256")" = "$sha" ]; then
        say "$tool $tag already installed (verified earlier)"
    else
        url=${GODSPEED_BASE_URL:-https://github.com/$repo/releases/download/$tag}/$asset
        work=$(mktemp -d "${TMPDIR:-/tmp}/godspeed-install.XXXXXX")
        say "fetching $tool $tag ($asset)"
        fetch "$url" "$work/$asset" || { rm -rf "$work"; die 5 "download failed: $url"; }
        got=$(sha256_of "$work/$asset")
        if [ "$got" != "$sha" ]; then
            rm -rf "$work"
            die 4 "checksum mismatch for $asset: expected $sha, got $got; nothing installed"
        fi
        # Refuse archives that escape their directory, before extracting.
        if ! tar -tzf "$work/$asset" > "$work/list" 2>/dev/null; then
            rm -rf "$work"; die 5 "cannot read archive $asset"
        fi
        if grep -E '(^/|(^|/)\.\.(/|$))' "$work/list" >/dev/null; then
            rm -rf "$work"; die 5 "archive $asset contains unsafe paths"
        fi
        mkdir "$work/x"
        tar -xzf "$work/$asset" -C "$work/x" --strip-components=1 || { rm -rf "$work"; die 5 "extract failed: $asset"; }
        oldifs=$IFS; IFS=,
        for b in $bins; do
            [ -f "$work/x/$b" ] || { IFS=$oldifs; rm -rf "$work"; die 5 "$asset is missing expected binary '$b'"; }
            # Confinement: links inside the archive are fine, but the binary's
            # fully resolved path (symlinked parents included) must stay inside
            # the extraction dir, or chmod/linking would touch an outside file.
            root_real=$(cd "$work/x" && pwd -P)
            bin_real=$(readlink -f "$work/x/$b" 2>/dev/null) || bin_real=
            case $bin_real in "$root_real"/*) ;; *) IFS=$oldifs; rm -rf "$work"; die 5 "$asset binary '$b' resolves outside the archive" ;; esac
            chmod 755 "$work/x/$b"
        done
        IFS=$oldifs
        mkdir -p "$PREFIX/store"
        rm -rf "$store"
        mv "$work/x" "$store"
        printf '%s' "$sha" > "$store/.sha256"
        rm -rf "$work"
    fi
    oldifs=$IFS; IFS=,
    for b in $bins; do link_cmd "$store/$b" "$(basename "$b")"; done
    IFS=$oldifs
}

# ---- install ----------------------------------------------------------------
if [ ! -f "$STAMP" ] && [ -d "$PREFIX" ] && [ -n "$(ls -A "$PREFIX")" ]; then
    die 6 "'$PREFIX' is not empty and was not created by this installer; refusing to claim it"
fi
mkdir -p "$PREFIX/libexec"
[ -f "$STAMP" ] || printf 'godspeed installer prefix\n' > "$STAMP"
[ "$0" -ef "$PREFIX/libexec/install.sh" ] || cp "$0" "$PREFIX/libexec/install.sh"
chmod 755 "$PREFIX/libexec/install.sh"
[ "$MANIFEST" -ef "$PREFIX/libexec/manifest.tsv" ] || cp "$MANIFEST" "$PREFIX/libexec/manifest.tsv"

if [ "$mode" = lazy ]; then
    found=
    plan_rows > "$PREFIX/.plan.$$"
    while IFS=$TAB read -r tool tier repo tag asset sha bins; do
        [ "$tool" = "$lazy_tool" ] || continue
        found=1
        install_tool "$tool" "$tier" "$repo" "$tag" "$asset" "$sha" "$bins"
    done < "$PREFIX/.plan.$$"
    rm -f "$PREFIX/.plan.$$"
    [ -n "$found" ] || die 2 "no manifest entry for '$lazy_tool' on $ARCH"
    exit 0
fi

plan_rows > "$PREFIX/.plan.$$"
while IFS=$TAB read -r tool tier repo tag asset sha bins; do
    if [ "$tier" = core ] || [ "$mode" = all ]; then
        install_tool "$tool" "$tier" "$repo" "$tag" "$asset" "$sha" "$bins"
    else
        oldifs=$IFS; IFS=,
        for b in $bins; do
            base=$(basename "$b")
            # Keep an already-installed lazy tool; otherwise (re)write the shim.
            store=$PREFIX/store/$tool-$tag-$ARCH
            if [ -f "$store/.sha256" ] && [ "$(cat "$store/.sha256")" = "$sha" ]; then
                link_cmd "$store/$b" "$base"
            else
                write_shim "$tool" "$base"
            fi
        done
        IFS=$oldifs
        say "$tool $tag will be fetched on first use"
    fi
done < "$PREFIX/.plan.$$"
rm -f "$PREFIX/.plan.$$"
report_gaps
say "done. Ensure $BIN_DIR is on PATH."
