#!/bin/sh
set -eu
test "$(uname -m)" = aarch64
test "$(id -u)" != 0
test ! -e /build-input
test -x /opt/godspeed/guest-bootstrap.py
for app in bun node python3 domainforge gauntlet realitytrace context-kernel swe-seed cognate neatcode cep godspeed-nav; do
  command -v "$app"
done
bun --version
bun -e 'if (2+2 !== 4) process.exit(1); console.log("Bun execution OK")'
domainforge --version
gauntlet --version
realitytrace --version
context-kernel --version
swe-seed --help >/dev/null
cognate --help >/dev/null
neatcode --help >/dev/null
cep --help >/dev/null
godspeed-nav --help >/dev/null
(cd /opt/godspeed/sdk && bun -e 'await import("@godspeedai/cognate"); console.log("Cognate import OK")')
f=$(mktemp)
printf 'guest write OK\n' > "$f"
cat "$f"
rm "$f"
echo "Agent Machine installation smoke passed (not a production or host-boundary qualification)."
