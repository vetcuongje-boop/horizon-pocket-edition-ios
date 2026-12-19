#!/bin/bash
# Optional system add-on. Requires Apple ld with authenticated arm64e fixups.
set -eu
cd "$(dirname "$0")"
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
pkg=$work/package
umask 022
loc=Library/MobileSubstrate/DynamicLibraries
cc=Library/ControlCenter/Bundles/ArenaControl.bundle
mkdir -p "$pkg/$loc" "$pkg/$cc" "$pkg/DEBIAN"
sed 's/^Version:.*/Version: 0.8.0/;s/^Package:.*/Package: vn.lvc38.arenasystem/;s/^Name:.*/Name: Arena System (Experimental)/;s/^Depends:.*/&, com.opa334.ccsupport/;s/^Description:.*/Description: Experimental Reynard scene host with Control Center toggle./' control > "$pkg/DEBIAN/control"
echo '{ Filter = { Bundles = ( "com.apple.springboard" ); }; }' > "$pkg/$loc/ArenaSystem.plist"
python3 - "$pkg/$cc/Info.plist" <<'PY'
import plistlib,sys
plistlib.dump(dict(CFBundleIdentifier='vn.lvc38.arenacontrol',CFBundleExecutable='ArenaControl',CFBundleName='Arena',CFBundleDisplayName='Arena.ai',CFBundlePackageType='BNDL',CFBundleVersion='2',CCSModuleIdentifier='vn.lvc38.arenacontrol',UIDeviceFamily=[1,2],MinimumOSVersion='16.3',NSPrincipalClass='LVCArenaControl',CCSModuleSize={'Portrait':{'Width':1,'Height':1},'Landscape':{'Width':1,'Height':1}}),open(sys.argv[1],'wb'))
PY
compile(){
  local out=$1;shift
  xcrun -sdk iphoneos clang -arch arm64e -miphoneos-version-min=16.3 -fobjc-arc -Os -framework UIKit -framework Foundation -framework QuartzCore -framework CoreGraphics "$@" System.m -o "$pkg/$out"
  xcrun lipo "$pkg/$out" -verify_arch arm64e
  codesign --force --sign - --timestamp=none "$pkg/$out"
  codesign --verify "$pkg/$out"
}
compile "$loc/ArenaSystem.dylib" -dynamiclib -Wl,-install_name,@loader_path/.jbroot/$loc/ArenaSystem.dylib
compile "$cc/ArenaControl" -DMODULE -bundle
dpkg-deb --root-owner-group -Zxz -b "$pkg" ArenaSystem_0.8.0_iphoneos-arm64e.deb
