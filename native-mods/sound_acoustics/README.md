# Sound Acoustics — experimental iOS build

This is a small, original Rust audio experiment for this fork. It adds a subtle, damped 115 ms echo to the final mixed audio output. It does not copy Sound Physics Remastered's GPL Java code. It is deliberately simpler: it does not yet raycast blocks, distinguish caves from outdoors, or model wall occlusion; the effect applies to the mixed output, including UI sounds.

## Build a test IPA on GitHub

1. Open **Actions → ios** in this repository.
2. Choose **Run workflow** and select branch `copilot/sound-acoustics-prototype`.
3. Set `deliver` to `true` and `mods` to `sound_acoustics`, then run it.
4. When the run succeeds, download the `horizon-pe-ios-<run>-native-mods` artifact. It contains an **unsigned** IPA; install it using your normal sideloading/signing tool.

This workflow requires GitHub-hosted macOS runners and can take a while. The echo stays opt-in: ordinary builds do not include the mod. The local native-mod build checks the `horizon-mixin.toml` against the pinned mixin tool and compiles it as part of the iOS build.

## Current limitations

The effect is applied after the mixer produces each buffer, so it is a simple global echo rather than per-sound room acoustics. The callback has a single preallocated delay line, reset only if the output sample rate changes. Test on a device for audio quality, latency and performance before sharing the IPA.
