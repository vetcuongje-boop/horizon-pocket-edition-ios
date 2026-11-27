# Sound acoustics prototype

An experimental Rust DSP primitive for a short, damped feedback echo, written independently; it does not copy Sound Physics Remastered source. The upstream mod is GPL-3.0, so this prototype is not a port of its implementation.

`crates/horizon-client-render/src/acoustics.rs` is not wired into the playback mixer yet. It has a small sample-processing API and unit tests, but does not change the sound in a game build at this stage. Integrating it requires adding per-voice effect state to `audio.rs` and selecting which positional/world sounds receive the effect. This first step intentionally does not claim wall occlusion, room detection, or parity with the Modrinth mod.
