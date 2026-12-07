#!/usr/bin/env python3
"""Fail the build if libgl4metal.dylib deploys newer than asked.

The renderer is built with -DCMAKE_OSX_DEPLOYMENT_TARGET=<min>, but gl4metal's own CMakeLists
appends a bare `-target arm64-apple-ios` to CMAKE_C_FLAGS, so the minimum actually stamped into the
Mach-O is decided by flag order and the SDK. iOS refuses to load a library whose minimum is newer
than the OS, and the failure is a silent dlopen miss at runtime, not a build error -- so check the
binary itself.

Usage: check_min_ios.py <path-to-dylib> <min-ios, e.g. 16.0>
Exit status: 0 when the dylib's minimum is <= the requested minimum, 1 otherwise, 2 on a parsing
problem.
"""

import struct
import sys

LC_VERSION_MIN_IPHONEOS = 0x24
LC_BUILD_VERSION = 0x32
PLATFORM_IOS = 2

MH_MAGIC_64 = 0xFEEDFACF


def version_tuple(value):
    return (value >> 16, (value >> 8) & 0xFF, value & 0xFF)


def describe(path):
    """Return (platform, minimum_version) from a 64-bit Mach-O, or raise ValueError."""
    with open(path, "rb") as fh:
        header = fh.read(32)
        if len(header) < 32:
            raise ValueError("file is too short to be a Mach-O")
        magic, _, _, _, ncmds, _, _, _ = struct.unpack("<IiiIIIII", header)
        if magic != MH_MAGIC_64:
            raise ValueError("not a 64-bit Mach-O (magic 0x%X)" % magic)

        for _ in range(ncmds):
            cmd_bytes = fh.read(8)
            if len(cmd_bytes) < 8:
                raise ValueError("truncated load commands")
            cmd, size = struct.unpack("<II", cmd_bytes)
            body = fh.read(size - 8)
            if cmd == LC_BUILD_VERSION:
                platform, minos = struct.unpack("<II", body[:8])
                return platform, version_tuple(minos)
            if cmd == LC_VERSION_MIN_IPHONEOS:
                minos = struct.unpack("<I", body[:4])[0]
                return PLATFORM_IOS, version_tuple(minos)
    raise ValueError("no LC_BUILD_VERSION or LC_VERSION_MIN_IPHONEOS in the load commands")


def main():
    if len(sys.argv) != 3:
        print(__doc__.strip().splitlines()[0], file=sys.stderr)
        print("usage: check_min_ios.py <dylib> <min-ios>", file=sys.stderr)
        return 2

    path, wanted_text = sys.argv[1], sys.argv[2]
    try:
        wanted = tuple(int(part) for part in wanted_text.split("."))
    except ValueError:
        print("check_min_ios: bad minimum %r" % wanted_text, file=sys.stderr)
        return 2
    wanted = (wanted + (0, 0))[:3]

    try:
        platform, minimum = describe(path)
    except (OSError, ValueError, struct.error) as error:
        print("check_min_ios: cannot read %s: %s" % (path, error), file=sys.stderr)
        return 2

    shown = "%d.%d.%d" % minimum
    if platform != PLATFORM_IOS:
        print("check_min_ios: %s is built for platform %d, not iOS (%d)"
              % (path, platform, PLATFORM_IOS), file=sys.stderr)
        return 1
    if minimum > wanted:
        print("check_min_ios: %s deploys to iOS %s, but %s was requested.\n"
              "The renderer would refuse to load on any device below %s. Pass\n"
              "  -DCMAKE_C_FLAGS=\"-arch arm64 -target arm64-apple-ios%s\"\n"
              "and the same for CMAKE_CXX_FLAGS (gl4metal appends its own bare -target, so the\n"
              "explicit -miphoneos-version-min from CMake is what makes this stick)."
              % (path, shown, "%d.%d" % wanted[:2], shown, "%d.%d" % wanted[:2]),
              file=sys.stderr)
        return 1

    print("check_min_ios: %s deploys to iOS %s (<= %d.%d), as intended"
          % (path, shown, wanted[0], wanted[1]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
