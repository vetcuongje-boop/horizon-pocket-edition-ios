"""Check the installed file layout and embedded ad-hoc signature's page hashes."""
from pathlib import Path
import hashlib, plistlib, struct, subprocess, tempfile

package = next(Path(__file__).parent.glob('ArenaBubble_0.4.0_iphoneos-arm64e.deb'))
assert subprocess.check_output(['dpkg-deb','-f',package,'Architecture']).strip()==b'iphoneos-arm64e'
with tempfile.TemporaryDirectory() as tmp:
    subprocess.run(['dpkg-deb','-x',package,tmp],check=True)
    folder=Path(tmp)/'Library/MobileSubstrate/DynamicLibraries'
    assert plistlib.loads((folder/'ArenaBubble.plist').read_bytes())=={'Filter':{'Executables':['Reynard']}}
    data=(folder/'ArenaBubble.dylib').read_bytes()
magic,cpu,subtype,kind,n=struct.unpack_from('<5I',data)
assert (magic,cpu,subtype,kind)==(0xfeedfacf,0x100000c,0,6)
cursor=32
commands={}
for _ in range(n):
    cmd,size=struct.unpack_from('<II',data,cursor)
    commands[cmd]=cursor
    cursor+=size
assert struct.unpack_from('<II',data,commands[0x32]+8)==(2,0x100300)
sig=struct.unpack_from('<I',data,commands[0x1d]+8)[0]
assert struct.unpack_from('>I',data,sig)[0]==0xfade0cc0
cd=sig+struct.unpack_from('>I',data,sig+16)[0]
magic,_,_,flags,offset,_,_,count,limit=struct.unpack_from('>9I',data,cd)
assert magic==0xfade0c02 and flags&2 and limit==sig and data[cd+36:cd+38]==bytes([32,2])
page=1<<data[cd+39]
assert count==(limit+page-1)//page
for i in range(count):
    start=cd+offset+32*i
    assert hashlib.sha256(data[i*page:min((i+1)*page,limit)]).digest()==data[start:start+32]
print('Reynard only, arm64 app dylib, minimum iOS 16.3, ad-hoc page hashes OK')
