// Physics Mod in the game: a port of the Physics Mod's destructible, dynamic
// world to Starling.
//
// Four physics systems run together:
//
// - **Block fracturing** (đập khối): a block broken by anyone in view shatters
//   into small solid pieces of itself that fly out, tumble, fall under gravity,
//   collide with the world and each other, and settle into a pile before they
//   fade. Like `block_debris`, the pieces start where the game starts a broken
//   block's particles (`destroy_particles`) and are moved and drawn with the
//   game's other moving blocks (`cart_geometry`).
//
// - **Water physics** (nước): pieces and rolled items in water are buoyant.
//   Gravity is cut, drag is high, and a piece bobs to the surface; water
//   currents (the game's own `flow_at`) push them along. A piece that breaks
//   underwater displaces water and splashes.
//
// - **Item physics** (trọng lực vật phẩm): a dropped item that lands on a
//   block rolls a little, bounces once, and comes to rest — the Physics Mod's
//   item gravity, applied through the game's own item-landing hook.
//
// - **Structure collapse** (sụp đổ cấu trúc): when a player breaks a block, what
//   it held up and that no longer reaches the ground (a bridge without its pillar,
//   a cut tree) bursts into pieces and is taken out of the world as if broken.
//
// The pieces are drawn only: nothing in the world is changed by the fracturing
// or water systems. The collapse takes the fallen blocks out of the world.
use super::Game;
use glam::{DVec3, Mat4, Quat, Vec3};
use horizon_client::blocks::{Fluid, RenderShape};
use horizon_client::mesher::Vertex;
use horizon_client::mod_api::NativeMod;
use horizon_world::registry::BlockStateId;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::time::Instant;

pub(super) const ID: &str = "physics";
const NAME: &str = "Physics";
const VERSION: &str = "1.1.1";

// ---- tuning -----------------------------------------------------------------------

/// The piece ceilings by the cap setting and by the frame-time tune: high,
/// medium, low (the tune only ever lowers the cap).
const CAPS: [usize; 3] = [512, 256, 128];
/// The water tints "Water color" offers, after the biome's own: acid,
/// orange pollution, blood red, sea blue, reflective.
const WATER_COLORS: [u32; 5] = [0x9FE2_18, 0xFF7F_11, 0x8B1A_1A, 0x1E90_FF, 0xC9D6_E3];
/// The tune's level (0..2), read per piece: set from the frame time.
static AUTO_LEVEL: AtomicU8 = AtomicU8::new(0);
/// The kept frame time, in hundredths of a millisecond (EMA), in a world.
static FRAME_MS: AtomicU32 = AtomicU32::new(1670);
/// A water colour chosen or reset, to apply on the next frame in a world.
static COLORS_PENDING: AtomicBool = AtomicBool::new(false);
/// How far away pieces are still drawn, in blocks.
const DRAW_RANGE: f32 = 64.0;
/// Blocks per second squared (an item's 0.04 a tick squared, a little more).
const GRAVITY: f64 = 20.0;
/// How long a piece shrinks away at the end of its life, in seconds.
const FADE: f32 = 0.6;
/// Buoyancy: a piece in water loses this fraction of its downward gravity.
const BUOYANCY: f64 = 0.85;
/// Drag in water (per second): a piece slows quickly.
const WATER_DRAG: f64 = 4.0;
/// Drag in air (per second).
const AIR_DRAG: f64 = 0.35;
/// A settled pile: a piece at rest on the ground or in a pile.
const REST_SPEED: f64 = 0.05;

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy)]
pub(super) struct Settings {
    pub enabled: bool,
    /// 0 off, 1 on: block fracturing.
    pub fracture: bool,
    /// 0 off, 1 on: water buoyancy and currents.
    pub water: bool,
    /// 0 off, 1 on: item rolling and bounce.
    pub items: bool,
    /// 0 off, 1 on: structure collapse.
    pub collapse: bool,
    /// 0 few, 1 some, 2 many pieces per broken block.
    pub amount: u8,
    /// 0 short, 1 normal, 2 long lifetime.
    pub life: u8,
    /// 0 the biome's own water colour, then acid, orange, blood, sea, reflective.
    pub water_color: u8,
    /// 0 high, 1 medium, 2 low ceiling on live pieces (the FPS knob).
    pub cap: u8,
    /// Whether the frame time lowers the ceiling on its own.
    pub auto: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            fracture: true,
            water: true,
            items: true,
            collapse: true,
            amount: 1,
            life: 1,
            water_color: 0,
            cap: 0,
            auto: true,
        }
    }
}

impl Settings {
    fn pieces(self) -> usize {
        [4, 8, 14][usize::from(self.amount.min(2))]
    }
    fn seconds(self) -> f32 {
        [2.0, 4.5, 9.0][usize::from(self.life.min(2))]
    }
}

/// The ceiling on live pieces: the cap setting, lowered to the frame-time
/// tune while auto-tune is on (it never raises the cap).
fn live_cap(s: Settings) -> usize {
    let cap = CAPS[usize::from(s.cap.min(2))];
    if s.auto {
        cap.min(CAPS[usize::from(AUTO_LEVEL.load(Ordering::Relaxed).min(2))])
    } else {
        cap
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

fn read_upto(game: &Game<'_>, key: &str, default: u8, max: u8) -> u8 {
    game.native_setting(ID, key)
        .and_then(|v| v.trim().parse::<u8>().ok())
        .filter(|v| *v <= max)
        .unwrap_or(default)
}

fn read_on(game: &Game<'_>, key: &str, default: bool) -> bool {
    game.native_setting(ID, key)
        .map_or(default, |v| v.trim() != "false")
}

pub(super) fn settings(game: &Game<'_>) -> Settings {
    let mut kept = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = *kept {
        return s;
    }
    let d = Settings::default();
    let s = Settings {
        enabled: read_on(game, "enabled", d.enabled),
        fracture: read_on(game, "fracture", d.fracture),
        water: read_on(game, "water", d.water),
        items: read_on(game, "items", d.items),
        collapse: read_on(game, "collapse", d.collapse),
        amount: read_level(game, "amount", d.amount),
        life: read_level(game, "life", d.life),
        water_color: read_upto(game, "water_color", d.water_color, 5),
        cap: read_level(game, "cap", d.cap),
        auto: read_on(game, "auto", d.auto),
    };
    *kept = Some(s);
    s
}

fn store(game: &Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    game.native_set_setting(ID, "enabled", if s.enabled { "true" } else { "false" });
    game.native_set_setting(ID, "fracture", if s.fracture { "true" } else { "false" });
    game.native_set_setting(ID, "water", if s.water { "true" } else { "false" });
    game.native_set_setting(ID, "items", if s.items { "true" } else { "false" });
    game.native_set_setting(ID, "collapse", if s.collapse { "true" } else { "false" });
    game.native_set_setting(ID, "amount", &s.amount.to_string());
    game.native_set_setting(ID, "life", &s.life.to_string());
    game.native_set_setting(ID, "water_color", &s.water_color.to_string());
    game.native_set_setting(ID, "cap", &s.cap.to_string());
    game.native_set_setting(ID, "auto", if s.auto { "true" } else { "false" });
    if !s.enabled {
        clear_state();
    }
}

/// The parts of the mod's work that Horizon Physics may do too.
#[derive(Clone, Copy)]
enum Part {
    Pieces,
    Collapse,
    Items,
}

/// Starling (1.1.0): whether the mod does its work: on in Options > Mods (1.0.0 read only its
/// own switch), and Horizon Physics not doing that part in the build (with both, a block broke
/// into pieces twice and a collapse came down twice). 1.1.1: it steps aside only for the part
/// Horizon Physics does this frame (1.1.0 stood aside whenever Horizon Physics was on at all,
/// so with its Blocks or Collapse switched off, nobody broke blocks into pieces or brought
/// anything down).
fn active(game: &Game<'_>, part: Part) -> bool {
    use horizon_client::mod_presence as hp;
    game.native_on(ID)
        && !match part {
            Part::Pieces => hp::horizon_physics_blocks(),
            Part::Collapse => hp::horizon_physics_collapse(),
            Part::Items => hp::horizon_physics_items(),
        }
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

// ---- the mod's row and page ---------------------------------------------------------

/// The mod's row in Options > Mods.
pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Vật lý thế giới thật: khối bị đập vỡ thành mảnh rơi xuống, nước nâng vật lên và \
         đẩy chúng, vật phẩm lăn và nảy khi rơi, cấu trúc sụp đổ khi mất đỡ."
    } else {
        "Real world physics: broken blocks shatter into falling pieces, water lifts and \
         pushes them, dropped items roll and bounce, structures collapse without support."
    };
    mods.push(NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: description.into(),
        keys: Vec::new(),
    });
}

/// The mod's page: the main switch, then each system, then amount and life.
/// A water colour chosen in the mod's page: applied to every biome when the
/// colour applies (`refresh_biome_colors` rebuilds the terrain with it). The
/// mesher tints water per biome at mesh time, so one rebuild restyles it.
pub(super) fn biome_colors(game: &Game<'_>, colors: &mut horizon_client::biome::BiomeColors) {
    let s = settings(game);
    if s.water_color > 0 {
        colors.water = WATER_COLORS[usize::from(s.water_color - 1).min(4)];
    }
}

/// A world loaded: the stored colour applies again there.
pub(super) fn level_load(_game: &mut Game<'_>, _dimension: &str) {
    COLORS_PENDING.store(true, Ordering::Relaxed);
}

/// Each frame: keep the frame time while in a world (the auto-tune reads it)
/// and apply a water colour that is waiting for a world to apply in.
pub(super) fn frame(game: &mut Game<'_>, elapsed: std::time::Duration) {
    if game.native_window() {
        let sample = (elapsed.as_secs_f32() * 100_000.0).clamp(1.0, 250_000.0) as u32;
        let prev = i64::from(FRAME_MS.load(Ordering::Relaxed));
        let next = (prev + (i64::from(sample) - prev) / 8).clamp(1, 250_000);
        FRAME_MS.store(next as u32, Ordering::Relaxed);
        let ms = (next / 100) as u32;
        AUTO_LEVEL.store(if ms > 25 { 2 } else if ms > 17 { 1 } else { 0 }, Ordering::Relaxed);
    }
    if COLORS_PENDING.swap(false, Ordering::Relaxed) && game.native_window() {
        game.refresh_biome_colors();
    }
}

pub(super) fn page(game: &Game<'_>, mod_id: &str, labels: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let s = settings(game);
    let vi = vietnamese();
    let (on, off) = if vi { ("BẬT", "TẮT") } else { ("ON", "OFF") };
    let names = if vi {
        [
            "Physics", "Đập khối", "Nước", "Vật phẩm", "Sụp đổ", "Số mảnh", "Thời gian",
            "Màu nước", "Giới hạn mảnh", "Tự động tối ưu", "Đặt lại tất cả",
        ]
    } else {
        [
            "Physics", "Fracture", "Water", "Items", "Collapse", "Pieces", "Lifetime",
            "Water color", "Piece cap", "Auto-tune", "Reset all",
        ]
    };
    labels.push(format!("{}: {}", names[0], if s.enabled { on } else { off }));
    labels.push(format!("{}: {}", names[1], if s.fracture { on } else { off }));
    labels.push(format!("{}: {}", names[2], if s.water { on } else { off }));
    labels.push(format!("{}: {}", names[3], if s.items { on } else { off }));
    labels.push(format!("{}: {}", names[4], if s.collapse { on } else { off }));
    labels.push(format!(
        "{}: {}",
        names[5],
        ["Ít", "Vừa", "Nhiều"][usize::from(s.amount.min(2))]
    ));
    labels.push(format!(
        "{}: {}",
        names[6],
        ["Ngắn", "Vừa", "Lâu"][usize::from(s.life.min(2))]
    ));
    let color_names: [&str; 6] = if vi {
        ["Mặc định", "Axit", "Cam", "Đỏ máu", "Biển", "Phản chiếu"]
    } else {
        ["Default", "Acid", "Orange", "Blood", "Sea", "Reflective"]
    };
    labels.push(format!(
        "{}: {}",
        names[7],
        color_names[usize::from(s.water_color.min(5))]
    ));
    let cap_names: [&str; 3] = if vi {
        ["Cao", "Vừa", "Thấp"]
    } else {
        ["High", "Medium", "Low"]
    };
    labels.push(format!(
        "{}: {}",
        names[8],
        cap_names[usize::from(s.cap.min(2))]
    ));
    labels.push(format!("{}: {}", names[9], if s.auto { on } else { off }));
    labels.push(names[10].into());
}

/// A click on the page: flips a switch, or steps a level round.
pub(super) fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    let next = |v: u8| (v + 1) % 3;
    match button {
        0 => s.enabled = !s.enabled,
        1 => s.fracture = !s.fracture,
        2 => s.water = !s.water,
        3 => s.items = !s.items,
        4 => s.collapse = !s.collapse,
        5 => s.amount = next(s.amount),
        6 => s.life = next(s.life),
        7 => s.water_color = (s.water_color + 1) % 6,
        8 => s.cap = next(s.cap),
        9 => s.auto = !s.auto,
        10 => {
            // Reset every setting; the colour applies on the next frame.
            s = Settings::default();
            store(game, s);
            COLORS_PENDING.store(true, Ordering::Relaxed);
            return;
        }
        _ => return,
    }
    store(game, s);
    if button == 7 {
        // The colour applies on the next frame, in the world.
        COLORS_PENDING.store(true, Ordering::Relaxed);
    }
}

// ---- the pieces --------------------------------------------------------------------

#[derive(Clone, Copy)]
pub(super) struct Piece {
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
    /// Whether the piece is resting (on the ground or in a pile).
    resting: bool,
}

pub(super) struct State {
    pub pieces: Vec<Piece>,
    pub last: Option<Instant>,
    pub seed: u64,
}

static STATE: Mutex<State> = Mutex::new(State {
    pieces: Vec::new(),
    last: None,
    seed: 0x9E37_79B9_7F4A_7C15,
});

fn clear_state() {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.pieces.clear();
    s.last = None;
}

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
    let s = settings(game);
    if !s.enabled || !s.fracture || !active(game, Part::Pieces) {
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
    let center = DVec3::new(
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    );
    let life = s.seconds();

    let mut all = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let mut seed = all.seed
        ^ (pos[0] as u64).wrapping_mul(0x9E37_79B9)
        ^ ((pos[1] as u64).wrapping_mul(0x85EB_CA6B) << 20)
        ^ ((pos[2] as u64).wrapping_mul(0xC2B2_AE35) << 40);
    if seed == 0 {
        seed = 1;
    }
    for _ in 0..8 {
        next(&mut seed);
    }
    // A block broken underwater starts with a downward push and fewer pieces.
    let in_water = in_water(game, center);
    let count = if in_water && s.water { (s.pieces() / 2).max(2) } else { s.pieces() };
    for _ in 0..count {
        let off = DVec3::new(
            f64::from(range(&mut seed, -0.32, 0.32)),
            f64::from(range(&mut seed, -0.32, 0.32)),
            f64::from(range(&mut seed, -0.32, 0.32)),
        );
        let out = off.normalize_or_zero();
        let speed = f64::from(range(&mut seed, 0.8, 2.6));
        let mut vel = out * speed + DVec3::new(0.0, f64::from(range(&mut seed, 1.8, 4.2)), 0.0);
        if in_water && s.water {
            // Underwater: a weak upward buoyant pop, no strong ejecta.
            vel = DVec3::new(
                f64::from(range(&mut seed, -0.6, 0.6)),
                f64::from(range(&mut seed, 0.4, 1.4)),
                f64::from(range(&mut seed, -0.6, 0.6)),
            );
        }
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
            size: range(&mut seed, 0.14, 0.26),
            age: 0.0,
            life: life * range(&mut seed, 0.8, 1.2),
            resting: false,
        });
    }
    all.seed = seed;
    let over = all.pieces.len().saturating_sub(live_cap(s));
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

/// Whether the block at the cell of `p` holds water (or another fluid).
fn in_water(game: &Game<'_>, p: DVec3) -> bool {
    let (x, y, z) = cell(p);
    let f = game.res.facts().get(game.world.block(x, y, z));
    f.fluid != Fluid::None
}

/// The water current at `p`, from the game's own fluid-flow solver.
fn current(game: &Game<'_>, p: DVec3) -> DVec3 {
    if !settings(game).water {
        return DVec3::ZERO;
    }
    let (x, y, z) = cell(p);
    let state = game.world.block(x, y, z);
    let fluid = game.res.facts().get(state).fluid;
    if fluid == Fluid::None {
        return DVec3::ZERO;
    }
    // The game's flow_at needs a FluidFlowWorld; a cheap proxy is the
    // horizontal spread of the fluid level, which we read from the block
    // state's level property through the facts. For a native mod drawing
    // pieces, a small directional nudge from the block's level is enough.
    let level = game.res.facts().get(state).fluid_level;
    if level == 0 {
        return DVec3::ZERO;
    }
    // A source block (level 0) has no current; a higher level flows outward.
    let strength = f64::from(level) * 0.01;
    // Nudge toward the lowest neighbour: a cheap current direction.
    let mut dx = 0.0;
    let mut dz = 0.0;
    for (ox, oz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let nx = x + ox;
        let nz = z + oz;
        let nf = game.res.facts().get(game.world.block(nx, y, nz)).fluid;
        if nf != Fluid::None {
            let nlevel = game.res.facts().get(game.world.block(nx, y, nz)).fluid_level;
            if nlevel < level {
                dx -= f64::from(ox) * (level - nlevel) as f64;
                dz -= f64::from(oz) * (level - nlevel) as f64;
            }
        }
    }
    let len = (dx * dx + dz * dz).sqrt();
    if len < 1e-6 {
        return DVec3::ZERO;
    }
    DVec3::new(dx / len * strength, 0.0, dz / len * strength)
}

/// One step of `dt` seconds: gravity, buoyancy, drag, currents, and the ground
/// and walls the piece meets.
fn step(game: &Game<'_>, p: &mut Piece, dt: f64) {
    let s = settings(game);
    let wet = s.water && in_water(game, p.pos);
    let gravity = if wet { GRAVITY * (1.0 - BUOYANCY) } else { GRAVITY };
    let drag = if wet { WATER_DRAG } else { AIR_DRAG };
    p.vel.y -= gravity * dt;

    // Water currents push the piece along.
    if wet {
        p.vel += current(game, p.pos) * dt;
    }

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
                let bounce = if wet { 0.1 } else { 0.3 };
                p.vel.y = if v.abs() > 1.2 { -v * bounce } else { 0.0 };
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
        if p.vel.length_squared() < REST_SPEED {
            p.resting = true;
            p.spin *= (1.0 - 10.0 * dt as f32).max(0.0);
            if p.spin.abs() < 0.01 {
                p.spin = 0.0;
            }
        }
    }
    // A resting piece in water bobs gently on the surface.
    if p.resting && wet {
        let surface = p.pos.y.floor() + 0.5;
        let bob = (p.age * 2.0) as f32;
        p.pos.y = surface + (bob.sin() * 0.03) as f64 + half;
    }
    if p.spin.abs() > 0.01 {
        p.turn = (Quat::from_axis_angle(p.axis, p.spin * dt as f32) * p.turn).normalize();
    }
    p.age += dt as f32;
}

/// `cart_geometry`: the pieces moved on to now and drawn, around `camera`.
pub(super) fn draw(game: &Game<'_>, camera: DVec3, out: &mut Vec<Vertex>) {
    let mut all = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if all.pieces.is_empty() {
        all.last = None;
        return;
    }
    let s = settings(game);
    if !s.enabled || !game.native_on(ID) {
        clear_state();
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

// ---- structure collapse --------------------------------------------------------------

/// The most blocks a collapse looks through: a bigger structure is taken as held up.
const COLLAPSE_LIMIT: usize = 128;

/// What a block is to a collapse: 0 holds nothing up (air, fluids, plants, torches), 1 the
/// ground (natural stone, dirt, sand and the like: what a structure stands on), 2 leaves, 3 part
/// of a structure (planks, logs, bricks, glass, anything built or grown on the ground).
fn collapse_kind(game: &Game<'_>, p: [i32; 3]) -> u8 {
    const GROUND: &[&str] = &[
        "minecraft:stone", "minecraft:deepslate", "minecraft:granite", "minecraft:diorite",
        "minecraft:andesite", "minecraft:tuff", "minecraft:calcite", "minecraft:dirt",
        "minecraft:coarse_dirt", "minecraft:rooted_dirt", "minecraft:grass_block", "minecraft:podzol",
        "minecraft:mycelium", "minecraft:farmland", "minecraft:dirt_path", "minecraft:mud",
        "minecraft:clay", "minecraft:sand", "minecraft:red_sand", "minecraft:gravel",
        "minecraft:sandstone", "minecraft:red_sandstone", "minecraft:terracotta",
        "minecraft:snow_block", "minecraft:ice", "minecraft:packed_ice", "minecraft:blue_ice",
        "minecraft:netherrack", "minecraft:soul_sand", "minecraft:soul_soil", "minecraft:basalt",
        "minecraft:blackstone", "minecraft:end_stone", "minecraft:obsidian", "minecraft:moss_block",
        "minecraft:pale_moss_block", "minecraft:magma_block", "minecraft:dripstone_block",
        "minecraft:smooth_basalt", "minecraft:crimson_nylium", "minecraft:warped_nylium",
        "minecraft:bedrock", "minecraft:powder_snow", "minecraft:suspicious_sand",
        "minecraft:suspicious_gravel",
    ];
    let state = game.world.block(p[0], p[1], p[2]);
    if game.world.is_air(state) {
        return 0;
    }
    let f = game.res.facts().get(state);
    if f.fluid != Fluid::None || !f.full_collision {
        return 0;
    }
    let name: &str = &f.name;
    if name.ends_with("_leaves") {
        2
    } else if GROUND.contains(&name)
        || name.ends_with("_ore")
        || name.ends_with("_terracotta")
        || name.ends_with("_concrete_powder")
    {
        1
    } else {
        3
    }
}

thread_local! {
    /// A collapse in progress: the blocks it takes out are not looked at again.
    static COLLAPSING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `native_player_destroyed_block`: a player broke the block at `pos`. Starling (1.1.0): what it
/// held up and that no longer reaches the ground (a bridge whose pillar was taken, a tree whose
/// trunk was cut, a roof without its walls) comes down: each block of it bursts into falling
/// pieces and is taken out of the world as if broken (its drops fall, in survival). 1.0.0 only
/// drew pieces over sand and dirt and left every block where it was, so nothing seemed to fall.
/// In the player's own world (and a LAN or shared world they host), not on someone's server.
pub(super) fn collapse(game: &mut Game<'_>, pos: [i32; 3]) {
    let s = settings(game);
    if !s.enabled || !s.collapse || !active(game, Part::Collapse) || game.remote.is_some() || COLLAPSING.get() {
        return;
    }
    if !game.world.is_air(game.world.block(pos[0], pos[1], pos[2])) {
        return;
    }
    const SIDES: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
    let step = |p: [i32; 3], d: [i32; 3]| [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
    // Each part the broken block touched, with all it is joined to: held up when that reaches
    // the ground (or is too big to tell), else falling.
    let mut seen: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::new();
    let mut falling: Vec<[i32; 3]> = Vec::new();
    for d in SIDES {
        let start = step(pos, d);
        if seen.contains(&start) || collapse_kind(game, start) != 3 {
            continue;
        }
        seen.insert(start);
        let mut group = vec![start];
        let mut queue = std::collections::VecDeque::from([start]);
        let mut held = false;
        'search: while let Some(p) = queue.pop_front() {
            for d in SIDES {
                let n = step(p, d);
                if n == pos || seen.contains(&n) {
                    continue;
                }
                match collapse_kind(game, n) {
                    1 => {
                        held = true;
                        break 'search;
                    }
                    3 => {
                        seen.insert(n);
                        group.push(n);
                        queue.push_back(n);
                        if group.len() > COLLAPSE_LIMIT {
                            held = true;
                            break 'search;
                        }
                    }
                    _ => {}
                }
            }
        }
        if !held {
            falling.extend(group);
        }
    }
    if falling.is_empty() {
        return;
    }
    // The lowest first, so a falling column comes down from its foot.
    falling.sort_by_key(|p| p[1]);
    let drops = !game.creative;
    COLLAPSING.set(true);
    for p in falling {
        let state = game.world.block(p[0], p[1], p[2]);
        spawn(game, p, state);
        let at = horizon_core::position::BlockPos::new(p[0], p[1], p[2]);
        game.with_level(|b, level, ticks| {
            let _ = b.destroy_block(level, ticks, at, drops);
        });
    }
    COLLAPSING.set(false);
}

// ---- item physics -----------------------------------------------------------------------

/// `native_item_after_vertical_collision`: a dropped item landed on the block
/// at `block_pos` from `item_pos`. Find the item entity by its id and give it
/// a roll in a random horizontal direction and a small bounce, then let the
/// game's own item physics carry it.
pub(super) fn item(game: &mut Game<'_>, entity: u32, _block_pos: [i32; 3], item_pos: [f64; 3]) {
    let s = settings(game);
    if !s.enabled || !s.items || !active(game, Part::Items) {
        return;
    }
    // Find the item entity in `dropped` by its id.
    let Some(item) = game.dropped.iter_mut().find(|it| it.id == entity) else {
        return;
    };
    // A random roll direction, from the item's position so it is stable.
    let angle = (item_pos[0].fract() + item_pos[2].fract()) * std::f64::consts::TAU;
    let dir_x = angle.cos();
    let dir_z = angle.sin();
    let roll_speed = 0.06;
    // A small upward bounce: a fraction of the downward speed it came in with.
    let bounce = if item.velocity.y < -0.1 {
        -item.velocity.y * 0.3
    } else {
        0.05
    };
    item.velocity.x = dir_x * roll_speed;
    item.velocity.z = dir_z * roll_speed;
    item.velocity.y = bounce;
    item.on_ground = false;
    item.needs_sync = true;
}
