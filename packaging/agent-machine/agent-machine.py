#!/usr/bin/env python3
"""Host-side Agent Machine lifecycle. Never grants guest network or authority."""
import argparse
import contextlib
import fcntl
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import socket
import stat
import subprocess
import sys
import uuid

HERE = Path(__file__).resolve().parent
PROFILES = ("personal", "enterprise", "evaluation", "worker", "airgapped")
TOOLS = ("bun", "node", "python3", "domainforge", "gauntlet", "realitytrace",
         "context-kernel", "swe-seed", "cognate", "neatcode", "cep", "godspeed-nav")


class Refused(Exception):
    pass


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path, value):
    temporary = path.with_name("." + path.name + "." + uuid.uuid4().hex)
    try:
        with temporary.open("x", encoding="utf-8") as stream:
            os.chmod(temporary, 0o600)
            json.dump(value, stream, indent=2, sort_keys=True)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary, path)
    finally:
        temporary.unlink(missing_ok=True)


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def check_image(image, sums):
    if not image.is_file() or not sums.is_file():
        raise Refused("image or SHA256SUMS missing")
    matches = []
    for line in sums.read_text(encoding="utf-8").splitlines():
        fields = line.split(maxsplit=1)
        if len(fields) == 2 and fields[1].lstrip("*").removeprefix("./") == image.name:
            matches.append(fields[0])
    if len(matches) != 1 or not re.fullmatch("[a-fA-F0-9]{64}", matches[0]):
        raise Refused("expected one SHA-256 entry for image")
    if sha256(image) != matches[0].lower():
        raise Refused("image checksum mismatch")
    return matches[0].lower()


def validate_profile(profile):
    if set(profile) != {"version", "role", "network"} or type(profile["version"]) is not int or profile["version"] != 1:
        raise Refused("unsupported deployment profile")
    if profile["role"] not in PROFILES or profile["network"] not in ("offline", "host-tailscale"):
        raise Refused("unsupported role or network")
    if profile["role"] in ("airgapped", "evaluation") and profile["network"] != "offline":
        raise Refused("offline profile cannot enable networking")
    return profile


def normalized_tailnet(value):
    value = value.lower().rstrip(".")
    if not re.fullmatch(r"[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?", value) or "." not in value:
        raise Refused("expected tailnet DNS suffix, not an IP, URL, or token")
    return value


def create(args):
    profile = validate_profile(read_json(args.profile))
    if profile["network"] == "host-tailscale" and not args.tailnet:
        raise Refused("connected profiles require --tailnet")
    if profile["network"] == "offline" and args.tailnet:
        raise Refused("offline profiles cannot specify a tailnet")
    digest = check_image(args.image, args.sums or args.image.parent / "SHA256SUMS")
    target = args.state.absolute()
    target.mkdir(mode=0o700, parents=False, exist_ok=False)
    try:
        disk = target / "machine.ext4"
        with gzip.open(args.image, "rb") as source, disk.open("xb") as destination:
            os.chmod(disk, 0o600)
            shutil.copyfileobj(source, destination, 1024 * 1024)
            destination.flush()
            os.fsync(destination.fileno())
        data = {"version": 1, "machine_id": str(uuid.uuid4()), "profile": profile,
                "image_sha256": digest,
                "tailnet": normalized_tailnet(args.tailnet) if args.tailnet else None,
                "cell_root": str(args.cell_root.resolve()) if args.cell_root else None}
        write_json(target / "instance.json", data)
    except BaseException:
        shutil.rmtree(target)
        raise
    print(data["machine_id"])


@contextlib.contextmanager
def locked(state):
    state = state.absolute()
    s = state.lstat()
    if not stat.S_ISDIR(s.st_mode) or s.st_uid != os.getuid() or s.st_mode & 0o077:
        raise Refused("instance directory must be private, owned by current user, and not a symlink")
    fd = os.open(state / ".lock", os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as exc:
            raise Refused("instance already in use") from exc
        for name in ("instance.json", "machine.ext4"):
            entry = (state / name).lstat()
            if not stat.S_ISREG(entry.st_mode) or entry.st_uid != os.getuid() or entry.st_mode & 0o077:
                raise Refused("instance files must be private regular files")
        data = read_json(state / "instance.json")
        if set(data) != {"version", "machine_id", "profile", "image_sha256", "tailnet", "cell_root"} or data["version"] != 1:
            raise Refused("invalid instance manifest")
        uuid.UUID(data["machine_id"])
        validate_profile(data["profile"])
        if data["profile"]["network"] == "host-tailscale":
            if not data["tailnet"] or normalized_tailnet(data["tailnet"]) != data["tailnet"]:
                raise Refused("invalid expected tailnet")
        elif data["tailnet"] is not None:
            raise Refused("offline instance has unexpected tailnet")
        yield state, data
    finally:
        os.close(fd)


def tailscale_status():
    try:
        result = subprocess.run(["tailscale", "status", "--json"], capture_output=True,
                                text=True, timeout=10, check=False)
        body = json.loads(result.stdout)
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return {"state": "unavailable", "tailnet": None, "connected": False}
    if not isinstance(body, dict):
        return {"state": "unavailable", "tailnet": None, "connected": False}
    self_node = body.get("Self") or {}
    tailnet = body.get("CurrentTailnet") or {}
    suffix = tailnet.get("MagicDNSSuffix") or body.get("MagicDNSSuffix")
    state = body.get("BackendState")
    return {"state": state, "tailnet": suffix.lower().rstrip(".") if isinstance(suffix, str) and suffix else None,
            "connected": result.returncode == 0 and state == "Running" and bool(self_node.get("Online"))}


def check_tailnet(data):
    if data["profile"]["network"] == "offline":
        return {"state": "disabled", "connected": False, "matches": False}
    result = tailscale_status()
    result["matches"] = result["tailnet"] == data["tailnet"]
    return result


def enroll(args, data):
    if data["profile"]["network"] != "host-tailscale":
        raise Refused("enrollment is not allowed by this offline profile")
    result = check_tailnet(data)
    if result["connected"] and result["matches"]:
        print("host already enrolled in expected tailnet")
        return
    if result["tailnet"] and not result["matches"]:
        raise Refused("host belongs to a different tailnet; no automatic account switch")
    if result["state"] not in ("NeedsLogin", "Stopped"):
        raise Refused("host Tailscale service is not ready for enrollment")
    if not args.authorize_host_enrollment:
        raise Refused("enrollment changes the physical host; explicitly authorize it")
    command = ["tailscale", "up", "--timeout=120s"]
    if args.auth_key_file:
        key = args.auth_key_file.absolute()
        info = key.lstat()
        if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
            raise Refused("auth key must be an owner-only regular file")
        command.append("--auth-key=file:" + str(key))
    # Never print the key, read it, store it in the image, or force reauthentication.
    if subprocess.run(command, check=False).returncode != 0:
        raise Refused("host enrollment failed")
    result = check_tailnet(data)
    if not (result["connected"] and result["matches"]):
        raise Refused("host did not connect to the expected tailnet")
    print("host tailnet connected; guest bridge remains unqualified")


def socket_reachable(root):
    if root is None:
        return False
    path = Path(root) / "server.sock"
    try:
        info = path.lstat()
        if not stat.S_ISSOCK(info.st_mode) or info.st_uid != os.getuid() or stat.S_IMODE(info.st_mode) != 0o600:
            return False
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
            client.settimeout(2)
            client.connect(str(path))
        return True
    except OSError:
        return False


def vm_command(state, operation):
    return ["unkernel-rs", operation, "--distro", "debian", "--mem", "2048",
            "--sandbox", "--require-sandbox", "--disk", str(state / "machine.ext4")]


def bootstrap(state, data):
    # Only a non-secret descriptor enters the guest. No host paths, sockets,
    # credentials, or authority claims. Always boot without network or mounts.
    descriptor = {"version": 1, "machine_id": data["machine_id"],
                  "role": data["profile"]["role"], "network": "offline"}
    command = vm_command(state, "exec") + ["--timeout-ms", "120000", "--stdin", "--",
                                          "python3", "/opt/godspeed/guest-bootstrap.py"]
    subprocess.run(command, input=json.dumps(descriptor), text=True, check=True)


def local_start(args, state, data):
    if data["profile"]["network"] != "offline" and not args.local_only:
        raise Refused("governed guest bridge not qualified; use --local-only explicitly")
    bootstrap(state, data)
    command = vm_command(state, "shell" if args.action == "start" else "exec")
    if args.action == "exec":
        argv = args.command
        if argv and argv[0] == "--":
            argv = argv[1:]
        if not argv:
            raise Refused("exec requires a guest command")
        command += ["--timeout-ms", "120000", "--"] + argv
    return subprocess.run(command, check=False).returncode


def doctor(state, data, guest=False):
    network = check_tailnet(data)
    report = {"machine_id": data["machine_id"], "profile": data["profile"]["role"],
              "runner_installed": shutil.which("unkernel-rs") is not None,
              "host_tailnet": network, "sea_forge_socket_reachable": socket_reachable(data["cell_root"]),
              "guest_network": "disabled", "guest_installation_smoke": "not_run",
              "authority_verified": False, "remote_capabilities_verified": False}
    if guest:
        try:
            bootstrap(state, data)
            subprocess.run(vm_command(state, "exec") + ["--timeout-ms", "120000", "--",
                           "sh", "/opt/godspeed/smoke.sh"], check=True, stdout=sys.stderr)
            report["guest_installation_smoke"] = "passed"
        except (OSError, subprocess.CalledProcessError):
            report["guest_installation_smoke"] = "failed"
    report["status"] = ("local_installation_checked" if data["profile"]["network"] == "offline"
                        and report["guest_installation_smoke"] == "passed" else
                        "blocked_governed_bridge" if data["profile"]["network"] == "host-tailscale"
                        else "not_checked")
    print(json.dumps(report, indent=2))
    return 0 if report["status"] == "local_installation_checked" else 1


def copy_disk(source, destination):
    with source.open("rb") as src, destination.open("xb") as dst:
        os.chmod(destination, 0o600)
        shutil.copyfileobj(src, dst, 1024 * 1024)
        dst.flush()
        os.fsync(dst.fileno())


def checkpoint(state, data, destination):
    destination = destination.absolute()
    destination.mkdir(mode=0o700, exist_ok=False)
    try:
        disk = destination / "machine.ext4"
        copy_disk(state / "machine.ext4", disk)
        write_json(destination / "checkpoint.json", {"version": 1,
                   "machine_id": data["machine_id"], "disk_sha256": sha256(disk)})
    except BaseException:
        shutil.rmtree(destination)
        raise


def restore(state, data, source, replace):
    if not replace:
        raise Refused("restore requires --replace; original disk is preserved")
    source = source.absolute()
    info = source.lstat()
    if not stat.S_ISDIR(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
        raise Refused("checkpoint must be an owner-only directory")
    disk = source / "machine.ext4"
    for path in (disk, source / "checkpoint.json"):
        info = path.lstat()
        if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
            raise Refused("checkpoint contains an unsafe file")
    manifest = read_json(source / "checkpoint.json")
    if manifest.get("version") != 1 or manifest.get("machine_id") != data["machine_id"]:
        raise Refused("checkpoint belongs to a different instance")
    temp = state / (".restore-" + uuid.uuid4().hex)
    backup = state / ("before-restore-" + uuid.uuid4().hex + ".ext4")
    try:
        copy_disk(disk, temp)
        if sha256(temp) != manifest.get("disk_sha256"):
            raise Refused("checkpoint checksum mismatch")
        os.link(state / "machine.ext4", backup)
        os.replace(temp, state / "machine.ext4")
        print("previous disk preserved at " + str(backup))
    finally:
        temp.unlink(missing_ok=True)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    new = commands.add_parser("create")
    new.add_argument("--state", required=True, type=Path)
    new.add_argument("--image", required=True, type=Path)
    new.add_argument("--sums", type=Path)
    new.add_argument("--profile", type=Path, default=HERE / "profiles/airgapped.json")
    new.add_argument("--tailnet")
    new.add_argument("--cell-root", type=Path)
    for name in ("bootstrap", "enroll", "start", "exec", "doctor", "checkpoint", "restore"):
        command = commands.add_parser(name)
        command.add_argument("--state", required=True, type=Path)
        if name == "enroll":
            command.add_argument("--authorize-host-enrollment", action="store_true")
            command.add_argument("--auth-key-file", type=Path)
        if name in ("start", "exec"):
            command.add_argument("--local-only", action="store_true")
        if name == "exec":
            command.add_argument("command", nargs=argparse.REMAINDER)
        if name == "doctor":
            command.add_argument("--guest", action="store_true")
        if name in ("checkpoint", "restore"):
            command.add_argument("--checkpoint", required=True, type=Path)
        if name == "restore":
            command.add_argument("--replace", action="store_true")
    args = parser.parse_args(argv)
    try:
        if args.action == "create":
            create(args)
            return 0
        with locked(args.state) as (state, data):
            if args.action == "bootstrap":
                bootstrap(state, data)
            elif args.action == "enroll":
                enroll(args, data)
            elif args.action in ("start", "exec"):
                return local_start(args, state, data)
            elif args.action == "doctor":
                return doctor(state, data, args.guest)
            elif args.action == "checkpoint":
                checkpoint(state, data, args.checkpoint)
            elif args.action == "restore":
                restore(state, data, args.checkpoint, args.replace)
        return 0
    except (Refused, OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as error:
        print("agent-machine: " + str(error), file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
