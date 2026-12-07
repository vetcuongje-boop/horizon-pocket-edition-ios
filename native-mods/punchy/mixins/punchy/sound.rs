// Procedural 44.1 kHz physical-modeled sound bank for Punchy 3.1b:
// - All 21 authored timeline `sound_effects` cues (`AnimationSoundCursor` / `SoundCursor`)
// - Weapon, tool, bow, crossbow, shield, equip, and inspect Foley layers
use super::Game;
use punchy_engine::actions::{ItemKind, Operation};
use std::{
    collections::HashMap,
    f32::consts::TAU,
    sync::{Arc, OnceLock},
};

const RATE: u32 = 44_100;

struct Bank {
    cues: HashMap<&'static str, Arc<Vec<f32>>>,
}

static BANK: OnceLock<Bank> = OnceLock::new();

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
        let u = (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / ((1u64 << 24) as f32);
        u * 2.0 - 1.0
    }
}

#[derive(Clone, Copy, Default)]
struct Svf {
    low: f32,
    band: f32,
}

impl Svf {
    fn step(&mut self, input: f32, cutoff_hz: f32, q: f32) -> (f32, f32, f32) {
        let f = (2.0 * ( std::f32::consts::PI * cutoff_hz.clamp(40.0, 16_000.0) / RATE as f32 ).sin())
            .clamp(0.002, 0.85);
        let damp = (1.0 / q.max(0.5)).clamp(0.05, 1.9);
        self.low += f * self.band;
        let high = input - self.low - damp * self.band;
        self.band += f * high;
        (self.low, self.band, high)
    }
}

fn env_ad(t: f32, attack: f32, decay: f32) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    if t < attack {
        let u = (t / attack.max(1e-4)).clamp(0.0, 1.0);
        0.5 - 0.5 * (u * std::f32::consts::PI).cos()
    } else {
        (-(t - attack) / decay.max(1e-4)).exp()
    }
}

fn finish(mut samples: Vec<f32>, peak_target: f32) -> Arc<Vec<f32>> {
    let fade = ((RATE as f32 * 0.004) as usize).min(samples.len() / 4).max(1);
    for i in 0..fade {
        let w = i as f32 / fade as f32;
        samples[i] *= w;
        let back = samples.len() - 1 - i;
        samples[back] *= w;
    }
    let peak = samples
        .iter()
        .fold(0.0_f32, |acc, &v| acc.max(v.abs()))
        .max(1e-4);
    let scale = peak_target / peak;
    for s in &mut samples {
        *s = (*s * scale).tanh();
    }
    Arc::new(samples)
}

/// Cloth / sleeve movement swish (`move1`, `move2`, `move3`, `move4`, `move32`).
fn synth_cloth_move(seed: u64, duration: f32, f0: f32, f1: f32, q: f32, peak: f32) -> Arc<Vec<f32>> {
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new(seed);
    let mut svf1 = Svf::default();
    let mut svf2 = Svf::default();
    let mut pink = 0.0_f32;
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let u = t / duration;
        let white = rng.next_f32();
        pink = pink * 0.84 + white * 0.16;
        let freq = f0 + (f1 - f0) * (u * std::f32::consts::PI).sin();
        let (_, bp1, _) = svf1.step(white * 0.65 + pink * 0.85, freq, q);
        let (lp2, bp2, _) = svf2.step(pink, freq * 0.48, 1.1);
        let env = env_ad(t, duration * 0.24, duration * 0.42);
        let ripple = 0.82 + 0.18 * (TAU * 26.0 * t).sin();
        out.push((bp1 * 0.72 + bp2 * 0.35 + lp2 * 0.18) * env * ripple);
    }
    finish(out, peak)
}

/// Fast weapon / blade spin or slash (`firstspinv2`, `spin2`, `lastspinv2`, `sword-attack2`).
fn synth_blade_spin(
    seed: u64,
    duration: f32,
    whoosh_f0: f32,
    whoosh_f1: f32,
    metal_hz: f32,
    metal_mix: f32,
    peak: f32,
) -> Arc<Vec<f32>> {
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new(seed);
    let mut svf = Svf::default();
    let mut phase1 = 0.0_f32;
    let mut phase2 = 0.0_f32;
    let mut phase3 = 0.0_f32;
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let u = (t / duration).clamp(0.0, 1.0);
        let sweep = whoosh_f0 + (whoosh_f1 - whoosh_f0) * (u.powf(0.75));
        let (_, bp, hp) = svf.step(rng.next_f32(), sweep, 2.4);
        let whoosh = (bp * 0.85 + hp * 0.18) * env_ad(t, duration * 0.28, duration * 0.36);

        let glide = 1.0 - 0.06 * u;
        phase1 = (phase1 + TAU * metal_hz * glide / RATE as f32) % TAU;
        phase2 = (phase2 + TAU * metal_hz * 2.71 * glide / RATE as f32) % TAU;
        phase3 = (phase3 + TAU * metal_hz * 4.13 / RATE as f32) % TAU;
        let ring = (phase1.sin() * 0.55 + phase2.sin() * 0.30 + phase3.sin() * 0.15)
            * env_ad(t, 0.003, duration * 0.55);
        out.push(whoosh + ring * metal_mix);
    }
    finish(out, peak)
}

/// Bow draw (`load_bow`): taut string tension + wooden stave creak grains.
fn synth_bow_load() -> Arc<Vec<f32>> {
    let duration = 0.34_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new(0xB077_10AD);
    let mut svf = Svf::default();
    let mut phase = 0.0_f32;
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let u = t / duration;
        let creak_rate = 34.0 + 28.0 * u;
        let grain = ((TAU * creak_rate * t).sin().max(0.0)).powi(3);
        let wood_hz = 290.0 + 220.0 * u;
        phase = (phase + TAU * wood_hz / RATE as f32) % TAU;
        let (_, fiber, _) = svf.step(rng.next_f32(), 950.0 + 900.0 * u, 3.0);
        let env = env_ad(t, 0.04, 0.22);
        out.push((phase.sin() * grain * 0.55 + fiber * 0.45) * env);
    }
    finish(out, 0.58)
}

/// Pickaxe / mining rock strike (`hitrockv2`): transient stone snap + mineral body knock.
fn synth_hit_rock() -> Arc<Vec<f32>> {
    let duration = 0.19_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new(0x510E_40C4);
    let mut svf = Svf::default();
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let crack = rng.next_f32() * (-t / 0.009).exp();
        let (_, grit, _) = svf.step(rng.next_f32(), 1_850.0, 2.2);
        let body = (TAU * (168.0 * (-t * 9.0).exp() + 92.0) * t).sin() * (-t / 0.048).exp();
        let clink = (TAU * 2_420.0 * t).sin() * (-t / 0.022).exp() * 0.28;
        out.push(crack * 0.65 + grit * (-t / 0.035).exp() * 0.45 + body * 0.65 + clink);
    }
    finish(out, 0.68)
}

/// Crystalline gem shimmer (`diamond`).
fn synth_diamond() -> Arc<Vec<f32>> {
    let duration = 0.46_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let fm = (TAU * 3_760.0 * t).sin() * 1.4 * (-t / 0.14).exp();
        let c1 = (TAU * 1_880.0 * t + fm).sin() * env_ad(t, 0.002, 0.24);
        let c2 = (TAU * 2_820.0 * t).sin() * env_ad((t - 0.035).max(0.0), 0.002, 0.22)
            * if t >= 0.035 { 0.65 } else { 0.0 };
        let c3 = (TAU * 3_760.0 * t).sin() * env_ad((t - 0.07).max(0.0), 0.002, 0.18)
            * if t >= 0.07 { 0.45 } else { 0.0 };
        out.push(c1 * 0.55 + c2 * 0.45 + c3 * 0.35);
    }
    finish(out, 0.55)
}

/// Cake & Gift special inspect cues.
fn synth_pop(freq0: f32, freq1: f32, duration: f32, noise_mix: f32, peak: f32) -> Arc<Vec<f32>> {
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new((freq0 as u64).wrapping_mul(0x9E37_79B9) ^ (freq1 as u64));
    let mut svf = Svf::default();
    let mut phase = 0.0_f32;
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let u = (t / duration).clamp(0.0, 1.0);
        let f = freq0 + (freq1 - freq0) * u;
        phase = (phase + TAU * f / RATE as f32) % TAU;
        let (_, bp, _) = svf.step(rng.next_f32(), 1_400.0 + 800.0 * (1.0 - u), 1.8);
        let env = env_ad(t, 0.004, duration * 0.45);
        out.push((phase.sin() * (1.0 - noise_mix) + bp * noise_mix) * env);
    }
    finish(out, peak)
}

fn synth_ignite() -> Arc<Vec<f32>> {
    let duration = 0.24_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new(0xCA4E_F12E);
    let mut svf = Svf::default();
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let strike = if t < 0.035 {
            rng.next_f32() * env_ad(t, 0.003, 0.018) * 1.1
        } else {
            0.0
        };
        let (_, sizzle, hp) = svf.step(rng.next_f32(), 3_200.0 - 1_100.0 * (t / duration), 1.6);
        let flare = (sizzle * 0.7 + hp * 0.3) * env_ad((t - 0.02).max(0.0), 0.015, 0.13);
        out.push(strike + flare);
    }
    finish(out, 0.56)
}

fn synth_blow() -> Arc<Vec<f32>> {
    let duration = 0.28_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new(0xCA4E_B107);
    let mut svf = Svf::default();
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let (lp, bp, _) = svf.step(rng.next_f32(), 620.0 - 220.0 * (t / duration), 1.4);
        out.push((bp * 0.75 + lp * 0.35) * env_ad(t, 0.035, 0.14));
    }
    finish(out, 0.52)
}

fn synth_chord(notes: &[f32], spacing: f32, duration: f32, peak: f32) -> Arc<Vec<f32>> {
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let mut s = 0.0_f32;
        for (idx, &hz) in notes.iter().enumerate() {
            let dt = t - idx as f32 * spacing;
            if dt >= 0.0 {
                let tone = (TAU * hz * dt).sin() * 0.7 + (TAU * hz * 2.0 * dt).sin() * 0.3;
                s += tone * env_ad(dt, 0.005, 0.20);
            }
        }
        out.push(s);
    }
    finish(out, peak)
}

/// Heavy blunt / axe / mace swing (`swing_heavy`).
fn synth_heavy_swing(f0: f32, f1: f32, thud_hz: f32) -> Arc<Vec<f32>> {
    let duration = 0.26_f32;
    let len = (duration * RATE as f32) as usize;
    let mut out = Vec::with_capacity(len);
    let mut rng = Rng::new((thud_hz as u64) ^ 0xA8E0_571F);
    let mut svf = Svf::default();
    let mut phase = 0.0_f32;
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let u = t / duration;
        let (lp, bp, _) = svf.step(rng.next_f32(), f0 + (f1 - f0) * u.sqrt(), 1.9);
        phase = (phase + TAU * (thud_hz * (1.0 - 0.35 * u)) / RATE as f32) % TAU;
        let whoosh = (bp * 0.78 + lp * 0.32) * env_ad(t, 0.045, 0.11);
        let sub = phase.sin() * env_ad(t, 0.015, 0.085) * 0.42;
        out.push(whoosh + sub);
    }
    finish(out, 0.60)
}

fn bank() -> &'static Bank {
    BANK.get_or_init(|| {
        let mut cues = HashMap::with_capacity(36);
        // 1. All 21 authored timeline `sound_effects` IDs in Punchy 3.1b `animations.json`:
        cues.insert("move1", synth_cloth_move(0x101, 0.16, 480.0, 920.0, 1.5, 0.42));
        cues.insert("move2", synth_cloth_move(0x102, 0.18, 420.0, 780.0, 1.4, 0.42));
        cues.insert("move3", synth_cloth_move(0x103, 0.20, 540.0, 1_080.0, 1.7, 0.44));
        cues.insert("move4", synth_cloth_move(0x104, 0.15, 620.0, 1_180.0, 1.8, 0.40));
        cues.insert("move32", synth_cloth_move(0x132, 0.22, 390.0, 860.0, 1.5, 0.45));

        cues.insert(
            "firstspinv2",
            synth_blade_spin(0x201, 0.22, 650.0, 2_100.0, 1_320.0, 0.26, 0.56),
        );
        cues.insert(
            "spin2",
            synth_blade_spin(0x202, 0.20, 780.0, 2_450.0, 1_560.0, 0.22, 0.54),
        );
        cues.insert(
            "lastspinv2",
            synth_blade_spin(0x203, 0.25, 920.0, 1_420.0, 1_740.0, 0.34, 0.58),
        );
        cues.insert(
            "sword-attack2",
            synth_blade_spin(0x204, 0.21, 560.0, 2_600.0, 1_180.0, 0.30, 0.62),
        );

        cues.insert("load_bow", synth_bow_load());
        cues.insert("hitrockv2", synth_hit_rock());
        cues.insert("diamond", synth_diamond());

        cues.insert(
            "punchy_cake_candle",
            synth_pop(320.0, 520.0, 0.09, 0.35, 0.44),
        );
        cues.insert("punchy_cake_ignite", synth_ignite());
        cues.insert("punchy_cake_blow", synth_blow());
        cues.insert(
            "punchy_cake_cheer",
            synth_chord(&[523.25, 659.25, 783.99, 1046.5], 0.055, 0.52, 0.54),
        );

        cues.insert("punchy_gift_hop", synth_pop(190.0, 360.0, 0.13, 0.25, 0.48));
        cues.insert("punchy_gift_lid", synth_pop(280.0, 690.0, 0.14, 0.30, 0.52));
        cues.insert("punchy_gift_drop", synth_pop(220.0, 95.0, 0.16, 0.40, 0.50));
        cues.insert(
            "punchy_gift_note",
            synth_cloth_move(0x701, 0.17, 1_100.0, 2_400.0, 2.0, 0.42),
        );
        cues.insert(
            "punchy_gift_reveal",
            synth_chord(&[587.33, 739.99, 880.0, 1174.66, 1479.98], 0.048, 0.58, 0.56),
        );

        // 2. Procedural Foley cues for non-annotated clips across all 223 animations:
        cues.insert(
            "foley_equip_blade",
            synth_blade_spin(0x301, 0.17, 500.0, 1_500.0, 1_480.0, 0.32, 0.38),
        );
        cues.insert(
            "foley_equip_heavy",
            synth_heavy_swing(260.0, 680.0, 128.0),
        );
        cues.insert(
            "foley_equip_cloth",
            synth_cloth_move(0x303, 0.14, 440.0, 880.0, 1.4, 0.34),
        );
        cues.insert(
            "foley_swing_sword",
            synth_blade_spin(0x304, 0.19, 540.0, 2_350.0, 1_240.0, 0.22, 0.48),
        );
        cues.insert(
            "foley_swing_heavy",
            synth_heavy_swing(220.0, 820.0, 108.0),
        );
        cues.insert(
            "foley_swing_spear",
            synth_blade_spin(0x306, 0.16, 860.0, 3_100.0, 980.0, 0.14, 0.46),
        );
        cues.insert(
            "foley_swing_fist",
            synth_heavy_swing(320.0, 980.0, 145.0),
        );
        cues.insert(
            "foley_inspect",
            synth_cloth_move(0x308, 0.19, 520.0, 1_120.0, 1.6, 0.38),
        );
        cues.insert(
            "foley_shield",
            synth_pop(185.0, 120.0, 0.13, 0.45, 0.44),
        );

        Bank { cues }
    })
}

pub(super) fn play_cue(game: &mut Game<'_>, cue: &str, volume: f32, pitch: f32) {
    if volume <= 0.001 {
        return;
    }
    let key = cue
        .rsplit(':')
        .next()
        .unwrap_or(cue)
        .trim_start_matches("sounds/")
        .trim_end_matches(".ogg");
    if let Some(samples) = bank().cues.get(key) {
        game.audio
            .play_samples_ex(samples.clone(), RATE, volume, pitch, None);
    } else if let Some(samples) = bank().cues.get("move1") {
        game.audio
            .play_samples_ex(samples.clone(), RATE, volume * 0.75, pitch, None);
    }
}

/// Action Foley layer when a clip starts (`Operation::Play`) and does not already define an
/// authored `sound_effects` cue at `t == 0`.
pub(super) fn play_transition_foley(
    game: &mut Game<'_>,
    op: &Operation,
    item_id: &str,
    item_kind: ItemKind,
    has_initial_authored_cue: bool,
    gain: f32,
    tick: i64,
) {
    if gain <= 0.001 || has_initial_authored_cue {
        return;
    }
    let Operation::Play(play) = op else {
        return;
    };
    let name = play.clip.name.as_str();
    let jitter = 0.94 + (((tick as u64).wrapping_mul(0x9E37_79B9) & 0xFF) as f32 / 255.0) * 0.12;
    let path = item_id.rsplit(':').next().unwrap_or(item_id);

    if name.contains("inspect") {
        play_cue(game, "foley_inspect", 0.55 * gain, jitter);
        if path.contains("diamond") || path.contains("amethyst") || path.contains("emerald") {
            play_cue(game, "diamond", 0.35 * gain, jitter * 1.05);
        }
        return;
    }
    if name.contains("equip") || name.contains("switch") || name.contains("take") {
        let (cue, vol) = if path.ends_with("_sword") || path == "shears" {
            ("foley_equip_blade", 0.42)
        } else if path.ends_with("_axe")
            || path == "mace"
            || path == "trident"
            || path.ends_with("_pickaxe")
        {
            ("foley_equip_heavy", 0.38)
        } else {
            ("foley_equip_cloth", 0.32)
        };
        play_cue(game, cue, vol * gain, jitter);
        return;
    }
    if name.contains("shield") {
        play_cue(game, "foley_shield", 0.48 * gain, jitter);
        return;
    }
    if name.contains("bow") && !name.contains("shot") && !name.contains("release") {
        play_cue(game, "load_bow", 0.46 * gain, jitter);
        return;
    }
    if name.contains("attack")
        || name.contains("swing")
        || name.contains("combo")
        || name.contains("crit")
        || name.contains("punch")
        || name.contains("stab")
    {
        let crit_boost = if name.contains("crit") { 1.18 } else { 1.0 };
        let (cue, vol, pitch_mul) = if path == "mace" || path.ends_with("_axe") || path.ends_with("_hammer") {
            ("foley_swing_heavy", 0.56, 0.90)
        } else if path == "trident" || path.contains("spear") || name.contains("stab") {
            ("foley_swing_spear", 0.52, 1.06)
        } else if path.ends_with("_sword") || matches!(item_kind, ItemKind::Sword) {
            ("foley_swing_sword", 0.54, 1.0)
        } else {
            ("foley_swing_fist", 0.44, 1.04)
        };
        play_cue(game, cue, vol * crit_boost * gain, jitter * pitch_mul);
    }
}
