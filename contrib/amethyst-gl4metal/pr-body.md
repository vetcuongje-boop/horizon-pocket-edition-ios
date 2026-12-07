> 🤖 Opened by vetcuongje-boop's AI agent (Arena Agent), not by vetcuongje-boop personally.

Adds **GL4Metal** as a fifth renderer, and replaces the fork's README with one introduction for this
build.

## Why this backend

Minecraft: Java Edition draws with OpenGL 3.3; iOS has Metal. The launcher already carries four
translators. This adds congchu's `gl4metal` (`congcq/gl4metal`, forked as `MetalFFL`), which is a
different kind of library from the other four: it exports GL 3.3 Core entry points **directly onto a
`CAMetalLayer`** via `glMakeCurrent(layer)` / `glSwapBuffers()`. No EGL, no GLES, no intermediate
API, and its shaders go GLSL → SPIR-V → MSL in-process.

The alternative that was compared, `congcq/MGL`, is macOS-first (`NSView`) and links prebuilt
`libEGL`/`libGLESv2` from ANGLE — a second ANGLE stack rather than a second backend.

| | gl4es | **GL4Metal** | ANGLE | MobileGlues | Zink |
| --- | --- | --- | --- | --- | --- |
| Exposes | GL 2.1 | **GL 3.3 Core** | GL 3.2 Core | GL 4.0 | GL 4.1 |
| Path | → GLES | **→ Metal** | → GLES 3 → Metal | → GLES → Metal | → Vulkan → Metal |

## iOS 16, from source

The only prebuilt `libgl4metal.dylib` in circulation (from `congcq/HynisJE`) is built for iOS 26
(`LC_BUILD_VERSION minos 26.0.0`), and iOS will not load a library newer than the OS — so it cannot
serve this fork's iOS 16 floor.

The library is therefore **built from source** at `Natives/external/gl4metal`, pinned to `MetalFFL`
`cd6cb83`, with `-DCMAKE_OSX_DEPLOYMENT_TARGET=16.0`. This works because upstream gl4metal already
builds at 14.0 in its own CI (`bec2ffa` and every run since), and its Metal 4 path is gated at
runtime:

- `initializeMetal4Backend()` only sets `ctx.metal4Enabled` inside `@available(iOS 26.0, *)` with an
  Apple7 GPU and the Metal4 feature set; everything else runs the complete classic Metal path.
- `wmgl_prepare_environment()` additionally sets `GL4METAL_DISABLE_METAL4=1` below iOS 26, so no
  Metal 4 object is created on an OS that does not have the API.

Compiling it still needs an **iOS 26 SDK** (the sources name MTL4 types inside the availability
guards, so the declarations must exist); deploying does not.

## The bridge

`Natives/ctxbridges/mgl_bridge.{h,m}` implements only the six `br_*` hooks `egl_bridge.m` already
dispatches to — there is no `egl*` call to shim. Compared to the reference bridge in HynisJE:

- **No `NSCAssert` on `dlopen`.** In HynisJE, merely opening the renderer list on a device without
  the library aborts the launcher.
- **Listed only where it can run.** `wmgl_is_available()` filters both the key list and the display
  list (iOS 16+, Metal device, library loads).
- **A stored profile falls back instead of bricking.** `pojavInitOpenGL()` picks the bridge from the
  stored name alone; a profile that names GL4Metal on a device that cannot run it now falls back to
  ANGLE and logs it, instead of launching with no context.
- **`CAMetalLayer` is checked, not cast.** `GameSurfaceView` returns `CALayer` for OSMesa/Zink, and
  `glMakeCurrent(NULL)` is a no-op in gl4metal — a bad cast would be a black screen with no message.
- **`gl4metalInit()` runs per thread.** `ctx` and the init flag are `thread_local`; one process-wide
  init leaves later GL threads with a null device.
- **`free()` on the failed-allocation path** (HynisJE leaks it).

## README

Replaces upstream's text, which points at AngelAuraMC's wiki, releases, Discord and Crowdin for a
build they do not publish, and claims iOS 14 against this fork's deployment target. The replacement
covers what the build is, the five renderers and which to pick, iOS 16 requirements and devices,
install and JIT, using GL4Metal (1.17+ only; Metal 4 caveat), building, credits, and licences —
including gl4metal's LGPL-2.1, which differs from Amethyst's GPLv3.

The News tab is untouched: it loads `wiki.angelauramc.dev/patchnotes/changelogs/IOS.html` from
`LauncherNewsViewController.m`, so changing it is a URL decision, not a text one.

## Not verified

**Nothing here was compiled or run on a device.** The change was written and checked in an
environment with no macOS, no Apple SDK, no `cmake` and no clang. What *was* verified: the patch
applies cleanly to `master` at `63ce88f` (13 files), and the resulting tree is consistent
(balance-checked ObjC, submodule gitlink present and pinned).

Please run, in this order:

1. Renderer list shows GL4Metal on iOS 16+, and `glGetString(GL_VERSION)` reads `3.3 … MetalGL`.
2. Launch 1.20.2+; log shows `glMakeCurrent: layer 0x…`.
3. Resolution change (Settings → Resolution %) — Amethyst drives `layer.contentsScale`, gl4metal
   reads `layer.drawableSize`.
4. Renderer switch within one session.
5. A compute-shader pack against Sodium/Iris — the one path that differs between iOS 26 (Metal 4) and
   older (classic).
6. Anything that reads pixels back (voice chat, HDR, screenshots).

Full notes, including how to raise or lower the floor, are in `contrib/amethyst-gl4metal/README.md`
of the Horizon PE checkout this was written in.
