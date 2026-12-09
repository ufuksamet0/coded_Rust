"""Collect actual bundled license/notice texts from locked Cargo dependencies."""
import json
from pathlib import Path
import subprocess
import hashlib
import re
import urllib.request
import urllib.error
from urllib.parse import urlparse

ROOT=Path(__file__).resolve().parents[1]
def repository_notices(package,base):
    # Some monorepo crates omit their root license files from the crate archive.
    # Retrieve only the exact published crate's VCS revision, never a moving branch.
    try:
        revision=json.loads((base/'.cargo_vcs_info.json').read_text())['git']['sha1']
        repo=urlparse(package.get('repository') or '')
        owner,name=repo.path.strip('/').removesuffix('.git').split('/')[:2]
    except (KeyError,ValueError,OSError):return []
    if repo.hostname!='github.com' or not re.fullmatch('[0-9a-f]{40}',revision):return []
    if not all(re.fullmatch('[A-Za-z0-9_.-]+',part) for part in (owner,name)):return []
    cache=ROOT/'packaging/licenses'/(owner+'--'+name+'--'+revision)
    cache.mkdir(parents=True,exist_ok=True)
    existing=[p for p in cache.iterdir() if p.suffix=='.txt']
    if existing:return [(str(p.relative_to(ROOT)),p.read_text(encoding='utf8')) for p in existing]
    sources=[];found=[]
    for filename in ['LICENSE-MIT','LICENSE-APACHE','LICENSE','LICENSE.txt','LICENSE.md','COPYING','COPYRIGHT','NOTICE']:
        url='https://raw.githubusercontent.com/'+owner+'/'+name+'/'+revision+'/'+filename
        try:
            with urllib.request.urlopen(urllib.request.Request(url,headers={'User-Agent':'coded-license-collector'}),timeout=15) as response: data=response.read(2*1024*1024+1)
            if len(data)>2*1024*1024:continue
            body=data.decode('utf8')
        except (urllib.error.URLError,UnicodeError):continue
        if not body.strip():continue
        destination=cache/(filename+'.txt');destination.write_text(body,encoding='utf8')
        found.append((str(destination.relative_to(ROOT)),body));sources.append({'url':url,'sha256':hashlib.sha256(data).hexdigest()})
    (cache/'sources.json').write_text(json.dumps(sources,indent=2)+'\n')
    return found

def collect(target,output):
    metadata=json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1','--filter-platform',target],cwd=ROOT))
    packages={p['id']:p for p in metadata['packages']};nodes={n['id']:n for n in metadata['resolve']['nodes']}
    workspace_members=set(metadata['workspace_members'])
    pending=list(workspace_members);selected=set()
    while pending:
        identity=pending.pop()
        if identity in selected: continue
        selected.add(identity)
        pending.extend(dep['pkg'] for dep in nodes[identity]['deps'] if any(k['kind'] in (None,'build') for k in dep['dep_kinds']))
    text=['Coded Rust third-party notices','Generated from Cargo.lock and actual dependency source license files.','Platform: '+target,'']
    missing=[];count=0
    # Cargo uses source=null for all path packages, not just first-party
    # workspace members. Non-member vendored dependencies still need notices.
    for p in sorted((packages[i] for i in selected-workspace_members),key=lambda p:(p['name'],p['version'])):
        base=Path(p['manifest_path']).parent.resolve();found=[]
        for file in base.rglob('*'):
            if not file.is_file():continue
            name=file.name.lower()
            if not any(word in name for word in ('license','copying','copyright','notice','ufl')):continue
            if file.suffix.lower() in ('.rs','.c','.h','.cpp','.o','.a','.png','.ttf'):continue
            try:
                file.resolve().relative_to(base)
                if file.stat().st_size>2*1024*1024:continue
                body=file.read_text(encoding='utf8')
            except (ValueError,UnicodeError,OSError):continue
            if body.strip():found.append((str(file.relative_to(base)),body))
        if not found and p['source']:found=repository_notices(p,base)
        if p['name']=='two-face':
            # Grammar dumps carry notices beyond the crate's MIT/Apache text.
            # Exported from the exact locked binary asset by syntax_assets.
            extra=ROOT/'packaging/licenses'/('two-face-'+p['version'])
            notice=extra/'embedded-syntax-notices.txt'
            try:
                manifest=json.loads((extra/'sources.json').read_text())
                body=notice.read_bytes()
                if manifest['version']!=p['version'] or manifest['notice_sha256']!=hashlib.sha256(body).hexdigest() or manifest['acknowledgement_asset_sha256']!=hashlib.sha256((base/'generated/acknowledgements_full.bin').read_bytes()).hexdigest():
                    raise ValueError('embedded notice provenance mismatch')
                found.append(('embedded-syntax-notices.txt',body.decode('utf8')))
            except (OSError,KeyError,ValueError,UnicodeError) as error:
                raise RuntimeError('Export and verify two-face embedded syntax notices before packaging.') from error
        if not found:missing.append(p['name']+' '+p['version']);continue
        text+=['='*72,p['name']+' '+p['version'],'Declared license: '+str(p.get('license') or 'see bundled text')]
        for name,body in sorted(found):text+=['--- '+name+' ---',body]
        count+=1
    sysroot=Path(subprocess.check_output(['rustc','--print','sysroot'],text=True).strip())
    for name in ['COPYRIGHT','LICENSE-APACHE','LICENSE-MIT']:
        source=sysroot/'share/doc/rust'/name
        if source.is_file():text+=['='*72,'Rust toolchain/standard-library '+name,source.read_text(encoding='utf8')]
    if missing:raise RuntimeError('License text review required for: '+', '.join(missing))
    Path(output).write_text('\n'.join(text)+'\n',encoding='utf8')
    return count
if __name__=='__main__':
    import argparse
    parser=argparse.ArgumentParser();parser.add_argument('--target',required=True);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args();print(collect(args.target,args.output))
