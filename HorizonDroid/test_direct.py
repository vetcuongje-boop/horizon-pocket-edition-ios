import plistlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zipfile
import direct


class DirectTest(unittest.TestCase):
    def test_direct(self):
        with tempfile.TemporaryDirectory() as tmp, zipfile.ZipFile(Path(__file__).with_name('Direct03.zip')) as bundle:
            root = Path(tmp)
            snap=direct.tune_snapshot(bundle.read('core/snap.c').decode())
            self.assertIn('save_tree(f, host, "", 0, scratch)',snap)
            self.assertNotIn('65536]',snap.split('static int save_tree(')[1].split('static const char *save_data')[0])
            gpu=direct.tune_gpu(bundle.read('gpu/host.c').decode())
            self.assertIn('convert ? row : s',gpu)
            self.assertIn('glGetString(GL_RENDERER)',gpu)
            self.assertIn('EGL_PLATFORM_ANGLE_TYPE_METAL_ANGLE',gpu)
            src = direct.modify(bundle.read('ios/main.m').decode())
            self.assertEqual(bundle.read('DirectTuning.inc'),Path(__file__).with_name('DirectTuning.inc').read_bytes())
            self.assertIn('if (ok) __atomic_fetch_add(&hdCounts',gpu)
            self.assertIn(r'%@\n  Bridge',src)
            self.assertIn('self.screen.image = img; self.hdImages++;',src)
            self.assertIn('HDwatch(self);',src)
            self.assertIn('CGColorSpaceRetain(rgb)',src)
            self.assertEqual(bundle.read('jre.py'),Path(direct.__file__).with_name('jre.py').read_bytes())
            self.assertIn('HDdpi()/160.0', src)
            self.assertIn('[display isEqual:self.warmDisplay]',src)
            self.assertIn('vc.pendingFrame = img;', src)
            self.assertNotIn('[self resumeCompiles];', src)
            self.assertIn('AoiApp install:apk', src)
            self.assertEqual(bundle.read('__main__.py'), Path(direct.__file__).read_bytes())
            ipa = root/'input.ipa'
            out = root/'out.ipa'
            (root/'ApkOnIphone').write_bytes(b'new')
            with zipfile.ZipFile(root/'test.apk','w') as guest:
                guest.writestr('classes.dex',b'dex')
                guest.writestr('assets/runtimes/jre-8/bin-arm64.tar.xz',b'8')
                guest.writestr('assets/runtimes/jre-25/bin-arm64.tar.xz',b'25')
            direct.modern_copy(root/'test.apk',root/'guest.apk')
            with zipfile.ZipFile(root/'guest.apk') as guest:
                self.assertEqual(guest.read('assets/runtimes/jre-25/bin-arm64.tar.xz'),b'25')
                self.assertNotIn('assets/runtimes/jre-8/bin-arm64.tar.xz',guest.namelist())
            apk = root/'modern.apk'
            apk.write_bytes(b'zip')
            with zipfile.ZipFile(ipa,'w') as z:
                z.writestr(direct.PLIST,plistlib.dumps({}))
                z.writestr(direct.ENTRY,b'old')
                z.writestr(direct.BASE+'ApkOnIphone',b'old')
            with patch.object(direct.build,'IPA',ipa), patch.object(direct,'OUT',out), patch.multiple(direct.zalith,NAME=apk,SIZE=3):
                direct.package(root,bundle.read('aoi.dex'))
            with zipfile.ZipFile(out) as z:
                self.assertEqual(z.read(direct.BASE+'Zalith.apk'),b'zip')
                self.assertEqual(z.read(direct.BASE+'ApkOnIphone'),b'new')
                info=plistlib.loads(z.read(direct.PLIST))
                self.assertEqual(info['CFBundleIdentifier'],'vn.starling.droiddirect03')
                self.assertIn('UIInterfaceOrientationLandscapeRight',info['UISupportedInterfaceOrientations'])
