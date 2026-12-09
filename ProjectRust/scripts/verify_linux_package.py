#!/usr/bin/env python3
"""Extract and verify a just-built native AppImage without installing or launching it."""

import argparse
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile

from check_release import require_local_file, release_hashes, sha256
from package import binary_arch


def launcher_is_executable(path):
    return os.access(path, os.X_OK)


def verify(manifest):
    if platform.system() != "Linux":
        raise ValueError("AppImage extraction requires Linux")
    release_hashes(manifest)
    record = json.loads(manifest.read_text(encoding="utf-8"))
    if record.get("format") != "appimage":
        raise ValueError("Manifest is not an AppImage candidate")
    artifact = require_local_file(manifest.parent, record["artifact"]).resolve()
    if binary_arch(artifact) != record["arch"]:
        raise ValueError("AppImage runtime has the wrong architecture")
    with tempfile.TemporaryDirectory(prefix="coded-appimage-verify-") as tmp:
        subprocess.run(
            [str(artifact), "--appimage-extract"], cwd=tmp,
            check=True, timeout=120, stdout=subprocess.DEVNULL,
            stdin=subprocess.DEVNULL,
        )
        root = Path(tmp).resolve() / "squashfs-root"
        if not root.is_dir() or root.is_symlink():
            raise ValueError("AppImage did not extract to a local bundle directory")
        desktop = require_local_file(root / "usr/bin", "coded-desktop")
        if binary_arch(desktop) != record["arch"]:
            raise ValueError("AppImage payload has the wrong architecture")
        # linuxdeploy can adjust RPATH, so the staged input digest is not
        # asserted against the bundled binary. Record both, distinctly.
        bundled_sha = sha256(desktop)
        doc = root / "usr/share/doc/coded"
        for name, source in (("LICENSE", "LICENSE.txt"),
                             ("THIRD_PARTY_NOTICES.txt", "THIRD_PARTY_NOTICES.txt")):
            if sha256(require_local_file(doc, name)) != sha256(manifest.parent / source):
                raise ValueError("AppImage notice does not match its candidate: " + name)
        launcher = root / "AppRun"
        if not launcher.is_file() or not launcher.resolve().is_relative_to(root):
            raise ValueError("AppImage launcher is missing or outside the bundle")
        if not launcher_is_executable(launcher):
            raise ValueError("AppImage launcher is not executable")
    return {
        "artifact": artifact.name,
        "extraction": "PASS",
        "architecture": "PASS",
        "notices": "PASS",
        "bundled_desktop_sha256": bundled_sha,
        "desktop_startup_from_artifact": "NOT_RUN",
        "native_library_notice_review": "REQUIRED_BEFORE_PUBLICATION",
    }


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("manifest", type=Path)
    print(json.dumps(verify(cli.parse_args().manifest), indent=2))
