#!/usr/bin/env python3
"""Initialize non-secret guest configuration from the host's instance descriptor."""
import json
import os
from pathlib import Path
import shutil
import sys
import uuid

TOOLS = ("bun", "node", "python3", "domainforge", "gauntlet", "realitytrace",
         "context-kernel", "swe-seed", "cognate", "neatcode", "cep", "godspeed-nav")


def main():
    if os.getuid() == 0:
        raise SystemExit("bootstrap must run as the guest user")
    descriptor = json.load(sys.stdin)
    if (set(descriptor) != {"version", "machine_id", "role", "network"}
            or descriptor["version"] != 1 or descriptor["network"] != "offline"
            or descriptor["role"] not in ("personal", "enterprise", "evaluation", "worker", "airgapped")):
        raise SystemExit("invalid instance descriptor")
    uuid.UUID(descriptor["machine_id"])
    missing = [name for name in TOOLS if shutil.which(name) is None]
    if missing:
        raise SystemExit("missing guest tools: " + ", ".join(missing))
    os.umask(0o077)
    directory = Path.home() / ".config" / "godspeed"
    directory.mkdir(parents=True, exist_ok=True, mode=0o700)
    path = directory / "agent-machine.json"
    try:
        with path.open("x", encoding="utf-8") as stream:
            json.dump(descriptor, stream, sort_keys=True)
            stream.write("\n")
    except FileExistsError:
        if json.loads(path.read_text(encoding="utf-8")) != descriptor:
            raise SystemExit("guest already belongs to another instance or profile")
    print("guest bootstrap: local descriptor initialized; applications remain on demand")


if __name__ == "__main__":
    main()
