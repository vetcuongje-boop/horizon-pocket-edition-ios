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

## 2. iOS 16, and where the library comes from

The goal was iOS 16. The only prebuilt `libgl4metal.dylib` this overlay first used (HynisJE's
`main` branch) has `LC_BUILD_VERSION minos 26.0.0`, and iOS refuses to load a library newer than
the OS.

**HynisJE's `dev` branch fixes that.** Its
[Natives/resources/Frameworks/libgl4metal.dylib](https://github.com/congcq/HynisJE/blob/dev/Natives/resources/Frameworks/libgl4metal.dylib)
is `minos 14.0.0`, 6,674,864 bytes, 800 exported symbols including `gl4metalInit`,
`glMakeCurrent`, `glSwapBuffers` and the GL 3.3 core entry points. It is the same library in the
build from [CI run 47609040534](https://github.com/congcq/HynisJE/actions/runs/47609040534)
(`dev` at `be49967`, "Development build", success). So the overlay ships **that** binary instead of
building the renderer, and no iOS 26 SDK is needed to build Amethyst any more.

What is still true about Metal 4: `ctx.metal4Enabled` is only set inside `@available(iOS 26.0, *)`
with an Apple7 GPU, so on iOS 16–25 this library is the complete classic Metal path.
`wmgl_prepare_environment()` sets `GL4METAL_DISABLE_METAL4=1` below iOS 26 so no Metal 4 object is
created on an OS that lacks the API.

The floor lives in two places that must agree: `GL4METAL_MIN_IOS` in
`Natives/cmake/gl4metal.cmake` and `wmgl_min_ios` in `Natives/ctxbridges/mgl_bridge.m`. A third
piece checks the binary itself: `check_min_ios.py` reads the Mach-O's `LC_BUILD_VERSION` and fails
the CMake configure if the dylib deploys above `GL4METAL_MIN_IOS` — a too-new minimum is otherwise
invisible, because the build succeeds and the library just never loads.

## 3. Apply, and build an IPA

```bash
git clone https://github.com/vetcuongje-boop/Amethyst-iOS-VIP.git
cd Amethyst-iOS-VIP
git checkout master

# 1. the patch: code, the new files, the repo's new README, and a CI workflow
git am /path/to/contrib/amethyst-gl4metal/patches/0001-gl4metal-renderer.patch

# 2. the renderer binary (6.4 MB, not committed) -- the script ships in the patch
./Natives/fetch-gl4metal.sh
#    writes Natives/resources/Frameworks/libgl4metal.dylib and verifies its minimum OS

# 3. build (gmake: GNU make, which the Makefile's conditionals assume)
export SDKPATH="$(xcrun --sdk iphoneos --show-sdk-path)"
gmake dsym package PLATFORM=2
```

**For an IPA without a Mac**, the patch adds `.github/workflows/build-ipa.yml`. The fork's own
`development.yml` cannot do it: it runs on Taylen27's self-hosted runner and is gated on
`if: github.actor == 'Taylen27'`, so on this fork it never runs. The new workflow uses hosted
`macos-latest`, fetches the renderer, builds, and uploads:

- `Amethyst-GL4Metal-ipa` — `*.ipa` for AltStore/SideStore
- `Amethyst-GL4Metal-trollstore` — `*.tipa` with TrollStore's JIT entitlement
- `Amethyst-GL4Metal-dSYM`

Trigger it from **Actions → Build IPA → Run workflow**, or push to `feat/gl4metal-renderer`. Expect
40–70 minutes; the slimmed IPA is ~50 MB (no JREs bundled), the full one ~200 MB. It has not been
run yet — see the note at the end. One thing to know first: a fork has Actions off until you turn it
on, under the **Actions** tab ("I understand my workflows, go ahead and enable them"). Nothing in
the repository can do that for you.

**Verified:** `git am` applies cleanly on a pristine `vetcuongje-boop/Amethyst-iOS-VIP@master`
(commit `63ce88f`), 14 files; every file in the patch is byte-identical to `overlay/`;
`fetch-gl4metal.sh` downloads the dylib and `check_min_ios.py` reports `14.0.0 <= 16.0`;
`check_min_ios.py` correctly *rejects* HynisJE `main`'s dylib (26.0) for a 16.0 floor.
**Not verified:** the app build and a device run — this sandbox is Linux x86_64 with no
clang, cmake, Xcode, iOS SDK or Java, so nothing here was compiled. The workflow is the way to get a
binary; §6 is what to check when it lands.

## 4. What the patch changes

| File | Change |
| --- | --- |
| `README.md` | **replaced** — one new introduction for the fork (`overlay/README.md`) |
| `Natives/ctxbridges/mgl_bridge.h` | **new** — the `gl4metal*` entry points, `wmgl_is_available()`, `wmgl_prepare_environment()` |
| `Natives/ctxbridges/mgl_bridge.m` | **new** — `br_*` hooks over `glMakeCurrent`/`glSwapBuffers` |
| `Natives/cmake/gl4metal.cmake` | **new** — ships `Natives/resources/Frameworks/libgl4metal.dylib` and checks its minimum OS |
| `.github/workflows/build-ipa.yml` | **new** — hosted-macOS build producing ipa/tipa artifacts |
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
