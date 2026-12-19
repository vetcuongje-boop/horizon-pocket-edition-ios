"""Native staging for the pinned Zalith 2.9.3 ARM64 APK. Never stage incomplete JREs."""
from pathlib import Path, PurePosixPath
import os
import subprocess
import tempfile
import shutil
import tarfile
import zipfile


def unpack(stream, root):
    try:
        import lzma
    except ImportError:
        lzma = None
    if lzma is not None:
        return read_tar(stream, root, 'r|xz')
    if not shutil.which('xz'):
        raise ValueError('Thiếu lzma và xz trong Luros')
    with tempfile.TemporaryFile(dir=root.parent) as packed, tempfile.TemporaryFile(dir=root.parent) as raw:
        shutil.copyfileobj(stream,packed)
        packed.seek(0)
        subprocess.run(['xz','-dc'],stdin=packed,stdout=raw,check=True)
        raw.seek(0)
        read_tar(raw,root,'r|')


def read_tar(stream, root, mode):
    links = []
    remaining = 512 * 1024**2
    with tarfile.open(fileobj=stream, mode=mode, bufsize=262144) as tar:
        for item in tar:
            rel = PurePosixPath(item.name)
            if rel.is_absolute() or '..' in rel.parts or item.name.endswith('.pack'):
                raise ValueError(item.name)
            if item.isdir():
                continue
            dest = root / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            if item.issym():
                real = Path(os.path.normpath(dest.parent/item.linkname))
                real.relative_to(root)
                links.append((dest,real))
                continue
            remaining -= item.size
            if not item.isfile() or remaining < 0:
                raise ValueError(item.name)
            with tar.extractfile(item) as src, dest.open('wb') as out:
                shutil.copyfileobj(src,out,262144)
            if dest.stat().st_size != item.size:
                raise ValueError(item.name)
    # Resolve legal notice aliases to ordinary files; never create host symlinks.
    for dest, real in links:
        shutil.copyfile(real,dest)


def check_arm64(file):
    with file.open('rb') as stream:
        header = stream.read(20)
    if (header[:6] != b'\x7fELF\x02\x01' or header[18:20] != b'\xb7\x00'):
        raise ValueError(f'Không phải ELF ARM64: {file}')


def stage(apk, folder):
    folder.mkdir(exist_ok=True)
    with zipfile.ZipFile(apk) as z:
        for version in (17,21,25):
            print('Java',version,'· giải nén bằng Luros',flush=True)
            root = folder/f'Internal-{version}'
            base = f'assets/runtimes/jre-{version}/'
            for filename in ('universal.tar.xz','bin-arm64.tar.xz'):
                with z.open(base+filename) as stream:
                    unpack(stream,root)
            for f in ('release','lib/modules','lib/server/libjvm.so','bin/java'):
                if not (root/f).stat().st_size: raise ValueError(f)
            lib=root/'lib'
            ft=lib/'libfreetype.so.6'
            if ft.is_file(): ft.replace(lib/'libfreetype.so')
            for name in ('libawt_xawt.so','libjsound.so'):
                entry='lib/arm64-v8a/'+name
                if name=='libjsound.so' and entry not in z.namelist(): continue
                (lib/name).write_bytes(z.read(entry))
            for file in [root/'bin/java', lib/'server/libjvm.so', lib/'libawt_xawt.so']:
                check_arm64(file)
            (root/'version').write_bytes(z.read(base+'version'))


def stage_lwjgl(apk, folder):
    import hashlib
    import json
    with zipfile.ZipFile(apk) as z:
        for version in ('3.3.3', '3.4.1'):
            component = 'app_runtime/lwjgl/' + version
            prefix = 'assets/' + component + '/'
            manifest = json.loads(z.read(prefix + 'manifest.json'))
            if (manifest['component'] != component or manifest['algorithm'] != 'SHA-1'
                    or manifest['formatVersion'] != 1 or not manifest['files']):
                raise ValueError(component)
            for entry in manifest['files']:
                path = PurePosixPath(entry['path'])
                if path.is_absolute() or '..' in path.parts or not path.name:
                    raise ValueError(entry['path'])
                dest = folder / version / path
                dest.parent.mkdir(parents=True, exist_ok=True)
                digest = hashlib.sha1()
                with z.open(prefix + str(path)) as src, dest.open('xb') as out:
                    for block in iter(lambda: src.read(262144), b''):
                        digest.update(block)
                        out.write(block)
                if digest.hexdigest() != entry['sha1'] or dest.stat().st_size != entry['size']:
                    raise ValueError(str(path))
            print('LWJGL', version, '· SHA-1 OK', flush=True)
