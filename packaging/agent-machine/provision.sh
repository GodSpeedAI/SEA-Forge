#!/usr/bin/env bash
set -euo pipefail
test "$(uname -m)" = aarch64
test "$(id -u)" = 0
export DEBIAN_FRONTEND=noninteractive
# Avoid starting package services while creating a golden image.
policy=/usr/sbin/policy-rc.d
made_policy=0
if [ ! -e "$policy" ]; then
  printf '#!/bin/sh\nexit 101\n' > "$policy"
  chmod 0755 "$policy"
  made_policy=1
fi
trap 'if [ "$made_policy" = 1 ]; then rm -f "$policy"; fi' EXIT
apt-get update
apt-get install -y --no-install-recommends ca-certificates curl git unzip \
  python3 python3-venv python3-pip nodejs npm build-essential pkg-config \
  libssl-dev postgresql jq ripgrep file openssh-client
apt-get install -y --no-install-recommends /build-input/*.deb
install -d -m 0755 /opt/godspeed /opt/godspeed/bin
unzip -q /build-input/bun-linux-aarch64.zip -d /tmp/godspeed-bun
install -m 0755 /tmp/godspeed-bun/bun-linux-aarch64/bun /usr/local/bin/bun
ln -sfn /usr/local/bin/bun /usr/local/bin/bunx
rm -rf /tmp/godspeed-bun
install -m 0755 /build-input/swe-seed /usr/local/bin/swe-seed

# Cognate is an SDK, not a long-running service. Install the published
# runtime and CLI into a shared application workspace for future use.
install -d -m 0755 /opt/godspeed/sdk
cd /opt/godspeed/sdk
printf '{"name":"godspeed-agent-machine","private":true,"dependencies":{"@godspeedai/cognate":"0.11.0","@godspeedai/cognate-cli":"0.11.0","@godspeedai/neatcode":"1.2.0"}}\n' > package.json
bun install
ln -sfn /opt/godspeed/sdk/node_modules/.bin/cognate /usr/local/bin/cognate
ln -sfn /opt/godspeed/sdk/node_modules/.bin/neatcode /usr/local/bin/neatcode

# Projects without native releases: install from recorded source commits.
python3 -m venv /opt/godspeed/python
/opt/godspeed/python/bin/pip install --no-cache-dir \
  'git+https://github.com/GodSpeedAI/canonical-evaluation-protocol.git@d6d3b9662e4065713ce94803d33356b1bee93be8' \
  'git+https://github.com/GodSpeedAI/GodSpeed-Agent.git@ff8230e3902dadf2eb839189a12dd5dabca6ded6'
ln -sfn /opt/godspeed/python/bin/cep /usr/local/bin/cep
ln -sfn /opt/godspeed/python/bin/godspeed-nav /usr/local/bin/godspeed-nav
/opt/godspeed/python/bin/pip freeze > /opt/godspeed/python-installed.txt
install -m 0755 /build-input/smoke.sh /opt/godspeed/smoke.sh
install -m 0755 /build-input/guest-bootstrap.py /opt/godspeed/guest-bootstrap.py
dpkg-query -W > /opt/godspeed/debian-installed.txt
bun --version
apt-get clean
rm -rf /var/lib/apt/lists/*
# No model credentials, production database, SEA-Forge authority daemon,
# host socket, or live host access belongs in this disk.
sync
