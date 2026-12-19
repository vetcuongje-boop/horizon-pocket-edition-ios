import os
from pathlib import Path
import plistlib
import stat
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import zipfile
import build


class PackageTest(unittest.TestCase):
    def test_package(self):
        with tempfile.TemporaryDirectory() as tmp:
            base=Path(tmp)
            ipa=base/'test.ipa'
            prefix='Payload/ApkOnIphone.app/'
            with zipfile.ZipFile(ipa,'w') as z:
                z.writestr(prefix+'Info.plist',plistlib.dumps(dict(CFBundleIdentifier='com.heyobi.apkoniphone',CFBundleExecutable='ApkOnIphone',MinimumOSVersion='15.0')))
                z.writestr(prefix+'ApkOnIphone',b'test only')
                z.writestr(prefix+'aroot/system/vendor/file',b'android')
                link=zipfile.ZipInfo(prefix+'aroot/vendor')
                link.external_attr=(stat.S_IFLNK|0o777)<<16
                z.writestr(link,b'/system/vendor')
            with self.assertRaises(ValueError):
                build.verify(ipa)
            stub=base/'ldid'
            stub.write_text('#!/bin/sh\ntest -x "$2"\n')
            stub.chmod(0o755)
            dest=base/'result/test.deb'
            dest.parent.mkdir()
            with patch.object(build,'IPA',ipa),patch.object(build,'DEB',dest),patch.dict(os.environ,PATH=tmp+':'+os.environ['PATH']):
                build.package(base)
            subprocess.run(['dpkg-deb','-x',dest,base/'out'],check=True)
            app=base/'out/Applications/HorizonDroid.app'
            self.assertEqual((app/'aroot/vendor/file').read_bytes(),b'android')
            self.assertEqual(plistlib.loads((app/'Info.plist').read_bytes())['CFBundleIdentifier'],'vn.starling.horizondroid')

    def test_escape(self):
        with tempfile.TemporaryDirectory() as tmp:
            with zipfile.ZipFile(Path(tmp)/'test.zip','w') as z:
                z.writestr('Payload/ApkOnIphone.app/../escape',b'')
                with self.assertRaises(ValueError):
                    build.extract(z,Path(tmp)/'app')
