"""Package the local Filza copy only. Never modify the installed app or sign code."""
import copy
import hashlib
import shutil
import sys
import os
import plistlib
import stat
import tempfile
import zipfile
from pathlib import Path


SKIN = Path('HorizonPE.app/assets/lowbudget.zip')


def digest(stream):
    h = hashlib.sha256()
    for data in iter(lambda: stream.read(262144), b''):
        h.update(data)
    return h.hexdigest()


def images(z):
    return [i for i in z.infolist() if i.filename.lower().endswith('.png')]


def skin_command(args):
    with zipfile.ZipFile(SKIN) as z:
        items = images(z)
        if len(args) == 1:
            print(len(items), 'PNG · xuất bằng: python3 local_ipa.py skin SỐ')
            for n, entry in enumerate(items):
                print(n, entry.filename)
            return
        index = int(args[1])
        if not 0 <= index < len(items):
            raise ValueError('Sai số ảnh')
        item = items[index]
        if item.file_size > 8 << 20:
            raise ValueError('PNG quá lớn')
        data = z.read(item)
        with Path(f'Skin-{index}.png').open('xb') as out:
            out.write(data)
        print(item.filename, '→', out.name)


def replace_image(target, index, source):
    with zipfile.ZipFile(SKIN) as original:
        items = images(original)
        if not 0 <= index < len(items):
            raise ValueError('Sai số ảnh')
        chosen = items[index]
        with source.open('rb') as f:
            data = f.read((8 << 20)+1)
        with original.open(chosen) as f:
            header = f.read(24)
        if (len(data) > 8 << 20 or not data.startswith(b'\x89PNG\r\n\x1a\n')
                or data[:24] != header or not data.endswith(b'IEND\xaeB`\x82')):
            raise ValueError('Cần PNG cùng kích thước, tối đa 8 MiB')
        print('Thay', chosen.filename, '· chữ ký tài nguyên cũ không còn hợp lệ; chưa ký lại.')
        with zipfile.ZipFile(target, 'x') as new:
            for entry in original.infolist():
                with new.open(copy.copy(entry), 'w') as out:
                    if entry is chosen:
                        out.write(data)
                    else:
                        with original.open(entry) as inp:
                            shutil.copyfileobj(inp, out, 262144)
        with zipfile.ZipFile(target) as check:
            if check.testzip():
                raise ValueError('Lỗi CRC skin')


def pack(change=None):
    app = Path('HorizonPE.app')
    tag = 'Skin' if change else 'Local'
    n = 1
    while True:
        output = Path(f'Starling-{tag}-{n:03}.ipa')
        if not os.path.lexists(output):
            break
        n += 1
    if app.is_symlink() or not app.is_dir():
        raise ValueError('Cần bản sao HorizonPE.app')
    files = []
    def fail(error):
        raise error
    for root, dirs, names in os.walk(app, onerror=fail):
        for name in sorted(dirs + names):
            path = Path(root)/name
            mode = path.lstat().st_mode
            if not (stat.S_ISDIR(mode) or stat.S_ISREG(mode)):
                raise ValueError('Không đóng gói liên kết hoặc file đặc biệt: '+str(path))
            files.append(path)
    info = plistlib.loads((app/'Info.plist').read_bytes())
    if info.get('CFBundleIdentifier') != 'starling.ios.vetcuongje' or info.get('CFBundleExecutable') != 'HorizonPE':
        raise ValueError('Sai bundle Starling: '+str(info.get('CFBundleIdentifier')))
    exe = app/'HorizonPE'
    if not exe.stat().st_mode & 0o111:
        raise ValueError('HorizonPE thiếu quyền thực thi')
    print('Starling', info.get('CFBundleShortVersionString'), '· build', info.get('CFBundleVersion'), flush=True)
    with tempfile.TemporaryDirectory(dir='.') as tmp:
        ipa = Path(tmp)/'local.ipa'
        skin = Path(tmp)/'skin.zip'
        if change:
            if SKIN not in files:
                raise ValueError('Thiếu lowbudget.zip')
            replace_image(skin, *change)
        with zipfile.ZipFile(ipa, 'x', zipfile.ZIP_DEFLATED, compresslevel=1, strict_timestamps=False) as z:
            for path in files:
                z.write(skin if change and path == SKIN else path, 'Payload/'+str(path))
        with zipfile.ZipFile(ipa) as z:
            if z.testzip() or z.getinfo('Payload/'+str(exe)).file_size != exe.stat().st_size:
                raise ValueError('Kiểm tra IPA thất bại')
            with exe.open('rb') as base, z.open('Payload/'+str(exe)) as packed:
                if digest(base) != digest(packed):
                    raise ValueError('Engine khác bản gốc')
        if os.path.lexists(output):
            raise ValueError('Không ghi đè IPA')
        ipa.rename(output)
    print('CRC OK ·', output, '%.1f MiB' % (output.stat().st_size / 2**20))


if __name__ == '__main__':
    try:
        args = sys.argv[1:]
        if not args:
            pack()
        elif args == ['list']:
            for path in sorted(Path('.').glob('Starling-*.ipa')):
                print(path, '%.1f MiB' % (path.stat().st_size / 2**20))
        elif args[0] == 'skin' and len(args) <= 2:
            skin_command(args)
        elif args[0] == 'replace' and len(args) == 3:
            pack((int(args[1]), Path(args[2])))
        else:
            sys.exit('local_ipa.py [list | skin [N] | replace N image.png]')
    except (OSError, ValueError, plistlib.InvalidFileException, zipfile.BadZipFile) as exc:
        raise SystemExit(str(exc))
