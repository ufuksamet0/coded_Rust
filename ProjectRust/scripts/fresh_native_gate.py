"""Prepare an isolated local native test bundle and serve loopback-only fixtures.
This does not launch or operate GUI applications. Use native UI tools to do that.
"""
import hashlib
import json
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import tempfile
import uuid
from http.server import ThreadingHTTPServer
from native_smoke_server import Handler

ROOT=Path(__file__).resolve().parents[1]
binary=ROOT/'target/debug/coded-desktop'
sha=lambda path:hashlib.sha256(path.read_bytes()).hexdigest()
original_sha=sha(binary)
identity=uuid.uuid4().hex[:8]
isolated=Path(tempfile.mkdtemp(prefix='coded-native-gate-',dir='/private/tmp'))
home=isolated/'home';work=isolated/'workspace';home.mkdir();work.mkdir()
server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
(work/'sample.txt').write_text('Fresh isolated native workspace.\nUnicode İstanbul 😀.\n')
config={'model':'fixture/native-smoke','providers':{'fixture':{'type':'openai','baseURL':f'http://127.0.0.1:{server.server_port}/v1','enabled':True,'models':['native-smoke']},'openrouter':{'enabled':False}}}
(home/'config.json').write_text(json.dumps(config,indent=2)+'\n');os.chmod(home/'config.json',0o600)
prefs={'windowState':{'x':80,'y':60,'width':1000,'height':700,'maximized':False},'recentWorkspaces':[],'config':{},'legacySetting':{'keep':True}}
(home/'coded-desktop.json').write_text(json.dumps(prefs,indent=2)+'\n');os.chmod(home/'coded-desktop.json',0o600)
bundle=ROOT/'test-data'/f'Coded Fresh Gate {identity}.app';contents=bundle/'Contents';macos=contents/'MacOS';resources=contents/'Resources';macos.mkdir(parents=True);resources.mkdir()
executable=macos/'coded-desktop';shutil.copy2(binary,executable);executable.chmod(0o755)
assert executable.stat().st_ino!=binary.stat().st_ino
icon=ROOT/'packaging/icons/icon.icns'
if icon.is_file():shutil.copy2(icon,resources/'icon.icns')
bundle_id='dev.coded.rust.fresh-gate-'+identity
info={'CFBundleExecutable':'coded-desktop','CFBundleIdentifier':bundle_id,'CFBundleName':'Coded Fresh Gate '+identity,'CFBundlePackageType':'APPL','CFBundleVersion':'0.1.0','CFBundleShortVersionString':'0.1.0','NSHighResolutionCapable':True,'LSEnvironment':{'HOME':str(home),'CODED_HOME':str(home)}}
if (resources/'icon.icns').exists():info['CFBundleIconFile']='icon.icns'
(contents/'Info.plist').write_bytes(plistlib.dumps(info))
subprocess.run(['codesign','--force','--sign','-',str(bundle)],check=True)
subprocess.run(['codesign','--verify','--deep','--strict',str(bundle)],check=True)
assert sha(binary)==original_sha
manifest={'bundle':str(bundle),'bundle_id':bundle_id,'name':info['CFBundleName'],'home':str(home),'workspace':str(work),'isolated_root':str(isolated),'loopback_port':server.server_port,'source_binary_sha256':original_sha,'signed_bundle_binary_sha256':sha(executable),'initial_preferences':prefs,'scope':'isolated local debug bundle, ad-hoc integrity only; no installer/distribution or trust claim'}
(ROOT/'docs/evidence/native-fresh-fixture.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(json.dumps(manifest,indent=2),flush=True)
try:server.serve_forever()
except KeyboardInterrupt:pass
finally:server.server_close()
