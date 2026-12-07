// Clean-room Rust 3D world animations, combat visuals, water/ambient Visuality FX,
// PlaceAnimator, ProjectileTumble, HitFlash, ExplosionVisuals & camera shake for VCraft Reborn.
use super::Game;
use glam::{DVec3, Mat4, Quat, Vec3};
use horizon_assets::item_model::DisplayContext;
use horizon_client::{
    blocks::{Fluid, RenderShape},
    items::ItemStack,
    mesher::Vertex,
    particles::{ParticleOptions, ParticleType},
    projectiles::{Projectile, ProjectileKind},
};
use horizon_world::registry::BlockStateId;
use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
    time::Instant,
};

const MAX_PLACES: usize = 64;
const PLACE_RANGE_SQ: f64 = 1024.0;
const MAX_RINGS: usize = 96;
const MAX_SLASHES: usize = 24;
const MAX_SPARKS: usize = 192;
const MAX_LIGHTS: usize = 12;

#[derive(Clone, Copy)]
struct PlacedBlock {
    pos: [i32; 3],
    state: BlockStateId,
    tint: Option<u32>,
    age: f32,
    duration: f32,
    axis: Vec3,
}

/// Horizontal water ripple (`BubblePops` / `WaterCircle`), explosion blast shockwave, or shield ring.
#[derive(Clone, Copy)]
struct RingFx {
    pos: DVec3,
    normal_up: bool,
    yaw: f32,
    pitch: f32,
    r0: f32,
    r1: f32,
    thickness: f32,
    color: [u8; 4],
    age: f32,
    life: f32,
}

/// 3D combat `SweepSlash` crescent arc ribbon.
#[derive(Clone, Copy)]
struct SlashFx {
    pos: DVec3,
    yaw: f32,
    pitch: f32,
    tilt: f32,
    radius: f32,
    color: [u8; 4],
    age: f32,
    life: f32,
}

/// 3D `HitSparks` / `BloodKill` / `Explosion` flying streak or droplet.
#[derive(Clone, Copy)]
struct Spark3d {
    pos: DVec3,
    vel: DVec3,
    gravity: f64,
    drag: f64,
    size: f32,
    stretch: f32,
    color: [u8; 4],
    age: f32,
    life: f32,
    bounce: bool,
}

#[derive(Clone, Copy)]
struct FlashLight {
    pos: [f64; 3],
    rgb: u32,
    radius: f32,
    intensity: f32,
    age: f32,
    life: f32,
}

struct WorldState {
    places: Vec<PlacedBlock>,
    rings: Vec<RingFx>,
    slashes: Vec<SlashFx>,
    sparks: Vec<Spark3d>,
    lights: Vec<FlashLight>,
    seen_dead_mobs: Vec<u32>,
    last_frame: Option<Instant>,
    last_hit_flash_at: Option<Instant>,
    shake_trauma: f32,
    shake_time: f32,
    bubble_sound_budget: u8,
    seed: u64,
    white_tex: Option<([f32; 2], u32)>,
}

impl Default for WorldState {
    fn default() -> Self {
        Self {
            places: Vec::new(),
            rings: Vec::new(),
            slashes: Vec::new(),
            sparks: Vec::new(),
            lights: Vec::new(),
            seen_dead_mobs: Vec::new(),
            last_frame: None,
            last_hit_flash_at: None,
            shake_trauma: 0.0,
            shake_time: 0.0,
            bubble_sound_budget: 3,
            seed: 0x7C2A_F72E_B024_2063,
            white_tex: None,
        }
    }
}

thread_local! {
    static WORLD: RefCell<WorldState> = RefCell::new(WorldState::default());
}

fn next_f32(seed: &mut u64) -> f32 {
    let mut x = *seed;
    if x == 0 {
        x = 0x9E37_79B9_7F4A_7C15;
    }
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *seed = x;
    ((x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32) / ((1u64 << 24) as f32)
}

fn rand_range(seed: &mut u64, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * next_f32(seed)
}

fn rgba_le([r, g, b, a]: [u8; 4]) -> u32 {
    u32::from_le_bytes([r, g, b, a])
}

pub(super) fn player_eye(game: &Game<'_>) -> Option<[f64; 3]> {
    let p = game.player.as_ref()?;
    Some([
        p.position.x,
        p.position.y + f64::from(p.dimensions.eye_height),
        p.position.z,
    ])
}

pub(super) fn reset() {
    WORLD.with(|w| *w.borrow_mut() = WorldState::default());
}

fn add_ring(s: &mut WorldState, ring: RingFx) {
    if s.rings.len() >= MAX_RINGS {
        s.rings.remove(0);
    }
    s.rings.push(ring);
}

fn add_spark(s: &mut WorldState, spark: Spark3d) {
    if s.sparks.len() >= MAX_SPARKS {
        s.sparks.remove(0);
    }
    s.sparks.push(spark);
}

fn add_light(s: &mut WorldState, light: FlashLight) {
    if s.lights.len() >= MAX_LIGHTS {
        s.lights.remove(0);
    }
    s.lights.push(light);
}

/// VCraft `PlaceAnimator`: spring-overshoot block placement animation + dust puff + tactile sound.
pub(super) fn on_place_block(game: &mut Game<'_>, pos: [i32; 3], state: BlockStateId) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    let facts = game.res.facts();
    let f = facts.get(state);
    if facts.is_air(state) || f.fluid != Fluid::None {
        return;
    }
    if cfg.sounds {
        super::vcraft_audio::play_material_place(game, pos, state, cfg.sound_gain());
    }
    if !cfg.place_anim || !matches!(f.render_shape, RenderShape::Model) {
        return;
    }
    let Some(player) = game.player.as_ref() else {
        return;
    };
    let center = DVec3::new(
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    );
    let dist_sq = (center.x - player.position.x).powi(2)
        + (center.y - player.position.y).powi(2)
        + (center.z - player.position.z).powi(2);
    if dist_sq > PLACE_RANGE_SQ {
        return;
    }
    let look_dir = (center - DVec3::new(player.position.x, player.position.y + 1.5, player.position.z))
        .as_vec3()
        .try_normalize()
        .unwrap_or(Vec3::Y);
    let axis = if look_dir.y.abs() >= look_dir.x.abs() && look_dir.y.abs() >= look_dir.z.abs() {
        Vec3::new(0.0, look_dir.y.signum(), 0.0)
    } else if look_dir.x.abs() >= look_dir.z.abs() {
        Vec3::new(look_dir.x.signum(), 0.0, 0.0)
    } else {
        Vec3::new(0.0, 0.0, look_dir.z.signum())
    };
    let tint = game.particle_sprite(state, pos).map(|(_, t)| t);
    WORLD.with(|w| {
        let mut s = w.borrow_mut();
        s.places.retain(|p| p.pos != pos);
        if s.places.len() >= MAX_PLACES {
            s.places.remove(0);
        }
        s.places.push(PlacedBlock {
            pos,
            state,
            tint,
            age: 0.0,
            duration: 0.28,
            axis,
        });
    });
    for i in 0..4 {
        let ang = (i as f64) * std::f64::consts::FRAC_PI_2 + 0.4;
        let p = [
            center.x + ang.cos() * 0.52,
            f64::from(pos[1]) + 0.06,
            center.z + ang.sin() * 0.52,
        ];
        let v = [ang.cos() * 0.03, 0.015, ang.sin() * 0.03];
        game.particles
            .add(&ParticleOptions::simple(ParticleType::Poof), p, v);
    }
}

/// VCraft `ProjectileTumble` + velocity streak (`thrown_item_geometry` hook).
pub(super) fn thrown_projectile_geometry(
    game: &Game<'_>,
    a: &Projectile,
    alpha: f64,
    at: [f64; 3],
    c: Vec3,
    packed: u32,
    out: &mut Vec<Vertex>,
) -> Option<bool> {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !cfg.projectile_tumble || !game.native_on(super::vcraft::ID) {
        return None;
    }
    if let ProjectileKind::Thrown(t) = &a.kind
        && super::native_entity_renderers::thrown_renderer(t).is_some()
    {
        return None;
    }
    let stack = match &a.kind {
        ProjectileKind::Snowball => ItemStack::new("minecraft:snowball", 1),
        ProjectileKind::Egg => ItemStack::new("minecraft:egg", 1),
        ProjectileKind::EnderPearl => ItemStack::new("minecraft:ender_pearl", 1),
        ProjectileKind::Potion(s, _) => (**s).clone(),
        ProjectileKind::ExperienceBottle => ItemStack::new("minecraft:experience_bottle", 1),
        ProjectileKind::Thrown(t) => ItemStack::new(t.item, 1),
        _ => return None,
    };
    let partial = alpha as f32;
    let t = a.age as f32 + partial;
    let vx = a.velocity.x as f32;
    let vy = a.velocity.y as f32;
    let vz = a.velocity.z as f32;
    let speed = (vx * vx + vy * vy + vz * vz).sqrt();
    let yaw = if vx.abs() + vz.abs() > 1e-4 {
        vx.atan2(vz)
    } else {
        (a.previous_yaw + partial * (a.yaw - a.previous_yaw)).to_radians()
    };
    let spin_rate = if a.stuck { 0.0 } else { 15.5 + speed * 8.0 };
    let tumble_pitch = t * spin_rate + (a.id as f32) * 1.37;
    let tumble_roll = (t * 6.2 + (a.id as f32) * 0.73).sin() * 0.42;
    let rot = Quat::from_rotation_y(yaw)
        * Quat::from_rotation_x(tumble_pitch)
        * Quat::from_rotation_z(tumble_roll);
    let scale = match &a.kind {
        ProjectileKind::Potion(_, _) | ProjectileKind::ExperienceBottle => 0.85,
        _ => 0.78,
    };
    let owner = super::item_draw::owner_at(at, 0.0, a.kind.id());
    let state = game.resolve_item(&stack, DisplayContext::Fixed, Some(&owner), a.id as i32);
    let pose = Mat4::from_translation(c) * Mat4::from_quat(rot) * Mat4::from_scale(Vec3::splat(scale));
    game.submit_item_world(&state, pose, packed, out);
    Some(true)
}

/// VCraft `HitFlash` (`pvp_render_frame` hook): crisp White -> Warm Crimson decay.
pub(super) fn hit_flash_texel(game: &Game<'_>, base: u32) -> u32 {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || cfg.hit_flash == 0 || !game.native_on(super::vcraft::ID) {
        return base;
    }
    let elapsed_ms = WORLD.with(|w| {
        w.borrow()
            .last_hit_flash_at
            .map(|t| t.elapsed().as_secs_f32() * 1000.0)
            .unwrap_or(10_000.0)
    });
    let u = (elapsed_ms / 280.0).clamp(0.0, 1.0);
    let ([r, g, b], opacity) = match cfg.hit_flash {
        // 1: VCraft Crisp (Bright White initial flash -> Warm Crimson)
        1 => {
            if u < 0.32 {
                let k = u / 0.32;
                (
                    [255, (255.0 - 180.0 * k) as u8, (255.0 - 175.0 * k) as u8],
                    0.72 - 0.16 * k,
                )
            } else {
                ([255, 58, 72], 0.46)
            }
        }
        // 2: Pure White Flash
        2 => ([255, 255, 255], 0.68),
        // 3: Neon Cyber Magenta-Cyan
        _ => ([255, 64, 196], 0.58),
    };
    let keep = (255.0 * (1.0 - opacity)).round().clamp(0.0, 255.0) as u8;
    u32::from_le_bytes([r, g, b, keep])
}

/// VCraft `SweepSlash` + `HitSparks` when the player attacks an entity (`pvp_attacked`).
pub(super) fn on_player_attack(game: &mut Game<'_>, id: i32, distance: f64) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    let Some(eye) = player_eye(game) else {
        return;
    };
    let yaw_rad = game.yaw.to_radians();
    let pitch_rad = game.pitch.to_radians();
    let forward = DVec3::new(
        -f64::from(yaw_rad.sin() * pitch_rad.cos()),
        -f64::from(pitch_rad.sin()),
        f64::from(yaw_rad.cos() * pitch_rad.cos()),
    );
    let d = distance.clamp(1.2, 4.5);
    let hit_pos = DVec3::from_array(eye) + forward * d;
    let held_item = game
        .held()
        .map_or("", |s| s.item.as_ref())
        .rsplit(':')
        .next()
        .unwrap_or("");
    let is_blade = held_item.ends_with("_sword")
        || held_item.ends_with("_axe")
        || held_item == "trident"
        || held_item == "mace";

    if cfg.sounds && is_blade {
        super::vcraft_audio::play_spatial(
            game,
            "hit_spark",
            hit_pos.to_array(),
            14.0,
            0.40 * cfg.sound_gain(),
            0.95 + ((id as u32 & 7) as f32) * 0.02,
        );
    }
    if !cfg.combat_fx {
        return;
    }
    WORLD.with(|w| {
        let mut s = w.borrow_mut();
        s.last_hit_flash_at = Some(Instant::now());
        let seed = &mut s.seed;
        if is_blade {
            let slash_color = if held_item.contains("diamond") || held_item.contains("trident") {
                [135, 245, 255, 225]
            } else if held_item.contains("netherite") {
                [255, 165, 110, 230]
            } else if held_item.contains("golden") {
                [255, 230, 105, 230]
            } else {
                [245, 248, 255, 220]
            };
            if s.slashes.len() >= MAX_SLASHES {
                s.slashes.remove(0);
            }
            let tilt = rand_range(seed, -0.55, 0.55);
            s.slashes.push(SlashFx {
                pos: DVec3::from_array(eye) + forward * (d * 0.78),
                yaw: game.yaw,
                pitch: game.pitch,
                tilt,
                radius: 1.05,
                color: slash_color,
                age: 0.0,
                life: 0.19,
            });
        }
        let count = if is_blade { 14 } else { 7 };
        for _ in 0..count {
            let dir = DVec3::new(
                f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
                f64::from(rand_range(&mut s.seed, -0.3, 1.0)),
                f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
            )
            .normalize_or_zero();
            let spd = f64::from(rand_range(&mut s.seed, 3.2, 7.8));
            let warm = rand_range(&mut s.seed, 0.0, 1.0) > 0.35;
            let color = if warm {
                [255, 220, 115, 245]
            } else {
                [255, 252, 235, 255]
            };
            add_spark(
                &mut s,
                Spark3d {
                    pos: hit_pos,
                    vel: dir * spd,
                    gravity: 16.0,
                    drag: 2.2,
                    size: rand_range(&mut s.seed, 0.035, 0.065),
                    stretch: 3.4,
                    color,
                    age: 0.0,
                    life: rand_range(&mut s.seed, 0.22, 0.42),
                    bounce: true,
                },
            );
        }
        add_light(
            &mut s,
            FlashLight {
                pos: hit_pos.to_array(),
                rgb: 0xFFD978,
                radius: 4.5,
                intensity: 0.65,
                age: 0.0,
                life: 0.12,
            },
        );
    });
}

/// Confirmed entity hurt (`pvp_hurt`): `ArmorProtectionSparkle` + `HitFlash` sync + HUD vignette.
pub(super) fn on_entity_hurt(game: &mut Game<'_>, id: i32, own: bool, by_me: Option<bool>) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    if own {
        super::vcraft_hud::on_local_player_hurt(game);
        let armor_pieces = game.armor.iter().flatten().count();
        if cfg.combat_fx && armor_pieces > 0
            && let Some(p) = game.player.as_ref()
        {
            let center = [p.position.x, p.position.y + 1.0, p.position.z];
            for i in 0..(armor_pieces * 2) {
                let a = (i as f64) * 0.9;
                game.particles.add(
                    &ParticleOptions::simple(ParticleType::EnchantedHit),
                    [center[0] + a.cos() * 0.45, center[1], center[2] + a.sin() * 0.45],
                    [a.cos() * 0.12, 0.08, a.sin() * 0.12],
                );
            }
        }
        return;
    }
    if by_me == Some(true) {
        WORLD.with(|w| w.borrow_mut().last_hit_flash_at = Some(Instant::now()));
    }
    if cfg.combat_fx
        && let Some(m) = game.mobs.iter().find(|m| m.id as i32 == id)
    {
        let at = [m.position.x, m.position.y + m.eye_height() * 0.65, m.position.z];
        game.particles.add(
            &ParticleOptions::simple(ParticleType::ElectricSpark),
            at,
            [0.0, 0.06, 0.0],
        );
    }
}

/// VCraft `BloodKillRenderer` / Kill Burst (`0 = Off`, `1 = Golden Sparks`, `2 = Crimson Mist & Drops`).
pub(super) fn spawn_kill_burst(game: &mut Game<'_>, at: [f64; 3]) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || cfg.kill_fx == 0 || !game.native_on(super::vcraft::ID) {
        return;
    }
    let crimson = cfg.kill_fx == 2;
    WORLD.with(|w| {
        let mut s = w.borrow_mut();
        let count = if crimson { 22 } else { 16 };
        for _ in 0..count {
            let dir = DVec3::new(
                f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
                f64::from(rand_range(&mut s.seed, 0.15, 1.15)),
                f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
            )
            .normalize_or_zero();
            let spd = f64::from(rand_range(&mut s.seed, 2.2, 6.2));
            let color = if crimson {
                let shade = rand_range(&mut s.seed, 135.0, 215.0) as u8;
                [shade, 18, 28, 235]
            } else {
                [255, 215, 95, 245]
            };
            add_spark(
                &mut s,
                Spark3d {
                    pos: DVec3::from_array(at),
                    vel: dir * spd,
                    gravity: 18.5,
                    drag: 1.6,
                    size: rand_range(&mut s.seed, 0.045, 0.085),
                    stretch: if crimson { 1.6 } else { 2.8 },
                    color,
                    age: 0.0,
                    life: rand_range(&mut s.seed, 0.45, 0.95),
                    bounce: true,
                },
            );
        }
    });
    let ty = if crimson {
        ParticleType::CrimsonSpore
    } else {
        ParticleType::Glow
    };
    for i in 0..8 {
        let a = (i as f64) * 0.785;
        game.particles.add(
            &ParticleOptions::simple(ty),
            [at[0] + a.cos() * 0.3, at[1], at[2] + a.sin() * 0.3],
            [a.cos() * 0.08, 0.08, a.sin() * 0.08],
        );
    }
}

/// VCraft `ShieldDisableSparkTracker` + `BubblePops` container sound + `ExplosionVisuals` +
/// `BucketEmptyFx` + `FireStarterFx` + `ToolWorkFx` + `ConsumableFx` from client level sounds!
pub(super) fn on_level_sound(game: &mut Game<'_>, name: &str, at: [f64; 3], volume: f32) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    let path = name.strip_prefix("minecraft:").unwrap_or(name);
    let gain = cfg.sound_gain();

    // 1. ShieldDisableSparkTracker (`SOUND_RANGE_SQ = 36.0` around target / 24 blocks from camera)
    if path == "item.shield.break" {
        if cfg.sounds {
            super::vcraft_audio::play_spatial(game, "shield_sparks", at, 20.0, 0.65 * gain, 1.0);
        }
        if cfg.combat_fx {
            WORLD.with(|w| {
                let mut s = w.borrow_mut();
                s.shake_trauma = (s.shake_trauma + 0.38).min(1.0);
                add_ring(
                    &mut s,
                    RingFx {
                        pos: DVec3::new(at[0], at[1] + 0.9, at[2]),
                        normal_up: true,
                        yaw: 0.0,
                        pitch: 0.0,
                        r0: 0.25,
                        r1: 1.85,
                        thickness: 0.14,
                        color: [255, 212, 92, 235],
                        age: 0.0,
                        life: 0.32,
                    },
                );
                for _ in 0..24 {
                    let dir = DVec3::new(
                        f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
                        f64::from(rand_range(&mut s.seed, -0.2, 1.1)),
                        f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
                    )
                    .normalize_or_zero();
                    let spd = f64::from(rand_range(&mut s.seed, 4.0, 9.5));
                    add_spark(
                        &mut s,
                        Spark3d {
                            pos: DVec3::new(at[0], at[1] + 0.9, at[2]),
                            vel: dir * spd,
                            gravity: 17.0,
                            drag: 1.9,
                            size: 0.055,
                            stretch: 3.6,
                            color: [255, 224, 110, 250],
                            age: 0.0,
                            life: rand_range(&mut s.seed, 0.30, 0.58),
                            bounce: true,
                        },
                    );
                }
                add_light(
                    &mut s,
                    FlashLight {
                        pos: [at[0], at[1] + 0.9, at[2]],
                        rgb: 0xFFCC55,
                        radius: 7.0,
                        intensity: 0.95,
                        age: 0.0,
                        life: 0.22,
                    },
                );
            });
            for i in 0..14 {
                let a = (i as f64) * 0.45;
                game.particles.add(
                    &ParticleOptions::simple(ParticleType::ElectricSpark),
                    [at[0], at[1] + 0.9, at[2]],
                    [a.cos() * 0.45, 0.18, a.sin() * 0.45],
                );
            }
        }
        return;
    }

    // 2. ExplosionVisuals (`CLASSIC`, `NEON`, `ANIME`, `PIXEL`) + Underwater Bubble Plume + Shake
    if path.contains("explode") {
        trigger_explosion_fx(game, at, (volume * 1.1).clamp(0.8, 3.2));
        return;
    }

    // 3. Underwater Container BubblePops (`chest`, `barrel`, `ender_chest`, `shulker_box`)
    if cfg.bubble_pops
        && (path.starts_with("block.chest.")
            || path.starts_with("block.barrel.")
            || path.starts_with("block.ender_chest.")
            || path.starts_with("block.shulker_box."))
        && super::vcraft_audio::block_submerged(game, at)
    {
        if cfg.sounds {
            super::vcraft_audio::play_underwater_container(game, at, gain);
        }
        for i in 0..14 {
            let a = (i as f64) * 0.45;
            let p = [
                at[0] + a.cos() * 0.32,
                at[1] + 0.65,
                at[2] + a.sin() * 0.32,
            ];
            game.particles.add(
                &ParticleOptions::simple(ParticleType::BubbleColumnUp),
                p,
                [a.cos() * 0.04, 0.18, a.sin() * 0.04],
            );
            game.particles
                .add(&ParticleOptions::simple(ParticleType::BubblePop), p, [0.0, 0.08, 0.0]);
        }
        WORLD.with(|w| {
            let mut s = w.borrow_mut();
            add_ring(
                &mut s,
                RingFx {
                    pos: DVec3::new(at[0], at[1] + 0.95, at[2]),
                    normal_up: true,
                    yaw: 0.0,
                    pitch: 0.0,
                    r0: 0.2,
                    r1: 1.35,
                    thickness: 0.09,
                    color: [165, 228, 255, 200],
                    age: 0.0,
                    life: 0.48,
                },
            );
        });
        return;
    }

    // 4. FireStarterFx & TntPrimeFx (`flintandsteel`, `firecharge`, `tnt.primed`)
    if cfg.interact_fx
        && (path == "item.flintandsteel.use"
            || path == "item.firecharge.use"
            || path == "entity.tnt.primed")
    {
        WORLD.with(|w| {
            let mut s = w.borrow_mut();
            for _ in 0..12 {
                let dir = DVec3::new(
                    f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
                    f64::from(rand_range(&mut s.seed, 0.2, 1.2)),
                    f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
                )
                .normalize_or_zero();
                add_spark(
                    &mut s,
                    Spark3d {
                        pos: DVec3::from_array(at),
                        vel: dir * f64::from(rand_range(&mut s.seed, 2.0, 5.2)),
                        gravity: 14.0,
                        drag: 2.0,
                        size: 0.04,
                        stretch: 2.6,
                        color: [255, 175, 55, 245],
                        age: 0.0,
                        life: 0.34,
                        bounce: true,
                    },
                );
            }
            add_light(
                &mut s,
                FlashLight {
                    pos: at,
                    rgb: 0xFF9933,
                    radius: 5.5,
                    intensity: 0.85,
                    age: 0.0,
                    life: 0.20,
                },
            );
        });
        for i in 0..6 {
            let a = (i as f64) * 1.047;
            game.particles.add(
                &ParticleOptions::simple(ParticleType::Lava),
                at,
                [a.cos() * 0.08, 0.12, a.sin() * 0.08],
            );
        }
        return;
    }

    // 5. ToolWorkFx (`axe.strip`, `axe.scrape`, `axe.wax_off`, `honeycomb.wax_on`, `shovel.flatten`,
    //    `hoe.till`, `anvil.use`, `grindstone.use`, `smithing_table.use`)
    if cfg.interact_fx
        && (path.starts_with("item.axe.")
            || path == "item.honeycomb.wax_on"
            || path == "item.shovel.flatten"
            || path == "item.hoe.till"
            || path == "block.anvil.use"
            || path == "block.grindstone.use"
            || path == "block.smithing_table.use")
    {
        let metal = path.starts_with("block.");
        let ty = if metal {
            ParticleType::Lava
        } else if path.contains("wax") {
            ParticleType::WaxOn
        } else {
            ParticleType::Scrape
        };
        for i in 0..10 {
            let a = (i as f64) * 0.628;
            game.particles.add(
                &ParticleOptions::simple(ty),
                [at[0], at[1] + 0.35, at[2]],
                [a.cos() * 0.16, 0.12, a.sin() * 0.16],
            );
        }
        if metal && cfg.sounds {
            super::vcraft_audio::play_spatial(game, "hit_spark", at, 14.0, 0.44 * gain, 1.12);
        }
        return;
    }

    // 6. BucketEmptyFx (`item.bucket.empty*`)
    if cfg.interact_fx && path.starts_with("item.bucket.empty") {
        let lava = path.contains("lava");
        let snow = path.contains("snow");
        let ring_color = if lava {
            [255, 128, 32, 225]
        } else if snow {
            [225, 245, 255, 215]
        } else {
            [125, 205, 255, 210]
        };
        WORLD.with(|w| {
            let mut s = w.borrow_mut();
            add_ring(
                &mut s,
                RingFx {
                    pos: DVec3::new(at[0], at[1] + 0.12, at[2]),
                    normal_up: true,
                    yaw: 0.0,
                    pitch: 0.0,
                    r0: 0.18,
                    r1: 1.25,
                    thickness: 0.10,
                    color: ring_color,
                    age: 0.0,
                    life: 0.42,
                },
            );
        });
        let ptype = if lava {
            ParticleType::Lava
        } else if snow {
            ParticleType::Snowflake
        } else {
            ParticleType::Splash
        };
        for i in 0..10 {
            let a = (i as f64) * 0.628;
            game.particles.add(
                &ParticleOptions::simple(ptype),
                [at[0] + a.cos() * 0.25, at[1] + 0.2, at[2] + a.sin() * 0.25],
                [a.cos() * 0.12, 0.14, a.sin() * 0.12],
            );
        }
    }
}

/// VCraft `ExplosionVisuals` (`CLASSIC`, `NEON`, `ANIME`, `PIXEL`) + trauma camera shake.
pub(super) fn trigger_explosion_fx(game: &mut Game<'_>, at: [f64; 3], power: f32) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || cfg.explosion_style == 0 || !game.native_on(super::vcraft::ID) {
        return;
    }
    let gain = cfg.sound_gain();
    if cfg.sounds {
        super::vcraft_audio::play_spatial(game, "explosion_sub", at, 36.0, 0.72 * gain, 1.0);
    }
    let submerged = super::vcraft_audio::block_submerged(game, at);
    let dist = player_eye(game).map_or(8.0, |e| {
        ((e[0] - at[0]).powi(2) + (e[1] - at[1]).powi(2) + (e[2] - at[2]).powi(2)).sqrt() as f32
    });
    let trauma = ((1.0 - dist / 24.0).clamp(0.0, 1.0) * 0.72 * (power / 2.0).clamp(0.5, 1.4))
        .clamp(0.0, 0.95);

    let (primary, secondary, light_hex) = match cfg.explosion_style {
        // 1: CLASSIC (Warm Amber Shockwave + Fiery Embers)
        1 => ([255, 182, 72, 235], [255, 96, 36, 220], 0xFF8C32),
        // 2: NEON (Cyber Cyan-Magenta Dual Shockwaves)
        2 => ([64, 245, 255, 240], [255, 64, 210, 235], 0x40F5FF),
        // 3: ANIME (Crisp White Impact Ring + Crimson/Gold Star Streaks)
        3 => ([255, 252, 240, 250], [255, 72, 92, 240], 0xFFF2CC),
        // 4: PIXEL (Chunky Golden-Orange Retro Burst)
        _ => ([255, 210, 64, 240], [240, 110, 42, 230], 0xFFCC40),
    };

    WORLD.with(|w| {
        let mut s = w.borrow_mut();
        s.shake_trauma = (s.shake_trauma + trauma).min(1.0);
        let radius = (2.6 * power).clamp(2.2, 6.8);
        add_ring(
            &mut s,
            RingFx {
                pos: DVec3::new(at[0], at[1] + 0.15, at[2]),
                normal_up: true,
                yaw: 0.0,
                pitch: 0.0,
                r0: 0.35,
                r1: radius,
                thickness: 0.24,
                color: primary,
                age: 0.0,
                life: 0.46,
            },
        );
        add_ring(
            &mut s,
            RingFx {
                pos: DVec3::new(at[0], at[1] + 0.5, at[2]),
                normal_up: false,
                yaw: 35.0,
                pitch: 25.0,
                r0: 0.25,
                r1: radius * 0.82,
                thickness: 0.18,
                color: secondary,
                age: 0.0,
                life: 0.38,
            },
        );
        for _ in 0..28 {
            let dir = DVec3::new(
                f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
                f64::from(rand_range(&mut s.seed, -0.25, 1.25)),
                f64::from(rand_range(&mut s.seed, -1.0, 1.0)),
            )
            .normalize_or_zero();
            let spd = f64::from(rand_range(&mut s.seed, 5.5, 14.5));
            let c = if next_f32(&mut s.seed) > 0.45 {
                primary
            } else {
                secondary
            };
            add_spark(
                &mut s,
                Spark3d {
                    pos: DVec3::from_array(at),
                    vel: dir * spd,
                    gravity: if submerged { 4.0 } else { 15.0 },
                    drag: if submerged { 4.2 } else { 1.4 },
                    size: if cfg.explosion_style == 4 { 0.11 } else { 0.075 },
                    stretch: if cfg.explosion_style == 4 { 1.0 } else { 3.8 },
                    color: c,
                    age: 0.0,
                    life: rand_range(&mut s.seed, 0.38, 0.85),
                    bounce: true,
                },
            );
        }
        add_light(
            &mut s,
            FlashLight {
                pos: at,
                rgb: light_hex,
                radius: 13.0,
                intensity: 1.0,
                age: 0.0,
                life: 0.35,
            },
        );
    });

    game.particles
        .add(&ParticleOptions::simple(ParticleType::Flash), at, [0.0; 3]);
    if submerged {
        for i in 0..20 {
            let a = (i as f64) * 0.314;
            game.particles.add(
                &ParticleOptions::simple(ParticleType::BubbleColumnUp),
                [at[0] + a.cos() * 0.8, at[1], at[2] + a.sin() * 0.8],
                [a.cos() * 0.22, 0.38, a.sin() * 0.22],
            );
        }
    }
}

/// Client tick: `BubblePops` surface ripples & Minnaert pops + `Visuality` ambient sparkles/rain
/// circles/soul/slime/charge + projectile streaks + mob death burst detection!
pub(super) fn tick(game: &mut Game<'_>) {
    if !game.native_window() {
        return;
    }
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    let Some(player_pos) = game.player.as_ref().map(|p| [p.position.x, p.position.y, p.position.z])
    else {
        return;
    };

    // 1. Detect newly dead mobs on client (`BloodKillRenderer` works in MP & SP!)
    if cfg.kill_fx > 0 {
        let mut newly_dead = Vec::new();
        WORLD.with(|w| {
            let mut s = w.borrow_mut();
            s.seen_dead_mobs
                .retain(|id| game.mobs.iter().any(|m| m.id == *id && !m.removed));
            for m in game.mobs.iter() {
                if !m.removed && !m.alive() && m.death_time <= 2 && !s.seen_dead_mobs.contains(&m.id)
                {
                    s.seen_dead_mobs.push(m.id);
                    newly_dead.push([m.position.x, m.position.y + m.eye_height() * 0.55, m.position.z]);
                }
            }
        });
        for pos in newly_dead {
            spawn_kill_burst(game, pos);
        }
    }

    // 2. Projectile flight streaks (`FlatProjectileSettings::streak`)
    if cfg.projectile_tumble {
        for p in game.creatures.projectiles.iter() {
            if p.stuck || p.age < 1 {
                continue;
            }
            let at = [p.position.x, p.position.y, p.position.z];
            let d2 = (at[0] - player_pos[0]).powi(2)
                + (at[1] - player_pos[1]).powi(2)
                + (at[2] - player_pos[2]).powi(2);
            if d2 > 1024.0 {
                continue;
            }
            let ty = match &p.kind {
                ProjectileKind::EnderPearl => Some(ParticleType::Portal),
                ProjectileKind::ExperienceBottle => Some(ParticleType::Glow),
                ProjectileKind::Potion(_, _) => Some(ParticleType::Witch),
                ProjectileKind::Snowball => Some(ParticleType::Snowflake),
                ProjectileKind::Arrow(_) | ProjectileKind::Trident => Some(ParticleType::Crit),
                _ => None,
            };
            if let Some(ty) = ty
                && (p.age + p.id).is_multiple_of(2)
            {
                game.particles
                    .add(&ParticleOptions::simple(ty), at, [0.0, 0.0, 0.0]);
            }
        }
    }

    // 3. `BubblePops` + `Visuality` (`WaterCircle` rain ripples, `Sparkle`, `Soul`, `Slime`, `Charge`)
    let (rain, thunder) = game.native_weather();
    let gain = cfg.sound_gain();
    let mut bubble_pops_to_play: Vec<([f64; 3], bool, u64)> = Vec::new();
    let mut ambient_particles: Vec<(ParticleType, [f64; 3], [f64; 3])> = Vec::new();

    WORLD.with(|w| {
        let mut s = w.borrow_mut();
        s.bubble_sound_budget = 3;
        let samples = if rain > 0.15 { 7 } else { 4 };
        for _ in 0..samples {
            let rx = player_pos[0] + f64::from(rand_range(&mut s.seed, -12.0, 12.0));
            let ry = player_pos[1] + f64::from(rand_range(&mut s.seed, -5.0, 6.0));
            let rz = player_pos[2] + f64::from(rand_range(&mut s.seed, -12.0, 12.0));
            let [bx, by, bz] = [rx.floor() as i32, ry.floor() as i32, rz.floor() as i32];
            let st = game.world.block(bx, by, bz);
            let facts = game.res.facts();
            if facts.is_air(st) {
                continue;
            }
            let info = facts.get(st);
            let name = info.name.rsplit(':').next().unwrap_or(&info.name);
            let above = game.world.block(bx, by + 1, bz);
            let above_air = facts.is_air(above);

            // Water surface: BubblePops & Rain WaterCircles!
            if info.fluid == Fluid::Water && above_air {
                let is_bubble_col = name == "bubble_column";
                let below_name = &facts.get(game.world.block(bx, by - 1, bz)).name;
                let hot_below = below_name.contains("magma") || below_name.contains("soul_sand");
                if cfg.bubble_pops && (is_bubble_col || hot_below || next_f32(&mut s.seed) < 0.08) {
                    let px = f64::from(bx) + f64::from(rand_range(&mut s.seed, 0.18, 0.82));
                    let py = f64::from(by) + 0.92;
                    let pz = f64::from(bz) + f64::from(rand_range(&mut s.seed, 0.18, 0.82));
                    add_ring(
                        &mut s,
                        RingFx {
                            pos: DVec3::new(px, py, pz),
                            normal_up: true,
                            yaw: 0.0,
                            pitch: 0.0,
                            r0: 0.05,
                            r1: rand_range(&mut s.seed, 0.28, 0.52),
                            thickness: 0.038,
                            color: [185, 235, 255, 195],
                            age: 0.0,
                            life: 0.42,
                        },
                    );
                    ambient_particles.push((ParticleType::BubblePop, [px, py + 0.03, pz], [0.0, 0.04, 0.0]));
                    let d2 = (px - player_pos[0]).powi(2)
                        + (py - player_pos[1]).powi(2)
                        + (pz - player_pos[2]).powi(2);
                    if cfg.sounds && s.bubble_sound_budget > 0 && d2 <= 256.0 {
                        s.bubble_sound_budget -= 1;
                        let seed_val = s.seed;
                        bubble_pops_to_play.push(([px, py, pz], hot_below || is_bubble_col, seed_val));
                    }
                } else if cfg.visuality && rain > 0.15 {
                    let (_, sky) = game.native_light([bx, by + 1, bz]);
                    if sky >= 13 {
                        let px = f64::from(bx) + f64::from(rand_range(&mut s.seed, 0.15, 0.85));
                        let py = f64::from(by) + 0.91;
                        let pz = f64::from(bz) + f64::from(rand_range(&mut s.seed, 0.15, 0.85));
                        add_ring(
                            &mut s,
                            RingFx {
                                pos: DVec3::new(px, py, pz),
                                normal_up: true,
                                yaw: 0.0,
                                pitch: 0.0,
                                r0: 0.04,
                                r1: rand_range(&mut s.seed, 0.32, 0.62),
                                thickness: 0.032,
                                color: [195, 228, 255, 170],
                                age: 0.0,
                                life: 0.48,
                            },
                        );
                    }
                }
                continue;
            }

            if !cfg.visuality {
                continue;
            }
            // Visuality Sparkle: amethyst, diamond, emerald, gold, sea lantern
            if name.contains("amethyst")
                || name.contains("diamond")
                || name.contains("emerald")
                || name.contains("gold_block")
                || name.contains("gold_ore")
            {
                let p = [
                    f64::from(bx) + f64::from(rand_range(&mut s.seed, -0.08, 1.08)),
                    f64::from(by) + f64::from(rand_range(&mut s.seed, 0.05, 1.08)),
                    f64::from(bz) + f64::from(rand_range(&mut s.seed, -0.08, 1.08)),
                ];
                ambient_particles.push((ParticleType::EndRod, p, [0.0, 0.012, 0.0]));
            } else if above_air && (name == "soul_sand" || name == "soul_soil") && next_f32(&mut s.seed) < 0.35 {
                let p = [
                    f64::from(bx) + f64::from(rand_range(&mut s.seed, 0.2, 0.8)),
                    f64::from(by) + 1.05,
                    f64::from(bz) + f64::from(rand_range(&mut s.seed, 0.2, 0.8)),
                ];
                ambient_particles.push((ParticleType::Soul, p, [0.0, 0.025, 0.0]));
            } else if name == "slime_block" && next_f32(&mut s.seed) < 0.45 {
                let p = [
                    f64::from(bx) + f64::from(rand_range(&mut s.seed, 0.1, 0.9)),
                    f64::from(by) + 1.02,
                    f64::from(bz) + f64::from(rand_range(&mut s.seed, 0.1, 0.9)),
                ];
                ambient_particles.push((ParticleType::ItemSlime, p, [0.0, 0.04, 0.0]));
            } else if thunder > 0.2 && (name.contains("copper") || name == "lightning_rod") {
                let p = [
                    f64::from(bx) + 0.5,
                    f64::from(by) + 1.05,
                    f64::from(bz) + 0.5,
                ];
                ambient_particles.push((ParticleType::ElectricSpark, p, [0.0, 0.06, 0.0]));
            }
        }
    });

    for (at, deep, seed_val) in bubble_pops_to_play {
        super::vcraft_audio::play_bubble_pop(game, at, deep, gain, seed_val);
    }
    for (ty, p, v) in ambient_particles {
        game.particles.add(&ParticleOptions::simple(ty), p, v);
    }
}

pub(super) fn camera_shake(game: &Game<'_>, _partial: f32, shake: &mut mod_api::Shake) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    WORLD.with(|w| {
        let s = w.borrow();
        let amount = s.shake_trauma * s.shake_trauma;
        if amount <= 0.001 {
            return;
        }
        let t = s.shake_time;
        shake.pitch += (t * 29.0).sin() * 2.8 * amount;
        shake.yaw += (t * 23.0 + 1.3).cos() * 3.1 * amount;
        shake.roll += (t * 37.0 + 2.7).sin() * 2.2 * amount;
    });
}

pub(super) fn append_lights(game: &Game<'_>, lights: &mut Vec<mod_api::ColoredLight>) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    WORLD.with(|w| {
        let s = w.borrow();
        for l in &s.lights {
            let fade = (1.0 - l.age / l.life.max(1e-3)).clamp(0.0, 1.0);
            if fade > 0.01 {
                lights.push(mod_api::ColoredLight::new(
                    l.pos,
                    l.rgb,
                    l.radius * (0.65 + 0.35 * fade),
                    l.intensity * fade,
                ));
            }
        }
    });
}

fn ensure_white_tex(game: &Game<'_>, s: &mut WorldState) -> Option<([f32; 2], u32)> {
    if let Some(tex) = s.white_tex {
        return Some(tex);
    }
    for block in [
        "minecraft:white_concrete",
        "minecraft:snow_block",
        "minecraft:quartz_block",
    ] {
        if let Some(state) = game.pack.assets.registry.default_state(block) {
            let mut scratch = Vec::new();
            game.block_model_vertices(state, 0, Mat4::IDENTITY, 0x00F0_00F0, false, &mut scratch);
            if scratch.len() >= 4 {
                let uv = [
                    (scratch[0].uv[0] + scratch[2].uv[0]) * 0.5,
                    (scratch[0].uv[1] + scratch[2].uv[1]) * 0.5,
                ];
                let tex = (uv, scratch[0].layer);
                s.white_tex = Some(tex);
                return Some(tex);
            }
        }
    }
    None
}

fn push_quad(
    out: &mut Vec<Vertex>,
    corners: [Vec3; 4],
    uv: [f32; 2],
    layer: u32,
    color: u32,
) {
    let v = |pos: Vec3| Vertex {
        pos: pos.to_array(),
        uv,
        layer,
        color,
        light: 0x00F0_00F0,
        normal: [0, 0, 0, 0],
    };
    out.extend_from_slice(&[
        v(corners[0]),
        v(corners[1]),
        v(corners[2]),
        v(corners[0]),
        v(corners[2]),
        v(corners[3]),
    ]);
}

/// Spring curve matching VCraft's `PlaceAnimator` (`0.18 -> 1.085 -> 1.00`).
fn place_spring(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    1.0 - (-6.2 * u).exp() * (9.5 * u).cos() * 0.82
}

/// 3D world geometry pass (`cart_geometry`): draws `PlaceAnimator` spring-popping blocks,
/// `WaterCircle` / `BubblePop` / `ExplosionVisuals` 3D rings, `SweepSlash` arcs & `HitSparks`!
pub(super) fn draw_world(game: &Game<'_>, camera: DVec3, out: &mut Vec<Vertex>) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        WORLD.with(|w| {
            let mut s = w.borrow_mut();
            s.places.clear();
            s.rings.clear();
            s.slashes.clear();
            s.sparks.clear();
            s.lights.clear();
            s.last_frame = None;
        });
        return;
    }

    WORLD.with(|w| {
        let mut s = w.borrow_mut();
        let now = Instant::now();
        let dt = s
            .last_frame
            .map_or(0.0, |t| now.duration_since(t).as_secs_f32())
            .min(0.1);
        s.last_frame = Some(now);

        if dt > 0.0 {
            s.shake_time += dt;
            s.shake_trauma = (s.shake_trauma - dt * 1.65).max(0.0);
            for p in &mut s.places {
                p.age += dt;
            }
            s.places.retain(|p| p.age < p.duration);

            for r in &mut s.rings {
                r.age += dt;
            }
            s.rings.retain(|r| r.age < r.life);

            for sl in &mut s.slashes {
                sl.age += dt;
            }
            s.slashes.retain(|sl| sl.age < sl.life);

            for l in &mut s.lights {
                l.age += dt;
            }
            s.lights.retain(|l| l.age < l.life);

            let dt64 = f64::from(dt);
            for sp in &mut s.sparks {
                sp.vel.y -= sp.gravity * dt64;
                sp.vel *= (1.0 - sp.drag * dt64).max(0.0);
                let next_pos = sp.pos + sp.vel * dt64;
                if sp.bounce {
                    let [bx, by, bz] = [
                        next_pos.x.floor() as i32,
                        next_pos.y.floor() as i32,
                        next_pos.z.floor() as i32,
                    ];
                    if game.res.facts().get(game.world.block(bx, by, bz)).full_collision {
                        sp.vel.y = (-sp.vel.y * 0.42).max(0.0);
                        sp.vel.x *= 0.65;
                        sp.vel.z *= 0.65;
                    } else {
                        sp.pos = next_pos;
                    }
                } else {
                    sp.pos = next_pos;
                }
                sp.age += dt;
            }
            s.sparks.retain(|sp| sp.age < sp.life);
        }

        // 1. Draw `PlaceAnimator` spring-popping placed blocks
        if cfg.place_anim {
            for p in &s.places {
                let current = game.world.block(p.pos[0], p.pos[1], p.pos[2]);
                if current != p.state {
                    continue;
                }
                let u = (p.age / p.duration).clamp(0.0, 1.0);
                let spring = place_spring(u);
                // Render a crisp 1.002..1.085 spring-popping shell so it visibly pops over the static chunk face without z-fighting!
                let visual_scale = spring.max(1.003);
                let bounce_offset = p.axis * ((1.0 - u) * (1.0 - u) * -0.14);
                let center = DVec3::new(
                    f64::from(p.pos[0]) + 0.5,
                    f64::from(p.pos[1]) + 0.5,
                    f64::from(p.pos[2]) + 0.5,
                );
                let rel = (center - camera).as_vec3() + bounce_offset;
                if rel.length_squared() > 1024.0 {
                    continue;
                }
                let m = Mat4::from_translation(rel)
                    * Mat4::from_scale(Vec3::splat(visual_scale))
                    * Mat4::from_translation(Vec3::splat(-0.5));
                let light = game.world.light(p.pos[0], p.pos[1] + 1, p.pos[2]);
                let packed = (u32::from(light >> 4) * 16) | ((u32::from(light & 15) * 16) << 8);
                let start = out.len();
                game.block_model_vertices(p.state, 0, m, packed, false, out);
                if let Some(tint) = p.tint {
                    let tint = horizon_client::mobs::render::abgr(tint);
                    for vertex in &mut out[start..] {
                        vertex.color = horizon_client::hud_layout::multiply(vertex.color, tint);
                    }
                }
            }
        }

        let Some((uv, layer)) = ensure_white_tex(game, &mut s) else {
            return;
        };

        // 2. Draw 3D `RingFx` (`WaterCircle` ripples, `BubblePop` rings, `ExplosionVisuals` shockwaves)
        let segs = 20_usize;
        for r in &s.rings {
            let rel = (r.pos - camera).as_vec3();
            if rel.length_squared() > 2304.0 {
                continue;
            }
            let u = (r.age / r.life.max(1e-3)).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - u).powi(3);
            let radius = r.r0 + (r.r1 - r.r0) * ease;
            let half_w = r.thickness * (1.0 - 0.55 * u) * 0.5;
            let alpha = ((r.color[3] as f32) * (1.0 - u).powf(1.35)) as u8;
            if alpha < 4 {
                continue;
            }
            let col = rgba_le([r.color[0], r.color[1], r.color[2], alpha]);
            let rot = if r.normal_up {
                Quat::IDENTITY
            } else {
                Quat::from_rotation_y(r.yaw.to_radians())
                    * Quat::from_rotation_x(r.pitch.to_radians())
            };
            for i in 0..segs {
                let a0 = (i as f32 / segs as f32) * TAU;
                let a1 = ((i + 1) as f32 / segs as f32) * TAU;
                let d0 = Vec3::new(a0.cos(), 0.0, a0.sin());
                let d1 = Vec3::new(a1.cos(), 0.0, a1.sin());
                let p0 = rel + rot * (d0 * (radius - half_w));
                let p1 = rel + rot * (d0 * (radius + half_w));
                let p2 = rel + rot * (d1 * (radius + half_w));
                let p3 = rel + rot * (d1 * (radius - half_w));
                push_quad(out, [p0, p1, p2, p3], uv, layer, col);
            }
        }

        // 3. Draw 3D `SweepSlash` crescent ribbons
        let arc_segs = 14_usize;
        for sl in &s.slashes {
            let rel = (sl.pos - camera).as_vec3();
            if rel.length_squared() > 1024.0 {
                continue;
            }
            let u = (sl.age / sl.life.max(1e-3)).clamp(0.0, 1.0);
            let alpha = ((sl.color[3] as f32) * (1.0 - u * u)) as u8;
            if alpha < 4 {
                continue;
            }
            let rot = Quat::from_rotation_y(-sl.yaw.to_radians())
                * Quat::from_rotation_x(-sl.pitch.to_radians())
                * Quat::from_rotation_z(sl.tilt);
            let sweep_start = -PI * 0.42 + u * 0.55;
            let sweep_span = PI * 0.78;
            for i in 0..arc_segs {
                let f0 = i as f32 / arc_segs as f32;
                let f1 = (i + 1) as f32 / arc_segs as f32;
                let taper0 = (f0 * PI).sin();
                let taper1 = (f1 * PI).sin();
                let a0 = sweep_start + f0 * sweep_span;
                let a1 = sweep_start + f1 * sweep_span;
                let w0 = 0.14 * taper0 * (1.0 - 0.4 * u);
                let w1 = 0.14 * taper1 * (1.0 - 0.4 * u);
                let d0 = Vec3::new(a0.sin(), 0.0, -a0.cos());
                let d1 = Vec3::new(a1.sin(), 0.0, -a1.cos());
                let col = rgba_le([
                    sl.color[0],
                    sl.color[1],
                    sl.color[2],
                    ((alpha as f32) * taper0.max(taper1)) as u8,
                ]);
                let p0 = rel + rot * (d0 * (sl.radius - w0));
                let p1 = rel + rot * (d0 * (sl.radius + w0));
                let p2 = rel + rot * (d1 * (sl.radius + w1));
                let p3 = rel + rot * (d1 * (sl.radius - w1));
                push_quad(out, [p0, p1, p2, p3], uv, layer, col);
            }
        }

        // 4. Draw 3D camera-aligned `Spark3d` streaks (`HitSparks`, `ShieldDisable`, `Explosion`, `BloodKill`)
        let cam_forward = {
            let yr = game.yaw.to_radians();
            let pr = game.pitch.to_radians();
            Vec3::new(-yr.sin() * pr.cos(), -pr.sin(), yr.cos() * pr.cos())
        };
        for sp in &s.sparks {
            let rel = (sp.pos - camera).as_vec3();
            if rel.length_squared() > 2304.0 {
                continue;
            }
            let u = (sp.age / sp.life.max(1e-3)).clamp(0.0, 1.0);
            let alpha = ((sp.color[3] as f32) * (1.0 - u)) as u8;
            if alpha < 4 {
                continue;
            }
            let vel_v = sp.vel.as_vec3();
            let dir = vel_v.try_normalize().unwrap_or(Vec3::Y);
            let side = dir.cross(cam_forward).try_normalize().unwrap_or(Vec3::X) * (sp.size * 0.5);
            let half_len = dir * (sp.size * sp.stretch * (1.0 - 0.35 * u) * 0.5);
            let col = rgba_le([sp.color[0], sp.color[1], sp.color[2], alpha]);
            push_quad(
                out,
                [
                    rel - half_len - side,
                    rel - half_len + side,
                    rel + half_len + side,
                    rel + half_len - side,
                ],
                uv,
                layer,
                col,
            );
        }
    });
}
