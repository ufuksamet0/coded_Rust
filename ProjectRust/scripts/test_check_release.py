"""Portable tests: no runner credentials, installer execution or network."""

import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from check_release import checksum_path, numeric_version, release_hashes, require_version


class ReleaseManifestTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.path = self.root / "Coded-1.2.3-linux-x64.json"
        files = {"coded.AppImage": b"installer", "coded": b"cli",
                 "LICENSE.txt": b"license", "THIRD_PARTY_NOTICES.txt": b"notices"}
        for name, contents in files.items():
            (self.root / name).write_bytes(contents)
        self.manifest = {
            "version": "1.2.3", "artifact": "coded.AppImage", "cli": "coded",
            "artifact_bytes": len(files["coded.AppImage"]),
            "artifact_sha256": hashlib.sha256(files["coded.AppImage"]).hexdigest(),
            "cli_sha256": hashlib.sha256(files["coded"]).hexdigest(),
        }
        self.write_manifest()

    def write_manifest(self):
        self.path.write_text(json.dumps(self.manifest), encoding="utf-8")

    def test_reproducible_checksums_and_exact_tag(self):
        sums = release_hashes(self.path, "v1.2.3")
        self.assertEqual(len(sums.splitlines()), 5)
        self.assertEqual(sums, release_hashes(self.path))
        self.assertEqual(checksum_path(self.path).suffix, ".sha256")
        with self.assertRaisesRegex(ValueError, "tag"):
            release_hashes(self.path, "v1.2.4")

    def test_mismatch_and_nonlocal_paths_are_rejected(self):
        (self.root / "coded").write_bytes(b"modified")
        with self.assertRaisesRegex(ValueError, "mismatch"):
            release_hashes(self.path)
        self.manifest["cli"] = "../coded"
        self.write_manifest()
        with self.assertRaisesRegex(ValueError, "filename"):
            release_hashes(self.path)

    def test_prerelease_version_stays_in_tag_not_native_metadata(self):
        version = "1.2.3-beta.2+build.4"
        self.assertEqual(require_version(version, "v" + version), version)
        self.assertEqual(numeric_version(version), "1.2.3")
        with self.assertRaisesRegex(ValueError, "tag"):
            require_version(version, "v1.2.3")

    def test_invalid_versions_are_rejected(self):
        for version in ("01.2.3", "1.2.3-01", "1.2", "v1.2.3"):
            self.manifest["version"] = version
            self.write_manifest()
            with self.assertRaisesRegex(ValueError, "version"):
                release_hashes(self.path)


if __name__ == "__main__":
    unittest.main()
