"""Portable fixture tests for AppImage checks; no execution of candidate binaries."""

import json
import os
from pathlib import Path
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch

from package import linux
from verify_linux_package import sha256, verify


def elf(machine):
    header = bytearray(64)
    header[:6] = b"\x7fELF\x02\x01"
    header[18:20] = machine.to_bytes(2, "little")
    return header


class AppImageVerificationTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for name, content in {
            "candidate.AppImage": elf(62),
            "coded": elf(62),
            "LICENSE.txt": b"Coded license text",
            "THIRD_PARTY_NOTICES.txt": b"third party notices",
        }.items():
            (self.root / name).write_bytes(content)
        self.manifest = self.root / "Coded-1.2.3-linux-x64.json"
        self.manifest.write_text(json.dumps({
            "version": "1.2.3", "format": "appimage", "arch": "x64",
            "artifact": "candidate.AppImage", "artifact_bytes": 64,
            "artifact_sha256": sha256(self.root / "candidate.AppImage"),
            "cli": "coded", "cli_sha256": sha256(self.root / "coded"),
        }), encoding="utf-8")

    def populate(self, cmd, *, cwd, **_):
        self.assertEqual(cmd[1:], ["--appimage-extract"])
        payload = Path(cwd) / "squashfs-root"
        bins = payload / "usr/bin"
        docs = payload / "usr/share/doc/coded"
        bins.mkdir(parents=True)
        docs.mkdir(parents=True)
        (bins / "coded-desktop").write_bytes(elf(62))
        (docs / "LICENSE").write_bytes((self.root / "LICENSE.txt").read_bytes())
        (docs / "THIRD_PARTY_NOTICES.txt").write_bytes(
            (self.root / "THIRD_PARTY_NOTICES.txt").read_bytes()
        )
        (payload / "AppRun").touch()
        return payload

    @patch("verify_linux_package.platform.system", return_value="Linux")
    def test_extracts_architecture_and_notices_without_claiming_startup(self, _):
        # The extracted files are fixtures, not executables. Windows ACLs do
        # not emulate Linux mode bits, so mock only this platform boundary.
        with patch("verify_linux_package.subprocess.run", side_effect=self.populate), patch(
            "verify_linux_package.launcher_is_executable", return_value=True
        ) as check_executable:
            result = verify(self.manifest)
        check_executable.assert_called_once()
        self.assertEqual(check_executable.call_args.args[0].name, "AppRun")
        self.assertEqual(result["extraction"], "PASS")
        self.assertEqual(result["desktop_startup_from_artifact"], "NOT_RUN")

    @patch("verify_linux_package.platform.system", return_value="Linux")
    def test_wrong_payload_architecture_is_rejected(self, _):
        def wrong_arch(*args, **kwargs):
            payload = self.populate(*args, **kwargs)
            (payload / "usr/bin/coded-desktop").write_bytes(elf(183))
        with patch("verify_linux_package.subprocess.run", side_effect=wrong_arch):
            with self.assertRaisesRegex(ValueError, "wrong architecture"):
                verify(self.manifest)


    @patch("verify_linux_package.platform.system", return_value="Linux")
    def test_nonexecutable_launcher_is_rejected(self, _):
        with patch("verify_linux_package.subprocess.run", side_effect=self.populate), patch(
            "verify_linux_package.launcher_is_executable", return_value=False
        ):
            with self.assertRaisesRegex(ValueError, "launcher is not executable"):
                verify(self.manifest)

    def test_packager_resolves_relative_tool_before_entering_staging(self):
        tools = self.root / "tools"
        tools.mkdir()
        relative = Path("tools") / "linuxdeploy-x64.AppImage"
        tool = self.root / relative
        tool.write_bytes(b"synthetic linuxdeploy")
        (self.root / "coded-desktop").write_bytes(elf(62))

        def build(args, *, cwd, env):
            self.assertEqual(Path(args[0]), tool.resolve())
            self.assertNotEqual(Path(cwd), self.root)
            Path(env["LDAI_OUTPUT"]).write_bytes(elf(62))

        original = Path.cwd()
        try:
            os.chdir(self.root)
            with patch("package.platform.system", return_value="Linux"), patch(
                "package.os.access", return_value=True
            ), patch("package.run", side_effect=build):
                artifact, info = linux(
                    SimpleNamespace(linuxdeploy=str(relative)),
                    self.root, self.root, "Coded-1.2.3-linux-x64", "1.2.3",
                )
            self.assertTrue(artifact.is_file())
            self.assertEqual(info["linuxdeploy_sha256"], sha256(tool))
        finally:
            os.chdir(original)


if __name__ == "__main__":
    unittest.main()
