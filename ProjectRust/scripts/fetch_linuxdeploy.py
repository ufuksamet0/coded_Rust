"""Fetch the official linuxdeploy artifact only if its locked SHA-256 matches."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import tempfile
import urllib.request
ROOT=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser();parser.add_argument('--arch',choices=['x64','arm64'],required=True);args=parser.parse_args()
entry=json.loads((ROOT/'packaging/tooling-lock.json').read_text())['linuxdeploy'][args.arch]
expected=entry['digest']
if not expected or not expected.startswith('sha256:'):raise RuntimeError('Missing official locked digest')
folder=ROOT/'tools';folder.mkdir(exist_ok=True);destination=folder/('linuxdeploy-'+args.arch+'.AppImage')
if destination.exists() and hashlib.sha256(destination.read_bytes()).hexdigest()==expected[7:]:print(destination);raise SystemExit(0)
with tempfile.NamedTemporaryFile(dir=folder,delete=False) as temporary:
    name=Path(temporary.name);digest=hashlib.sha256()
    try:
        request=urllib.request.Request(entry['url'],headers={'User-Agent':'coded-build-tool-fetch'})
        with urllib.request.urlopen(request,timeout=45) as response:
            while True:
                block=response.read(1024*1024)
                if not block:break
                temporary.write(block);digest.update(block)
        temporary.flush()
        if digest.hexdigest()!=expected[7:]:raise RuntimeError('linuxdeploy checksum mismatch; refusing to execute changed upstream artifact')
    except BaseException:
        name.unlink(missing_ok=True);raise
os.replace(name,destination);destination.chmod(0o755);print(destination)
