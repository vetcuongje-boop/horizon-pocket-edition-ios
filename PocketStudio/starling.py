"""Offline Luros diagnostics and lossless repack of known TrollStore base IPAs."""
import copy
import hashlib
import plistlib
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

BASES = {
    '3ca834f49662bea841611560632c9f3d60352e83438f03fee1ed61fd0467f28a': '307',
    '859a8210645b2ca97007ee7e1d108a7dea8f0624765b3d47cbc967b774ee516b': '312',
}
APP = 'Payload/HorizonPE.app/'


def doctor():
    for name in ('rustc', 'cargo', 'clang', 'ld', 'ldid', 'cmake', 'git'):
        print(name, shutil.which(name) or '—')
    print('Trống: %.1f GiB' % (shutil.disk_usage('.').free / 2**30))
    for item in sorted(Path('.').glob('*.ipa')):
        print('IPA:', item.name)
    if not shutil.which('rustc'):
        print('A: thiếu rustc. C: có thể đóng gói lại IPA nền đã xác minh.')
        return
    version = subprocess.check_output(['rustc', '-vV'], text=True, timeout=20)
    print(version)
    if shutil.which('cargo'):
        subprocess.run(['cargo', '-V'], timeout=20, check=True)
    with tempfile.TemporaryDirectory(dir='.') as tmp:
        subprocess.run(['rustc', '--edition=2024', '--target=aarch64-apple-ios',
                        '--crate-type=lib', '--emit=obj', '-o', 'probe.o', '-'],
                       input=b'pub fn hello() -> String { String::from("Starling") }',
                       cwd=tmp, check=True, timeout=90)
        with (Path(tmp)/'probe.o').open('rb') as f:
            if f.read(8) != bytes.fromhex('cffaedfe0c000001'):
                raise ValueError('Không phải Mach-O arm64')
    print('A: tạo object arm64 OK. Chưa kiểm tra link, Cargo workspace hoặc chạy game.')


def repack(source):
    digest = hashlib.sha256()
    with source.open('rb') as f:
        for chunk in iter(lambda: f.read(256*1024), b''):
            digest.update(chunk)
        build = BASES.get(digest.hexdigest())
        if not build:
            raise ValueError('Cần IPA TrollStore #307 hoặc ZIP gốc #312 đúng SHA256.')
        f.seek(0)
        if build == '312':
            with tempfile.TemporaryDirectory(dir='.') as tmp, zipfile.ZipFile(f) as artifact:
                ipa = Path(tmp)/'base.ipa'
                with artifact.open('HorizonPE-iOS-TrollStore.ipa') as inp, ipa.open('wb') as out:
                    shutil.copyfileobj(inp, out, 256*1024)
                package(ipa, build)
        else:
            package(f, build)


def package(base, build):
    output = Path('Starling-Local-' + build + '.ipa')
    if output.exists() or output.is_symlink():
        raise ValueError('Đã có ' + output.name + ', không ghi đè.')
    with zipfile.ZipFile(base) as src, tempfile.TemporaryDirectory(dir='.') as tmp:
        info = plistlib.loads(src.read(APP+'Info.plist'))
        if (info['CFBundleIdentifier'], info['CFBundleExecutable']) != ('starling.ios.vetcuongje', 'HorizonPE'):
            raise ValueError('Sai ứng dụng')
        src.getinfo(APP+'HorizonPE')
        ipa = Path(tmp)/'local.ipa'
        with zipfile.ZipFile(ipa, 'w') as dst:
            for entry in src.infolist():
                if entry.filename.startswith('Payload/'):
                    with src.open(entry) as inp, dst.open(copy.copy(entry), 'w') as out:
                        shutil.copyfileobj(inp, out, 256*1024)
        with zipfile.ZipFile(ipa) as check:
            for entry in check.infolist():
                with src.open(entry.filename) as original, check.open(entry) as result:
                    while True:
                        block = original.read(256*1024)
                        if block != result.read(256*1024):
                            raise ValueError('Payload khác bản gốc')
                        if not block:
                            break
        ipa.rename(output)
    print(output, '· giữ nguyên engine và tài nguyên #' + build + ', không có fix mới.')


if __name__ == '__main__':
    try:
        if sys.argv[1:] in ([], ['doctor']):
            doctor()
        elif len(sys.argv) == 3 and sys.argv[1] == 'repack':
            repack(Path(sys.argv[2]))
        else:
            sys.exit('starling.py doctor | repack BASE.ipa|ARTIFACT.zip')
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, zipfile.BadZipFile) as e:
        sys.exit(str(e))
