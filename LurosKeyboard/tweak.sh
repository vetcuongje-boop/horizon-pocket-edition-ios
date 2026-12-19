#!/bin/bash
set -eu
cd "$(dirname "$0")"
t=$(mktemp -d);trap 'rm -rf "$t"' EXIT
loc=Library/MobileSubstrate/DynamicLibraries
mkdir -p "$t/pkg/$loc" "$t/pkg/DEBIAN"
cat > "$t/pkg/DEBIAN/control" <<END
Package: vn.lvc38.lurosinput
Name: Luros Input
Version: 0.13
Architecture: iphoneos-arm64e
Maintainer: lvc38_
Section: Tweaks
Depends: firmware (>= 16.3), mobilesubstrate
Description: Translation and manually saved clipboard snippets for existing keyboards.
END
cat > "$t/pkg/$loc/LurosInput.plist" <<END
{ Filter = { Bundles = ( "com.apple.UIKit" ); }; }
END
if [[ $(uname) == Darwin ]]; then
    lib="$t/pkg/$loc/LurosInput.dylib"
    xcrun -sdk iphoneos clang -arch arm64 -arch arm64e -miphoneos-version-min=16.3 -dynamiclib -fobjc-arc -Os -fblocks Tools.m -lsqlite3 -framework Foundation -framework UIKit -framework CoreGraphics -framework QuartzCore -Wl,-install_name,@loader_path/.jbroot/$loc/LurosInput.dylib -o "$lib"
    xcrun lipo "$lib" -verify_arch arm64 arm64e
    codesign -fs - "$lib"
    sed -i '' 's/Version: 0.13$/Version: 0.13-1/' "$t/pkg/DEBIAN/control"
else
"$CC" -target arm64-apple-ios16.3 -isysroot "$SDKROOT" -fobjc-arc -Os -fblocks -c Tools.m -o "$t/k.o"
"$LD" -arch arm64 -dylib -platform_version ios 16.3 16.5 -syslibroot "$SDKROOT" -adhoc_codesign -lobjc -lsqlite3 -lSystem -framework Foundation -framework UIKit -framework CoreGraphics -framework QuartzCore -install_name "@loader_path/.jbroot/$loc/LurosInput.dylib" "$t/k.o" -o "$t/pkg/$loc/LurosInput.dylib"
fi
cp Languages.LICENSE "$t/pkg/$loc/LurosInput.LICENSE"
dpkg-deb --root-owner-group -Zxz -b "$t/pkg" LurosInput_0.13.deb
