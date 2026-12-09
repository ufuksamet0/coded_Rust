"""Mount and copy only into isolated test-data, then verify the actual DMG bundle."""
import argparse
import json
from pathlib import Path
import plistlib
import subprocess
import tempfile
from package import binary_arch,sha,ROOT
from check_release import numeric_version
parser=argparse.ArgumentParser();parser.add_argument('manifest',type=Path);args=parser.parse_args();manifest=args.manifest.resolve();info=json.loads(manifest.read_text());artifact=manifest.parent/info['artifact']
assert sha(artifact)==info['artifact_sha256'],'DMG changed since packaging'
work=ROOT/'test-data';work.mkdir(exist_ok=True);installed=Path(tempfile.mkdtemp(prefix='installed-macos-',dir=work))/'Coded.app'
with tempfile.TemporaryDirectory(prefix='mount-macos-',dir=work) as mount:
    subprocess.run(['hdiutil','attach','-readonly','-nobrowse','-mountpoint',mount,str(artifact)],check=True,stdout=subprocess.PIPE)
    try:
        subprocess.run(['ditto',str(Path(mount)/'Coded.app'),str(installed)],check=True)
    finally:subprocess.run(['hdiutil','detach',mount],check=True,stdout=subprocess.PIPE)
plist=plistlib.loads((installed/'Contents/Info.plist').read_bytes());binary=installed/'Contents/MacOS'/plist['CFBundleExecutable']
assert binary_arch(binary)==info['arch'],'Wrong package architecture'
assert sha(binary)==info['app_binary_sha256'],'Installed executable differs from signed package stage'
assert plist['CFBundleIdentifier']==info['bundle_id'],'Bundle identity changed'
assert plist['CFBundleShortVersionString']==numeric_version(info['version']),'Bundle marketing version changed'
assert plist['CFBundleVersion']==numeric_version(info['version']),'Bundle build version changed'
assert (installed/'Contents/Resources/THIRD_PARTY_NOTICES.txt').stat().st_size>1000
subprocess.run(['codesign','--verify','--deep','--strict',str(installed)],check=True)
trust=subprocess.run(['spctl','--assess','--type','execute',str(installed)],stdout=subprocess.PIPE,stderr=subprocess.PIPE)
report={'artifact':artifact.name,'mount_readonly_copy':'PASS','architecture':'PASS','signed_executable_hash':'PASS','bundle_identity':'PASS','codesign_verification':'PASS','gatekeeper_assessment':'PASS' if trust.returncode==0 else 'NOT_ACCEPTED','gatekeeper_exit_code':trust.returncode,'gatekeeper_detail':trust.stderr.decode('utf8','replace').strip(),'installed_app':str(installed),'runtime':'NOT_RUN_BY_ARCHIVE_VERIFIER','test_variant':info['test_variant']}
destination=ROOT/'docs/evidence'/('macos-package-'+info['arch']+('-test' if info['test_variant'] else '')+'.json');destination.write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2))
