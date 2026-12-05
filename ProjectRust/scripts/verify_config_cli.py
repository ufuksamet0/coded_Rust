"""Run current CLI config loading against isolated JSON files; no network calls."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
root = Path(__file__).resolve().parents[1]
binary = root/'target/debug/coded'
checks = []
with tempfile.TemporaryDirectory(prefix='config-cli-',dir=root/'test-data') as directory:
    home = Path(directory)/'home'; home.mkdir()
    work = Path(directory)/'workspace'; work.mkdir()
    path = home/'config.json'
    env = {'PATH':os.environ.get('PATH',''),'HOME':str(home),'CODED_HOME':str(home),'NO_COLOR':'1'}
    valid = '{"model":"fixture/test","maxTokens":12.0,"limits":{"maxSteps":4e0,"maxOutputChars":100.0},"providers":{"fixture":{"type":"openai","enabled":true,"contextWindow":128.0,"future":null}},"ui":{"future":null},"modes":{"review":{"name":"Review","permissions":{"future":null},"future":null}}}'
    for name, raw, success, fragment in [
        ('integral floats and unknown nested nulls',valid,True,'fixture/test'),
        ('invalid known boolean','{"ui":{"showTokenUsage":"bad"}}',False,'Invalid config in'),
        ('known null rejected','{"providers":{"fixture":{"apiKey":null}}}',False,'providers.fixture.apiKey'),
        ('oversized counter rejected','{"maxTokens":100000000000000000000}',False,'maxTokens'),
    ]:
        path.write_text(raw)
        result = subprocess.run([str(binary),'doctor','--cwd',str(work),'--mode','review'],env=env,input='',capture_output=True,text=True,timeout=20)
        assert (result.returncode==0)==success,(name,result.returncode,result.stdout,result.stderr)
        assert fragment in result.stdout+result.stderr,(name,result.stdout,result.stderr)
        if not success: assert str(path) in result.stderr,(name,result.stderr)
        assert path.read_text()==raw,name
        checks.append({'name':name,'exit_code':result.returncode,'source_path_retained':str(path) in result.stdout+result.stderr,'input_unchanged':True})
report={'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'checks':checks,'result':'PASS','scope':'Actual host CLI doctor subprocesses; only isolated data and no provider requests.'}
(root/'docs/evidence/config-cli.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))
