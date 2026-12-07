# Amethyst iOS — T27 build
**Minecraft: Java Edition on iPhone and iPad**, with GL4Metal as a fifth renderer.
This is the iOS/iPadOS launcher from [Taylen27/Amethyst-iOS](https://github.com/Taylen27/Amethyst-iOS),
itself a fork of [AngelAuraMC/Amethyst-iOS](https://github.com/AngelAuraMC/Amethyst-iOS). Amethyst
descends from zhuowei's [Boardwalk](https://github.com/zhuowei/Boardwalk). Nothing here is an
official Minecraft product, and none of it ships Mojang's files: the game is downloaded from Mojang
on your own device, with your own account.
The one thing this build adds is **GL4Metal** — congchu's OpenGL 3.3 Core driver that speaks Metal
directly, with no EGL, no GLES and no translation layer in between.
---
## 1. What you get
- **The real Java Edition**, from the earliest beta to the newest snapshot, not Pocket Edition.
- **Mods**: Forge, Fabric, OptiFine and Quilt, with a modpack and mod installer built into the launcher.
- **Controls made for touch**: movable, resizable on-screen controls, plus keyboard, mouse and
  controllers (DualSense included).
- **JIT-aware**: built for TrollStore and jailbroken devices, and usable on stock iOS with a
  sideloading tool that can attach a debugger.
- **Microsoft accounts** and **demo mode**, handled in-app.

### The five renderers

Minecraft: Java Edition draws with OpenGL; iOS has Metal. Everything below is a bridge between the
two, and they are not interchangeable — a version, a mod or a shader pack may work on one and not
another. Pick per profile, in **Settings → Video → Renderer**.

| Renderer | Exposes | Notes |
| --- | --- | --- |
| holy gl4es | OpenGL 2.1 | The safe default. Old versions, and anything modern that only needs 2.1. |
| **GL4Metal** | OpenGL 3.3 Core | **New here.** Desktop GL on Metal directly. Needs iOS 16+. |
| ANGLE | OpenGL 3.2 Core (limited) | Broadest compatibility for 1.17+; some GL 3.3 features missing. |
| MobileGlues | OpenGL 4.0 | Experimental; highest advertised version besides Zink. |
| Zink (Mesa) | OpenGL 4.1 | GL → Vulkan → MoltenVK → Metal. The longest path, and the slowest. |

GL4Metal is what to try if you want a shader-heavy modpack on a modern device: it is the only
renderer in the list that implements the desktop GL that Sodium and Iris expect, without routing
through GLES first. It is marked experimental, and it is.

## 2. Requirements

**iOS 16.0 or newer**, on a 64-bit device with Metal:

- iPhone 8 and later
- iPad (6th generation) and later, iPad Air (3rd generation) and later, iPad mini (5th generation) and later
Anything that runs iOS 16 has the GPU this needs. Older Amethyst releases claim iOS 14; this build
does not, because its deployment target follows the renderer's.

**JIT matters more than the device.** Without just-in-time compilation the game runs, badly. iOS
withholds JIT from apps it is not debugging, so one of the workarounds in §4 is not optional.

## 3. Installing

1. Get an IPA. There are no published builds of this fork yet; build one (§6), or use a release
   from [upstream Amethyst](https://github.com/AngelAuraMC/Amethyst-iOS/releases) and add the
   renderer yourself.
2. Install it with a tool that can sign it and grant JIT.

**TrollStore** is the recommendation where it is supported: permanent signing, JIT without a
computer, and a higher memory limit. **AltStore** or **SideStore** are the next best, and need a
computer nearby for the first install.

Signing services that use distribution certificates without your UDID **will not work**: Amethyst
needs entitlements they do not grant. A development certificate is fine, because it carries
`com.apple.security.get-task-allow`, which is what makes JIT possible.

Install sideloading tools and IPAs only from sources you trust. A jailbreak gives the same
benefits as TrollStore; it is not recommended on a device you rely on.

## 4. JIT

| | AltStore | SideStore | StikDebug | TrollStore | Jitterbug | Jailbroken |
| --- | --- | --- | --- | --- | --- | --- |
| Needs a second device | yes | yes ⁽¹⁾ | yes ⁽¹⁾ | no | if no VPN | no |
| Needs Wi-Fi | yes | yes ⁽¹⁾ | yes ⁽¹⁾ | no | yes | no |
| Enabled automatically | yes ⁽²⁾ | no | yes | yes | no | yes |

⁽¹⁾ first time only. ⁽²⁾ needs AltServer on the local network.

If the game starts and then sits at a black screen, JIT is the first thing to check — not the
renderer.

## 5. Using GL4Metal

Select it in **Settings → Video → Renderer** (or per profile in the profile editor), then launch a
**1.17 or newer** version. Below 1.17, use gl4es: the game asks for a GL 2.1 context and GL4Metal
reports 3.3, which is the wrong answer.

It appears in the list only where it can run. On a device below iOS 16, or one where the library
failed to load, the entry is absent, and a profile that already names it falls back to ANGLE with a
line in the log rather than launching with no context at all.

Worth knowing:

- **Metal 4 is not used below iOS 26.** GL4Metal has a Metal 4 command path for iOS 26 and later
  with an Apple7 GPU; on everything older it runs its complete classic Metal path. This is handled
  automatically, and can be forced off with `GL4METAL_DISABLE_METAL4=1`.
- **It is a work in progress.** GL4Metal does not implement all of GL 3.3. A missing entry point
  shows up as a crash in the GL call that wanted it, not a polite error.
- **Change resolution in Settings, not in-game**, if the picture comes back the wrong size: the
  renderer sizes itself from the layer Amethyst gives it.

## 6. Building

Needs macOS with Xcode (an **iOS 26 SDK** — GL4Metal's sources reference Metal 4 types), `ldid`,
`cmake`, and JDK 8.

```bash
git clone https://github.com/vetcuongje-boop/Amethyst-iOS-VIP.git
cd Amethyst-iOS-VIP

# submodules, including the renderer
git submodule update --init --recursive

# the renderer's own submodules (glslang, SPIRV-Cross forks)
git -C Natives/external/gl4metal submodule update --init --recursive

# build
export SDKPATH="$(xcrun --sdk iphoneos --show-sdk-path)"
make native          # or: make all
```

`libgl4metal.dylib` is built out of tree by `Natives/cmake/gl4metal.cmake` with
`-DCMAKE_OSX_DEPLOYMENT_TARGET=16.0`, and the Makefile copies it into
`AngelAuraAmethyst.app/Frameworks` like the other renderers. To move the floor, change
`GL4METAL_MIN_IOS` there and `wmgl_min_ios` in `Natives/ctxbridges/mgl_bridge.m` together.

The renderer's log is on by default (`GL4METAL_DEBUG 1`), which is useful for a first run and noisy
afterwards.

## 7. Credits

Amethyst exists because a lot of people wrote it: **@crystall1nedev** (project manager, iOS port),
**@khanhduytran0**, **@artdeell**, **@Mathius-Boulay**, **@zhuowei** (Boardwalk), **@jkcoxson**,
**@Diatrus**, and the AngelAuraMC community. This fork is **Taylen27**'s; the GL4Metal renderer is
**congchu**'s (`congcq/gl4metal`, forked here as `MetalFFL`), and the bridge that wires it into the
launcher follows the one in `congcq/HynisJE`.

## 8. Licences

Amethyst is GPLv3. The renderer is **LGPL-2.1** — shipping `libgl4metal.dylib` in the app bundle
brings LGPL's relinking obligation with it; keep that in mind before distributing a build.

Third-party components, all as upstream shipped them:

- [Caciocavallo](https://github.com/PojavLauncherTeam/caciocavallo) — GPLv2
- [Boardwalk](https://github.com/zhuowei/Boardwalk) — Apache 2.0
- [gl4es](https://github.com/ptitSeb/gl4es) — MIT
- [Mesa](https://gitlab.freedesktop.org/mesa/mesa) — MIT
- [MetalANGLE](https://github.com/khanhduytran0/metalangle) — BSD 2.0
- [MoltenVK](https://github.com/KhronosGroup/MoltenVK) — Apache 2.0
- [openal-soft](https://github.com/kcat/openal-soft) — LGPLv2
- [Azul Zulu JDK](https://www.azul.com/downloads/?package=jdk) — GPLv2 + Classpath
- [LWJGL3](https://github.com/PojavLauncherTeam/lwjgl3) — BSD 3
- [shaderc](https://github.com/khanhduytran0/shaderc) — Apache 2.0
- [fishhook](https://github.com/facebook/fishhook) — BSD 3
- [UnzipKit](https://github.com/abbeycode/UnzipKit) — BSD 2
- [DBNumberedSlider](https://github.com/immago/DBNumberedSlider) — Apache 2.0
- [NRFileManager](https://github.com/mozilla-mobile/firefox-ios) — MPL 2.0
- [gl4metal](https://github.com/congcq/gl4metal) — **LGPL-2.1**
- [glslang](https://github.com/congcq/glslang), [SPIRV-Cross](https://github.com/congcq/SPIRV-Cross) — Apache 2.0 / Khronos
- Minecraft avatars by [MCHeads](https://mc-heads.net)
