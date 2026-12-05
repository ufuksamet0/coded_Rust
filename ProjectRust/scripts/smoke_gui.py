"""Run the capture-enabled native UI in an isolated home and reject blank PNGs."""
import argparse
import json
import hashlib
import os
import platform
from pathlib import Path
import struct
import subprocess
import tempfile
import zlib
ROOT=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser();parser.add_argument('--binary',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args()
output=args.output.resolve();output.relative_to(ROOT);output.parent.mkdir(parents=True,exist_ok=True);output.unlink(missing_ok=True)
(ROOT/'test-data').mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='coded-gui-',dir=ROOT/'test-data') as home:
    env=dict(os.environ,CODED_HOME=home,CODED_CAPTURE_TO=str(output))
    result=subprocess.run([str(args.binary.resolve())],env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=45)
    if result.returncode:raise RuntimeError('Native GUI failed: '+result.stderr.decode('utf8','replace'))
if not output.is_file():raise RuntimeError('No viewport screenshot was produced')
data=output.read_bytes()
if data[:8]!=b'\x89PNG\r\n\x1a\n':raise RuntimeError('Invalid screenshot format')
width,height=struct.unpack_from('>II',data,16);position=8;compressed=bytearray()
while position<len(data):
    length=struct.unpack_from('>I',data,position)[0];kind=data[position+4:position+8]
    if kind==b'IDAT':compressed.extend(data[position+8:position+8+length])
    position+=12+length
raw=zlib.decompress(compressed)
if width<320 or height<240 or len(set(raw))<32:raise RuntimeError('Blank or implausibly small viewport capture')
output.with_suffix('.json').write_text(json.dumps({'host':platform.system()+' '+platform.machine(),'binary':str(args.binary.resolve()),'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'native_startup':'PASS','capture_nonblank':'PASS','exit_code':result.returncode,'size':[width,height],'ui_parity':'NOT_PROVEN_BY_STARTUP_CAPTURE'},indent=2)+'\n')
print('Native GUI startup/capture PASS')
