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


## Deployment lifecycle (Linux host)

The artifact includes the Python 3.11+ standard-library launcher and five
versioned JSON profiles. It is an operator-side program, not an agent harness.
The pinned native runner must be installed and its assets fetched first.
The launcher requires the outer sandbox to be available; a host that cannot
satisfy this requirement is refused, not silently run without confinement.
Use a private local directory and always use the launcher for disk operations.

    python3 agent-machine.py create --state ./local-machine --image ./agent-machine.ext4.gz
    python3 agent-machine.py bootstrap --state ./local-machine
    python3 agent-machine.py doctor --state ./local-machine --guest
    python3 agent-machine.py start --state ./local-machine

Create verifies the artifact checksum, creates a private disk and a distinct
host-managed UUID, and refuses to overwrite an existing instance. The guest
bootstrap runs as the guest user, verifies the installed tools, and writes
a non-secret descriptor under ~/.config/godspeed. Re-running it with the same
descriptor is safe. No app is promoted to a running service merely by being
installed; database initialization, model endpoints, credentials, domain
applications, and Cognate bindings still require their actual deployment
contracts. No agent is needed to reconstruct the established local setup.

The evaluation and airgapped profiles are offline. The personal, enterprise,
and worker profiles require an explicitly named tailnet and may optionally
identify the existing host-side cell root:

    python3 agent-machine.py create --state ./personal-machine \
        --image ./agent-machine.ext4.gz --profile profiles/personal.json \
        --tailnet YOUR-TAILNET-DNS-SUFFIX --cell-root /path/to/authorized/cell
    python3 agent-machine.py enroll --state ./personal-machine \
        --authorize-host-enrollment
    python3 agent-machine.py doctor --state ./personal-machine --guest

Enrollment reuses a connected host identity in the expected tailnet. It refuses
a mismatched existing tailnet and requires explicit authorization before running
the host's Tailscale CLI. For unattended first enrollment, supply
--auth-key-file pointing to an operator-owned mode-0600 file outside the image.
The launcher passes the file reference, never the key, to tailscale up.
Use a restricted, one-off key and operator-administered tailnet grants.
The launcher neither installs Tailscale nor changes tailnet ACLs, enables SSH,
advertises routes, forces reauthentication, or exposes a guest network.
The Tailscale daemon owns persistent host identity, not the guest disk.

**Connectivity boundary:** unkernel-rs v0.8.0 implements opt-in TCP NAT with
CGNAT blocked by default. Its DNS allowlist is domain/subdomain and resolved-IP
based, not a per-operation authority gate. The upstream JS SDK's embedded
Tailscale client has not been established in this native runtime. We do not
enable --allow-lan, mount the SEA-Forge socket, or expose SFWP over TCP.
The host can join the mesh, but a guest-to-host governed capability transport
is not yet implemented or qualified. Connected profiles therefore refuse
normal launch until that boundary exists; explicitly use --local-only for
local development, with no guest network:

    python3 agent-machine.py start --state ./personal-machine --local-only

Doctor separates host tailnet connectivity, local socket reachability, guest
installation smoke, and unresolved authority/capability readiness. A reachable
socket is not a verified authority decision. A connected profile returns a
nonzero status until a governed bridge is qualified. Do not interpret the
installation smoke as proof of federation or production containment.

## Recovery

Stop the guest before copying its disk. The launcher takes a per-instance
exclusive lock during all operations (direct invocations of the upstream
runner must not be used concurrently). Checkpoints copy the disk and bind its
digest to that instance's UUID. They may contain sensitive working data, so
keep them private. They are not sanitized templates or transferable identities.

    python3 agent-machine.py checkpoint --state ./local-machine --checkpoint ./local-backup
    python3 agent-machine.py restore --state ./local-machine --checkpoint ./local-backup --replace

Restore verifies the copy and refuses another instance's checkpoint; the
previous disk remains available as before-restore-*.ext4. This is a cold disk
checkpoint, not a live memory snapshot or cross-host migration. Create a new
instance from the clean golden artifact for a safe independent starting point.

## Verification and next settlement

Host tests: python3 -m unittest discover -s packaging/agent-machine -p test_deploy.py -v.
CI still requires a fresh offline installation smoke before artifact upload.
The provisioning command timeout is explicitly bounded at 30 minutes (rather
than upstream's 30 seconds), with a 31-minute VM deadline and a separate
120-second smoke timeout.

Live qualification remains: successful ARM64 artifact build; two independent
instances; supported outer containment on the actual host; a guest-to-host
transport bound to a trusted workload identity and existing SEA-Forge authority
and evidence contracts; a real Cognate remote provider invocation with
positive and denied/revoked controls; restart and disconnect recovery. No new
federation protocol is introduced by the deployment launcher.
