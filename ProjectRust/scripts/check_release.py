#!/usr/bin/env python3
"""Verify Coded’s local distribution files; does not sign, run, or upload them."""

import argparse
import hashlib
import hmac
import json
from pathlib import Path
import re

VERSION = re.compile(
    r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
    r"(?:-(?:0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)"
    r"(?:\.(?:0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*))*)?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
)
FILENAME = re.compile(r"[0-9A-Za-z][0-9A-Za-z._+-]{0,191}")
DIGEST = re.compile(r"[0-9a-f]{64}")
SUPPORT_FILES = ("LICENSE.txt", "THIRD_PARTY_NOTICES.txt")


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def require_local_file(directory, name):
    if not isinstance(name, str) or not FILENAME.fullmatch(name):
        raise ValueError("Invalid artifact filename")
    path = directory / name
    if not path.is_file() or path.is_symlink():
        raise ValueError(f"Missing or non-regular artifact: {name}")
    return path


def require_version(version, expected_tag=None):
    if not isinstance(version, str) or not VERSION.fullmatch(version):
        raise ValueError("Invalid release version")
    if expected_tag is not None and expected_tag != "v" + version:
        raise ValueError("Release tag does not match the package version")
    return version


def numeric_version(version):
    """Native bundle/install metadata cannot carry SemVer suffixes."""
    return re.split(r"[-+]", require_version(version), maxsplit=1)[0]


def release_hashes(manifest_path, expected_tag=None):
    if manifest_path.is_symlink():
        raise ValueError("Refusing a symbolic-link manifest")
    release = json.loads(manifest_path.read_text(encoding="utf-8"))
    require_version(release.get("version"), expected_tag)
    directory = manifest_path.parent
    pairs = {}
    occupied_names = {name.casefold() for name in (*SUPPORT_FILES, manifest_path.name)}
    for key in ("artifact", "cli"):
        name = release.get(key)
        path = require_local_file(directory, name)
        if name.casefold() in occupied_names:
            raise ValueError("Artifact filenames must be distinct")
        occupied_names.add(name.casefold())
        expected = release.get(key + "_sha256")
        actual = sha256(path)
        if not isinstance(expected, str) or not DIGEST.fullmatch(expected) or not hmac.compare_digest(actual, expected):
            raise ValueError(f"SHA-256 mismatch: {name}")
        pairs[name] = actual
    size = release.get("artifact_bytes")
    if type(size) is not int or size <= 0 or (directory / release["artifact"]).stat().st_size != size:
        raise ValueError("Installer size does not match the manifest")
    for name in (manifest_path.name, *SUPPORT_FILES):
        pairs[name] = sha256(require_local_file(directory, name))
    return "".join(f"{digest}  {name}\n" for name, digest in sorted(pairs.items()))


def checksum_path(manifest):
    return manifest.with_suffix(".sha256")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("manifest", type=Path)
    cli.add_argument("--expected-tag", help="Require v<exact version from manifest>")
    args = cli.parse_args()
    expected = release_hashes(args.manifest, args.expected_tag)
    sums = require_local_file(args.manifest.parent, checksum_path(args.manifest).name)
    if not hmac.compare_digest(expected.encode("ascii"), sums.read_bytes()):
        raise SystemExit("The checksum file does not match the distribution.")
    print("Release manifest and SHA-256 checks passed.")


if __name__ == "__main__":
    main()
