#!/usr/bin/env python3
"""Build local Coded distribution artifacts. Never publishes or touches user data."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import shutil
import struct
import subprocess
import tempfile
from collect_licenses import collect
from check_release import checksum_path, numeric_version, release_hashes, require_version

ROOT = Path(__file__).resolve().parents[1]
TARGETS = {
    'aarch64-apple-darwin': ('macos','arm64','dmg'),
    'x86_64-apple-darwin': ('macos','x64','dmg'),
    'x86_64-pc-windows-msvc': ('windows','x64','nsis'),
    'i686-pc-windows-msvc': ('windows','ia32','nsis'),
    'x86_64-unknown-linux-gnu': ('linux','x64','appimage'),
    'aarch64-unknown-linux-gnu': ('linux','arm64','appimage'),
}
def run(args, **kwargs):
    subprocess.run([str(arg) for arg in args], check=True, **kwargs)
def sha(path):
    digest=hashlib.sha256()
    with Path(path).open('rb') as source:
        for block in iter(lambda:source.read(1024*1024),b''): digest.update(block)
    return digest.hexdigest()
def binary_arch(path):
    with Path(path).open('rb') as source:
        head=source.read(64)
        if head[:4]==b'\xcf\xfa\xed\xfe':
            cpu=struct.unpack_from('<I',head,4)[0]
            return {0x01000007:'x64',0x0100000c:'arm64'}.get(cpu,'unknown')
        if head[:2]==b'MZ':
            source.seek(struct.unpack_from('<I',head,60)[0]);pe=source.read(6)
            if pe[:4]!=b'PE\0\0': raise ValueError('Invalid PE header')
            return {0x8664:'x64',0x14c:'ia32',0xaa64:'arm64'}.get(struct.unpack_from('<H',pe,4)[0],'unknown')
        if head[:4]==b'\x7fELF':
            machine=struct.unpack_from('<H' if head[5]==1 else '>H',head,18)[0]
            return {62:'x64',183:'arm64',3:'ia32'}.get(machine,'unknown')
    raise ValueError('Unrecognized native binary: '+str(path))
def version():
    metadata=json.loads(subprocess.check_output(['cargo','metadata','--no-deps','--locked','--format-version','1'],cwd=ROOT))
    return next(p['version'] for p in metadata['packages'] if p['name']=='coded-desktop')
def executable(source,destination):
    shutil.copy2(source,destination);destination.chmod(0o755)
def macos(args,source,output,stem,release):
    if platform.system()!='Darwin': raise RuntimeError('DMG creation requires macOS hdiutil/codesign')
    native_version=numeric_version(release)
    with tempfile.TemporaryDirectory(prefix='.coded-dmg-',dir=output) as temporary:
        staging=Path(temporary);app=staging/'Coded.app';contents=app/'Contents'
        (contents/'MacOS').mkdir(parents=True);(contents/'Resources').mkdir()
        executable(source/'coded-desktop',contents/'MacOS/coded-desktop')
        shutil.copy2(ROOT/'assets/icon.icns',contents/'Resources/icon.icns')
        shutil.copy2(ROOT/'LICENSE',contents/'Resources/LICENSE.txt')
        shutil.copy2(output/'THIRD_PARTY_NOTICES.txt',contents/'Resources/THIRD_PARTY_NOTICES.txt')
        info={'CFBundleIdentifier':args.bundle_id,'CFBundleName':'Coded','CFBundleDisplayName':'Coded','CFBundleExecutable':'coded-desktop','CFBundleVersion':native_version,'CFBundleShortVersionString':native_version,'CFBundlePackageType':'APPL','CFBundleIconFile':'icon.icns','LSApplicationCategoryType':'public.app-category.developer-tools','NSHighResolutionCapable':True,'NSHumanReadableCopyright':'Copyright © 2024 Coded Contributors'}
        # An explicitly requested test variant gets isolated data before signing.
        if args.test_home: info['LSEnvironment']={'CODED_HOME':str(args.test_home.resolve())}
        (contents/'Info.plist').write_bytes(plistlib.dumps(info))
        signing=['codesign','--force','--sign',args.sign_identity or '-']
        if args.sign_identity: signing+=['--options','runtime','--timestamp']
        run(signing+[app]);run(['codesign','--verify','--deep','--strict',app])
        os.symlink('/Applications',staging/'Applications')
        destination=output/(stem+'.dmg')
        run(['hdiutil','create','-volname','Coded','-srcfolder',staging,'-format','UDZO','-ov',destination])
        run(['hdiutil','verify',destination])
        return destination,{'bundle_id':args.bundle_id,'signing':'explicit identity; distribution trust not established' if args.sign_identity else 'ad-hoc','notarization':'NOT_RUN','test_variant':bool(args.test_home),'app_binary_sha256':sha(contents/'MacOS/coded-desktop')}
def windows(args,source,output,stem,release,arch):
    compiler=args.makensis or shutil.which('makensis')
    if not compiler and os.name=='nt':
        candidate=Path(os.environ.get('ProgramFiles(x86)',r'C:\Program Files (x86)'))/'NSIS/makensis.exe'
        if candidate.exists(): compiler=str(candidate)
    if not compiler: raise RuntimeError('NSIS makensis is required to generate the installer')
    destination=output/(stem+'.exe');prefix='/D' if os.name=='nt' else '-D'
    product_version=numeric_version(release)+'.0'
    definitions={'BINARY_DIR':source,'ASSETS_DIR':ROOT/'assets','LICENSE_FILE':ROOT/'LICENSE','OUTFILE':destination,'VERSION':release,'VERSION_NUMERIC':product_version,'ARCH':arch,'NOTICES_FILE':output/'THIRD_PARTY_NOTICES.txt'}
    run([compiler]+[prefix+key+'='+str(value) for key,value in definitions.items()]+[ROOT/'packaging/windows/coded.nsi'])
    return destination,{'signing':'UNSIGNED','install_scope':'current user','installer_runtime':'NOT_RUN'}
def linux(args,source,output,stem,release):
    if platform.system()!='Linux': raise RuntimeError('AppImage dependency bundling must run on Linux')
    deploy=args.linuxdeploy or shutil.which('linuxdeploy')
    if not deploy: raise RuntimeError('Provide --linuxdeploy with the official architecture-matched linuxdeploy tool')
    # Resolve before run() changes cwd to the AppImage staging directory.
    deploy=Path(deploy).resolve(strict=True)
    if not deploy.is_file() or not os.access(deploy,os.X_OK):
        raise RuntimeError('linuxdeploy must be an executable file: '+str(deploy))
    with tempfile.TemporaryDirectory(prefix='.coded-appimage-',dir=output) as temporary:
        staging=Path(temporary);appdir=staging/'Coded.AppDir';(appdir/'usr/bin').mkdir(parents=True)
        executable(source/'coded-desktop',appdir/'usr/bin/coded-desktop')
        legal=appdir/'usr/share/doc/coded';legal.mkdir(parents=True);shutil.copy2(ROOT/'LICENSE',legal/'LICENSE')
        shutil.copy2(output/'THIRD_PARTY_NOTICES.txt',legal/'THIRD_PARTY_NOTICES.txt')
        shutil.copy2(ROOT/'assets/icon.png',staging/'coded.png')
        destination=output/(stem+'.AppImage')
        env=dict(os.environ,APPIMAGE_EXTRACT_AND_RUN='1',LDAI_OUTPUT=str(destination),LDAI_VERSION=release)
        run([deploy,'--appdir',appdir,'--executable',appdir/'usr/bin/coded-desktop','--desktop-file',ROOT/'packaging/linux/dev.coded.app.desktop','--icon-file',staging/'coded.png','--output','appimage'],cwd=staging,env=env)
        if not destination.is_file():
            generated=list(staging.glob('*.AppImage'))
            if len(generated)!=1: raise RuntimeError('linuxdeploy did not generate exactly one AppImage')
            shutil.move(str(generated[0]),destination)
        destination.chmod(0o755)
        return destination,{'linuxdeploy_sha256':sha(deploy),'runtime':'NOT_RUN','native_dependency_license_review':'REQUIRED_BEFORE_PUBLICATION'}
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--target',choices=TARGETS)
    parser.add_argument('--verify-version-only',action='store_true',help='Validate the Cargo version/tag without building or packaging')
    parser.add_argument('--expected-tag',help='Require v<exact Cargo SemVer>')
    parser.add_argument('--profile',choices=['release','dev'],default='release')
    parser.add_argument('--skip-build',action='store_true')
    parser.add_argument('--binary-dir',type=Path)
    parser.add_argument('--output-dir',type=Path,default=ROOT/'dist')
    parser.add_argument('--bundle-id',default='dev.coded.app')
    parser.add_argument('--test-home',type=Path,help='Explicit isolated local verification variant; not a distributable default')
    parser.add_argument('--sign-identity',help='Explicit signing identity; never selected automatically')
    parser.add_argument('--makensis');parser.add_argument('--linuxdeploy')
    args=parser.parse_args()
    if args.verify_version_only:
        print(require_version(version(),args.expected_tag));return
    if args.target is None: parser.error('--target is required when packaging')
    release=require_version(version(),args.expected_tag)
    system,arch,kind=TARGETS[args.target]
    if system!='macos' and (args.test_home or args.sign_identity or args.bundle_id!='dev.coded.app'):
        parser.error('--test-home, --sign-identity and --bundle-id are macOS bundle options')
    output=args.output_dir.resolve();output.relative_to(ROOT);output.mkdir(parents=True,exist_ok=True)
    if args.test_home:
        args.test_home=args.test_home.resolve();args.test_home.relative_to(ROOT/'test-data');args.test_home.mkdir(parents=True,exist_ok=True)
        if args.bundle_id=='dev.coded.app': raise ValueError('Use a distinct --bundle-id for isolated test variants')
    if not args.skip_build: run(['cargo','build','--workspace','--locked','--profile',args.profile,'--target',args.target],cwd=ROOT,env=dict(os.environ,CARGO_TARGET_DIR=str(ROOT/'target')))
    source=(args.binary_dir or ROOT/'target'/args.target/('release' if args.profile=='release' else 'debug')).resolve()
    extension='.exe' if system=='windows' else ''
    for binary in ['coded','coded-desktop']:
        actual=binary_arch(source/(binary+extension))
        if actual!=arch: raise ValueError('Refusing to label '+actual+' binary as '+args.target)
    notice_count=collect(args.target,output/'THIRD_PARTY_NOTICES.txt')
    shutil.copy2(ROOT/'LICENSE',output/'LICENSE.txt')
    stem='Coded-'+release+'-'+system+'-'+arch
    if args.test_home: stem+='-test'
    if system=='macos': artifact,extra=macos(args,source,output,stem,release)
    elif system=='windows': artifact,extra=windows(args,source,output,stem,release,arch)
    else: artifact,extra=linux(args,source,output,stem,release)
    # CLI is a separate artifact, preserving its standalone installation model.
    cli=output/('coded-'+release+'-'+system+'-'+arch+extension);executable(source/('coded'+extension),cli)
    manifest={'target':args.target,'arch':arch,'version':release,'profile':args.profile,'build_performed':not args.skip_build,'build_profile_provenance':'built by this invocation' if not args.skip_build else 'caller-supplied binaries; consult build evidence','format':kind,'artifact':artifact.name,'artifact_sha256':sha(artifact),'artifact_bytes':artifact.stat().st_size,'cli':cli.name,'cli_sha256':sha(cli),'desktop_binary_sha256':sha(source/('coded-desktop'+extension)),'dependency_notice_count':notice_count,**extra}
    manifest_path=output/(stem+'.json')
    manifest_path.write_text(json.dumps(manifest,indent=2)+'\n',encoding='utf-8')
    checksum_path(manifest_path).write_bytes(release_hashes(manifest_path).encode('ascii'))
    print(json.dumps(manifest,indent=2))
if __name__=='__main__': main()
