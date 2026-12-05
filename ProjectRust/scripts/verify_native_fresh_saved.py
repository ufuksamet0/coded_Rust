"""Verify only the saved data of the explicitly isolated native UI fixture."""
import hashlib
import json
from pathlib import Path
import stat

ROOT = Path(__file__).resolve().parents[1]
manifest = json.loads((ROOT / 'docs/evidence/native-fresh-fixture.json').read_text())
home = Path(manifest['home'])
assert str(home).startswith('/private/tmp/coded-native-gate-')
assert home.name == 'home'
files = list((home / 'sessions').rglob('*.json'))
sessions = [(path, json.loads(path.read_text())) for path in files]
path, session = next((p, s) for p, s in sessions if len(s['messages']) == 12)
messages = session['messages']
expected = 'Streaming fixture: Merhaba İstanbul 😀. This response came through real local HTTP SSE. '
assert messages[1]['content'] == expected
approved = messages[4]['result']
assert approved['isError'] is False
assert approved['metadata']['exitCode'] == 0
assert approved['metadata']['timedOut'] is False
assert 'Native approved shell' in approved['content']
assert approved['metadata']['durationMs'] >= 0
denied = messages[8]['result']
assert denied['isError'] is True
assert denied['content'].startswith('Permission denied:')
assert 'metadata' not in denied  # No successful process metadata on the rejected request.
partial = messages[-1]['content']
assert partial and expected.startswith(partial) and partial != expected
assert session['usage'] == {'inputTokens': 60, 'outputTokens': 45}
assert session['meta']['workspace'] == manifest['workspace']
prefs_path = home / 'coded-desktop.json'
prefs = json.loads(prefs_path.read_text())
assert prefs['legacySetting'] == {'keep': True}
assert prefs['windowState']['width'] == 1470
assert prefs['windowState']['height'] == 858
assert manifest['workspace'] in [w if isinstance(w, str) else w.get('path') for w in prefs['recentWorkspaces']]
assert stat.S_IMODE(prefs_path.stat().st_mode) == 0o600
bundle_binary = Path(manifest['bundle']) / 'Contents/MacOS/coded-desktop'
assert hashlib.sha256(bundle_binary.read_bytes()).hexdigest() == manifest['signed_bundle_binary_sha256']
report = {
    'fixture': 'native-fresh-fixture.json',
    'session_path': str(path),
    'session_sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
    'message_count': len(messages),
    'saved_checks': ['exact Unicode SSE response', 'approved process result and metadata',
                     'denied permission result', 'cancelled partial prefix', 'usage totals',
                     'workspace identity', 'preserved unknown preference', 'outer dimensions',
                     'recent workspace', '0600 preferences', 'exact tested bundle hash'],
    'result': 'PASS',
    'scope': 'Disk assertions for this isolated fixture; native UI actions and restart are separately observed evidence.'
}
(ROOT / 'docs/evidence/native-fresh-saved.json').write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps(report, indent=2))
