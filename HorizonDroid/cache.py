"""Offline LiquidAPK compile vault. Run on trusted files only, with LiquidAPK closed."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import tempfile
import time

DEFAULT = 'com.movtery.zalithlauncher.v2'
FILES = ['.state', 'arm64/base.odex', 'arm64/base.vdex', 'arm64/base.art']


def digest(path):
    if path.is_symlink() or not path.is_file() or not path.stat().st_size:
        raise ValueError('Thiếu hoặc sai tệp: '+str(path))
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(524288), b''):
            h.update(block)
    return h.hexdigest()


def signature(folder):
    if folder.is_symlink() or (folder/'arm64').is_symlink():
        raise ValueError('Không dùng liên kết')
    hashes = {name: digest(folder/name) for name in FILES if name != FILES[-1] or (folder/name).exists()}
    if (folder/'.state').read_text().strip() not in ('speed','verify','speed-profile'):
        raise ValueError('Biên dịch chưa thành công')
    return hashes


def transfer(action, apk, vault):
    if apk.is_symlink() or not apk.is_dir() or (apk/'oat.new').exists():
        raise ValueError('Cần thư mục app/apk sau khi biên dịch xong')
    key = digest(apk/'base.apk')
    runtime = apk.parent.parent/'local/tmp/aoi.dex'
    engine = digest(runtime) if runtime.exists() else 'manual'
    root = vault/key/engine
    oat = apk/'oat'
    if action == 'save':
        hashes = signature(oat)
        root.mkdir(parents=True, exist_ok=True)
        dest = root/str(time.time_ns())
        with tempfile.TemporaryDirectory(dir=root) as tmp:
            stage = Path(tmp)/'cache'
            (stage/'arm64').mkdir(parents=True)
            for name in hashes:
                shutil.copyfile(oat/name, stage/name)
            if signature(stage) != hashes or digest(apk/'base.apk') != key:
                raise ValueError('Dữ liệu đã thay đổi')
            (stage/'hashes.json').write_text(json.dumps(hashes))
            stage.rename(dest)
        return dest
    if not root.is_dir():
        raise ValueError('Không có bản lưu khớp APK và runtime')
    dest = max((p for p in root.iterdir() if p.name.isdigit() and p.is_dir()),default=None)
    if not dest or dest.is_symlink() or signature(dest) != json.loads((dest/'hashes.json').read_text()):
        raise ValueError('Bản lưu hỏng hoặc không có')
    if oat.is_symlink() or (oat.exists() and any(oat.iterdir())):
        raise ValueError('Đổi tên oat cũ thành oat.backup trước, không ghi đè')
    with tempfile.TemporaryDirectory(dir=apk) as tmp:
        stage = Path(tmp)/'oat'
        (stage/'arm64').mkdir(parents=True)
        for name in signature(dest):
            shutil.copyfile(dest/name, stage/name)
        if signature(stage) != signature(dest):
            raise ValueError('Lỗi sao chép')
        stage.rename(oat)
    return oat


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('action',choices=['save','restore','list'])
    parser.add_argument('folder',type=Path,nargs='?',default=Path(DEFAULT))
    args = parser.parse_args()
    vault = Path.cwd()/'DroidVault'
    try:
        if args.action == 'list':
            for item in sorted(vault.glob('*/*/*/hashes.json')):
                print(item.parent, (item.parent/'.state').read_text().strip())
        else:
            folder = args.folder
            apk = folder if folder.name=='apk' else folder/'app/apk'
            print('OK:',transfer(args.action,apk,vault))
    except (OSError,ValueError) as e:
        parser.error(str(e))
