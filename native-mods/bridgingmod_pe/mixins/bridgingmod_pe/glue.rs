// Bridging Mod in the game (Horizon PE): Bedrock's reach-around placement. With a block in hand
// and the crosshair out past the edge of a block into the air (where vanilla has nothing to place
// against), Use places the block against that block's side, in the gap the view looks into, so a
// bridge is built walking forward and looking ahead. A see-through outline shows where it goes.
//
// As squeeglii's Bridging Mod does it, on the client: the gap is found along the view's ray, and
// the use is an ordinary use on the side of the block next to it (the hit is given to the game's
// own use, `forced_hit`), so the server sees a normal placement: it works in single player, on
// LAN and on servers with no mod. (The registry's 0.2.2 did it on the server, from a right click
// in the air, which this edition's window never sends with a block in hand.)
//
// Its behaviour follows Bridging Mod (squeeglii, MIT); written anew for Horizon, no code shared.
use super::{Game, Hit};
use horizon_client::mod_api::NativeMod;
use horizon_client::world_geometry::WorldGeometry;
use mod_api::{WorldDepth, WorldLine, WorldQuad};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) const ID: &str = "bridgingmod_pe";
const NAME: &str = "Bridging Mod";
const VERSION: &str = "1.0.0";

/// From how far along the reach the ray is walked (closer is the block the player stands on).
const START: f64 = 0.2;
/// The ray's step, in blocks.
const STEP: f64 = 0.05;

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    pub enabled: bool,
    /// Only while sneaking (upstream's "crouch to bridge").
    pub sneak_only: bool,
    /// The outline of where the block goes.
    pub preview: bool,
    /// Also below the feet's level: a gap one block lower (stairs down), as well as level.
    pub lower: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: true, sneak_only: false, preview: true, lower: true }
    }
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

fn on_off(game: &Game<'_>, key: &str, default: bool) -> bool {
    game.native_setting(ID, key).map_or(default, |v| v.trim() != "false")
}

pub(super) fn settings(game: &Game<'_>) -> Settings {
    let mut kept = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = *kept {
        return s;
    }
    let d = Settings::default();
    let s = Settings {
        enabled: on_off(game, "enabled", d.enabled),
        sneak_only: on_off(game, "sneak_only", d.sneak_only),
        preview: on_off(game, "preview", d.preview),
        lower: on_off(game, "lower", d.lower),
    };
    *kept = Some(s);
    s
}

fn store(game: &Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let word = |b: bool| if b { "true" } else { "false" };
    game.native_set_setting(ID, "enabled", word(s.enabled));
    game.native_set_setting(ID, "sneak_only", word(s.sneak_only));
    game.native_set_setting(ID, "preview", word(s.preview));
    game.native_set_setting(ID, "lower", word(s.lower));
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

// ---- the gap ------------------------------------------------------------------------

/// A block item in the acting hand.
fn block_in_hand(game: &Game<'_>) -> bool {
    game.held()
        .is_some_and(|s| game.items().get(&s.item).is_some_and(|i| i.block.is_some()))
}

/// A block a block can be placed against: solid, not a fluid, not replaceable.
fn holds(game: &Game<'_>, p: [i32; 3]) -> bool {
    let state = game.world.block(p[0], p[1], p[2]);
    if game.res.facts().is_air(state) {
        return false;
    }
    let f = game.res.facts().get(state);
    f.fluid == horizon_client::blocks::Fluid::None && !f.replaceable && (f.full_collision || !f.outline.is_empty())
}

/// A cell a block can go in.
fn open(game: &Game<'_>, p: [i32; 3]) -> bool {
    let state = game.world.block(p[0], p[1], p[2]);
    game.res.facts().is_air(state) || game.res.facts().get(state).replaceable
}

/// The bridge's place now: the block side the use goes to and the cell the block goes in. None
/// when the crosshair is on something (the game's own use), or there is no gap in view.
fn target(game: &Game<'_>) -> Option<(Hit, [i32; 3])> {
    if !game.native_window() || !game.native_on(ID) {
        return None;
    }
    let s = settings(game);
    if !s.enabled || !block_in_hand(game) || game.forced_hit.is_some() {
        return None;
    }
    let p = game.player.as_ref()?;
    if p.spectator || (s.sneak_only && !(p.shift_key_down || p.local_crouching)) {
        return None;
    }
    if game.pick().is_some() || game.pick_entity_hit().is_some() || game.remote_use_targets_entity() {
        return None;
    }
    let (eye, dir) = game.aim()?;
    let reach = game.reach();
    // The level of the block under the feet (standing on a block at y, the feet are at y + 1).
    let feet = (p.position.y - 0.01).floor() as i32;
    let half = f64::from(p.dimensions.width) / 2.0;
    let (bottom, top) = (p.position.y, p.position.y + f64::from(p.dimensions.height));
    let in_body = |c: [i32; 3]| {
        let (x, y, z) = (f64::from(c[0]), f64::from(c[1]), f64::from(c[2]));
        x < p.position.x + half
            && x + 1.0 > p.position.x - half
            && z < p.position.z + half
            && z + 1.0 > p.position.z - half
            && y < top
            && y + 1.0 > bottom
    };
    // The sides the view points into, the one it points into most first: the block placed
    // against is behind the gap on those.
    let sx = if dir[0] >= 0.0 { 1 } else { -1 };
    let sz = if dir[2] >= 0.0 { 1 } else { -1 };
    let sides: [[i32; 3]; 2] = if dir[0].abs() >= dir[2].abs() {
        [[sx, 0, 0], [0, 0, sz]]
    } else {
        [[0, 0, sz], [sx, 0, 0]]
    };
    let levels: &[i32] = if s.lower { &[feet, feet - 1] } else { &[feet] };
    let mut t = reach * START;
    let mut last: Option<[i32; 3]> = None;
    while t <= reach {
        let at = [eye[0] + dir[0] * t, eye[1] + dir[1] * t, eye[2] + dir[2] * t];
        t += STEP;
        let cell = [at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32];
        if last == Some(cell) {
            continue;
        }
        last = Some(cell);
        if !levels.contains(&cell[1]) || !open(game, cell) || in_body(cell) {
            continue;
        }
        for side in sides {
            let against = [cell[0] - side[0], cell[1], cell[2] - side[2]];
            if !holds(game, against) {
                continue;
            }
            let point = [
                f64::from(against[0]) + 0.5 + f64::from(side[0]) * 0.5,
                f64::from(against[1]) + 0.5,
                f64::from(against[2]) + 0.5 + f64::from(side[2]) * 0.5,
            ];
            let far = (0..3).map(|i| (point[i] - eye[i]).powi(2)).sum::<f64>();
            if far > reach * reach {
                continue;
            }
            let hit = Hit { pos: against, face: side, point, inside: false };
            return Some((hit, cell));
        }
    }
    None
}

/// Set while the use aimed at the bridge runs (the hook's own nested call).
static USING: AtomicBool = AtomicBool::new(false);

/// `remote_use`'s HEAD: true when this ran the use at the bridge's side (the original is
/// skipped), false to let the game use what the crosshair is on.
pub(super) fn use_now(game: &mut Game<'_>, attempt: mod_api::InteractionAttempt) -> bool {
    if USING.load(Ordering::Relaxed) {
        return false;
    }
    let Some((hit, _)) = target(game) else {
        return false;
    };
    USING.store(true, Ordering::Relaxed);
    game.forced_hit = Some(hit);
    game.remote_use(attempt);
    game.forced_hit = None;
    USING.store(false, Ordering::Relaxed);
    true
}

/// The outline of where the block goes: see-through faint, then sharp where in view.
pub(super) fn world(game: &Game<'_>, draw: &mut WorldGeometry) {
    if !settings(game).preview {
        return;
    }
    let Some((hit, cell)) = target(game) else {
        return;
    };
    let (x0, y0, z0) = (f64::from(cell[0]), f64::from(cell[1]), f64::from(cell[2]));
    let (x1, y1, z1) = (x0 + 1.0, y0 + 1.0, z0 + 1.0);
    let c = [
        [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1],
        [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1],
    ];
    const EDGES: [(usize, usize); 12] = [
        (0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7),
    ];
    let lines = |color: u32, depth: WorldDepth| -> Vec<WorldLine> {
        EDGES.iter().map(|&(a, b)| WorldLine::new(c[a], c[b], color, 2.0, depth)).collect()
    };
    let _ = draw.lines(&lines(0x50FF_FFFF, WorldDepth::ThroughWalls));
    let _ = draw.lines(&lines(0xE0FF_FFFF, WorldDepth::Tested));
    // The side it is placed against, lightly filled.
    let f = hit.face;
    let face = if f[0] != 0 {
        let x = if f[0] > 0 { x0 } else { x1 };
        [[x, y0, z0], [x, y1, z0], [x, y1, z1], [x, y0, z1]]
    } else {
        let z = if f[2] > 0 { z0 } else { z1 };
        [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]
    };
    let _ = draw.quads(&[WorldQuad::new(face, 0x30FF_FFFF, WorldDepth::Tested)]);
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Xây cầu kiểu Bedrock: cầm khối, nhìn ra khỏi mép khối vào khoảng trống rồi bấm Dùng, \
         khối được đặt vào cạnh của khối bên cạnh, ngay chỗ bạn nhìn, nên vừa đi tới vừa nhìn \
         phía trước là xây được cầu. Có khung xem trước chỗ khối sẽ đặt. Chạy cả chơi đơn, LAN \
         và server không cần mod."
    } else {
        "Bedrock-style bridging: with a block in hand, look out past the edge of a block into the \
         gap and press Use: the block goes against the side of the block next to it, where you \
         look, so you build a bridge walking forward and looking ahead. An outline shows where \
         it goes. Works in single player, on LAN and on servers without any mod."
    };
    mods.push(NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: description.into(),
        keys: Vec::new(),
    });
}

pub(super) fn page(game: &Game<'_>, mod_id: &str, labels: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let s = settings(game);
    let vi = vietnamese();
    let (on, off) = if vi { ("BẬT", "TẮT") } else { ("ON", "OFF") };
    let word = |b: bool| if b { on } else { off };
    if vi {
        labels.push(format!("Xây cầu: {}", word(s.enabled)));
        labels.push(format!("Chỉ khi ngồi (Sneak): {}", word(s.sneak_only)));
        labels.push(format!("Khung xem trước: {}", word(s.preview)));
        labels.push(format!("Cả thấp hơn chân một khối: {}", word(s.lower)));
    } else {
        labels.push(format!("Bridging: {}", word(s.enabled)));
        labels.push(format!("Only while sneaking: {}", word(s.sneak_only)));
        labels.push(format!("Preview outline: {}", word(s.preview)));
        labels.push(format!("Also a block below the feet: {}", word(s.lower)));
    }
}

pub(super) fn page_click(game: &Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.enabled = !s.enabled,
        1 => s.sneak_only = !s.sneak_only,
        2 => s.preview = !s.preview,
        3 => s.lower = !s.lower,
        _ => return,
    }
    store(game, s);
}
