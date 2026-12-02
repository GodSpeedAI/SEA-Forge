import argparse
import gzip
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("agent_machine", Path(__file__).with_name("agent-machine.py"))
am = importlib.util.module_from_spec(spec)
spec.loader.exec_module(am)


class DeploymentTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.image = self.root / "agent-machine.ext4.gz"
        with gzip.open(self.image, "wb") as stream:
            stream.write(b"golden disk")
        self.sums = self.root / "SHA256SUMS"
        self.sums.write_text(am.sha256(self.image) + "  " + self.image.name + "\n")

    def create(self, name, role="airgapped", tailnet=None):
        state = self.root / name
        am.create(argparse.Namespace(state=state, image=self.image, sums=self.sums,
                  profile=am.HERE / "profiles" / (role + ".json"), tailnet=tailnet, cell_root=None))
        return state

    def test_independent_instance_and_no_overwrite(self):
        a, b = self.create("a"), self.create("b")
        self.assertNotEqual(am.read_json(a / "instance.json")["machine_id"],
                            am.read_json(b / "instance.json")["machine_id"])
        (a / "machine.ext4").write_bytes(b"changed")
        self.assertEqual((b / "machine.ext4").read_bytes(), b"golden disk")
        with self.assertRaises(FileExistsError):
            self.create("a")
        self.assertEqual((a / "machine.ext4").read_bytes(), b"changed")
        self.assertEqual((a / "machine.ext4").stat().st_mode & 0o777, 0o600)

    def test_invalid_image_and_profile(self):
        self.sums.write_text("0" * 64 + "  " + self.image.name + "\n")
        with self.assertRaises(am.Refused):
            self.create("bad")
        self.assertFalse((self.root / "bad").exists())
        with self.assertRaises(am.Refused):
            am.validate_profile({"version": 1, "role": "airgapped", "network": "host-tailscale"})

    def test_lock_prevents_concurrent_use(self):
        state = self.create("a")
        with am.locked(state):
            with self.assertRaises(am.Refused):
                with am.locked(state):
                    pass

    def test_bootstrap_is_offline_and_does_not_share_host_identity(self):
        state = self.create("a", "personal", "example.ts.net")
        with am.locked(state) as (state, data), patch.object(am.subprocess, "run") as run:
            am.bootstrap(state, data)
            argv = run.call_args.args[0]
            for forbidden in ("--net", "--allow-lan", "--mount", "--publish"):
                self.assertNotIn(forbidden, argv)
            self.assertIn("--require-sandbox", argv)
            descriptor = json.loads(run.call_args.kwargs["input"])
            self.assertEqual(descriptor["network"], "offline")
            self.assertNotIn("tailnet", descriptor)
            self.assertNotIn("cell_root", descriptor)

    def test_connected_launch_refuses_without_explicit_local_only(self):
        state = self.create("a", "personal", "example.ts.net")
        with am.locked(state) as (state, data), patch.object(am.subprocess, "run") as run:
            with self.assertRaises(am.Refused):
                am.local_start(argparse.Namespace(action="start", local_only=False), state, data)
            run.assert_not_called()

    def test_enrollment_reuses_identity_and_refuses_other_tailnet(self):
        state = self.create("a", "personal", "example.ts.net")
        args = argparse.Namespace(authorize_host_enrollment=False, auth_key_file=None)
        data = am.read_json(state / "instance.json")
        with patch.object(am, "tailscale_status", return_value={
                "state": "Running", "connected": True, "tailnet": "example.ts.net"}), \
             patch.object(am.subprocess, "run") as run:
            am.enroll(args, data)
            run.assert_not_called()
        with patch.object(am, "tailscale_status", return_value={
                "state": "Running", "connected": True, "tailnet": "other.ts.net"}):
            with self.assertRaises(am.Refused):
                am.enroll(args, data)
        with patch.object(am, "tailscale_status", return_value={
                "state": "NeedsLogin", "connected": False, "tailnet": None}):
            with self.assertRaises(am.Refused):
                am.enroll(args, data)

    def test_key_file_passed_as_path_and_not_as_secret(self):
        state = self.create("a", "personal", "example.ts.net")
        data = am.read_json(state / "instance.json")
        key = self.root / "key"
        key.write_text("test-not-a-real-key")
        key.chmod(0o600)
        args = argparse.Namespace(authorize_host_enrollment=True, auth_key_file=key)
        with patch.object(am, "tailscale_status", side_effect=[
                {"state": "NeedsLogin", "connected": False, "tailnet": None},
                {"state": "Running", "connected": True, "tailnet": "example.ts.net"}]), \
             patch.object(am.subprocess, "run", return_value=subprocess.CompletedProcess([], 0)) as run:
            am.enroll(args, data)
            argv = run.call_args.args[0]
            self.assertIn("--auth-key=file:" + str(key), argv)
            self.assertNotIn("test-not-a-real-key", " ".join(argv))
        key.chmod(0o644)
        with patch.object(am, "tailscale_status", return_value={
                "state": "NeedsLogin", "connected": False, "tailnet": None}), \
             patch.object(am.subprocess, "run") as run:
            with self.assertRaises(am.Refused):
                am.enroll(args, data)
            run.assert_not_called()

    def test_checkpoint_recovery_and_cross_instance_refusal(self):
        a, b = self.create("a"), self.create("b")
        backup = self.root / "snapshot"
        with am.locked(a) as (state, data):
            am.checkpoint(state, data, backup)
            (state / "machine.ext4").write_bytes(b"new work")
            with self.assertRaises(am.Refused):
                am.restore(state, data, backup, False)
            am.restore(state, data, backup, True)
            self.assertEqual((state / "machine.ext4").read_bytes(), b"golden disk")
            self.assertEqual(next(state.glob("before-restore-*.ext4")).read_bytes(), b"new work")
            (backup / "machine.ext4").write_bytes(b"tampered")
            with self.assertRaises(am.Refused):
                am.restore(state, data, backup, True)
        with am.locked(b) as (state, data):
            with self.assertRaises(am.Refused):
                am.restore(state, data, backup, True)

    def test_doctor_never_claims_remote_readiness(self):
        state = self.create("a", "worker", "example.ts.net")
        data = am.read_json(state / "instance.json")
        with patch.object(am, "tailscale_status", return_value={
                "state": "Running", "connected": True, "tailnet": "example.ts.net"}), \
             patch.object(am, "socket_reachable", return_value=True):
            self.assertEqual(am.doctor(state, data), 1)


if __name__ == "__main__":
    unittest.main()
