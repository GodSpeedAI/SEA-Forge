# Agent Machine image

A prepared Debian ARM64 computer for agentic software. Build on Linux ARM64
with the existing unkernel-rs v0.8.0 release, pinned upstream Unkernel
v0.3.0-261130-3ef745b. No new emulator, operating system or agent harness.

The guest contains Bun, Node, Python, common development tools, DomainForge,
Cognate SDK/CLI, Gauntlet, RealityTrace, Context Kernel, NeatCode, SWE_SEED,
CEP and GodSpeed-Agent. PostgreSQL is installed for later Gauntlet setup;
its database credentials and initialization belong to the deployment.
The default CEP source is main, not the unmerged calibration branch.
The host-side SEA-Forge authority daemon and Horizon operator interface are
deliberately not installed inside the guest. Neither is required to boot
the standalone computer. No host bridge or model credential is provisioned.

## Build

The branch-scoped Agent Machine workflow builds and uploads the disk only
after a second, offline boot runs the installation smoke as the guest user.
Locally, on an ARM64 Linux machine with Rust/Cargo, curl, git, tar, e2fsprogs,
gzip and adequate disk space:

    bash packaging/agent-machine/build.sh ./agent-machine-out

Published native packages are selected by exact release and asset name and
checked against their published SHA-256 files. npm direct dependencies and
Git source commits are pinned; Debian and transitive registry dependencies
are not fully locked, so the build is repeatable but not bit-reproducible.
The image includes installed Debian and Python inventories.

## Run

Download the workflow artifact; verify SHA256SUMS; decompress the image
into a private working copy. Install the matching unkernel-rs release
for your host from https://github.com/NJannasch/unkernel-rs/releases/tag/v0.8.0,
verify its published checksum, and run:

    sha256sum -c SHA256SUMS
    gzip -dk agent-machine.ext4.gz
    unkernel-rs fetch
    unkernel-rs shell --distro debian --mem 2048 --sandbox --disk ./agent-machine.ext4

The disk is a persistent overlay, not a bootable bare-metal ISO. The runner
fetches the matching kernel and Debian base separately. Copy the disk for
each independent instance; do not share it across simultaneous writers.
Linux --sandbox is the upstream outer OS sandbox; use the documented
platform-specific controls on other hosts.

## Scope and boundaries

Build networking is opt-in to obtain dependencies. The runtime example has
no network and no host mounts by default. Do not expose unrestricted host
mounts, host networking, credentials or the SEA-Forge socket as a substitute
for governed capabilities. A separately authorized host integration must
use the existing SEA-Forge authority interface. Model access (API/local)
and PostgreSQL/application setup are deployment-specific. Browser/extension
boot, host bridge, production service supervision, restore and isolation
qualification are separate from this installation smoke. Do not claim they
have been established by this image build.
