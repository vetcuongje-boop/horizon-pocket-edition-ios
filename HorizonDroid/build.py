"""Local-only RootHide packaging of LiquidAPK. No installation or APK execution."""
import argparse
import hashlib
import os
from pathlib import Path, PurePosixPath
import plistlib
import shutil
import stat
import subprocess
import sys
import tempfile
import zipfile

VERSION = '0.74.131'
URL = f'https://github.com/heyobi/apk-on-iphone/releases/download/v{VERSION}/ApkOnIphone.ipa'
SHA = 'bd731f18a43789d5a3a4c20cf68b606b35a6c9429fbdeb390546c070d8162cca'
SIZE = 250344009
IPA = Path('ApkOnIphone.ipa')
DEB = Path('HorizonDroid-0.1.0.deb')


def verify(file):
    if file.is_symlink() or not file.is_file() or file.stat().st_size != SIZE:
        raise ValueError('Sai kích thước IPA. Cần đúng bản '+VERSION)
    digest = hashlib.sha256()
    with file.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024*1024), b''):
            digest.update(chunk)
    if digest.hexdigest() != SHA:
        raise ValueError('Sai SHA256. Không đóng gói hoặc cài IPA này.')
    print('LiquidAPK', VERSION, '· SHA256 OK', flush=True)


def fetch():
    if IPA.exists() or IPA.is_symlink():
        verify(IPA)
        return
    part = IPA.with_suffix('.ipa.part')
    if part.is_symlink() or (part.exists() and not part.is_file()):
        raise ValueError('Đường dẫn tải không an toàn')
    if not part.exists() or part.stat().st_size < SIZE:
        subprocess.run(['curl','-q','-fL','--proto','=https','--retry','2','--max-time','1800',
                        '--max-filesize',str(SIZE),'-C','-','-o',str(part),URL],check=True)
    verify(part)
    part.rename(IPA)


def extract(archive, app):
    prefix = 'Payload/ApkOnIphone.app/'
    links = []
    remaining = 3 * 1024**3
    for item in archive.infolist():
        if not item.filename.startswith(prefix) or item.is_dir():
            continue
        name = PurePosixPath(item.filename[len(prefix):])
        if not name.parts or name.is_absolute() or '..' in name.parts:
            raise ValueError('Invalid archive path')
        out = app / name
        out.parent.mkdir(parents=True, exist_ok=True)
        mode = item.external_attr >> 16
        remaining -= item.file_size
        if remaining < 0:
            raise ValueError('IPA quá lớn')
        if stat.S_ISLNK(mode):
            if name.parts[0] != 'aroot' or item.file_size > 4096:
                raise ValueError('Unexpected symlink')
            # Android absolute paths refer to the guest, never the phone's /system.
            raw = archive.read(item).decode()
            guest = app / 'aroot'
            dest = guest / raw.lstrip('/') if raw.startswith('/') else out.parent / raw
            dest = Path(os.path.normpath(dest))
            dest.relative_to(guest)
            links.append((out, os.path.relpath(dest, out.parent)))
            continue
        with archive.open(item) as src, out.open('xb') as dst:
            shutil.copyfileobj(src, dst, 524288)
        out.chmod(0o755 if mode & 0o111 else 0o644)
    # Create links last so they cannot redirect archive writes.
    for out, target in links:
        out.symlink_to(target)
    plist = app / 'Info.plist'
    info = plistlib.loads(plist.read_bytes())
    if (info['CFBundleExecutable'] != 'ApkOnIphone' or
            info['CFBundleIdentifier'] != 'com.heyobi.apkoniphone' or
            not (app/'aroot/system').is_dir()):
        raise ValueError('Thiếu Android runtime hoặc sai ứng dụng')
    print('iOS tối thiểu:', info['MinimumOSVersion'], '· Android links:', len(links))
    info.update(CFBundleDisplayName='HorizonDroid', CFBundleIdentifier='vn.starling.horizondroid')
    plist.write_bytes(plistlib.dumps(info))
    (app/'ApkOnIphone').chmod(0o755)


def package(work):
    root = work/'pkg'
    app = root/'Applications/HorizonDroid.app'
    with zipfile.ZipFile(IPA) as archive:
        extract(archive, app)
    subprocess.run(['ldid','-S','ApkOnIphone'], cwd=app, check=True)
    control = root/'DEBIAN'
    control.mkdir()
    (control/'control').write_text('''Package: vn.starling.horizondroid
Name: HorizonDroid (LiquidAPK test)
Version: 0.1.0
Architecture: iphoneos-arm64e
Maintainer: HorizonDroid
Section: Applications
Homepage: https://github.com/heyobi/apk-on-iphone
Description: Local experimental RootHide repack of LiquidAPK 0.74.131 (GPL-3.0-or-later)
''')
    subprocess.run(['dpkg-deb','--root-owner-group','-Zgzip','-z1','--build','pkg',DEB.name],cwd=work,check=True)
    subprocess.run(['dpkg-deb','--info',DEB.name],cwd=work,check=True)
    (work/DEB.name).rename(DEB)


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--ipa-only',action='store_true')
    args=parser.parse_args()
    fetch()
    print('IPA gốc:', IPA.resolve(),flush=True)
    if args.ipa_only:
        return
    if DEB.exists() or DEB.is_symlink():
        raise ValueError('Đã có DEB. Đổi tên bản cũ trước.')
    if subprocess.check_output(['dpkg','--print-architecture'], text=True).strip()!='iphoneos-arm64e':
        raise ValueError('Chỉ hỗ trợ RootHide iphoneos-arm64e')
    for tool in ['ldid','dpkg-deb']:
        if not shutil.which(tool):
            raise ValueError('Thiếu '+tool)
    if shutil.disk_usage('.').free < 4*1024**3:
        raise ValueError('Cần trống ít nhất 4 GiB')
    with tempfile.TemporaryDirectory(dir='.') as temp:
        package(Path(temp).resolve())
    print('Đã tạo, chưa cài:', DEB.resolve())


if __name__=='__main__':
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError, zipfile.BadZipFile) as error:
        sys.exit('Dừng: '+str(error))
