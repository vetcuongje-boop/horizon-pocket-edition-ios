"""Explicit terminal handoff. Accept a single source file, never a shell script."""
import base64
import hashlib
import os
import plistlib
import shutil
import subprocess
import tempfile
import zipfile
from pathlib import Path


def bridge(project, args):
    import build
    if len(args) != 2 or len(args[1]) > 90000:
        raise ValueError('Cần SHA256 và source base64 (tối đa 64 KiB)')
    source = base64.b64decode(args[1], validate=True)
    digest = hashlib.sha256(source).hexdigest()
    if not 0 < len(source) <= 65536 or digest != args[0] or b'\0' in source:
        raise ValueError('Bản nháp không hợp lệ hoặc bị cắt')
    source.decode('utf-8')
    work = Path(tempfile.mkdtemp(prefix='Bridge-', dir=project))
    (work/'main.m').write_bytes(source)
    print('Luros ·', work.name, digest[:12], flush=True)
    build.build(work, project.parent.parent/'SDKs')
    print(work/'PocketDemo.ipa')


def package(project, work):
    arch = subprocess.check_output(['dpkg', '--print-architecture'], text=True).strip()
    if arch != 'iphoneos-arm64e':
        raise ValueError('Chỉ đóng gói RootHide iphoneos-arm64e, máy báo '+arch)
    for tool in ['ldid', 'dpkg-deb']:
        if not shutil.which(tool):
            raise ValueError('Thiếu '+tool)
    root = work/'pkg'
    app = root/'Applications/HorizonStudioLab.app'
    app.mkdir(parents=True)
    with zipfile.ZipFile(work/'HorizonStudio.ipa') as z:
        for name in ['HorizonStudio','Info.plist','Guide.jpg','Icon60@2x.png','Icon60@3x.png']:
            (app/name).write_bytes(z.read('Payload/HorizonStudio.app/'+name))
    plist = app/'Info.plist'
    info = plistlib.loads(plist.read_bytes())
    info.update(CFBundleIdentifier='vn.starling.horizonstudiolab', CFBundleDisplayName='Horizon Lab')
    plist.write_bytes(plistlib.dumps(info))
    (app/'HorizonStudio').chmod(0o755)
    subprocess.run(['ldid','-S','HorizonStudio'], cwd=app, check=True)
    control = root/'DEBIAN'
    control.mkdir()
    (control/'control').write_text('Package: vn.starling.horizonstudiolab\nName: Horizon Lab\n'
        'Version: 0.6.0\nArchitecture: iphoneos-arm64e\nMaintainer: Horizon Studio\n'
        'Section: Applications\nDescription: Experimental native editor and Luros handoff\n')
    subprocess.run(['dpkg-deb','--root-owner-group','-Zgzip','--build','pkg','HorizonLab.deb'],cwd=work,check=True)
    (work/'HorizonLab.deb').replace(project/'HorizonLab.deb')
    print('HorizonLab.deb · chưa cài')


def starling(project):
    """Use a local Actions artifact or an already authenticated gh client."""
    import hashlib
    name = 'horizon-pe-trollstore-312'
    src = project/(name+'.zip')
    with tempfile.TemporaryDirectory(dir=project) as tmp:
        if not src.is_file():
            if not shutil.which('gh'):
                raise ValueError('Đặt '+src.name+' trong PocketStudio (Kho câu lệnh → Tải Starling #312)')
            src = Path(tmp)/'artifact.zip'
            with src.open('wb') as out:
                subprocess.run(['gh','api','repos/vetcuongje-boop/horizon-pocket-edition-ios/actions/artifacts/16992624079/zip'], stdout=out, check=True)
        h = hashlib.sha256()
        with src.open('rb') as f:
            for block in iter(lambda:f.read(1048576),b''):
                h.update(block)
            if h.hexdigest() != '859a8210645b2ca97007ee7e1d108a7dea8f0624765b3d47cbc967b774ee516b':
                raise ValueError('Sai SHA256 artifact #312. Dừng.')
            f.seek(0)
            dest = Path(tmp)/'Starling-312.ipa'
            with zipfile.ZipFile(f) as archive, archive.open('HorizonPE-iOS-TrollStore.ipa') as ipa, dest.open('wb') as out:
                shutil.copyfileobj(ipa,out)
        with zipfile.ZipFile(dest) as ipa:
            if ipa.testzip() or not any(p.startswith('Payload/') and p.endswith('.app/Info.plist') for p in ipa.namelist()):
                raise ValueError('IPA lỗi')
        dest.replace(project/dest.name)
        print('✓ SHA256 + CRC · Starling-312.ipa → mở bằng TrollStore, sao lưu world trước khi cài.')
