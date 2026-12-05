"""Build an isolated test app bundle; GUI launch/actions use native UI tooling."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import tempfile
import uuid
parser = argparse.ArgumentParser()
parser.add_argument('--evidence', default='native-keyboard-fixture.json')
args = parser.parse_args()
if Path(args.evidence).name != args.evidence or not args.evidence.endswith('.json'):
    parser.error('--evidence must be a JSON basename')
root = Path(__file__).resolve().parents[1]
if (root/'docs/evidence'/args.evidence).exists():
    parser.error('Evidence manifest already exists; choose a new --evidence name')
identity = uuid.uuid4().hex[:8]
home = Path(tempfile.mkdtemp(prefix='coded-keyboard-', dir='/private/tmp'))
(home/'config.json').write_text(json.dumps({'providers': {'openrouter': {'enabled': False}}})+'\n')
os.chmod(home/'config.json', 0o600)
name = 'Coded Keyboard Gate '+identity
bundle = root/'test-data'/(name+'.app')
macos = bundle/'Contents/MacOS'
macos.mkdir(parents=True)
source = root/'target/debug/coded-desktop'
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
original_hash = sha(source)
shutil.copy2(source, macos/'coded-desktop')
assert source.stat().st_ino != (macos/'coded-desktop').stat().st_ino
bundle_id = 'dev.coded.rust.keyboard-gate-'+identity
info = {'CFBundleExecutable': 'coded-desktop', 'CFBundleIdentifier': bundle_id,
        'CFBundleName': name, 'CFBundlePackageType': 'APPL', 'CFBundleVersion': '0.1.0',
        'NSHighResolutionCapable': True, 'LSEnvironment': {'HOME': str(home), 'CODED_HOME': str(home)}}
(bundle/'Contents/Info.plist').write_bytes(plistlib.dumps(info))
subprocess.run(['codesign', '--force', '--sign', '-', str(bundle)], check=True)
subprocess.run(['codesign', '--verify', '--deep', '--strict', str(bundle)], check=True)
assert sha(source) == original_hash
manifest = {'bundle': str(bundle), 'bundle_id': bundle_id, 'home': str(home),
            'source_binary_sha256': original_hash, 'signed_binary_sha256': sha(macos/'coded-desktop'),
            'scope': 'Owned isolated local native keyboard test; no installer or distribution claim'}
(root/'docs/evidence'/args.evidence).write_text(json.dumps(manifest,indent=2)+'\n')
print(json.dumps(manifest,indent=2))
