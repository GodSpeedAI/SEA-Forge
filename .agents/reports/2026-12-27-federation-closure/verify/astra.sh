#!/bin/bash
# astra.sh PROMPT OUT: one independent check. It sees the published code and results only, read-only, and nothing else of this computer.
V=${VERIFY_DIR:?the folder with workbench, horizon, sea-forge, domainforge, results}
timeout ${T:-1500} bwrap --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --ro-bind /etc /etc --ro-bind-try /run/systemd/resolve /run/systemd/resolve --ro-bind-try /mnt/wsl/resolv.conf /mnt/wsl/resolv.conf --proc /proc --dev /dev --tmpfs /tmp --tmpfs $H \
 --ro-bind $R $R --bind ~/.codex/auth.json $H/.codex/auth.json --ro-bind $V/workbench /check/workbench --ro-bind $V/horizon /check/horizon --ro-bind $V/sea-forge /check/sea-forge --ro-bind $V/domainforge /check/domainforge --ro-bind $V/results /check/results --chdir /check --unshare-pid --die-with-parent --clearenv --setenv HOME $H --setenv PATH /usr/bin:/bin \
 $C exec --skip-git-repo-check --dangerously-bypass-approvals-and-sandbox -m gpt-6.3-astra -c model_reasoning_effort=medium - < "$1" > "$2" 2> "$2.err"; echo "exit $?"
