"""Loopback-only HTTP fixture for exercising the real native Rust application.
No production code imports this script. All data stays under test-data/native-e2e.
"""
import json
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HOME = ROOT / 'test-data/native-e2e/home'
WORK = ROOT / 'test-data/native-e2e/workspace'
def prepare():
    HOME.mkdir(parents=True, exist_ok=True)
    WORK.mkdir(parents=True, exist_ok=True)
    (WORK / 'sample.txt').write_text('Native smoke fixture.\nUnicode: İstanbul 😀\n')
    (HOME / 'config.json').write_text(json.dumps({
        'model': 'fixture/native-smoke',
        'providers': {'fixture': {'type': 'openai', 'baseURL': 'http://127.0.0.1:18766/v1', 'enabled': True, 'models': ['native-smoke']}},
    }, indent=2))

class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_GET(self):
        if self.path != '/v1/models':
            self.send_error(404)
            return
        body = json.dumps({'data':[{'id':'fixture/live-model','name':'Discovered fixture model','context_length':32000,'top_provider':{'max_completion_tokens':2048}}]}).encode()
        self.send_response(200)
        self.send_header('Content-Type','application/json')
        self.send_header('Content-Length',str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        length = int(self.headers.get('content-length', 0))
        if length > 1_000_000:
            self.send_error(413)
            return
        request = json.loads(self.rfile.read(length))
        messages = request.get('messages', [])
        prompt = next((m.get('content', '') for m in reversed(messages) if m.get('role') == 'user'), '')
        self.send_response(200)
        self.send_header('Content-Type', 'text/event-stream')
        self.send_header('Connection', 'close')
        self.end_headers()
        def event(value):
            self.wfile.write(('data: ' + json.dumps(value, ensure_ascii=False) + '\n\n').encode())
            self.wfile.flush()
        try:
            if messages and messages[-1].get('role') == 'tool':
                text = 'The isolated fixture tool completed. Session history is retained.'
            elif any(label in prompt.lower() for label in ['transcript tool fixture','transcript error fixture','transcript running fixture']):
                command = "sleep 1; printf 'Running tool completed\\n'" if 'transcript running fixture' in prompt.lower() else "printf 'Transcript error line\\n'; exit 7" if 'transcript error fixture' in prompt.lower() else "printf 'Transcript line 1\\nTranscript line 2\\nTranscript line 3\\nTranscript line 4\\nTranscript line 5\\nTranscript line 6\\nTranscript line 7\\nTranscript line 8\\n'"
                event({'choices':[{'delta':{'tool_calls':[{'index':0,'id':'transcript-tool','type':'function','function':{'name':'run_command','arguments':json.dumps({'command':command})}}]}}]})
                event({'choices':[{'delta':{},'finish_reason':'tool_calls'}]})
                self.wfile.write(b'data: [DONE]\n\n')
                return
            elif 'diff permission fixture' in prompt.lower() or 'dangerous permission fixture' in prompt.lower():
                # Only isolated permission tests use these paths and commands.
                tool = 'write_file' if 'diff permission fixture' in prompt.lower() else 'run_command'
                arguments = {'path':'review.txt','content':''.join(f'new row {i}\n' for i in range(40))} if tool == 'write_file' else {'command':'rm -rf review-victim'}
                event({'choices':[{'delta':{'tool_calls':[{'index':0,'id':'permission-review','type':'function','function':{'name':tool,'arguments':json.dumps(arguments)}}]}}]})
                event({'choices':[{'delta':{},'finish_reason':'tool_calls'}]})
                self.wfile.write(b'data: [DONE]\n\n')
                return
            elif 'write fixture' in prompt.lower() or 'permission fixture' in prompt.lower():
                tool = 'run_command' if 'permission fixture' in prompt.lower() else 'write_file'
                arguments = {'command': "printf 'Native approved shell\\n'"} if tool == 'run_command' else {'path': 'result.txt', 'content': 'Native permission roundtrip.\n'}
                event({'choices': [{'delta': {'tool_calls': [{'index': 0, 'id': 'smoke-write', 'type': 'function', 'function': {'name': tool, 'arguments': json.dumps(arguments)}}]}}]})
                event({'choices': [{'delta': {}, 'finish_reason': 'tool_calls'}]})
                self.wfile.write(b'data: [DONE]\n\n')
                return
            elif 'markdown fixture' in prompt.lower():
                text = '# Markdown fixture\n- [ ] Pending item\n- [x] Done item\n> Quoted **strong**\n\n| Name | Value |\n|---|---|\n| alpha | beta |\n\n```rust\nfn main() { let count = 42; }\n```'
            else:
                text = 'Streaming fixture: Merhaba İstanbul 😀. This response came through real local HTTP SSE.'
            for word in text.split(' '):
                event({'choices': [{'delta': {'content': word + ' '}}]})
                time.sleep(0.08 if 'slow' not in prompt.lower() else 0.6)
            event({'choices': [{'delta': {}, 'finish_reason': 'stop'}], 'usage': {'prompt_tokens': 20, 'completion_tokens': 15}})
            self.wfile.write(b'data: [DONE]\n\n')
        except (BrokenPipeError, ConnectionResetError):
            pass
        finally:
            self.close_connection = True

if __name__ == '__main__':
    prepare()
    print('Native fixture listening on 127.0.0.1:18766; isolated home/workspace prepared.', flush=True)
    try:
        ThreadingHTTPServer(('127.0.0.1', 18766), Handler).serve_forever()
    except KeyboardInterrupt:
        pass
