"""Verify actual chronological cards, tool details and resume in an isolated PTY."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import pty
import re
import select
import signal
import struct
import subprocess
import tempfile
import termios
import threading
import time
from http.server import ThreadingHTTPServer
from native_smoke_server import Handler
from pty_screen import Screen
ROOT=Path(__file__).resolve().parents[1];BINARY=ROOT/'target/debug/coded'
with tempfile.TemporaryDirectory(prefix='transcript-pty-',dir=ROOT/'test-data') as directory:
    isolated=Path(directory);home=isolated/'home';work=isolated/'workspace';home.mkdir();work.mkdir()
    (work/'review.txt').write_text(''.join(f'old row {i}\n' for i in range(40)))
    server=ThreadingHTTPServer(('127.0.0.1',0),Handler);threading.Thread(target=server.serve_forever,daemon=True).start()
    (home/'config.json').write_text(json.dumps({'model':'fixture/test','providers':{'fixture':{'type':'openai','baseURL':f'http://127.0.0.1:{server.server_port}/v1','enabled':True,'models':['test']}}}))
    master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',42,120,0,0));before=termios.tcgetattr(slave)
    env={'HOME':str(isolated),'CODED_HOME':str(home),'PATH':os.environ.get('PATH',''),'TERM':'xterm-256color'}
    child=subprocess.Popen([str(BINARY),'--cwd',str(work)],stdin=slave,stdout=slave,stderr=slave,env=env)
    screen=Screen(120,42);checks={};snapshots={}
    def drain(seconds=.35):
        end=time.monotonic()+seconds
        while time.monotonic()<end:
            ready,_,_=select.select([master],[],[],max(0,end-time.monotonic()))
            if ready:
                try:data=os.read(master,65536)
                except OSError:break
                if not data:break
                screen.feed(data)
    def send(data):os.write(master,data);drain()
    def expect(text):
        end=time.monotonic()+8
        while text not in screen.text() and time.monotonic()<end and child.poll() is None:drain(.1)
        assert text in screen.text(),f'Missing {text!r}:\n{screen.text()}'
    def check(name,condition=True):
        assert condition,name+'\n'+screen.text();checks[name]='PASS'
    def idle():expect('Hazır');drain(.2)
    def transcript_text():
        pane=screen.cols-(37 if screen.cols>=104 and screen.rows>=26 else 0)
        return '\n'.join(''.join(row[1:pane-1]).rstrip() for row in screen.cells[4:-4])
    try:
        drain(1);idle();send(b'/usage\r');expect('Henüz token kullanılmadı.')
        send(b'stream fixture\r');expect('SSE.');idle()
        check('notice_keeps_chronological_position',screen.text().index('ℹ Henüz token')<screen.text().index('▣ Sen'))
        check('user_and_assistant_local_clock',bool(re.search(r'▣ Sen \d{2}:\d{2}',screen.text())) and bool(re.search(r'◈ Coded \d{2}:\d{2}',screen.text())))
        check('rounded_user_card','╭' in screen.text() and '│ stream fixture' in screen.text());snapshots['messages']=screen.text()
        send(b'transcript tool fixture\r');expect('Onay gerekli');send(b'\r');idle();expect('Transcript line 4');expect('alt+d')
        check('tool_summary_stats_and_duration',bool(re.search(r'çıkış\s+0 ·\s+[0-9.]+(?:ms|s)',transcript_text())) and '✓ $ printf' in screen.text())
        check('compact_tool_output_hides_later_lines','Transcript line 8' not in screen.text())
        snapshots['compact']=screen.text();send(b'\x1bd');expect('Transcript line 8');check('alt_d_expands_actual_output');snapshots['verbose']=screen.text()
        send(b'/verbose\r');expect('alt+d');check('slash_verbose_collapses_output','Transcript line 8' not in screen.text())
        send(b'transcript error fixture\r');expect('Onay gerekli');send(b'y');idle();expect('çıkış 7');expect('Transcript error line')
        check('error_tool_keeps_command_header','✗ $ printf' in screen.text() and 'exit code: 7' in screen.text());snapshots['error']=screen.text()
        send(b'transcript running fixture\r');expect('Onay gerekli');send(b'y');expect('$ sleep 1')
        check('running_tool_has_animated_bar_and_frame',bool(re.search(r'[▰▱]{20}',transcript_text())));snapshots['running']=screen.text()
        idle();expect('Running tool completed')
        send(b'diff permission fixture\r');idle();expect('Yaz review.txt');expect('+40 −40');expect('[+]')
        check('write_card_uses_numbered_diff','+new row 0' in screen.text() and '-old row 0' in screen.text());snapshots['diff']=screen.text()
        saved=list((home/'sessions').rglob('*.json'));check('session_saves_real_tool_metadata',len(saved)==1 and any(m.get('role')=='tool' and m['result'].get('metadata',{}).get('diff') for m in json.loads(saved[0].read_text())['messages']))
        send(b'/compact\r');expect('Context compacted');check('compact_preserves_visible_history','Yaz review.txt' in screen.text())
        send(b'/clear\r');idle();check('clear_removes_previous_cards','Yaz review.txt' not in screen.text())
        send(b'/sessions\r');expect('Oturumlar');send(b'\r');idle();expect('Yaz review.txt');expect('+40 −40');expect('[+]')
        check('resume_restores_tool_diff_stats_and_summary');snapshots['resume']=screen.text()
        send(b'/usage\r');expect('Cost estimate unavailable for this model')
        send(b'/theme light\r');idle();expect('Yaz review.txt');expect('Cost estimate unavailable for this model');check('theme_reload_retains_timeline_and_notices');snapshots['light']=screen.text()
        fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));os.kill(child.pid,signal.SIGWINCH);screen=Screen(80,24);drain(.4)
        send(b'/clear\r');idle()
        for i in range(3):send(f'history message {i}\r'.encode());idle()
        expect('history message 2');check('item_window_selects_latest_pair','history message 0' not in screen.text())
        send(b'\x1b[5~');expect('history message 1');expect('PgDn en sona');check('page_up_skips_three_items','history message 2' not in screen.text());snapshots['history']=screen.text()
        send(b'\x1b[1;5B');expect('history message 2');check('ctrl_down_returns_latest_items','PgDn en sona' not in screen.text())
        send(b'\x1b[1;5A');expect('history message 1');check('ctrl_up_uses_item_scroll')
        send(b'\x1b[5~');expect('PgDn en sona');check('scroll_reaches_banner','history message' not in screen.text())
        send(b'\x1b[5~');check('overscroll_matches_empty_source_window','history message' not in screen.text() and 'PgDn en sona' not in screen.text())
        fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',26,90,0,0));os.kill(child.pid,signal.SIGWINCH);screen=Screen(90,26);drain(.4);expect('history message 2');check('resize_resets_item_scroll')
        send(b'\x1b[5~');expect('PgDn en sona');send(b'/usage\r');expect('PgDn en sona');check('slash_notice_preserves_scroll','history message 2' not in screen.text())
        send(b'history reset fixture\r');idle();expect('history reset fixture');check('new_prompt_resets_item_scroll','PgDn en sona' not in screen.text())
        send(b'one\ntwo\nthree');expect('three');expect('ctrl+j satır')
        input_top=next(i for i,line in enumerate(screen.text().splitlines()) if '╭ › Mesaj' in line)
        send(b'\x1b[A'*2);expect('one');expect('two');expect('three')
        check('multiline_height_independent_of_cursor',next(i for i,line in enumerate(screen.text().splitlines()) if '╭ › Mesaj' in line)==input_top)
        check('input_footer_visible','ctrl+j satır' in screen.text());snapshots['multiline']=screen.text()
        send(b'\x03');send(b'\x1b[200~'+b'\n'.join(f'input line {i}'.encode() for i in range(12))+b'\x1b[201~');expect('input line 11')
        check('long_input_keeps_caret_in_view',screen.y<screen.rows-2 and 'input line 0' not in screen.text());snapshots['long-input']=screen.text()
        send(b'\x03')
        fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',36,120,0,0));os.kill(child.pid,signal.SIGWINCH);screen=Screen(120,36);drain(.4);expect('Dashboard')
        check('sidebar_uses_source_36_columns',screen.cells[3][84]=='╭' and screen.cells[3][119]=='╮')
        send(b'/model\r');expect('Modeller');check('modal_hides_sidebar_and_composer','Dashboard' not in screen.text() and 'Mesaj' not in screen.text())
        send(b'\x1b');expect('Dashboard');expect('Mesaj')
        fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));os.kill(child.pid,signal.SIGWINCH);screen=Screen(80,24);drain(.4)
        send(b'/');expect('◈ Komutlar');expect('Mesaj');expect('ctrl+j satır');check('short_completion_keeps_input_visible');snapshots['composer-completion']=screen.text()
        send(b'\x15')
        send(b'\x03');child.wait(timeout=8);check('terminal_restored',termios.tcgetattr(slave)==before)
        evidence=ROOT/'docs/evidence'
        for name,content in snapshots.items():(evidence/f'rust-transcript-{name}.txt').write_text(content)
        report={'platform':platform.system()+' '+platform.machine(),'binary_sha256':hashlib.sha256(BINARY.read_bytes()).hexdigest(),'checks':checks,'exit_code':child.returncode,'scope':'real isolated PTY, loopback provider and real core file/shell/session operations; no production user data'}
        (evidence/'transcript-pty.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2))
    finally:
        if child.poll() is None:child.terminate();child.wait(timeout=8)
        server.shutdown();server.server_close();os.close(master);os.close(slave)
