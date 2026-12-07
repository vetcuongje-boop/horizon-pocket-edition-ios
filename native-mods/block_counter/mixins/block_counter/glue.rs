// Block Counter in the game: the blocks this device's player breaks, this session and in all
// (kept between sessions), in a box in a corner. Written for Horizon PE's HNMod channel.
use super::Game;
use horizon_client::extras::Corner;
use horizon_client::extras_hud::Corners;
use horizon_client::hud::HudBatch;
use horizon_client::mod_api::NativeMod;
use std::sync::Mutex;
use std::time::Duration;

pub(super) const ID: &str = "block_counter";
const NAME: &str = "Block Counter";
const VERSION: &str = "1.0.0";
const BACKGROUND: u32 = 0x7800_0000;
const INK: u32 = 0xFFFF_FFFF;
const DIM_INK: u32 = 0xFFAA_AAAA;
/// The total is written down at most this often (and when it changed).
const SAVE_EVERY: Duration = Duration::from_secs(10);

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    /// 0 top left, 1 top right, 2 bottom left, 3 bottom right.
    pub corner: u8,
    /// The all-time total as a second line.
    pub total: bool,
    /// The box shows.
    pub shown: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { corner: 0, total: true, shown: true }
    }
}

/// What is counted: this session's blocks, the total kept, whether it changed since it was
/// written down, and the time since.
struct Count {
    loaded: bool,
    session: u64,
    total: u64,
    dirty: bool,
    since: Duration,
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);
static COUNT: Mutex<Count> =
    Mutex::new(Count { loaded: false, session: 0, total: 0, dirty: false, since: Duration::ZERO });

fn flag(game: &Game<'_>, key: &str, default: bool) -> bool {
    game.native_setting(ID, key).map_or(default, |v| v.trim() != "false")
}

pub(super) fn settings(game: &Game<'_>) -> Settings {
    let mut kept = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = *kept {
        return s;
    }
    let d = Settings::default();
    let s = Settings {
        corner: game
            .native_setting(ID, "corner")
            .and_then(|v| v.trim().parse::<u8>().ok())
            .filter(|v| *v <= 3)
            .unwrap_or(d.corner),
        total: flag(game, "total", d.total),
        shown: flag(game, "shown", d.shown),
    };
    *kept = Some(s);
    s
}

fn store(game: &mut Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "corner", &s.corner.to_string());
    game.native_set_setting(ID, "total", b(s.total));
    game.native_set_setting(ID, "shown", b(s.shown));
}

fn count(game: &Game<'_>) -> std::sync::MutexGuard<'static, Count> {
    let mut c = COUNT.lock().unwrap_or_else(|e| e.into_inner());
    if !c.loaded {
        c.loaded = true;
        c.total = game
            .native_setting(ID, "count")
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(0);
    }
    c
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

fn corner(s: Settings) -> Corner {
    match s.corner {
        1 => Corner::TopRight,
        2 => Corner::BottomLeft,
        3 => Corner::BottomRight,
        _ => Corner::TopLeft,
    }
}

/// 1234567 as "1,234,567".
pub(super) fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

// ---- counting -----------------------------------------------------------------------

/// A block broken: counted when the player breaking it is this device's (not a LAN guest's).
pub(super) fn destroy(game: &mut Game<'_>, _pos: [i32; 3], canceled: &mut bool) {
    if *canceled || !game.native_on(ID) || game.lan_acting_uuid.is_some() {
        return;
    }
    let mut c = count(game);
    c.session += 1;
    c.total += 1;
    c.dirty = true;
}

/// The total written down now and then, and once more when the world is left.
pub(super) fn frame(game: &mut Game<'_>, elapsed: Duration) {
    let total = {
        let mut c = count(game);
        c.since += elapsed;
        let left = game.player.is_none();
        if !c.dirty || (c.since < SAVE_EVERY && !left) {
            return;
        }
        c.dirty = false;
        c.since = Duration::ZERO;
        c.total
    };
    game.native_set_setting(ID, "count", &total.to_string());
}

/// The box.
pub(super) fn hud(game: &mut Game<'_>, batch: &mut HudBatch, corners: &mut Corners) {
    if !game.native_on(ID) || game.player.is_none() {
        return;
    }
    let s = settings(game);
    if !s.shown || !game.native_corner_shown(corner(s)) {
        return;
    }
    let vi = vietnamese();
    let (session, total) = {
        let c = count(game);
        (c.session, c.total)
    };
    let mut lines: Vec<(String, u32)> = Vec::with_capacity(2);
    let label = if vi { "Đã đào" } else { "Mined" };
    lines.push((format!("{label}: {}", grouped(session)), INK));
    if s.total {
        let label = if vi { "Tổng" } else { "Total" };
        lines.push((format!("{label}: {}", grouped(total)), DIM_INK));
    }
    let w = lines.iter().map(|(l, _)| game.native_text_width(l)).fold(0.0, f32::max) + 4.0;
    let h = 10.0 * lines.len() as f32 + 2.0;
    let (x, y) = corners.place(corner(s), w, h);
    game.native_fill(batch, [x, y, w, h], BACKGROUND);
    for (i, (line, ink)) in lines.iter().enumerate() {
        game.native_text(batch, line, [x + 2.0, y + 2.0 + 10.0 * i as f32], *ink, true);
    }
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Đếm khối: số khối bạn đã phá trong lần chơi này và tổng từ trước tới giờ, ở một góc \
         màn hình."
    } else {
        "The blocks you broke this session and in all, in a corner of the screen."
    };
    mods.push(NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: description.into(),
        keys: Vec::new(),
    });
}

fn corner_label(c: u8, vi: bool) -> &'static str {
    match (c, vi) {
        (1, false) => "Top right",
        (2, false) => "Bottom left",
        (3, false) => "Bottom right",
        (_, false) => "Top left",
        (1, true) => "Trên phải",
        (2, true) => "Dưới trái",
        (3, true) => "Dưới phải",
        (_, true) => "Trên trái",
    }
}

pub(super) fn page(game: &Game<'_>, mod_id: &str, labels: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let s = settings(game);
    let vi = vietnamese();
    let (on, off) = if vi { ("BẬT", "TẮT") } else { ("ON", "OFF") };
    if vi {
        labels.push(format!("Hiện: {}", if s.shown { on } else { off }));
        labels.push(format!("Góc: {}", corner_label(s.corner, vi)));
        labels.push(format!("Dòng tổng: {}", if s.total { on } else { off }));
        labels.push("Đặt lại lần chơi này".to_owned());
        labels.push("Đặt lại tổng".to_owned());
    } else {
        labels.push(format!("Shown: {}", if s.shown { on } else { off }));
        labels.push(format!("Corner: {}", corner_label(s.corner, vi)));
        labels.push(format!("Total line: {}", if s.total { on } else { off }));
        labels.push("Reset this session".to_owned());
        labels.push("Reset the total".to_owned());
    }
}

pub(super) fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.shown = !s.shown,
        1 => s.corner = (s.corner + 1) % 4,
        2 => s.total = !s.total,
        3 => {
            count(game).session = 0;
            return;
        }
        4 => {
            {
                let mut c = count(game);
                c.total = 0;
                c.dirty = false;
            }
            game.native_set_setting(ID, "count", "0");
            return;
        }
        _ => return,
    }
    store(game, s);
}
