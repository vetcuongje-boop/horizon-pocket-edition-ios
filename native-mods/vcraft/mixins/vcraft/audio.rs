// Clean-room Rust 44.1 kHz physical-modeled audio synthesizer & positional sound engine
// for VCraft Reborn 2.0.6 on Horizon Pocket Edition.
use super::Game;
use horizon_client::blocks::Fluid;
use horizon_world::registry::BlockStateId;
use std::{
    collections::HashMap,
    f32::consts::TAU,
    sync::{Arc, OnceLock},
};

const RATE: u32 = 44_100;

/// VCraft `MaterialTable` acoustic classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MaterialKind {
    Wood,
    Stone,
    Metal,
    Copper,
    Crystal,
    Glass,
    Cloth,
    Foliage,
    Sand,
    Mud,
    Snow,
    Nether,
}

impl MaterialKind {
    pub(super) fn classify(block_name: &str) -> Self {
        let p = block_name.rsplit(':').next().unwrap_or(block_name);
        if p.contains("amethyst") || p.contains("prismarine") || p.contains("sea_lantern") {
            Self::Crystal
        } else if p.contains("glass") || p.contains("ice") || p.contains("glowstone") {
            Self::Glass
        } else if p.contains("copper") || p.contains("lightning_rod") {
            Self::Copper
        } else if p.contains("iron")
            || p.contains("anvil")
            || p.contains("chain")
            || p.contains("lantern")
            || p.contains("hopper")
            || p.contains("cauldron")
            || p.contains("netherite")
        {
            Self::Metal
        } else if p.contains("wool") || p.contains("carpet") || p.contains("bed") || p.contains("banner") {
            Self::Cloth
        } else if p.contains("leaves")
            || p.contains("moss")
            || p.contains("grass")
            || p.contains("azalea")
            || p.contains("vine")
            || p.contains("hay")
        {
            Self::Foliage
        } else if p.contains("sand") || p.contains("gravel") || p.contains("concrete_powder") {
            Self::Sand
        } else if p.contains("mud") || p.contains("slime") || p.contains("honey") || p.contains("clay") {
            Self::Mud
        } else if p.contains("snow") || p.contains("powder_snow") {
            Self::Snow
        } else if p.contains("netherrack")
            || p.contains("soul")
            || p.contains("crimson")
            || p.contains("warped")
            || p.contains("basalt")
            || p.contains("blackstone")
        {
            Self::Nether
        } else if p.contains("planks")
            || p.contains("log")
            || p.contains("wood")
            || p.contains("chest")
            || p.contains("barrel")
            || p.contains("fence")
            || p.contains("door")
            || p.contains("trapdoor")
            || p.contains("bamboo")
            || p.contains("crafting_table")
            || p.contains("bookshelf")
        {
            Self::Wood
        } else {
            Self::Stone
        }
    }
}

struct SoundBank {
    cues: HashMap<&'static str, Arc<Vec<f32>>>,
}

static BANK: OnceLock<SoundBank> = OnceLock::new();

#[derive(Clone, Copy)]
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed | 1)
    }
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        ((x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / ((1u64 << 24) as f32)) * 2.0
            - 1.0
    }
}

fn env_ad(t: f32, attack: f32, decay: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else if t < attack {
        let u = (t / attack.max(1e-4)).clamp(0.0, 1.0);
        0.5 - 0.5 * (u * std::f32::consts::PI).cos()
    } else {
        (-(t - attack) / decay.max(1e-4)).exp()
    }
}

fn finish(mut samples: Vec<f32>, target_peak: f32) -> Arc<Vec<f32>> {
    let fade = ((RATE as f32 * 0.003) as usize).min(samples.len() / 4).max(1);
    for i in 0..fade {
        let w = i as f32 / fade as f32;
        samples[i] *= w;
        let back = samples.len() - 1 - i;
        samples[back] *= w;
    }
    let peak = samples.iter().fold(0.0_f32, |a, &v| a.max(v.abs())).max(1e-4);
    let scale = target_peak / peak;
    for s in &mut samples {
        *s = (*s * scale).tanh();
    }
    Arc::new(samples)
}

/// Minnaert acoustic bubble chirp (`f(t) = f0 * (1 + k * t^1.6)`): authentic water surface pop!
fn synth_bubble_pop(f0: f32, f1: f32, duration: f32, peak: f32) -> Arc<Vec<f32>> {
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut phase = 0.0_f32;
    let mut rng = Rng::new((f0 as u64).wrapping_mul(0x9E37_79B9));
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let u = (t / duration).clamp(0.0, 1.0);
        let freq = f0 + (f1 - f0) * u.powf(1.65);
        phase = (phase + TAU * freq / RATE as f32) % TAU;
        let droplet = phase.sin() * env_ad(t, 0.0025, duration * 0.42);
        let snap = if u > 0.65 {
            rng.next_f32() * (-((u - 0.65) * 18.0)).exp() * 0.18
        } else {
            0.0
        };
        out.push(droplet + snap);
    }
    finish(out, peak)
}

/// Underwater chest/barrel pressurized bubble cascade.
fn synth_container_bubbles() -> Arc<Vec<f32>> {
    let duration = 0.42_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = vec![0.0_f32; len];
    let specs = [
        (0.00_f32, 260.0_f32, 620.0_f32, 0.09_f32, 0.65_f32),
        (0.06, 340.0, 820.0, 0.08, 0.55),
        (0.13, 410.0, 980.0, 0.075, 0.50),
        (0.21, 310.0, 740.0, 0.085, 0.42),
        (0.29, 480.0, 1_120.0, 0.07, 0.35),
    ];
    for &(start, f0, f1, dur, amp) in &specs {
        let s0 = (start * RATE as f32) as usize;
        let count = (dur * RATE as f32) as usize;
        let mut phase = 0.0_f32;
        for j in 0..count {
            if s0 + j >= len {
                break;
            }
            let t = j as f32 / RATE as f32;
            let u = t / dur;
            let f = f0 + (f1 - f0) * u.powf(1.6);
            phase = (phase + TAU * f / RATE as f32) % TAU;
            out[s0 + j] += phase.sin() * env_ad(t, 0.003, dur * 0.45) * amp;
        }
    }
    finish(out, 0.58)
}

/// Metallic shield-disable spark ring (`ShieldDisableSparkTracker`).
fn synth_shield_sparks() -> Arc<Vec<f32>> {
    let duration = 0.36_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new(0x5A1E_1DB2);
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let clang = ((TAU * 940.0 * t).sin() * 0.45
            + (TAU * 1_610.0 * t).sin() * 0.32
            + (TAU * 2_890.0 * t).sin() * 0.23)
            * env_ad(t, 0.002, 0.16);
        let fizz = rng.next_f32() * (TAU * 3_400.0 * t).sin() * env_ad(t, 0.004, 0.09) * 0.40;
        out.push(clang + fizz);
    }
    finish(out, 0.62)
}

/// Crisp melee hit spark / sweep transient.
fn synth_hit_spark() -> Arc<Vec<f32>> {
    let duration = 0.14_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new(0xFA57_50A2);
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let ping = ((TAU * 2_180.0 * t).sin() * 0.6 + (TAU * 3_540.0 * t).sin() * 0.4)
            * env_ad(t, 0.0015, 0.055);
        let snap = rng.next_f32() * env_ad(t, 0.001, 0.018) * 0.55;
        out.push(ping + snap);
    }
    finish(out, 0.48)
}

/// Tactile block-place spring thud (`PlaceAnimator`).
fn synth_place_pop(base_hz: f32, bright: f32) -> Arc<Vec<f32>> {
    let duration = 0.11_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut phase = 0.0_f32;
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let u = t / duration;
        let f = base_hz * (0.78 + 0.36 * (1.0 - (1.0 - u).powi(2)));
        phase = (phase + TAU * f / RATE as f32) % TAU;
        let overtone = (phase * 2.4).sin() * bright * env_ad(t, 0.002, 0.032);
        out.push((phase.sin() * env_ad(t, 0.003, 0.048) + overtone) * 0.8);
    }
    finish(out, 0.36)
}

/// Explosion sub-bass punch (`ExplosionVisuals`).
fn synth_explosion_sub() -> Arc<Vec<f32>> {
    let duration = 0.55_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut phase = 0.0_f32;
    let mut rng = Rng::new(0xB00A_50B1);
    let mut lp = 0.0_f32;
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let f = 36.0 + 78.0 * (-t * 9.5).exp();
        phase = (phase + TAU * f / RATE as f32) % TAU;
        lp = lp * 0.92 + rng.next_f32() * 0.08;
        let rumble = (phase.sin() * 0.72 + lp * 0.55) * env_ad(t, 0.006, 0.24);
        out.push(rumble);
    }
    finish(out, 0.66)
}

/// UI spring open (`ScreenPopups`), button tap (`WidgetPress`), hotbar glide tick, pickup chime.
fn synth_ui_tone(f0: f32, f1: f32, duration: f32, peak: f32) -> Arc<Vec<f32>> {
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut phase = 0.0_f32;
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let u = (t / duration).clamp(0.0, 1.0);
        let f = f0 + (f1 - f0) * (1.0 - (1.0 - u).powi(2));
        phase = (phase + TAU * f / RATE as f32) % TAU;
        out.push(phase.sin() * env_ad(t, 0.002, duration * 0.42));
    }
    finish(out, peak)
}

fn bank() -> &'static SoundBank {
    BANK.get_or_init(|| {
        let mut cues = HashMap::with_capacity(20);
        cues.insert("bubble_pop_soft", synth_bubble_pop(380.0, 960.0, 0.075, 0.42));
        cues.insert("bubble_pop_deep", synth_bubble_pop(250.0, 640.0, 0.095, 0.46));
        cues.insert("container_bubbles", synth_container_bubbles());
        cues.insert("shield_sparks", synth_shield_sparks());
        cues.insert("hit_spark", synth_hit_spark());
        cues.insert("place_wood", synth_place_pop(165.0, 0.18));
        cues.insert("place_stone", synth_place_pop(135.0, 0.28));
        cues.insert("place_metal", synth_place_pop(310.0, 0.55));
        cues.insert("place_crystal", synth_place_pop(620.0, 0.72));
        cues.insert("place_soft", synth_place_pop(115.0, 0.08));
        cues.insert("explosion_sub", synth_explosion_sub());
        cues.insert("ui_popup_open", synth_ui_tone(310.0, 520.0, 0.065, 0.24));
        cues.insert("ui_press", synth_ui_tone(640.0, 420.0, 0.032, 0.20));
        cues.insert("hotbar_glide", synth_ui_tone(480.0, 560.0, 0.024, 0.13));
        cues.insert("pickup_chime", synth_ui_tone(740.0, 1_110.0, 0.075, 0.22));
        cues.insert("low_hp_beat", synth_place_pop(64.0, 0.04));
        SoundBank { cues }
    })
}

pub(super) fn play_ui(game: &mut Game<'_>, cue: &str, gain: f32, pitch: f32) {
    if gain <= 0.001 {
        return;
    }
    if let Some(samples) = bank().cues.get(cue) {
        game.audio
            .play_samples_ex(samples.clone(), RATE, gain, pitch, None);
    }
}

pub(super) fn play_spatial(
    game: &mut Game<'_>,
    cue: &str,
    at: [f64; 3],
    range: f32,
    gain: f32,
    pitch: f32,
) {
    if gain <= 0.001 {
        return;
    }
    if let Some(samples) = bank().cues.get(cue) {
        game.audio
            .play_samples_ex(samples.clone(), RATE, gain, pitch, Some((at, range)));
    }
}

pub(super) fn play_bubble_pop(game: &mut Game<'_>, at: [f64; 3], deep: bool, gain: f32, seed: u64) {
    if gain <= 0.001 {
        return;
    }
    let pitch = 0.85 + ((seed & 0xFF) as f32 / 255.0) * 0.30;
    let cue = if deep {
        "bubble_pop_deep"
    } else {
        "bubble_pop_soft"
    };
    play_spatial(game, cue, at, 16.0, 0.38 * gain, pitch);
    game.audio.play_unshared(
        "minecraft:block.bubble_column.bubble_pop",
        Some(at),
        (0.24 * gain).min(1.0),
        pitch,
    );
}

pub(super) fn play_underwater_container(game: &mut Game<'_>, at: [f64; 3], gain: f32) {
    if gain <= 0.001 {
        return;
    }
    play_spatial(game, "container_bubbles", at, 16.0, 0.62 * gain, 1.0);
    game.audio.play_unshared(
        "minecraft:block.bubble_column.whirlpool_ambient",
        Some(at),
        (0.35 * gain).min(1.0),
        1.18,
    );
}

pub(super) fn play_material_place(
    game: &mut Game<'_>,
    pos: [i32; 3],
    state: BlockStateId,
    gain: f32,
) {
    if gain <= 0.001 {
        return;
    }
    let name = &game.res.facts().get(state).name;
    let mat = MaterialKind::classify(name);
    let (cue, pitch) = match mat {
        MaterialKind::Wood => ("place_wood", 1.0),
        MaterialKind::Stone | MaterialKind::Nether => ("place_stone", 0.96),
        MaterialKind::Metal | MaterialKind::Copper => ("place_metal", 1.05),
        MaterialKind::Crystal | MaterialKind::Glass => ("place_crystal", 1.08),
        MaterialKind::Cloth | MaterialKind::Foliage | MaterialKind::Sand | MaterialKind::Mud
        | MaterialKind::Snow => ("place_soft", 1.02),
    };
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    play_spatial(game, cue, at, 14.0, 0.36 * gain, pitch);
}

pub(super) fn block_submerged(game: &Game<'_>, at: [f64; 3]) -> bool {
    let [x, y, z] = [
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
    ];
    for dy in [0, 1] {
        let st = game.world.block(x, y + dy, z);
        if game.res.facts().get(st).fluid == Fluid::Water {
            return true;
        }
    }
    false
}
