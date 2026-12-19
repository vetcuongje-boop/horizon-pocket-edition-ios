#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${SDKROOT:?Set SDKROOT to an iPhoneOS SDK}"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
pkg="$work/package"
loc=Library/MobileSubstrate/DynamicLibraries
mkdir -p "$pkg/DEBIAN" "$pkg/$loc"
cp control "$pkg/DEBIAN/"
cp ArenaBubble.plist "$pkg/$loc/"
lib="$pkg/$loc/ArenaBubble.dylib"
python3 -c 'import json; print("#define AB_SCRIPT @" + json.dumps(open("watch.js").read(),ensure_ascii=False))' > "$work/Watch.h"
"${CC:-clang}" -target arm64-apple-ios16.3 -isysroot "$SDKROOT" -I"$work" -fobjc-arc -fblocks -fno-modules -Os -Wall -Werror -c ArenaBubble.m -o "$work/Bubble.o"
"${LD:-ld64.lld}" -arch arm64 -dylib -platform_version ios 16.3 16.5 -adhoc_codesign -syslibroot "$SDKROOT" -lSystem -lobjc -framework Foundation -framework UIKit -framework CoreGraphics -framework QuartzCore -framework UserNotifications -framework ImageIO -framework PhotosUI -framework WebKit -install_name "@loader_path/.jbroot/$loc/ArenaBubble.dylib" "$work/Bubble.o" -o "$lib"
chmod 755 "$pkg" "$lib"
dpkg-deb --root-owner-group -Zxz -b "$pkg" ./ArenaBubble_0.4.0_iphoneos-arm64e.deb
