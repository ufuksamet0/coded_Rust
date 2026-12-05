"""Exercise real permission/editor/process flows using an isolated native PTY."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import pty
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

ROOT=Path(__file__).resolve().parents[1]
BINARY=ROOT/'target/debug/coded'
with tempfile.TemporaryDirectory(prefix='permission-pty-',dir=ROOT/'test-data') as directory:
    isolated=Path(directory);home=isolated/'home';work=isolated/'workspace';review_temp=isolated/'review-temp'
    for path in [home,work,review_temp]:path.mkdir()
    original=''.join(f'old row {i}\n' for i in range(40))
    (work/'review.txt').write_text(original)
    victim=work/'review-victim';victim.mkdir();(victim/'owned.txt').write_text('Isolated test-owned victim only.\n')
    server=ThreadingHTTPServer(('127.0.0.1',0),Handler);threading.Thread(target=server.serve_forever,daemon=True).start()
    config={'model':'fixture/test','providers':{'fixture':{'type':'openai','baseURL':f'http://127.0.0.1:{server.server_port}/v1','enabled':True,'models':['test']}},'modes':{'review':{'name':'Review','tools':'*','permissions':{'read':'allow','write':'ask','shell':'ask','network':'allow'}}}}
    (home/'config.json').write_text(json.dumps(config))
    editor=isolated/'review-editor';editor_log=isolated/'editor.json'
    master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',36,120,0,0));before=termios.tcgetattr(slave)
    env={'HOME':str(isolated),'CODED_HOME':str(home),'PATH':os.environ.get('PATH',''),'TERM':'xterm-256color','VISUAL':str(editor),'EDITOR':str(isolated/'unused-editor'),'TMPDIR':str(review_temp)}
    child=subprocess.Popen([str(BINARY),'--cwd',str(work),'--mode','review'],stdin=slave,stdout=slave,stderr=slave,env=env)
    screen=Screen();checks={};snapshots={}
    def drain(seconds=.3):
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
    def idle():expect('Hazır');drain(.15)
    def editor_returned():
        end=time.monotonic()+8
        ready=lambda: editor_log.exists() and not list(review_temp.iterdir()) and not termios.tcgetattr(slave)[3]&termios.ICANON
        while not ready() and time.monotonic()<end and child.poll() is None:drain(.05)
        assert ready(), 'Editor did not finish and restore raw mode'
    try:
        drain(1);idle()
        send(b'diff permission fixture\r');expect('Onay gerekli');expect('+new row 0');expect('e / Ctrl+E')
        check('diff_request_is_pending', (work/'review.txt').read_text()==original)
        send(b'\x1b[B');expect('↑ 1 satır daha')
        send(b'\x1b[6~');expect('↑ 13 satır daha')
        send(b'\x1b[5~');expect('↑ 1 satır daha');check('diff_arrows_and_page_window')
        send(b'd');expect('+new row 0');check('expanded_diff_restarts_at_first_row','↑ 1 satır daha' not in screen.text())
        send(b'e');expect('Onay gerekli');check('failed_editor_returns_to_raw_prompt',not termios.tcgetattr(slave)[3]&termios.ICANON and not list(review_temp.iterdir()))
        editor.write_text('#!/usr/bin/env python3\nimport json,os,stat,sys,termios\nfrom pathlib import Path\np=Path(sys.argv[1])\nPath('+repr(str(editor_log))+').write_text(json.dumps({"path":str(p),"body":p.read_text(),"mode":stat.S_IMODE(p.stat().st_mode),"canonical":bool(termios.tcgetattr(0)[3]&termios.ICANON)}))\np.write_text("EDITOR REVIEW MUST NOT REPLACE TOOL INPUT")\n')
        editor.chmod(0o700)
        send(b'e');editor_returned();expect('Onay gerekli');review=json.loads(editor_log.read_text())
        check('VISUAL_editor_receives_actual_diff','old row 0' in review['body'] and 'new row 39' in review['body'])
        check('editor_runs_in_canonical_terminal',review['canonical'])
        check('review_temp_private_and_removed',review['mode']==0o600 and not Path(review['path']).exists() and not list(review_temp.iterdir()))
        check('editor_does_not_apply_or_approve_changes',(work/'review.txt').read_text()==original)
        snapshots['diff']=screen.text()
        send(b'\r');idle();check('normal_enter_allows_original_action',(work/'review.txt').read_text()==''.join(f'new row {i}\n' for i in range(40)))
        send(b'dangerous permission fixture\r');expect('Tehlikeli işlem');expect('evet yaz')
        send(b'y');send(b'\r');expect('Tehlikeli işlem');check('dangerous_single_y_does_not_allow',victim.exists())
        send(b'a');send(b'\r');expect('Tehlikeli işlem');check('dangerous_always_shortcut_does_not_allow',victim.exists())
        editor_log.unlink();send(b'\x05');editor_returned();expect('Tehlikeli işlem');review=json.loads(editor_log.read_text());check('dangerous_ctrl_e_reviews_JSON','"command": "rm -rf review-victim"' in review['body'] and victim.exists())
        send(b'\x03');idle();check('dangerous_ctrl_c_denies',victim.exists())
        send(b'dangerous permission fixture\r');expect('Tehlikeli işlem');check('new_request_resets_diff_expansion','↑ 13 satır daha' not in screen.text())
        send(b'\x1b[200~evet\x1b[201~');expect('❯ evet');snapshots['dangerous']=screen.text()
        send(b'\r');idle();check('typed_confirmation_runs_only_isolated_action',not victim.exists())
        send(b'permission fixture\r');expect('Onay gerekli');send(b'a');idle();check('session_always_approval')
        send(b'permission fixture\r');idle();check('session_approval_reused','Onay gerekli' not in screen.text())
        fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',18,70,0,0));os.kill(child.pid,signal.SIGWINCH);screen=Screen(70,18);drain(.5)
        # Clear resets core session approvals; custom Review mode remains active.
        send(b'/clear\r');idle();(work/'review.txt').write_text(original)
        send(b'diff permission fixture\r');expect('Onay gerekli');expect('y / Enter izin ver');expect('Ctrl+E')
        check('short_terminal_keeps_approval_controls');snapshots['short']=screen.text()
        send(b'\x1b');idle();check('escape_denies_write',(work/'review.txt').read_text()==original)
        send(b'\x03');child.wait(timeout=8);check('terminal_restored',termios.tcgetattr(slave)==before)
        evidence=ROOT/'docs/evidence'
        for name,content in snapshots.items():(evidence/f'rust-permission-{name}.txt').write_text(content)
        report={'platform':platform.system()+' '+platform.machine(),'binary_sha256':hashlib.sha256(BINARY.read_bytes()).hexdigest(),'checks':checks,'exit_code':child.returncode,'scope':'real isolated PTY, loopback SSE, core tools and test-only editor; no production user data or user terminal'}
        (evidence/'permission-pty.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2))
    finally:
        if child.poll() is None:child.terminate();child.wait(timeout=8)
        server.shutdown();server.server_close();os.close(master);os.close(slave)
