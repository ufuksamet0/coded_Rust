"""Run unchanged TypeScript and Rust session stores in separate, sequential processes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary', type=Path, default=ROOT / 'target/debug/examples/session_bridge')
args = parser.parse_args()
BINARY = args.binary.resolve()
BINARY.relative_to(ROOT)
checks = []


def check(name, condition):
    if not condition:
        raise AssertionError(name)
    checks.append(name)


def invoke(language, workspace, env, **request):
    command = ([str(BINARY), str(workspace)] if language == 'rust' else
               [str(ROOT.parent / 'packages/cli/node_modules/.bin/tsx'),
                str(ROOT / 'scripts/original-session-bridge.ts'), str(workspace)])
    result = subprocess.run(command, input=json.dumps(request), text=True,
                            capture_output=True, timeout=20, check=True, env=env, cwd=ROOT)
    return json.loads(result.stdout)


def call(language, workspace, env, **request):
    result = invoke(language, workspace, env, **request)
    if not result['ok']:
        raise AssertionError(f'{language} {request["op"]}: {result["error"]}')
    return result['value']


with tempfile.TemporaryDirectory(prefix='coded-session-interop-') as temporary:
    root = Path(temporary).resolve()
    home = root / 'home'
    home.mkdir()
    workspace = root / 'İstanbul 😀 project'
    workspace.mkdir()
    env = {**os.environ, 'CODED_SESSION_TEST_ROOT': str(root), 'CODED_HOME': str(home),
           'TSX_DISABLE_CACHE': '1'}
    path = Path(call('rust', workspace, env, op='path'))
    check('Unicode workspace maps to the identical session directory',
          str(path) == call('original', workspace, env, op='path'))
    check('Both stores start empty', call('rust', workspace, env, op='latest') is None
          and call('original', workspace, env, op='latest') is None)
    messages = [
        {'role': 'user', 'content': 'İstanbul 😀\nSecond line\t中文'},
        {'role': 'assistant', 'content': '', 'toolCalls': [
            {'id': 'call-1', 'name': 'read_file', 'input': {'path': 'a.txt', 'nested': [0, False, None]}}]},
        {'role': 'tool', 'result': {'toolCallId': 'call-1', 'name': 'read_file',
                                  'content': 'line 1\nline 2', 'isError': False,
                                  'metadata': {'lines': 2, 'optional': None}}},
        {'role': 'assistant', 'content': 'Done ✓', 'toolCalls': []},
    ]
    meta = {'id': 'interop-root', 'title': 'Unicode session 😀',
            'createdAt': '2020-01-02T03:04:05.006Z', 'updatedAt': 'ignored',
            'workspace': str(workspace), 'model': 'local/test', 'mode': 'build',
            'parentId': 'ancestor-session'}
    usage = {'inputTokens': 0, 'outputTokens': 23}
    original_meta = call('original', workspace, env, op='save', messages=messages, meta=meta, usage=usage)
    loaded = call('rust', workspace, env, op='load', id=meta['id'])
    check('Rust reads original messages, tool payloads, usage and metadata exactly',
          loaded == {'meta': original_meta, 'messages': messages, 'usage': usage})
    messages.append({'role': 'user', 'content': 'Continue from Rust'})
    update = {**meta, 'title': '', 'mode': 'plan', 'createdAt': '1999-01-01T00:00:00.000Z'}
    update.pop('parentId')
    rust_meta = call('rust', workspace, env, op='save', messages=messages, meta=update)
    check('Rust update preserves original creation, title and parent',
          all(rust_meta[k] == original_meta[k] for k in ['id', 'createdAt', 'title', 'parentId']))
    loaded = call('original', workspace, env, op='load', id=meta['id'])
    check('Original reads Rust update and inherited zero-valued usage exactly',
          loaded == {'meta': rust_meta, 'messages': messages, 'usage': usage})
    if os.name == 'posix':
        check('Rust replacement restricts session permissions to 0600',
              (path / 'interop-root.json').stat().st_mode & 0o777 == 0o600)
    messages.append({'role': 'assistant', 'content': 'Original resumed ✓'})
    updated_original = call('original', workspace, env, op='save', messages=messages, meta=update)
    check('Rust reopens original subsequent save',
          call('rust', workspace, env, op='load', id=meta['id']) ==
          {'meta': updated_original, 'messages': messages, 'usage': usage})
    branch = {**meta, 'id': 'interop-fork', 'title': 'Fork', 'parentId': meta['id']}
    branch_meta = call('rust', workspace, env, op='save', messages=messages[:1], meta=branch,
                       usage={'inputTokens': 12, 'outputTokens': 0})
    check('Original reads Rust-created fork, parent and explicit usage',
          call('original', workspace, env, op='load', id=branch['id']) ==
          {'meta': branch_meta, 'messages': messages[:1], 'usage': {'inputTokens': 12, 'outputTokens': 0}})
    check('Both stores agree on list order and latest after fork',
          call('rust', workspace, env, op='list') == call('original', workspace, env, op='list')
          and call('rust', workspace, env, op='latest') == call('original', workspace, env, op='latest'))
    (path / 'corrupt.json').write_text('{truncated', encoding='utf8')
    (path / 'interrupted.json.tmp').write_text('{unfinished', encoding='utf8')
    check('Both lists ignore corrupt JSON and interrupted original temporary writes',
          call('rust', workspace, env, op='list') == call('original', workspace, env, op='list')
          and len(call('rust', workspace, env, op='list')) == 2)
    for language in ['original', 'rust']:
        for session_id in ['missing', 'corrupt', '../escape']:
            check(f'{language} rejects load {session_id}',
                  not invoke(language, workspace, env, op='load', id=session_id)['ok'])
    call('rust', workspace, env, op='delete', id=branch['id'])
    check('Rust deletion visible to original',
          call('original', workspace, env, op='latest')['meta']['id'] == meta['id'])
    call('original', workspace, env, op='delete', id=meta['id'])
    for language in ['rust', 'original']:
        call(language, workspace, env, op='delete', id=meta['id'])
    check('Original deletion and repeated deletion leave both lists empty',
          call('rust', workspace, env, op='list') == call('original', workspace, env, op='list') == [])
    empty = {**meta, 'id': 'no-usage', 'title': ''}
    empty.pop('parentId')
    saved = call('rust', workspace, env, op='save', messages=[], meta=empty)
    check('Rust empty session omits absent optional fields for original',
          call('original', workspace, env, op='load', id=empty['id']) == {'meta': saved, 'messages': []}
          and saved['title'] == 'Untitled session' and 'parentId' not in saved)
    other = root / 'different workspace'
    other.mkdir()
    check('Workspace directories remain isolated in both implementations',
          call('rust', other, env, op='list') == call('original', other, env, op='list') == [])

sources = ['packages/core/src/agent/session.ts', 'packages/core/src/utils/paths.ts']
report = {'host': platform.platform(), 'scope': 'real store methods in sequential original/Rust subprocesses; isolated temporary data only',
          'result': 'PASS', 'passed': len(checks), 'checks': checks,
          'binary': str(BINARY.relative_to(ROOT)), 'binary_sha256': hashlib.sha256(BINARY.read_bytes()).hexdigest(),
          'original_sources_sha256': {p: hashlib.sha256((ROOT.parent / p).read_bytes()).hexdigest() for p in sources},
          'rust_sources_sha256': {p: hashlib.sha256((ROOT / p).read_bytes()).hexdigest() for p in
                                 ['crates/coded-core/src/session.rs', 'crates/coded-core/examples/session_bridge.rs']},
          'not_covered': ['frontend resume execution', 'power loss/disk failure durability', 'Windows/Linux native filesystem behavior',
                          'concurrent original/Rust writers (outside accepted usage)', 'session ancestor symlink races', 'future/unknown schema fields']}
destination = ROOT / 'docs/evidence/session-cross-process.json'
destination.write_text(json.dumps(report, indent=2) + '\n')
print(f'PASS: {len(checks)} sequential cross-process session checks; {destination}')
