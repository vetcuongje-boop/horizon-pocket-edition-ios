# GL4Metal in Amethyst-iOS (Taylen27 fork)

An overlay that adds **congchu's Metal renderer** — `congcq/gl4metal`, forked as
[`vetcuongje-boop/MetalFFL`](https://github.com/vetcuongje-boop/MetalFFL) — to
[`vetcuongje-boop/Amethyst-iOS-VIP`](https://github.com/vetcuongje-boop/Amethyst-iOS-VIP)
(fork of [`Taylen27/Amethyst-iOS`](https://github.com/Taylen27/Amethyst-iOS)).

It also replaces the fork's README with a single new introduction
(`overlay/README.md`, applied by the patch).

These files are an overlay for another repository: nothing in the Horizon Rust workspace reads
them. They live here because this is the checkout the work was done in.

---

## 1. Why gl4metal and not MGL

Both congcq projects were compared, since both are "OpenGL on Metal":

| | `congcq/gl4metal` (MetalFFL) | `congcq/MGL` |
| --- | --- | --- |
| Target | iOS, `arm64-apple-ios`, renders to a `CAMetalLayer` | macOS first (`NSView`, GLFW for Mac) |
| GL version | 3.3 Core Profile | 4.6 and ES 3.x (partial) |
| Entry point | `glMakeCurrent(void *metalLayer)` + `glSwapBuffers()`, no EGL | `createGLMContext(...)`, `MGLswapBuffers(ctx)` |
| Shader path | glslang → SPIR-V → SPIRV-Cross → MSL, in-process | links prebuilt `libEGL`/`libGLESv2` frameworks from ANGLE |
| Build | self-contained CMake + two submodules | needs prebuilt static libs and scripted xcbuild |
| Metal 4 | yes, on iOS 26 + Apple7, falls back to classic Metal | no |
| Precedent in an Amethyst fork | **yes** — `congcq/HynisJE` ships it as a renderer option | only a `mgl_bridge` name, unused |

gl4metal wins on every axis that matters here: iOS-targeted, a context API that maps 1:1 onto
Amethyst's `br_*` hooks, no EGL, a build that works from source, and a working reference
integration in another Amethyst fork. MGL's iOS support is bolted on and its framework links pull in
ANGLE — which Amethyst already has — so it would be a second ANGLE stack, not a second backend.

If you want MGL later, `overlay/Natives/ctxbridges/mgl_bridge.m` is the file to rewrite; the rest of
the plumbing (renderer list, CMake target, availability gate) stays.

### How the five renderers differ

| Renderer (`RENDERER_NAME_*`) | Library | What it is |
| --- | --- | --- |
| `libgl4es_114.dylib` | gl4es 1.1.4 | desktop GL 1.x/2.1 → GLES → Metal |
| `libgl4metal.dylib` | **this overlay** | desktop GL 3.3 Core → **Metal**, directly |
| `libtinygl4angle.dylib` | ANGLE | desktop GL 3.2 Core → GLES 3 → Metal |
| `libmobileglues.dylib` | MobileGlues | desktop GL 4.0 → GLES → Metal |
| `libOSMesa.8.dylib` | Mesa/Zink | GL 4.1 → Vulkan (MoltenVK) → Metal |

---

## 2. iOS 16, and what that costs

The goal was iOS 16, the floor this fork actually supports. That rules out the only prebuilt
`libgl4metal.dylib` in circulation (HynisJE's): its `LC_BUILD_VERSION` says `minos 26.0.0`, and iOS
refuses to load a library newer than the OS. So the renderer is **built from source**, against
Amethyst's own deployment target.

What made that possible: upstream gl4metal builds at `-DCMAKE_OSX_DEPLOYMENT_TARGET=14.0` in its own
CI (`bec2ffa`, and every successful run since), and its Metal 4 code is gated at runtime on
`ctx.metal4Enabled`, which is only set inside `@available(iOS 26.0, *)`. On iOS 16–25 the library is
therefore a complete classic-Metal OpenGL 3.3 driver.

Two consequences, both wired into the patch:

- **The SDK to compile it still has to be iOS 26.** The sources name MTL4 types, so the declarations
  have to exist at compile time even though they are guarded at run time. Building needs Xcode's
  iOS 26 SDK; the product deploys to 16.
- **The Metal 4 path is switched off below iOS 26** — `wmgl_prepare_environment()` sets
  `GL4METAL_DISABLE_METAL4=1`, which gl4metal honours. Only the compute/transfer part of the driver
  uses Metal 4; rasterisation is classic Metal on every OS, so this changes performance, not what
  renders.

The floor lives in two places that must agree: `GL4METAL_MIN_IOS` in
`overlay/Natives/cmake/gl4metal.cmake` and `wmgl_min_ios` in `overlay/Natives/ctxbridges/mgl_bridge.m`.
Raising only the first gives a library the app will not load; raising only the second gives an entry
that dlopen refuses.

It is not enough to pass the flag, because gl4metal's own CMakeLists appends a bare
`-target arm64-apple-ios` to `CMAKE_C_FLAGS`, which resets the minimum to the SDK default depending
on flag order. So the CMake file names the version explicitly in the flags *and* runs
`check_min_ios.py` after the build: it reads the Mach-O's `LC_BUILD_VERSION` and fails the build if
the binary deploys above `GL4METAL_MIN_IOS`. A too-new minimum is otherwise invisible — the build
succeeds and the library simply never loads on the devices it was meant for.

If gl4metal ever stops building at 16, the fallbacks are to raise `GL4METAL_MIN_IOS` to the oldest
target that builds, and to keep ANGLE/MobileGlues for older devices — not to claim support that has
not been built.

---

## 3. Apply

```bash
git clone https://github.com/vetcuongje-boop/Amethyst-iOS-VIP.git
cd Amethyst-iOS-VIP
git checkout master

# 1. the patch: code, the new files, the repo's new README, and the submodule entry.
#    `git am`, not `git apply`: git apply turns the submodule gitlink (160000) into an empty file
#    and the submodule is then silently never registered.
git am /path/to/contrib/amethyst-gl4metal/patches/0001-gl4metal-renderer.patch

# 2. the renderer source (the patch adds the .gitmodules entry and the gitlink;
#    this materialises it)
git submodule update --init --recursive Natives/external/gl4metal
git -C Natives/external/gl4metal submodule update --init --recursive

# 3. build (unchanged Makefile; the new CMake include builds and copies the dylib)
export SDKPATH="$(xcrun --sdk iphoneos --show-sdk-path)"
make native
```

The patch pins the renderer to MetalFFL `cd6cb83` (gl4metal 1.1, the state HynisJE tests).
The patch is a mailbox-format commit (`git format-patch`) for exactly this reason: it carries the
gitlink, its message and its authorship, and `git am` applies submodule entries the way `git apply`
cannot.

**Verified:** `git am` applies cleanly on a pristine `vetcuongje-boop/Amethyst-iOS-VIP@master`
(commit `63ce88f`), 14 files, with the submodule gitlink intact (`160000 cd6cb83`); the submodule
and its own glslang/SPIRV-Cross submodules fetch; `check_min_ios.py` correctly rejects the known
iOS 26 dylib for a 16.0 floor. **Not verified:** the build and the iOS 16 run itself — they need
macOS, an iOS 26 SDK, `ldid` and JDK 8. This sandbox has `make` only, so nothing here was compiled
or run on a device. §6 is the test list.

---

## 4. What the patch changes

| File | Change |
| --- | --- |
| `README.md` | **replaced** — one new introduction for the fork (`overlay/README.md`) |
| `Natives/ctxbridges/mgl_bridge.h` | **new** — the `gl4metal*` entry points, `wmgl_is_available()`, `wmgl_prepare_environment()` |
| `Natives/ctxbridges/mgl_bridge.m` | **new** — `br_*` hooks over `glMakeCurrent`/`glSwapBuffers` |
| `Natives/cmake/gl4metal.cmake` | **new** — builds `libgl4metal.dylib` from source at `GL4METAL_MIN_IOS` |
| `Natives/cmake/check_min_ios.py` | **new** — build-time check that the built dylib really deploys that low |
| `.gitmodules` + `Natives/external/gl4metal` | **new** — the renderer as a submodule, pinned to `cd6cb83` |
| `Natives/CMakeLists.txt` | compiles `mgl_bridge.m`, includes `cmake/gl4metal.cmake` |
| `Natives/utils.h` | `RENDERER_NAME_GL4METAL "libgl4metal.dylib"` |
| `Natives/ctxbridges/bridge_tbl.h` | `mgl_render_window_t` in the `basic_render_window_t` union |
| `Natives/egl_bridge.m` | dispatch to `set_mgl_bridge_tbl()`, with an availability fallback |
| `Natives/LauncherPreferences.m` | renderer key/name lists include GL4Metal only when it can run |
| `Natives/resources/{en,vi}.lproj/Localizable.strings` | the two renderer strings |

### Deliberate differences from HynisJE's version

HynisJE (`b22b6f67`, `4c510130`, `9580e74e`) is the reference for the bridge; this is a
reimplementation with the following changes, each for a failure it would otherwise hide:

1. **No `NSCAssert` on `dlopen`.** HynisJE asserts the library loads, so on a device without it,
   merely opening the renderer list aborts the launcher. A missing library is a normal
   "unavailable" answer.
2. **The renderer is gated on availability**, in both the key and the display list, so the option
   only exists where it works.
3. **A stored profile falls back instead of bricking.** `pojavInitOpenGL()` picks the bridge from the
   stored renderer name alone; a profile made on a newer device would leave an older one with no
   context. Here it falls back to ANGLE and logs it.
4. **`CAMetalLayer` is checked, not cast blindly.** `GameSurfaceView` returns `CALayer` for
   OSMesa/Zink, and `glMakeCurrent(NULL)` is a no-op in gl4metal rather than an error, so a bad cast
   is a black screen with no message.
5. **`gl4metalInit()` runs on every thread that makes the window current.** In gl4metal both `ctx`
   and the init flag are `thread_local`; one process-wide init leaves later GL threads with a null
   device. This is the behavioural point most worth re-testing on a device.
6. **`glSwapInterval` is not forwarded.** The exported symbol is a stub, and `pojavSwapInterval()`
   arrives on a JVM thread that does not own the render thread's `ctx`.
7. **`free()` on the context allocation if the layer is wrong** (HynisJE leaks it).

---

## 5. The new introduction

`overlay/README.md` replaces the fork's README wholesale: upstream's text is AngelAuraMC's, still
points at their wiki, releases, Discord and Crowdin for a build they do not publish, and claims
iOS 14, which this fork's deployment target contradicts. The replacement covers what this build is,
its five renderers and which to pick, iOS 16 requirements and device list, install and JIT, using
GL4Metal (including the 1.17+ and iOS 26 caveats), building, credits, and the licences — with
gl4metal's LGPL-2.1 called out, since it differs from Amethyst's GPLv3.

The News tab is not part of this: it loads
`wiki.angelauramc.dev/patchnotes/changelogs/IOS.html` from `LauncherNewsViewController.m`, so
changing it means changing the URL, not the text. A fork with no changelog of its own should
probably point elsewhere or drop the tab; that is a product decision left alone here.

---

## 6. Testing on a device

In order of what is most likely to be wrong:

1. **Renderer list.** GL4Metal is listed on iOS 16+, and not on a device without the library.
   `glGetString(GL_VERSION)` should read `3.3 … MetalGL` after selecting it.
2. **Launch 1.20.2+.** Log should show `glMakeCurrent: layer 0x…`.
3. **Resolution change** (Settings → Resolution %). Amethyst drives `layer.contentsScale`; gl4metal
   reads `layer.drawableSize`. A wrong-sized or squashed picture means the drawable needs resizing —
   fix it in the bridge, not in gl4metal.
4. **Renderer switching in one session** (launch, quit, switch, launch).
5. **Compute shaders.** These are the part that differs between iOS 26 (Metal 4) and older
   (classic). Sodium/Iris with a shader pack is the demanding case; a compute-heavy pack that works
   on 26 and not on 16 pinpoints the Metal 4 gate.
6. **Voice chat, HDR, screenshots** — anything that reads pixels back.

---

## 7. Upstream drift

- gl4metal is a work in progress and says so: it does not implement all of GL 3.3. A missing entry
  point is a crash in the GL call that wanted it, not a clean error.
- Its submodules are `congcq/glslang` and `congcq/SPIRV-Cross` forks, so a from-source build must
  use those, not upstream Khronos trees.
- **Licence: gl4metal is LGPL-2.1**, unlike Amethyst (GPLv3) and Horizon (MIT). Shipping the dylib
  inside the app carries LGPL's relinking obligation. That is a decision to take deliberately.
