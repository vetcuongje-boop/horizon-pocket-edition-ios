"""Run the actual injected C helpers independently of UIKit and ANGLE."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
import zipfile
import direct


class BridgeTests(unittest.TestCase):
    @unittest.skipUnless(shutil.which('cc'), 'needs host C compiler')
    def test_tick_and_readback_cache(self):
        with zipfile.ZipFile(Path(__file__).with_name('Direct03.zip')) as z:
            sf = direct.tune_sf(z.read('core/sf.c').decode())
            gpu = direct.tune_gpu(z.read('gpu/host.c').decode())
        helpers = sf[sf.index('static unsigned hdDivisor'):sf.index('struct conn {')]
        helpers += gpu[gpu.index('static uint8_t *hdPixels'):gpu.index('static struct surf surfs[')]
        source = '''#include <stdint.h>
#include <stdlib.h>
#include <assert.h>
#define PERIOD_NS 16666667LL
''' + helpers + '''
int main(void) {
    for(int n=1;n<=3;n++) {
        hdSetPacing(60/n);
        int64_t t=0;
        for(int frame=1; frame<=120; frame++) {
            t=hdNextTick(t);
            assert(t==frame*n*PERIOD_NS);
            assert(hdNextTick(t-1)==t);
        }
    }
    hdSetPacing(0); assert(hdNextTick(0)==PERIOD_NS);
    uint8_t *p=hdAcquirePixels(814*414*4);
    assert(p && p==hdAcquirePixels(814*414*4));
    assert(p==hdAcquirePixels(100));
    uint8_t *large=hdAcquirePixels(9*1024*1024);
    assert(large && large!=p); free(large);
    hdRequestTrim(); assert(hdAcquirePixels(128) && hdCapacity==128);
    hdReleasePixels(); assert(!hdCapacity && !hdPixels);
}
'''
        with tempfile.TemporaryDirectory() as tmp:
            exe=Path(tmp)/'check'
            subprocess.run(['cc','-std=c11','-Wall','-Werror','-x','c','-','-o',exe],
                           text=True,input=source,check=True)
            subprocess.run([exe],check=True)
