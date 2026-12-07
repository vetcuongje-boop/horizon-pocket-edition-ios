#!/bin/bash
# Fetch the prebuilt libgl4metal.dylib that loads on iOS 16+, into the place the other renderers live.
#
# Source: congcq/HynisJE, branch dev, Natives/resources/Frameworks/libgl4metal.dylib. That branch's
# library carries LC_BUILD_VERSION minos 14.0; `main`'s is minos 26.0 and cannot load below iOS 26.
# It is the same file as in HynisJE's CI run 47609040534.
#
# Usage: ./Natives/fetch-gl4metal.sh [output-path]
# Default output: Natives/resources/Frameworks/libgl4metal.dylib (relative to this repo).
#
# 6.4 MB of binary, so it is not committed: this script is what makes a tree reproducible. The
# Build IPA workflow runs the same download itself when the file is missing.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
dest="${1:-$root/Natives/resources/Frameworks/libgl4metal.dylib}"
min_ios="${GL4METAL_MIN_IOS:-16.0}"

mkdir -p "$(dirname "$dest")"

if [ -f "$dest" ]; then
    echo "Already present: $dest"
else
    echo "Downloading congcq/HynisJE@dev libgl4metal.dylib"
    if command -v gh >/dev/null 2>&1; then
        # The API path works where raw.githubusercontent.com is blocked.
        gh api -H "Accept: application/vnd.github.raw" \
            "repos/congcq/HynisJE/contents/Natives/resources/Frameworks/libgl4metal.dylib?ref=dev" \
            > "$dest.part"
    else
        curl -fL --retry 3 -o "$dest.part" \
            "https://github.com/congcq/HynisJE/raw/dev/Natives/resources/Frameworks/libgl4metal.dylib"
    fi
    mv "$dest.part" "$dest"
fi

chmod 755 "$dest"
size=$(wc -c <"$dest" | tr -d ' ')
if [ "$size" -lt 4000000 ]; then
    echo "error: $dest is only $size bytes; that is not the renderer" >&2
    rm -f "$dest"
    exit 1
fi

# The minimum OS in the Mach-O decides which devices can load this at all.
python3 "$here/cmake/check_min_ios.py" "$dest" "$min_ios"
echo "Ready: $dest"
