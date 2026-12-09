"""Portable fixture tests for AppImage checks; no execution of candidate binaries."""

import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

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
        with patch("verify_linux_package.subprocess.run", side_effect=self.populate):
            result = verify(self.manifest)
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


if __name__ == "__main__":
    unittest.main()
