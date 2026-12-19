"""Fetch and statically check the official Zalith 2 APK; never execute its contents."""
import hashlib
from pathlib import Path
import re
import subprocess
import sys
import zipfile

NAME = 'ZalithLauncher-2.9.3-arm64-v8a.apk'
URL = 'https://github.com/ZalithLauncher/ZalithLauncher2/releases/download/2.9.3/' + NAME
SHA = 'dcccca956f84f43182c71d607349a5801c171ee245a7596257f0a9096a63fb2c'
SIZE = 183785364


def inspect(path):
    if path.is_symlink() or not path.is_file() or path.stat().st_size != SIZE:
        raise ValueError('Sai kích thước hoặc đường dẫn APK')
    digest = hashlib.sha256()
    with path.open('rb') as f:
        for block in iter(lambda: f.read(1048576), b''):
            digest.update(block)
    if digest.hexdigest() != SHA:
        raise ValueError('Sai SHA256 — không cài')
    with zipfile.ZipFile(path) as apk:
        names = apk.namelist()
        dex = [n for n in names if re.fullmatch(r'classes\d*\.dex', n)]
        libs = [n for n in names if n.startswith('lib/arm64-v8a/') and n.endswith('.so')]
        if 'AndroidManifest.xml' not in names or 'classes.dex' not in dex or not libs or apk.testzip():
            raise ValueError('APK thiếu thành phần hoặc CRC lỗi')
        for name in libs:
            with apk.open(name) as f:
                header = f.read(20)
            if header[:6] != b'\x7fELF\x02\x01' or header[18:20] != b'\xb7\x00':
                raise ValueError('Không phải thư viện AArch64: '+name)
        print('SHA256 và CRC OK ·', len(dex), 'DEX ·', len(libs), 'thư viện ARM64')
        print('DEX tổng: %.1f MiB' % (sum(apk.getinfo(n).file_size for n in dex)/1048576))


def main():
    target = Path(NAME)
    part = Path(NAME+'.part')
    if target.is_symlink() or part.is_symlink():
        raise ValueError('Không dùng liên kết')
    if not target.exists():
        if not part.exists() or part.stat().st_size < SIZE:
            subprocess.run(['curl','-q','-fL','--proto','=https','--retry','2','--max-time','1200',
                            '--max-filesize',str(SIZE),'-C','-','-o',str(part),URL],check=True)
        inspect(part)
        part.rename(target)
    else:
        inspect(target)
    print('LiquidAPK → Add APK:', target.resolve())


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError, zipfile.BadZipFile) as err:
        sys.exit(str(err))
