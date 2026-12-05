"""Measure a single isolated context workload, outside Cargo, in fresh processes."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import statistics
import subprocess
root=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('phase',choices=['before','after'])
parser.add_argument('--binary',type=Path,required=True)
parser.add_argument('--prefix',default='context-memory')
args=parser.parse_args()
if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]*",args.prefix):parser.error("--prefix must be an evidence basename")
binary=args.binary.resolve();binary.relative_to(root)
report_path=root/f'docs/evidence/{args.prefix}-{args.phase}.json'
if report_path.exists():raise SystemExit('Measurement already exists; preserve it before another run.')
rows=[]
for run in range(1,4):
    result=subprocess.run(['/usr/bin/time','-l',str(binary),'--ignored','--exact','context_preparation_large_history_workload'],capture_output=True,text=True,timeout=30)
    output=result.stdout+'\n'+result.stderr
    assert result.returncode==0 and 'test result: ok. 1 passed' in output,output
    rss=re.search(r'(\d+)\s+maximum resident set size',result.stderr)
    assert rss,result.stderr
    log=root/f'docs/evidence/{args.prefix}-{args.phase}-{run}.log';log.write_text(output)
    rows.append({'run':run,'maximum_resident_set_size_raw':int(rss.group(1)),'log':log.name})
report={'phase':args.phase,'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'runs':rows,'median_maximum_resident_set_size_raw':statistics.median(row['maximum_resident_set_size_raw'] for row in rows),'tool':'/usr/bin/time -l on current macOS host','profile':'same workspace test profile: opt-level=1, debug=0; fresh process per sample','workload':'60 user messages of 512 KiB each, one Agent construction and prepare_messages(system), context window 128000; last two oversized messages intentionally retained like source','scope':'Synthetic isolated core workload only; not original-vs-Rust application performance or release/UI profiling.'}
report_path.write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2))
