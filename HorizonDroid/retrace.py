"""Extract both frames from Zalith's R8 map without loading the 177 MB file into RAM."""
import hashlib
from pathlib import Path
import re
import subprocess
import sys

NAME = 'ZalithLauncher-mapping-2.9.3-arm64-v8a.txt'
URL = 'https://github.com/ZalithLauncher/ZalithLauncher2/releases/download/2.9.3/' + NAME
SHA = 'bdd26e927c488838fc38a8513ad727db32c7b8a5336ef75d05694b11d5581c39'
SIZE = 177169492
FRAMES = {'al6': ('e', 9), 'com.movtery.zalithlauncher.ZLApplication': ('onCreate', 63)}


def select(lines):
    frame = None
    for raw in lines:
        if raw.startswith(b'#') or not raw.strip():
            continue
        if not raw.startswith((b' ', b'\t')):
            frame = FRAMES.get(raw.rstrip().rsplit(b' -> ', 1)[-1].rstrip(b':').decode())
            if frame:
                yield raw.decode().strip()
        elif frame and raw.rstrip().endswith(b' -> ' + frame[0].encode()):
            limits = re.match(rb'\s*(\d+):(\d+):', raw)
            if not limits or int(limits[1]) <= frame[1] <= int(limits[2]):
                yield raw.decode().strip()


def main():
    path = Path(NAME)
    if path.is_symlink():
        sys.exit('Không dùng symlink')
    if not path.exists():
        part = Path(NAME+'.part')
        if part.is_symlink():
            sys.exit('Không dùng symlink')
        if not part.exists() or part.stat().st_size < SIZE:
            subprocess.run(['curl','-q','-fL','--proto','=https','--retry','2','--max-time','1200',
                            '--max-filesize',str(SIZE),'-C','-','-o',str(part),URL],check=True)
        path = part
    digest = hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(1048576), b''):
            digest.update(chunk)
    if digest.hexdigest() != SHA:
        sys.exit('Sai SHA256: '+str(path))
    if path.name != NAME:
        path = path.rename(NAME)
    print('Zalith 2.9.3 ARM64 · SHA256 OK')
    with path.open('rb') as f:
        for line in select(f):
            print(line)


if __name__ == '__main__':
    main()
