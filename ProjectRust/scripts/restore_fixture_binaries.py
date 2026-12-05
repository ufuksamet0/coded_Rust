"""List or restore losslessly archived, obsolete development fixture executables."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import tempfile

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('path', nargs='?', help='One executable path from the archive manifest; omit to list.')
args = parser.parse_args()
manifest = json.loads((ROOT/'docs/evidence/archived-fixture-binaries.json').read_text())
if args.path is None:
    for record in manifest['records']:
        print('\n'.join(record['paths']))
else:
    target = (ROOT/args.path).resolve()
    relative = target.relative_to(ROOT).as_posix()
    record = next((row for row in manifest['records'] if relative in row['paths']), None)
    if record is None:
        raise SystemExit('Path is not an archived fixture executable.')
    if target.exists():
        if hashlib.sha256(target.read_bytes()).hexdigest() != record['sha256']:
            raise SystemExit('Existing file differs; refusing to overwrite it.')
        print('Already restored:', relative)
    else:
        with tempfile.NamedTemporaryFile(dir=target.parent) as temporary:
            digest = hashlib.sha256()
            size = 0
            with gzip.open(ROOT/record['archive'],'rb') as source:
                while chunk := source.read(1024*1024):
                    digest.update(chunk)
                    size += len(chunk)
                    temporary.write(chunk)
            if digest.hexdigest() != record['sha256'] or size != record['bytes']:
                raise SystemExit('Archive hash/size mismatch; nothing restored.')
            temporary.flush()
            os.fsync(temporary.fileno())
            os.chmod(temporary.name,record['mode'])
            os.link(temporary.name,target)  # Exclusive target creation.
            os.utime(target,ns=(record['mtime_ns'],record['mtime_ns']))
        print('Restored:', relative)
