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

## iOS 16: which library, and why

HynisJE's `main` carries `libgl4metal.dylib` with `LC_BUILD_VERSION minos 26.0.0`, which iOS refuses
to load below 26. Its **`dev` branch** carries a `minos 14.0.0` build (the one in
[CI run 47609040534](https://github.com/congcq/HynisJE/actions/runs/47609040534), `dev` @ `be49967`,
success): 6,674,864 bytes, 800 exported symbols, including `gl4metalInit`/`glMakeCurrent`/
`glSwapBuffers`. That is the binary this PR ships, so no iOS 26 SDK is needed to build the app.

Metal 4 stays gated where it belongs: `initializeMetal4Backend()` only sets `ctx.metal4Enabled`
inside `@available(iOS 26.0, *)` with an Apple7 GPU and the Metal4 feature set, so on iOS 16–25 this
is the complete classic Metal path; `wmgl_prepare_environment()` also sets
`GL4METAL_DISABLE_METAL4=1` below 26.

The dylib is **not committed** (6.4 MB, and it is HynisJE's build rather than ours):
`./Natives/fetch-gl4metal.sh`, which the patch adds, fetches it into
`Natives/resources/Frameworks/`, beside the other four renderers. `check_min_ios.py` reads the
Mach-O's `LC_BUILD_VERSION` at CMake configure time and fails if it deploys above the target — a
too-new minimum is otherwise invisible, because the build succeeds and the library never loads.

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

## Getting a build

The fork's `development.yml` cannot produce one: it runs on Taylen27's self-hosted runner and is
gated on `if: github.actor == 'Taylen27'`, so on this fork it never runs. This PR adds
`.github/workflows/build-ipa.yml`, which builds on hosted `macos-latest` and uploads
`Amethyst-GL4Metal-ipa`, `Amethyst-GL4Metal-trollstore` and dSYM artifacts. Trigger it from the
Actions tab (`Build IPA → Run workflow`); 40–70 minutes.

## Not verified

**Nothing here was compiled or run on a device.** The change was written and checked in a Linux
sandbox with no macOS, no Apple SDK, no `cmake`, no clang and no Java. What *was* verified: the patch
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
