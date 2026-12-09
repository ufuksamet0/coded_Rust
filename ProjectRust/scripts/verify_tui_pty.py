"""Exercise the actual Rust TUI in an isolated PTY; no user terminal is controlled."""
import argparse
import hashlib
import fcntl
import json
import os
from pathlib import Path
import pty
import platform
import re
import select
import signal
import struct
import subprocess
import tempfile
import termios
import time
import threading
from http.server import ThreadingHTTPServer
from native_smoke_server import Handler

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary', type=Path, default=ROOT/'target/debug/coded')
args = parser.parse_args()
BINARY = args.binary.resolve()
BINARY.relative_to(ROOT)

def keyword_color_present(data):
    # Crossterm can combine foreground/background in one SGR sequence.
    for sequence in re.findall(rb'\x1b\[([0-9;]*)m',data):
        values=[int(value or b'0') for value in sequence.split(b';')]
        index=0
        while index<len(values):
            code=values[index]
            if code in (38,48,58) and index+1<len(values):
                mode=values[index+1]
                if mode==5 and index+2<len(values):
                    if code==38 and values[index+2]==4:return True
                    index+=3;continue
                if mode==2:index+=5;continue
            if code==34:return True
            index+=1
    return False

from pty_screen import Screen

with tempfile.TemporaryDirectory(prefix='coded-pty-', dir=ROOT/'test-data') as isolated:
    isolated = Path(isolated)
    home, work = isolated/'home', isolated/'workspace'
    home.mkdir(); work.mkdir()
    (work/'src').mkdir()
    (work/'src/first.rs').write_text('Preview first line\n'+'\n'.join(f'Preview line {i}' for i in range(2,11))+'\nUNSHOWN line 11\nUNSHOWN line 12')
    (work/'src/second.rs').write_text('Second selected file\nUnicode İstanbul 😀\n')
    (work/'many').mkdir()
    for index in range(8):
        (work/f'many/item{index}.txt').write_text(f'File candidate {index}\n')
    server = ThreadingHTTPServer(('127.0.0.1',0),Handler)
    threading.Thread(target=server.serve_forever,daemon=True).start()
    (home/'config.json').write_text(json.dumps({'model':'fixture/test','limits':{'contextTokens':64000},'providers':{'fixture':{'type':'openai','baseURL':f'http://127.0.0.1:{server.server_port}/v1','enabled':True,'models':['test']},'openrouter':{'type':'openai','baseURL':f'http://127.0.0.1:{server.server_port}/v1','enabled':True,'apiKey':'fixture-catalog-key'}}}))
    master, slave = pty.openpty()
    fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',36,120,0,0))
    original = termios.tcgetattr(slave)
    env = {'HOME':str(isolated),'CODED_HOME':str(home),'PATH':os.environ.get('PATH',''),'TERM':'xterm-256color'}
    child = subprocess.Popen([str(BINARY),'--cwd',str(work)],stdin=slave,stdout=slave,stderr=slave,env=env)
    screen = Screen()
    raw = bytearray()
    def drain(seconds=.35):
        deadline = time.monotonic()+seconds
        while time.monotonic()<deadline:
            ready,_,_ = select.select([master],[],[],max(0,deadline-time.monotonic()))
            if ready:
                try: data = os.read(master,65536)
                except OSError: break
                if not data: break
                raw.extend(data);screen.feed(data)
    def send(data): os.write(master,data);drain()
    def expect(text):
        deadline = time.monotonic()+6
        while text not in screen.text() and time.monotonic()<deadline and child.poll() is None: drain(.1)
        assert text in screen.text(), f'Missing {text!r}:\n{screen.text()}'
    try:
        drain(1);expect('Coded');expect('Dashboard');expect('Hazır')
        welcome = screen.text()
        expect('ctx 0/64k');expect('BAĞLAM 0%')
        send(b'/');expect('◈ Komutlar');expect('15 sonuç');expect('[build|plan]');expect('Görünüm')
        palette_wide = screen.text()
        send(b'\x15');send(b'/zzzzzzz');expect('Eşleşen komut yok.');expect('sonuç yok')
        palette_empty = screen.text()
        send(b'\x15');send(b'@src/');expect('Preview first line');expect('Preview line 10')
        assert 'UNSHOWN line 11' not in screen.text(), 'File preview exceeded ten lines'
        send(b'\x1b[B');expect('Second selected file');expect('Unicode İstanbul 😀')
        file_preview = screen.text()
        send(b'\t');expect('@src/second.rs')
        assert 'Second selected file' not in screen.text(), 'Preview remained after completing the token'
        assert not list((home/'sessions').rglob('*.json')), 'File completion submitted a provider turn'
        send(b'\x15')
        send(b'@many/');send(b'\x1b[B'*7);expect('❯ @many/item7.txt');expect('File candidate 7')
        file_eighth = screen.text()
        send(b'\x15')
        send('/yardım'.encode());expect('❯ /help')
        send(b'\r');expect('Yardım');send(b'\x1b')
        send(b'/sessons\r');expect('Oturumlar');send(b'\x1b')
        send(b'/');expect('❯ /sessions')
        send(b'\x1b[B' * 10);expect('❯ /usage')
        command_search = screen.text()
        send(b'\x15')
        send(b'/model\r');expect('Modeller')
        send(b'Discovered');expect('Discovered fixture model')
        send(b'\x1b')
        send(b'/usage\r');expect('Henüz token kullanılmadı.')
        send(b'stream fixture\r');expect('came through real local');expect('HTTP SSE.');expect('Hazır')
        send(b'permission fixture\r');expect('Tehlikeli işlem');expect('run_command')
        # Shell actions require a typed, one-shot confirmation.
        send(b'evet\r');expect('Native approved shell');expect('Hazır')
        send(b'slow fixture\r');expect('Yazıyor')
        expect('tok/s')
        assert re.search(r'[1-9][0-9]* tok/s',screen.text()), 'Live output did not produce a positive measured rate'
        send(b'\x03');expect('Hazır')
        markdown_start = len(raw)
        send(b'markdown fixture\r');expect('fn main()');expect('alpha');expect('Hazır')
        markdown_bottom = screen.text()
        markdown_sgr = sorted(set(re.findall(rb'\x1b\[([0-9;]*)m',raw[markdown_start:])))
        assert keyword_color_present(raw[markdown_start:]), f'Syntax keyword color missing; SGR={markdown_sgr}\n{screen.text()}'
        expect('☐ Pending item');expect('☑ Done item');expect('Quoted strong')
        send(b'\x1b[5~');expect('PgDn en sona')
        send(b'\x1b[6~');expect('☐ Pending item');expect('Quoted strong')
        markdown_top = screen.text()
        send(b'/usage\r');expect('60 input · 45 output · 105 total')
        expect('Cost estimate unavailable for this model');expect('per-turn output ██▁█')
        expect('ctx 105/64k');expect('▱▱▱▱▱▱')
        usage_screen = screen.text()
        saved=list((home/'sessions').rglob('*.json'))
        assert len(saved)==1, saved
        data=json.loads(saved[0].read_text())
        shell_results=[m['result'] for m in data['messages']
                       if m.get('role')=='tool' and m.get('result',{}).get('name')=='run_command']
        assert len(shell_results)==1 and 'Native approved shell' in shell_results[0]['content']
        assert shell_results[0]['metadata']['permissionAudit']['decision']=='approved-once'
        assert any(m.get('role')=='assistant' and 'local HTTP SSE' in m.get('content','') for m in data['messages']), 'Provider text was not preserved in the session'
        send(b'/clear\r');expect('Hazır')
        send(b'/sessions\r');expect('Oturumlar');expect('stream fixture')
        send(b'\r');expect('fn main()');expect('alpha')
        send(b'/help\r');expect('Yardım');expect('/providers')
        send(b'\x1b');send(b'/mode plan\r');expect('plan')
        send(b'/theme light\r')
        assert json.loads((home/'config.json').read_text())['ui']['theme']=='light'
        send(b'hello\x17');expect('Mesaj')
        assert 'hello' not in screen.text(), 'Ctrl+W did not remove the input word'
        # Resize the actual kernel PTY, then deliver the process's normal resize signal.
        fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,78,0,0))
        os.kill(child.pid,signal.SIGWINCH)
        screen = Screen(78,24);drain(.6);expect('Coded')
        narrow = screen.text()
        assert 'Hazır' in narrow.splitlines()[-1] and '/help' in narrow.splitlines()[-1] and 'ctx ' not in narrow.splitlines()[-1], 'Compact status did not hide context and secondary hints'
        send(b'/model');expect('❯ /model');expect('[provider/model]')
        fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,73,0,0))
        os.kill(child.pid,signal.SIGWINCH)
        screen = Screen(73,24);drain(.6);expect('❯ /model')
        assert '[provider/model]' not in screen.text(), 'Argument column remained below 74 columns'
        palette_narrow = screen.text()
        send(b'\x1b')
        send(b'\x03')
        child.wait(timeout=5)
        assert child.returncode==0, child.returncode
        restored=termios.tcgetattr(slave)
        assert restored==original, 'Terminal attributes were not restored'
        assert b'\x1b[?1049h' not in raw, 'Original Ink uses the normal screen buffer'
        normal_exit = child.returncode
        screen = Screen(73,24)
        child = subprocess.Popen([str(BINARY),'--cwd',str(work)],stdin=slave,stdout=slave,stderr=slave,env=env)
        drain(.6);expect('Coded');expect('Hazır')
        child.terminate();child.wait(timeout=5)
        assert child.returncode==130, child.returncode
        assert termios.tcgetattr(slave)==original, 'SIGTERM did not restore terminal attributes'
        evidence=ROOT/'docs/evidence'
        (evidence/'rust-tui-wide.txt').write_text(welcome)
        (evidence/'rust-tui-narrow.txt').write_text(narrow)
        (evidence/'rust-tui-command-search.txt').write_text(command_search)
        (evidence/'rust-tui-palette-wide.txt').write_text(palette_wide)
        (evidence/'rust-tui-palette-empty.txt').write_text(palette_empty)
        (evidence/'rust-tui-palette-narrow.txt').write_text(palette_narrow)
        (evidence/'rust-tui-file-preview.txt').write_text(file_preview)
        (evidence/'rust-tui-file-eighth.txt').write_text(file_eighth)
        (evidence/'rust-tui-markdown-bottom.txt').write_text(markdown_bottom)
        (evidence/'rust-tui-markdown-top.txt').write_text(markdown_top)
        (evidence/'rust-tui-usage.txt').write_text(usage_screen)
        (evidence/'rust-tui-pty.json').write_text(json.dumps({'platform':platform.system()+' '+platform.machine(),'binary':str(BINARY),'binary_sha256':hashlib.sha256(BINARY.read_bytes()).hexdigest(),'wide':[120,36],'narrow':[78,24],'palette_narrow':[73,24],'SIGTERM_size':[73,24],'checks':{'startup':'PASS','dashboard':'PASS','live_model_discovery_picker':'PASS','real_http_stream':'PASS','tool_permission_allow':'PASS','stream_cancel':'PASS','autosave':'PASS','clear_resume':'PASS','help_overlay':'PASS','live_measured_token_rate':'PASS','compact_usage_status':'PASS','empty_usage_notice':'PASS','configured_context_budget':'PASS','cumulative_usage_summary':'PASS','per_turn_usage_sparkline':'PASS','rich_markdown_blocks':'PASS','syntax_keyword_ansi_color':'PASS','markdown_transcript_scrolling':'PASS','adaptive_command_palette':'PASS','zero_result_palette':'PASS','file_preview_ten_lines':'PASS','file_preview_selection':'PASS','file_eighth_candidate_visible':'PASS','file_completion_without_submit':'PASS','palette_argument_width_threshold':'PASS','Turkish_command_keyword':'PASS','fuzzy_command_execution':'PASS','recent_command_order':'PASS','completion_selection_visible_after_sixth_row':'PASS','mode_switch':'PASS','theme_persistence':'PASS','word_delete':'PASS','kernel_resize':'PASS','ctrl_c_exit':'PASS','terminal_attributes_restored':'PASS','SIGTERM_terminal_restoration':'PASS','original_normal_screen_buffer':'PASS'},'exit_codes':{'normal':normal_exit,'SIGTERM':child.returncode}},indent=2)+'\n')
        print('Native PTY: HTTP stream, permission, cancel, autosave/resume, dashboard, commands, resize and terminal restoration PASS')
    finally:
        if child.poll() is None:
            child.terminate()
            try: child.wait(timeout=3)
            except subprocess.TimeoutExpired: child.kill();child.wait()
        server.shutdown();server.server_close()
        os.close(master);os.close(slave)
