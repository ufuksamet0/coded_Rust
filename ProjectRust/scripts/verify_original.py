#!/usr/bin/env python3
"""Check the original tree against the pre-migration snapshot without changing it."""
import hashlib
import json
from pathlib import Path
import sys

target = Path(__file__).resolve().parents[1]
root = target.parent
baseline = json.loads((target / 'docs/migration/ORIGINAL_FILE_MANIFEST.json').read_text())
excluded = {'.git', 'node_modules', 'dist', 'out', 'build', 'dist-electron', 'release',
            'coverage', 'ProjectRust', 'projectrust', 'target', '.next', '__pycache__'}

def inventory(directory):
    for entry in directory.iterdir():
        if entry.name in excluded or entry.name == '.DS_Store' or entry.is_symlink():
            continue
        if entry.is_dir():
            yield from inventory(entry)
        elif entry.is_file():
            yield entry

expected = {row['path']: row['sha256'] for row in baseline}
actual = {str(path.relative_to(root)): hashlib.sha256(path.read_bytes()).hexdigest()
          for path in inventory(root)}
result = {
    'files': len(expected),
    'changed': sorted(path for path in expected.keys() & actual.keys() if expected[path] != actual[path]),
    'missing': sorted(expected.keys() - actual.keys()),
    'added': sorted(actual.keys() - expected.keys()),
}
print(json.dumps(result, indent=2))
sys.exit(bool(result['changed'] or result['missing'] or result['added']))
