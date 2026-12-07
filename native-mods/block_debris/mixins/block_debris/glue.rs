// Block Debris in the game: a broken block bursts into small solid pieces of itself
// that fly, tumble, fall, bounce off the ground and settle before they fade.
//
// The pieces start where the game starts a broken block's particles
// (`destroy_particles`, so a block broken by anyone in view bursts too) and are moved
// on and drawn with the game's other moving blocks (`cart_geometry`), as the block's
// own model (`block_model_vertices`) turned and made small, lit where each piece is.
// They are only drawn: nothing in the world is changed.
use super::Game;
use glam::{DVec3, Mat4, Quat, Vec3};
use horizon_client::blocks::{Fluid, RenderShape};
use horizon_client::mesher::Vertex;
use horizon_client::mod_api::NativeMod;
use horizon_world::registry::BlockStateId;
use std::sync::Mutex;
use std::time::Instant;

pub(super) const ID: &str = "block_debris";
const NAME: &str = "Block Debris";
const VERSION: &str = "1.0.1";

/// The most pieces at once: the oldest go first past it.
const MAX_PIECES: usize = 256;
/// How far away pieces are still drawn, in blocks.
const DRAW_RANGE: f32 = 64.0;
/// Blocks per second squared (an item's 0.04 a tick squared, a little more).
const GRAVITY: f64 = 20.0;
/// How long a piece shrinks away at the end of its life, in seconds.
const FADE: f32 = 0.6;

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    pub enabled: bool,
    /// 0 few, 1 some, 2 many.
    pub amount: u8,
    /// 0 short, 1 normal, 2 long.
    pub life: u8,
    /// 0 small, 1 medium, 2 large.
    pub size: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: true, amount: 1, life: 1, size: 1 }
    }
}

impl Settings {
    fn pieces(self) -> usize {
        [5, 9, 16][usize::from(self.amount.min(2))]
    }
    fn seconds(self) -> f32 {
        [1.6, 3.5, 8.0][usize::from(self.life.min(2))]
    }
    fn sizes(self) -> (f32, f32) {
        [(0.10, 0.18), (0.14, 0.26), (0.20, 0.36)][usize::from(self.size.min(2))]
    }
}

/// The settings as last read or kept: read once, not every frame.
static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

fn read_level(game: &Game<'_>, key: &str, default: u8) -> u8 {
    game.native_setting(ID, key)
        .and_then(|v| v.trim().parse::<u8>().ok())
        .filter(|v| *v <= 2)
        .unwrap_or(default)
}

pub(super) fn settings(game: &Game<'_>) -> Settings {
    let mut kept = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = *kept {
        return s;
    }
    let d = Settings::default();
    let s = Settings {
        enabled: game.native_setting(ID, "enabled").map_or(d.enabled, |v| v.trim() != "false"),
        amount: read_level(game, "amount", d.amount),
        life: read_level(game, "life", d.life),
        size: read_level(game, "size", d.size),
    };
    *kept = Some(s);
    s
}

fn store(game: &Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    game.native_set_setting(ID, "enabled", if s.enabled { "true" } else { "false" });
    game.native_set_setting(ID, "amount", &s.amount.to_string());
    game.native_set_setting(ID, "life", &s.life.to_string());
    game.native_set_setting(ID, "size", &s.size.to_string());
    if !s.enabled {
        PIECES.lock().unwrap_or_else(|e| e.into_inner()).pieces.clear();
    }
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

// ---- the mod's row and page ---------------------------------------------------------

/// The mod's row in Options > Mods.
pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Khối bị phá vỡ thành những mảnh nhỏ thật sự: văng ra, xoay, rơi theo trọng lực, \
         nảy trên mặt đất rồi biến mất."
    } else {
        "Broken blocks burst into small solid pieces of themselves that fly, tumble, fall, \
         bounce off the ground and settle before they fade."
    };
    mods.push(NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: description.into(),
        keys: Vec::new(),
    });
}

fn level_name(vi: bool, kind: usize, level: u8) -> &'static str {
    const EN: [[&str; 3]; 3] = [["Few", "Some", "Many"], ["Short", "Normal", "Long"], ["Small", "Medium", "Large"]];
    const VI: [[&str; 3]; 3] = [["Ít", "Vừa", "Nhiều"], ["Ngắn", "Vừa", "Lâu"], ["Nhỏ", "Vừa", "Lớn"]];
    let table = if vi { &VI } else { &EN };
    table[kind][usize::from(level.min(2))]
}

/// The mod's page: the main switch, then how many pieces, how long they stay and how big.
pub(super) fn page(game: &Game<'_>, mod_id: &str, labels: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let s = settings(game);
    let vi = vietnamese();
    let (on, off) = if vi { ("BẬT", "TẮT") } else { ("ON", "OFF") };
    let names = if vi {
        ["Mảnh vỡ", "Số mảnh", "Thời gian", "Kích thước"]
    } else {
        ["Debris", "Pieces", "Lifetime", "Size"]
    };
    labels.push(format!("{}: {}", names[0], if s.enabled { on } else { off }));
    labels.push(format!("{}: {}", names[1], level_name(vi, 0, s.amount)));
    labels.push(format!("{}: {}", names[2], level_name(vi, 1, s.life)));
    labels.push(format!("{}: {}", names[3], level_name(vi, 2, s.size)));
}

/// A click on the page: flips the switch, or steps a level round.
pub(super) fn page_click(game: &Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    let next = |v: u8| (v + 1) % 3;
    match button {
        0 => s.enabled = !s.enabled,
        1 => s.amount = next(s.amount),
        2 => s.life = next(s.life),
        3 => s.size = next(s.size),
        _ => return,
    }
    store(game, s);
}

// ---- the pieces ---------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Piece {
    state: BlockStateId,
    /// Multiplied into the model's colours: the block's particle tint, if it has one.
    tint: Option<u32>,
    pos: DVec3,
    vel: DVec3,
    /// The piece's turn, and the axis and speed (radians a second) it tumbles at.
    turn: Quat,
    axis: Vec3,
    spin: f32,
    /// Its edge, in blocks.
    size: f32,
    age: f32,
    life: f32,
}

struct Pieces {
    pieces: Vec<Piece>,
    last: Option<Instant>,
    seed: u64,
}

static PIECES: Mutex<Pieces> = Mutex::new(Pieces { pieces: Vec::new(), last: None, seed: 0x9E37_79B9_7F4A_7C15 });

/// xorshift64*: 0 to 1.
fn next(seed: &mut u64) -> f32 {
    let mut x = *seed;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *seed = x;
    ((x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32) / ((1u64 << 24) as f32)
}

fn range(seed: &mut u64, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * next(seed)
}

/// `destroy_particles`: the block at `pos` broke, so its pieces start flying.
pub(super) fn spawn(game: &Game<'_>, pos: [i32; 3], state: BlockStateId) {
    // Horizon PE: Horizon Physics, when a build has it and its Blocks are on, crumbles the
    // block itself (1.0.1: only then; it stood aside whenever Horizon Physics was on at all).
    if !game.native_on(ID) || horizon_client::mod_presence::horizon_physics_blocks() {
        return;
    }
    let s = settings(game);
    if !s.enabled {
        return;
    }
    let facts = game.res.facts();
    let f = facts.get(state);
    // Only blocks drawn as a model, and solid enough to break into pieces: not
    // fluids, fire, flowers or torches.
    if !matches!(f.render_shape, RenderShape::Model) || f.fluid != Fluid::None || !f.full_collision {
        return;
    }
    let tint = game.particle_sprite(state, pos).map(|(_, tint)| tint);
    let center = DVec3::new(f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.5, f64::from(pos[2]) + 0.5);
    let (small, large) = s.sizes();
    let life = s.seconds();

    let mut all = PIECES.lock().unwrap_or_else(|e| e.into_inner());
    let mut seed = all.seed
        ^ (pos[0] as u64).wrapping_mul(0x9E37_79B9)
        ^ (pos[1] as u64).wrapping_mul(0x85EB_CA6B) << 20
        ^ (pos[2] as u64).wrapping_mul(0xC2B2_AE35) << 40;
    if seed == 0 {
        seed = 1;
    }
    for _ in 0..8 {
        next(&mut seed);
    }
    for _ in 0..s.pieces() {
        let off = DVec3::new(
            f64::from(range(&mut seed, -0.32, 0.32)),
            f64::from(range(&mut seed, -0.32, 0.32)),
            f64::from(range(&mut seed, -0.32, 0.32)),
        );
        let out = off.normalize_or_zero();
        let speed = f64::from(range(&mut seed, 0.8, 2.6));
        let vel = out * speed + DVec3::new(0.0, f64::from(range(&mut seed, 1.8, 4.2)), 0.0);
        let axis = Vec3::new(range(&mut seed, -1.0, 1.0), range(&mut seed, -1.0, 1.0), range(&mut seed, -1.0, 1.0))
            .try_normalize()
            .unwrap_or(Vec3::Y);
        let start = Vec3::new(range(&mut seed, -1.0, 1.0), range(&mut seed, -1.0, 1.0), range(&mut seed, -1.0, 1.0))
            .try_normalize()
            .unwrap_or(Vec3::X);
        all.pieces.push(Piece {
            state,
            tint,
            pos: center + off,
            vel,
            turn: Quat::from_axis_angle(start, range(&mut seed, 0.0, std::f32::consts::TAU)),
            axis,
            spin: range(&mut seed, 5.0, 16.0) * if next(&mut seed) < 0.5 { -1.0 } else { 1.0 },
            size: range(&mut seed, small, large),
            age: 0.0,
            life: life * range(&mut seed, 0.8, 1.2),
        });
    }
    all.seed = seed;
    let over = all.pieces.len().saturating_sub(MAX_PIECES);
    if over > 0 {
        all.pieces.drain(..over);
    }
}

fn cell(p: DVec3) -> (i32, i32, i32) {
    (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32)
}

/// A cell a piece cannot go into: a block with a full collision box.
fn solid(game: &Game<'_>, p: DVec3) -> bool {
    let (x, y, z) = cell(p);
    let state = game.world.block(x, y, z);
    game.res.facts().get(state).full_collision
}

fn in_water(game: &Game<'_>, p: DVec3) -> bool {
    let (x, y, z) = cell(p);
    game.res.facts().get(game.world.block(x, y, z)).fluid != Fluid::None
}

/// One step of `dt` seconds: gravity, drag, and the ground and walls the piece meets.
fn step(game: &Game<'_>, p: &mut Piece, dt: f64) {
    let wet = in_water(game, p.pos);
    let gravity = if wet { GRAVITY * 0.25 } else { GRAVITY };
    let drag = if wet { 4.0 } else { 0.35 };
    p.vel.y -= gravity * dt;
    p.vel *= (1.0 - drag * dt).max(0.0);
    // A piece that starts inside a block (the broken one, not yet gone from the
    // world as it bursts) moves out freely.
    let inside = solid(game, p.pos);
    let half = f64::from(p.size) * 0.5;
    let mut grounded = false;
    for axis in [1usize, 0, 2] {
        let v = p.vel[axis];
        if v == 0.0 {
            continue;
        }
        let mut next = p.pos;
        next[axis] += v * dt;
        let mut probe = next;
        probe[axis] += half.copysign(v);
        if !inside && solid(game, probe) {
            if axis == 1 {
                if v < 0.0 {
                    grounded = true;
                    // Rest on the block below.
                    p.pos.y = probe.y.floor() + 1.0 + half;
                }
                p.vel.y = if v.abs() > 1.2 { -v * 0.3 } else { 0.0 };
                p.vel.x *= 0.55;
                p.vel.z *= 0.55;
                p.spin *= 0.5;
            } else {
                p.vel[axis] = -v * 0.3;
                p.spin *= 0.8;
            }
        } else {
            p.pos = next;
        }
    }
    if grounded {
        // Slide to a stop on the ground.
        let friction = (1.0 - 8.0 * dt).max(0.0);
        p.vel.x *= friction;
        p.vel.z *= friction;
        if p.vel.length_squared() < 0.01 {
            p.spin *= (1.0 - 10.0 * dt as f32).max(0.0);
        }
    }
    if p.spin.abs() > 0.01 {
        p.turn = (Quat::from_axis_angle(p.axis, p.spin * dt as f32) * p.turn).normalize();
    }
    p.age += dt as f32;
}

/// `cart_geometry`: the pieces moved on to now and drawn, around `camera`.
pub(super) fn draw(game: &Game<'_>, camera: DVec3, out: &mut Vec<Vertex>) {
    let mut all = PIECES.lock().unwrap_or_else(|e| e.into_inner());
    if all.pieces.is_empty() {
        all.last = None;
        return;
    }
    if !game.native_on(ID) {
        all.pieces.clear();
        all.last = None;
        return;
    }
    let now = Instant::now();
    // Drawn more than once a frame (another view): moved only once.
    let dt = all.last.map_or(0.0, |t| now.duration_since(t).as_secs_f64()).min(0.1);
    all.last = Some(now);
    if dt > 0.0 {
        let steps = (dt / 0.02).ceil().max(1.0);
        let sub = dt / steps;
        for p in all.pieces.iter_mut() {
            for _ in 0..steps as u32 {
                step(game, p, sub);
            }
        }
        all.pieces.retain(|p| p.age < p.life && p.pos.y > -128.0);
    }
    for p in &all.pieces {
        let rel = (p.pos - camera).as_vec3();
        if rel.length_squared() > DRAW_RANGE * DRAW_RANGE {
            continue;
        }
        let left = p.life - p.age;
        let scale = p.size * (left / FADE).clamp(0.0, 1.0);
        if scale <= 0.005 {
            continue;
        }
        let m = Mat4::from_translation(rel)
            * Mat4::from_quat(p.turn)
            * Mat4::from_scale(Vec3::splat(scale))
            * Mat4::from_translation(Vec3::splat(-0.5));
        let (x, y, z) = cell(p.pos);
        let light = game.world.light(x, y, z);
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
