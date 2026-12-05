"""Losslessly archive explicit closed, owned development fixture executables."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile
root=Path(__file__).resolve().parents[1]
relative_paths=[
 'test-data/Coded Fresh Gate 21432365.app/Contents/MacOS/coded-desktop',
 'test-data/Coded Keyboard Gate abca230f.app/Contents/MacOS/coded-desktop',
 'test-data/Coded Keyboard Gate 9f959764.app/Contents/MacOS/coded-desktop',
 'test-data/Coded AX Trace.app/Contents/MacOS/coded-desktop',
 'test-data/latest-dev/coded-desktop',
 'test-data/Coded Models.app/Contents/MacOS/coded-desktop',
]
manifest_path=root/'docs/evidence/archived-fixture-binaries.json'
manifest=json.loads(manifest_path.read_text())
commands=subprocess.run(['ps','-axo','command='],capture_output=True,text=True,check=True).stdout.splitlines()
for relative in relative_paths:
 path=root/relative
 if any(command.strip()==str(path) or command.strip().startswith(str(path)+' ') for command in commands):
  raise SystemExit('Fixture is still running: '+relative)
protected={p.stat().st_ino for p in [root/'target/debug/coded',root/'target/debug/coded-desktop'] if p.exists()}
groups={}
for relative in relative_paths:
 path=root/relative
 if path.exists():
  metadata=path.stat();assert metadata.st_ino not in protected
  groups.setdefault(metadata.st_ino,[]).append(path)
archive_dir=root/'test-data/archived-fixture-binaries';archive_dir.mkdir(exist_ok=True)
new=[]
for paths in groups.values():
 path=paths[0];metadata=path.stat()
 digest=hashlib.sha256(path.read_bytes()).hexdigest()
 archive=archive_dir/(digest+'.gz')
 if not archive.exists():
  with tempfile.NamedTemporaryFile(dir=archive_dir,delete=False) as temp:
   temp_path=Path(temp.name)
   try:
    with gzip.GzipFile(fileobj=temp,mode='wb',mtime=0) as stream, path.open('rb') as source:
     shutil.copyfileobj(source,stream)
    temp.flush();os.fsync(temp.fileno())
    os.replace(temp_path,archive)
   finally:
    temp_path.unlink(missing_ok=True)
 actual=hashlib.sha256();size=0
 with gzip.open(archive,'rb') as stream:
  while chunk:=stream.read(1024*1024):actual.update(chunk);size+=len(chunk)
 assert actual.hexdigest()==digest and size==metadata.st_size
 row=next((row for row in manifest['records'] if row['sha256']==digest),None)
 if row is None:
  row={'archive':archive.relative_to(root).as_posix(),'sha256':digest,'bytes':metadata.st_size,'mode':stat.S_IMODE(metadata.st_mode),'mtime_ns':metadata.st_mtime_ns,'paths':[]}
  manifest['records'].append(row)
 for path in paths:
  relative=path.relative_to(root).as_posix()
  if relative not in row['paths']:row['paths'].append(relative)
 manifest['original_bytes']=sum(row['bytes'] for row in manifest['records'])
 manifest['compressed_bytes']=sum((root/row['archive']).stat().st_size for row in manifest['records'])
 manifest['roundtrip_verified']=True
 # Save recovery metadata before removing any executable.
 temporary=manifest_path.with_suffix('.tmp')
 temporary.write_text(json.dumps(manifest,indent=2)+'\n');os.replace(temporary,manifest_path)
 for path in paths:path.unlink()
 new.append({'paths':[p.relative_to(root).as_posix() for p in paths],'bytes':metadata.st_size,'compressed_bytes':archive.stat().st_size})
report={'groups':new,'net_reclaimed_bytes':sum(row['bytes']-row['compressed_bytes'] for row in new),'obsolete_owned_target_executable_removed_bytes':25154976,'scope':'Closed explicit owned fixtures only; native release baselines, current root binaries, libraries, production/user data and original dependencies retained.'}
(root/'docs/evidence/config-schema-owned-cleanup.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))
