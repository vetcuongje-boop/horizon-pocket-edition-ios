#!/bin/bash
set -eu
cd "$(dirname "$0")"
t=$(mktemp -d);trap 'rm -rf "$t"' EXIT
app=$t/Applications/Luros.app
ext=$app/PlugIns/Keys.appex
mkdir -p "$ext" "$t/DEBIAN"
python3 - "$app" "$ext" <<'PY'
import sys,plistlib
for i,path in enumerate(sys.argv[1:]):
 p=dict(CFBundleExecutable=['Luros','Keys'][i],CFBundleIdentifier='vn.lvc38.luroskeys'+'.keyboard'*i,CFBundleDisplayName='Luros',CFBundleName='Luros',CFBundleVersion='2',CFBundleShortVersionString='0.2',CFBundlePackageType=['APPL','XPC!'][i],MinimumOSVersion='16.3',CFBundleSupportedPlatforms=['iPhoneOS'],UIDeviceFamily=[1])
 if i:p['NSExtension']=dict(NSExtensionPointIdentifier='com.apple.keyboard-service',NSExtensionPrincipalClass='LurosKeys',NSExtensionAttributes=dict(PrimaryLanguage='vi-VN',IsASCIICapable=False,PrefersRightToLeft=False,RequestsOpenAccess=True))
 else:p['UILaunchScreen']={}
 plistlib.dump(p,open(path+'/Info.plist','wb'))
PY
for name in Luros Keys;do
 if [ "$name" = Keys ];then flags=-fapplication-extension;entry=_main;out=$ext;else flags=-DHOST;entry=_main;out=$app;fi
 "$CC" -target arm64-apple-ios16.3 -isysroot "$SDKROOT" -fobjc-arc -Os -fblocks $flags -c Key.m -o "$t.o"
 "$LD" -arch arm64 -e "$entry" -platform_version ios 16.3 16.5 -syslibroot "$SDKROOT" -adhoc_codesign -lobjc -lSystem -framework Foundation -framework UIKit -framework CoreGraphics -framework QuartzCore "$t.o" -o "$out/$name"
 rm "$t.o"
done
cat > "$t/DEBIAN/control" <<END
Package: vn.lvc38.luroskeys
Name: Luros Keyboard
Version: 0.2
Architecture: iphoneos-arm64e
Maintainer: lvc38_
Section: Utilities
Description: Experimental Vietnamese keyboard extension for iOS 16.3
Depends: firmware (>= 16.3)
END
cat > "$t/DEBIAN/postinst" <<'END'
#!/bin/sh
uicache -p /Applications/Luros.app || uicache -a
END
chmod 755 "$t/DEBIAN/postinst"
chmod 755 "$t"
dpkg-deb --root-owner-group -Zxz -b "$t" LurosKeyboard_0.2.deb
mkdir "$t/Payload"
mv "$app" "$t/Payload/"
(cd "$t" && zip -qr LurosKeyboard.ipa Payload)
cp "$t/LurosKeyboard.ipa" LurosKeyboard_0.2.ipa
