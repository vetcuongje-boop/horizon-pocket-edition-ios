"""Run with python3 Native/build.py from Luros Projects/HorizonDroid."""
import os, plistlib, shutil, subprocess, tempfile, zipfile
from pathlib import Path


def build():
    clang = os.getenv('STUDIO_CLANG') or shutil.which('clang')
    sdks = sorted(Path.cwd().parent.parent.glob('SDKs/iphoneos*'))
    if not clang or not sdks:
        raise SystemExit('Cần clang và iOS SDK trong Luros')
    with tempfile.TemporaryDirectory(dir='.') as tmp:
        app = Path(tmp)/'Native.app'
        app.mkdir()
        subprocess.run([clang, '-target', 'arm64-apple-ios16.0', '-isysroot',
                        str(sdks[-1]).removeprefix('/rootfs'), '-fobjc-arc', '-fblocks',
                        '-framework', 'UIKit', '-framework', 'Foundation', '-framework',
                        'UniformTypeIdentifiers', str(Path(__file__).with_name('main.m')),
                        '-o', str(app/'Native')], check=True)
        info = dict(CFBundleExecutable='Native', CFBundleIdentifier='vn.starling.droiddirect03',
                    CFBundleName='DroidDirect', CFBundlePackageType='APPL', CFBundleVersion='143',
                    CFBundleShortVersionString='1.4.3', MinimumOSVersion='16.0', UIDeviceFamily=[1],
                    UILaunchScreen={}, UIFileSharingEnabled=True, LSSupportsOpeningDocumentsInPlace=True,
                    UISupportedInterfaceOrientations=['UIInterfaceOrientation'+x for x in
                        ('Portrait','LandscapeLeft','LandscapeRight')])
        (app/'Info.plist').write_bytes(plistlib.dumps(info))
        with zipfile.ZipFile('DroidDirect-Native-143.ipa','x') as ipa:
            for file in app.iterdir():
                ipa.write(file, 'Payload/Native.app/'+file.name)


if __name__ == '__main__':
    build()
