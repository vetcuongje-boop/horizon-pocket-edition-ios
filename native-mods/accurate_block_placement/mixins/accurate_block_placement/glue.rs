// Accurate Block Placement Reborn in the game (Horizon PE): placing blocks with Use held, timed to
// the view instead of the clock. Vanilla places a held block every four ticks: moving the view
// fast skips spots, and holding it still piles blocks up toward the player. Here:
//
// - a new spot, a block: the moment the view comes to a new block side, the block goes there,
//   however soon after the last one (bridging, walls, floors, sweeping a row);
// - no extra blocks: while the view stays on the block just placed, nothing more is placed;
// - building backwards (or up, jumping): placing onto the block just placed, toward the player,
//   goes once the player has moved into another block, one block a step;
// - a single click stays one block: the click's own block is noted, so the next spot is the
//   view's next one, not the block the click made.
//
// Only for a block in hand and a replaceable spot; anything else (a door, a chest, a tool) is
// used at the game's own rate. On a server that is not the player's own it does nothing unless
// asked to (Options > Mods > Accurate Block Placement), so it cannot trip a server's anticheat.
//
// Its behaviour follows Accurate Block Placement: Reborn (Clayborn, Flourick, schwar and
// KadTheHunter, MIT); written anew for Horizon, no code shared.
use super::Game;
use horizon_client::mod_api::NativeMod;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub(super) const ID: &str = "accurate_block_placement";
const NAME: &str = "Accurate Block Placement Reborn";
const VERSION: &str = "1.0.0";

/// Longer than a tick and a half between two asks: the button was let go in between, and this
/// is a new press.
const NEW_PRESS: Duration = Duration::from_millis(120);

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    /// On in its own page (Options > Mods also turns the whole mod off).
    pub enabled: bool,
    /// Also on servers that are not the player's own world.
    pub servers: bool,
    /// Building backwards (toward the player) one block a step; off: never toward the player
    /// while Use stays held.
    pub backwards: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: true, servers: false, backwards: true }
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
        servers: on_off(game, "servers", d.servers),
        backwards: on_off(game, "backwards", d.backwards),
    };
    *kept = Some(s);
    s
}

fn store(game: &Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let word = |b: bool| if b { "true" } else { "false" };
    game.native_set_setting(ID, "enabled", word(s.enabled));
    game.native_set_setting(ID, "servers", word(s.servers));
    game.native_set_setting(ID, "backwards", word(s.backwards));
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

// ---- the hold -----------------------------------------------------------------------

/// What the held Use did so far.
#[derive(Clone, Copy)]
struct Hold {
    /// When the timer was last asked (each tick while Use is held).
    asked: Instant,
    /// The block side the view was on at the last ask.
    target: Option<([i32; 3], [i32; 3])>,
    /// Where the last block of this hold went (the click's own included).
    placed: Option<[i32; 3]>,
    /// The block the player stood in then.
    stood: [i32; 3],
}

static HOLD: Mutex<Option<Hold>> = Mutex::new(None);

/// The block the player is in.
fn standing(game: &Game<'_>) -> Option<[i32; 3]> {
    let p = game.player.as_ref()?;
    Some([
        p.position.x.floor() as i32,
        p.position.y.floor() as i32,
        p.position.z.floor() as i32,
    ])
}

/// A block item in the acting hand.
fn block_in_hand(game: &Game<'_>) -> bool {
    game.held()
        .is_some_and(|s| game.items().get(&s.item).is_some_and(|i| i.block.is_some()))
}

/// Just before `remote_handle_input`: before the tick's keys act, the held Use's timer (the game's
/// `use_delay`, which the held Use waits to be 0) as this mod wants it.
pub(super) fn before_input(game: &mut Game<'_>) {
    if !game.right {
        return;
    }
    let value = game.use_delay;
    let wanted = use_delay(game, value);
    if wanted != value {
        game.use_delay = wanted;
    }
}

/// The held Use's timer as this tick should read it: 0 to place now.
fn use_delay(game: &Game<'_>, value: u32) -> u32 {
    if !game.native_window() || !game.native_on(ID) {
        return value;
    }
    let s = settings(game);
    // On someone else's server: their rules (the game's own rate).
    let elsewhere = game.remote.is_some() && game.integrated.is_none();
    if !s.enabled || (elsewhere && !s.servers) || !block_in_hand(game) {
        *HOLD.lock().unwrap_or_else(|e| e.into_inner()) = None;
        return value;
    }
    let now = Instant::now();
    let Some(stood) = standing(game) else {
        return value;
    };
    let hit = if game.pick_entity_hit().is_some() { None } else { game.pick() };
    let mut kept = HOLD.lock().unwrap_or_else(|e| e.into_inner());
    let fresh = kept.as_ref().is_none_or(|h| now.duration_since(h.asked) > NEW_PRESS);
    let Some(hit) = hit else {
        // Looking at nothing: nothing to place; the hold goes on.
        match kept.as_mut() {
            Some(h) if !fresh => {
                h.asked = now;
                h.target = None;
            }
            _ => *kept = Some(Hold { asked: now, target: None, placed: None, stood }),
        }
        return value;
    };
    let target = (hit.pos, hit.face);
    let spot = hit.beside();
    if fresh {
        // The press: its click places on this side this tick, at the game's own time; the
        // next spot is the view's next one.
        *kept = Some(Hold { asked: now, target: Some(target), placed: Some(spot), stood });
        return value;
    }
    let Some(h) = kept.as_mut() else {
        return value;
    };
    h.asked = now;
    let moved_view = h.target != Some(target);
    h.target = Some(target);
    // Only a spot a block can go in: clicking a door or a chest keeps the game's rate.
    let state = game.world.block(spot[0], spot[1], spot[2]);
    if !game.res.facts().get(state).replaceable {
        return value;
    }
    let place = if h.placed == Some(spot) {
        // The block is there already (or on its way): nothing more.
        false
    } else if h.placed == Some(hit.pos) {
        // The view is on the block just placed: it came there because the block did, not the
        // view. Onward toward the player (building backwards, or up while jumping) once the
        // player stands in another block; any other side waits for the view to move.
        let toward = {
            let p = game.player.as_ref();
            p.is_some_and(|p| {
                let to = [
                    p.position.x - (f64::from(hit.pos[0]) + 0.5),
                    p.position.y - f64::from(hit.pos[1]),
                    p.position.z - (f64::from(hit.pos[2]) + 0.5),
                ];
                let f = hit.face;
                // Up onto it only while the player is above that spot (a jump of a tower), not
                // a block at the feet of someone walking on along a bridge.
                let up_ok = f[1] <= 0 || p.position.y > f64::from(spot[1]) + 0.05;
                up_ok && f64::from(f[0]) * to[0] + f64::from(f[1]) * to[1] + f64::from(f[2]) * to[2] > 0.0
            })
        };
        s.backwards && toward && stood != h.stood
    } else {
        // The view came to a new side: a block there now. (A side the view stays on while the
        // last block failed keeps the game's rate.)
        moved_view || value == 0
    };
    if place {
        h.placed = Some(spot);
        h.stood = stood;
        return 0;
    }
    // Waiting: never the game's own repeat onto the same block meanwhile.
    if h.placed == Some(spot) || h.placed == Some(hit.pos) { value.max(1) } else { value }
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Đặt khối chính xác: giữ nút Dùng với một khối trên tay, mỗi chỗ mới tầm nhìn đi tới \
         được đặt khối ngay, nhanh mấy cũng không bỏ sót; nhìn yên thì không đặt thêm khối nào. \
         Xây lùi (về phía mình) đặt một khối mỗi bước. Cửa, rương và đồ khác dùng như thường. \
         Mặc định chỉ chạy trong thế giới của bạn (chơi đơn, LAN bạn mở)."
    } else {
        "Hold Use with a block: every new spot the view comes to gets its block at once, however \
         fast you move, and holding the view still places nothing more. Building backwards \
         (toward yourself) places one block a step. Doors, chests and other things are used as \
         usual. By default only in your own worlds (single player, a LAN world you host)."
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
        labels.push(format!("Đặt khối chính xác: {}", word(s.enabled)));
        labels.push(format!("Cả trên server người khác: {}", word(s.servers)));
        labels.push(format!("Xây lùi mỗi bước một khối: {}", word(s.backwards)));
    } else {
        labels.push(format!("Accurate placement: {}", word(s.enabled)));
        labels.push(format!("Also on other servers: {}", word(s.servers)));
        labels.push(format!("Build backwards, a block a step: {}", word(s.backwards)));
    }
}

pub(super) fn page_click(game: &Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.enabled = !s.enabled,
        1 => s.servers = !s.servers,
        2 => s.backwards = !s.backwards,
        _ => return,
    }
    store(game, s);
}
