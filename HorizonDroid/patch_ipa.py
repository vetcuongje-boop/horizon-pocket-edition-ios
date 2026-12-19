"""LiquidAPK 0.74.131 local patch. Run in an independent container."""
import hashlib
import plistlib
from pathlib import Path
import shutil
import sys
import tempfile
import zipfile

from build import IPA, fetch

ENTRY = 'Payload/ApkOnIphone.app/aroot/data/local/tmp/aoi.dex'
DEX_HASH = 'ed0eb9d3373990122bb6d650c7823ba59530e7082644c9a60204f8232a1ffa29'


PLIST = 'Payload/ApkOnIphone.app/Info.plist'
BUNDLE = 'vn.starling.droidfix02'


def patch(source, target, dex):
    if target.exists() or target.is_symlink():
        raise ValueError('Đổi tên IPA đầu ra cũ trước khi chạy lại')
    if hashlib.sha256(dex).hexdigest() != DEX_HASH:
        raise ValueError('Sai SHA256 DEX')
    with tempfile.TemporaryDirectory(dir=target.parent) as work:
        temp = Path(work)/target.name
        with zipfile.ZipFile(source) as src, zipfile.ZipFile(temp,'w') as out:
            if src.namelist().count(ENTRY) != 1:
                raise ValueError('Không tìm thấy đúng một aoi.dex')
            for item in src.infolist():
                if item.filename == ENTRY:
                    out.writestr(item, dex)
                elif item.filename == PLIST:
                    info = plistlib.loads(src.read(item))
                    info.update(CFBundleIdentifier=BUNDLE, CFBundleDisplayName='DroidFix02', CFBundleName='DroidFix02')
                    info.pop('CFBundleURLTypes', None)
                    out.writestr(item, plistlib.dumps(info))
                elif '/_CodeSignature/' not in item.filename:
                    with src.open(item) as inp, out.open(item,'w') as dest:
                        shutil.copyfileobj(inp,dest,524288)
        with zipfile.ZipFile(temp) as check:
            if plistlib.loads(check.read(PLIST))['CFBundleIdentifier'] != BUNDLE or check.testzip() or check.read(ENTRY) != dex:
                raise ValueError('Lỗi kiểm tra IPA')
        temp.rename(target)


if __name__ == '__main__':
    with zipfile.ZipFile(sys.argv[0]) as bundle:
        dex = bundle.read('aoi.dex')
    fetch()
    print('Đang đóng gói, giữ lại IPA gốc…', flush=True)
    patch(IPA, Path('DroidFix02.ipa'), dex)
    print('DroidFix02.ipa · CRC OK · chưa cài')
