"""Run the production CLI/agent/provider/tool pipeline against source glob fixtures."""
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / 'target/debug/coded'
FIXTURE = ROOT / 'docs/evidence/original-glob.json'
fixture = json.loads(FIXTURE.read_text())
observations = []


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_POST(self):
        length = int(self.headers.get('Content-Length', '0'))
        if length > 1024 * 1024:
            self.send_error(413)
            return
        request = json.loads(self.rfile.read(length))
        self.server.requests.append(request)
        if len(self.server.requests) == 1:
            events = [
                {'choices': [{'delta': {'tool_calls': [{'index': 0, 'id': 'glob-fixture',
                    'type': 'function', 'function': {'name': 'glob',
                    'arguments': json.dumps(self.server.tool_input)}}]}}]},
                {'choices': [{'delta': {}, 'finish_reason': 'tool_calls'}]},
            ]
        else:
            events = [{'choices': [{'delta': {'content': 'Glob fixture complete'}}]},
                      {'choices': [{'delta': {}, 'finish_reason': 'stop'}]}]
        body = (''.join('data: ' + json.dumps(event) + '\n\n' for event in events)
                + 'data: [DONE]\n\n').encode()
        self.send_response(200)
        self.send_header('Content-Type', 'text/event-stream')
        self.send_header('Content-Length', str(len(body)))
        self.send_header('Connection', 'close')
        self.end_headers()
        self.wfile.write(body)


with tempfile.TemporaryDirectory(prefix='coded-glob-cli-') as temporary:
    parent = Path(temporary).resolve()
    workspace, home = parent / 'workspace', parent / 'home'
    workspace.mkdir()
    home.mkdir()
    portable = os.name == 'nt'
    for name in fixture['files']:
        if portable and name in fixture['portableExcludedFiles']:
            continue
        path = workspace / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text('fixture\n')
    if not portable:
        for name, target in fixture['links']:
            (workspace / name).symlink_to(target)
    env = {'HOME': str(parent), 'CODED_HOME': str(home),
           'PATH': os.environ.get('PATH', ''), 'NO_COLOR': '1'}
    if portable:
        for key in ['SYSTEMROOT', 'WINDIR', 'COMSPEC', 'PATHEXT']:
            if key in os.environ:
                env[key] = os.environ[key]
        env['USERPROFILE'] = str(parent)
    with ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
        server.daemon_threads = True
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            (home / 'config.json').write_text(json.dumps({'model': 'fixture/glob', 'providers': {
                'fixture': {'type': 'openai', 'enabled': True, 'models': ['glob'],
                            'baseURL': f'http://127.0.0.1:{server.server_port}/v1'}}}))
            for index, case in enumerate(fixture['cases']):
                text_workspace = str(workspace).replace('\\', '/')
                server.tool_input = {**case['input'], 'pattern': case['input']['pattern'].replace(
                    '<WORKSPACE>', text_workspace)}
                server.requests = []
                expected = (case.get('expectedWindowsRust', case['expectedWindows']) if portable
                            else case.get('expectedRust', case['expected']))
                result = subprocess.run([str(BINARY), '--cwd', str(workspace), '--json', '-p',
                                         f'Run glob fixture {index}'], env=env, cwd=ROOT,
                                        input='', text=True, capture_output=True, timeout=20)
                assert result.returncode == 0, (case['input'], result.stderr)
                events = [json.loads(line) for line in result.stdout.splitlines()]
                tools = [event for event in events if event['type'] == 'tool_end']
                assert len(tools) == 1, (case['input'], events)
                output = tools[0]
                assert output['name'] == 'glob'
                content = output['content'].replace(text_workspace, '<WORKSPACE>')
                assert content == expected['content'], (case['input'], content, expected)
                assert output['isError'] == expected.get('isError', False), case['input']
                metadata = {key: value for key, value in output['metadata'].items()
                            if key != 'durationMs'}
                assert metadata == expected.get('metadata', {}), (case['input'], metadata)
                assert len(server.requests) == 2, case['input']
                feedback = [m for m in server.requests[1]['messages'] if m['role'] == 'tool']
                assert len(feedback) == 1 and feedback[0]['tool_call_id'] == 'glob-fixture'
                assert feedback[0]['content'] == output['content'], case['input']
                assert any(event['type'] == 'done' and not event['interrupted'] for event in events)
                observations.append({'input': case['input'], 'result': 'PASS',
                                     'metadata': metadata, 'isError': output['isError'],
                                     'intentional_fix': case.get('intentionalFix')})
        finally:
            server.shutdown()
            worker.join(timeout=5)
            assert not worker.is_alive()

report = {'result': 'PASS', 'host': platform.platform(), 'cases': len(observations),
          'provider_requests': 2 * len(observations), 'binary_sha256': hashlib.sha256(BINARY.read_bytes()).hexdigest(),
          'fixture_sha256': hashlib.sha256(FIXTURE.read_bytes()).hexdigest(), 'observations': observations,
          'scope': 'actual production CLI, NDJSON, shared Agent, loopback OpenAI SSE, real glob registry and feedback; isolated home/workspace',
          'not_covered': ['authenticated remote providers', 'native UI', 'other-platform execution']}
destination = ROOT / 'docs/evidence/glob-cli-results.json'
destination.write_text(json.dumps(report, indent=2) + '\n')
print(f'PASS {len(observations)} production CLI glob cases / {2 * len(observations)} HTTP requests')
