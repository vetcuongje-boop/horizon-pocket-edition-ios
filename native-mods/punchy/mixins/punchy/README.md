# Punchy 3.1.0 (Horizon Pocket Edition iOS)

Full Rust port of **Punchy 3.1b** for Horizon Pocket Edition (`Starling 0.9.0`):

- **223 Authored First-Person Animations**: GeckoLib/Blockbench keyframe evaluation with Catmull-Rom & step curves, procedural expressions, dual-hand pose blending, mining/swing/bow/crossbow/shield/food/drink/throw/equip/inspect state machines, locomotion sway, and `"camera"` bone motion (`native_camera_shake`).
- **44.1 kHz Physical-Model Sound Engine (`sound.rs`)**: Synthesizes all 21 authored `sound_effects` timeline cues (`move1..4`, `move32`, `firstspinv2`, `spin2`, `lastspinv2`, `sword-attack2`, `load_bow`, `hitrockv2`, `diamond`, `punchy_cake_*`, `punchy_gift_*`) plus 9 procedural weapon/equip/shield/inspect Foley cues via `Audio::play_samples_ex`.
- **iOS Touch & Command Support**: On-screen `INSP` / `NGẮM` touch pill button above the right hotbar, `/punchy <inspect|reload|sound>` client command, and Vietnamese/English settings in `Options > Mods`.
