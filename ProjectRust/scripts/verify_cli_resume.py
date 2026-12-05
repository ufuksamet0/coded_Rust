"""Exercise original-source and Rust CLI resume with isolated sessions and loopback HTTP."""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import platform
import queue
import subprocess
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary', type=Path, default=ROOT / 'target/debug/coded')
args = parser.parse_args()
BINARY = args.binary.resolve()
BINARY.relative_to(ROOT)
TSX = ROOT.parent / 'packages/cli/node_modules/.bin/tsx'
requests = queue.Queue()
checks, observations = [], []


def check(name, condition):
    if not condition:
        raise AssertionError(name)
    checks.append(name)


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_POST(self):
        length = int(self.headers.get('Content-Length', '0'))
        if length > 1024 * 1024:
            self.send_error(413)
            return
        requests.put(json.loads(self.rfile.read(length)))
        body = ('data: {"choices":[{"delta":{"content":"Resumed ✓"}}]}\n\n'
                'data: {"choices":[{"delta":{},"finish_reason":"stop"}],'
                '"usage":{"prompt_tokens":5,"completion_tokens":3}}\n\n'
                'data: [DONE]\n\n').encode()
        self.send_response(200)
        self.send_header('Content-Type', 'text/event-stream')
        self.send_header('Content-Length', str(len(body)))
        self.send_header('Connection', 'close')
        self.end_headers()
        self.wfile.write(body)


def original_store(env, workspace, **request):
    result = subprocess.run([str(TSX), str(ROOT / 'scripts/original-session-bridge.ts'), str(workspace)],
                            input=json.dumps(request), text=True, capture_output=True,
                            check=True, timeout=20, env=env, cwd=ROOT)
    response = json.loads(result.stdout)
    if not response['ok']:
        raise AssertionError(response['error'])
    return response['value']


with tempfile.TemporaryDirectory(prefix='coded-cli-resume-') as temporary:
    root = Path(temporary).resolve()
    home, workspace, empty_workspace = (root / name for name in ['home', 'İstanbul 😀', 'empty'])
    for directory in [home, workspace, empty_workspace]:
        directory.mkdir()
    env = {'HOME': str(root), 'CODED_HOME': str(home), 'CODED_SESSION_TEST_ROOT': str(root),
           'PATH': os.environ.get('PATH', ''), 'NO_COLOR': '1', 'TSX_DISABLE_CACHE': '1'}
    with ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
        server.daemon_threads = True
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            (home / 'config.json').write_text(json.dumps({
                'model': 'fixture/default', 'providers': {'fixture': {
                    'type': 'openai', 'baseURL': f'http://127.0.0.1:{server.server_port}/v1',
                    'enabled': True, 'models': ['default', 'saved', 'latest', 'override']}}}))
            history = [
                {'role': 'user', 'content': 'Original history İstanbul 😀'},
                {'role': 'assistant', 'content': '', 'toolCalls': [
                    {'id': 'prior-read', 'name': 'read_file', 'input': {'path': 'notes.txt'}}]},
                {'role': 'tool', 'result': {'toolCallId': 'prior-read', 'name': 'read_file',
                                          'content': 'Stored tool result', 'metadata': {'lines': 1}}},
                {'role': 'assistant', 'content': 'Prior answer ✓'},
            ]
            meta = {'id': 'first', 'title': 'Saved conversation', 'createdAt': '2020-01-01T00:00:00.000Z',
                    'updatedAt': 'ignored', 'workspace': str(workspace), 'model': 'fixture/saved', 'mode': 'plan'}
            original_store(env, workspace, op='save', messages=history, meta=meta,
                           usage={'inputTokens': 11, 'outputTokens': 7})
            latest_history = [{'role': 'user', 'content': 'Latest stored question'},
                              {'role': 'assistant', 'content': 'Latest stored answer'}]
            original_store(env, workspace, op='save', messages=latest_history,
                           meta={**meta, 'id': 'latest', 'model': 'fixture/latest', 'mode': 'build'},
                           usage={'inputTokens': 2, 'outputTokens': 1})
            directory = Path(original_store(env, workspace, op='path'))
            (directory / 'broken.json').write_text('{truncated')
            before = {p.name: p.read_bytes() for p in directory.iterdir()}

            cases = [
                ('explicit', ['--resume', 'first'], workspace, 'saved', 'plan', history, (11, 7), False),
                ('latest', ['--resume'], workspace, 'latest', 'build', latest_history, (2, 1), False),
                ('continue', ['--continue'], workspace, 'latest', 'build', latest_history, (2, 1), False),
                ('empty-id', ['--resume='], workspace, 'latest', 'build', latest_history, (2, 1), False),
                ('explicit-wins', ['--continue', '--resume', 'first'], workspace, 'saved', 'plan', history, (11, 7), False),
                ('override', ['--resume', 'first', '--model', 'fixture/override', '--mode', 'build'],
                 workspace, 'override', 'build', history, (11, 7), False),
                ('missing', ['--resume', 'missing'], workspace, 'default', 'build', [], (0, 0), True),
                ('corrupt', ['--resume', 'broken'], workspace, 'default', 'build', [], (0, 0), True),
                ('invalid-id', ['--resume', '../escape'], workspace, 'default', 'build', [], (0, 0), True),
                ('empty-project', ['--continue'], empty_workspace, 'default', 'build', [], (0, 0), True),
            ]
            for name, flags, work, model, mode, prior, usage, warning in cases:
                for language in ['original', 'rust']:
                    command = ([str(BINARY)] if language == 'rust' else
                               [str(TSX), '--tsconfig', str(ROOT / 'scripts/original-cli.tsconfig.json'),
                                str(ROOT.parent / 'packages/cli/src/index.ts')])
                    result = subprocess.run(command + ['--cwd', str(work)] + flags +
                                            ['--json', '-p', 'Continue now'], input='', text=True,
                                            capture_output=True, timeout=25, env=env, cwd=ROOT)
                    check(f'{language}/{name}: successful fallback or resume', result.returncode == 0)
                    request = requests.get(timeout=3)
                    events = [json.loads(line) for line in result.stdout.splitlines()]
                    done = events[-1]
                    check(f'{language}/{name}: NDJSON final done and streamed answer',
                          done['type'] == 'done' and not done['interrupted'] and
                          any(e.get('type') == 'text' and e.get('delta') == 'Resumed ✓' for e in events))
                    check(f'{language}/{name}: selected model and mode tool set',
                          request['model'] == model and
                          ('write_file' in [t['function']['name'] for t in request['tools']]) == (mode == 'build'))
                    non_system = [m for m in request['messages'] if m['role'] != 'system']
                    if language == 'rust':
                        check(f'rust/{name}: stored history plus new prompt reaches provider',
                              len(non_system) == len(prior) + 1 and
                              non_system[-1] == {'role': 'user', 'content': 'Continue now'})
                        if prior:
                            check(f'rust/{name}: prior Unicode user/assistant content retained',
                                  non_system[0]['content'] == prior[0]['content'] and
                                  non_system[-2]['content'] == prior[-1]['content'])
                        if prior == history:
                            check(f'rust/{name}: historical tool call and result retained',
                                  non_system[1]['tool_calls'][0]['id'] == 'prior-read' and
                                  json.loads(non_system[1]['tool_calls'][0]['function']['arguments']) == {'path': 'notes.txt'} and
                                  non_system[2]['tool_call_id'] == 'prior-read' and
                                  non_system[2]['content'] == 'Stored tool result')
                        expected = {'inputTokens': usage[0] + 5, 'outputTokens': usage[1] + 3}
                    else:
                        check(f'original/{name}: observed source defect discards headless history',
                              non_system == [{'role': 'user', 'content': 'Continue now'}])
                        expected = {'inputTokens': 5, 'outputTokens': 3}
                    check(f'{language}/{name}: usage contract', done['usage'] == expected)
                    check(f'{language}/{name}: diagnostics stay on stderr',
                          bool(result.stderr.strip()) == warning and '\x1b' not in result.stdout)
                    observations.append({'implementation': language, 'case': name,
                                         'model': request['model'], 'mode': mode, 'prior_messages_sent': len(non_system) - 1,
                                         'usage': done['usage'], 'warning': bool(result.stderr.strip())})
            check('Headless runs preserve saved files exactly',
                  {p.name: p.read_bytes() for p in directory.iterdir()} == before)
            check('Exactly one provider request per successful CLI run', requests.empty())
        finally:
            server.shutdown()
            worker.join(timeout=5)
            check('Loopback fixture stopped', not worker.is_alive())

sources = ['packages/cli/src/index.ts', 'packages/cli/src/headless.ts', 'packages/core/src/agent/session.ts']
report = {'result': 'PASS', 'host': platform.platform(), 'passed': len(checks), 'checks': checks,
          'scope': 'actual original TypeScript CLI source and Rust CLI subprocesses; original-written isolated sessions; loopback SSE',
          'observations': observations, 'binary': str(BINARY.relative_to(ROOT)),
          'binary_sha256': hashlib.sha256(BINARY.read_bytes()).hexdigest(),
          'original_sources_sha256': {p: hashlib.sha256((ROOT.parent / p).read_bytes()).hexdigest() for p in sources},
          'rust_sources_sha256': {p: hashlib.sha256((ROOT / p).read_bytes()).hexdigest() for p in
                                 ['crates/coded-cli/src/main.rs', 'crates/coded-cli/src/headless.rs']},
          'intentional_fix': 'Original headless routing selects session model/mode but discards messages/usage; Rust retains both.',
          'not_covered': ['interactive TUI startup/resume UI', 'native desktop', 'cross-platform process/filesystem behavior',
                          'authenticated remote provider behavior']}
destination = ROOT / 'docs/evidence/cli-resume-cross-process.json'
destination.write_text(json.dumps(report, indent=2) + '\n')
print(f'PASS: {len(checks)} CLI resume checks across {len(observations)} actual runs; {destination}')
