// FPS & CPS HUD in the game: frames a second (green, yellow or red by how smooth it is), the
// 1% low and the slowest frame of the last seconds, and clicks a second, in a box in a corner.
// Written for Horizon PE's HNMod channel.
use super::Game;
use horizon_client::extras::Corner;
use horizon_client::extras_hud::Corners;
use horizon_client::hud::HudBatch;
use horizon_client::mod_api::NativeMod;
use std::sync::Mutex;

pub(super) const ID: &str = "fps_hud";
const NAME: &str = "FPS & CPS HUD";
const VERSION: &str = "1.0.0";
const BACKGROUND: u32 = 0x7800_0000;
const DIM_INK: u32 = 0xFFAA_AAAA;
const GOOD: u32 = 0xFF55_FF55;
const FAIR: u32 = 0xFFFF_FF55;
const POOR: u32 = 0xFFFF_5555;

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    /// 0 top left, 1 top right, 2 bottom left, 3 bottom right.
    pub corner: u8,
    /// The 1% low and the slowest frame as a second line.
    pub lows: bool,
    /// Clicks a second (attack and use) as a last line.
    pub cps: bool,
    /// A box behind the text.
    pub background: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { corner: 1, lows: false, cps: false, background: true }
    }
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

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
        lows: flag(game, "lows", d.lows),
        cps: flag(game, "cps", d.cps),
        background: flag(game, "background", d.background),
    };
    *kept = Some(s);
    s
}

fn store(game: &mut Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "corner", &s.corner.to_string());
    game.native_set_setting(ID, "lows", b(s.lows));
    game.native_set_setting(ID, "cps", b(s.cps));
    game.native_set_setting(ID, "background", b(s.background));
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

fn corner(s: Settings) -> Corner {
    match s.corner {
        0 => Corner::TopLeft,
        2 => Corner::BottomLeft,
        3 => Corner::BottomRight,
        _ => Corner::TopRight,
    }
}

/// The colour frames a second are drawn in: green from 50, yellow from 30, red under it.
pub(super) fn ink(fps: u32) -> u32 {
    match fps {
        50.. => GOOD,
        30..=49 => FAIR,
        _ => POOR,
    }
}

// ---- the box ------------------------------------------------------------------------

pub(super) fn hud(game: &mut Game<'_>, batch: &mut HudBatch, corners: &mut Corners) {
    if !game.native_on(ID) || game.player.is_none() {
        return;
    }
    let s = settings(game);
    if !game.native_corner_shown(corner(s)) {
        return;
    }
    let vi = vietnamese();
    let (fps, slowest, low) = game.native_frame_rate();
    let mut lines: Vec<(String, u32)> = Vec::with_capacity(3);
    lines.push((format!("{fps} FPS"), ink(fps)));
    if s.lows {
        let line = if vi {
            format!("1% thấp: {low}  chậm nhất: {slowest}")
        } else {
            format!("1% low: {low}  min: {slowest}")
        };
        lines.push((line, DIM_INK));
    }
    if s.cps {
        let (attack, use_) = game.native_clicks();
        let line = if vi {
            format!("CPS: {attack} | {use_} (đánh | dùng)")
        } else {
            format!("CPS: {attack} | {use_}")
        };
        lines.push((line, DIM_INK));
    }
    let w = lines.iter().map(|(l, _)| game.native_text_width(l)).fold(0.0, f32::max) + 4.0;
    let h = 10.0 * lines.len() as f32 + 2.0;
    let (x, y) = corners.place(corner(s), w, h);
    if s.background {
        game.native_fill(batch, [x, y, w, h], BACKGROUND);
    }
    for (i, (line, color)) in lines.iter().enumerate() {
        game.native_text(batch, line, [x + 2.0, y + 2.0 + 10.0 * i as f32], *color, true);
    }
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Hiện FPS (khung hình mỗi giây, đổi màu theo độ mượt), FPS thấp và số lần bấm mỗi giây \
         ở một góc màn hình."
    } else {
        "Frames a second (coloured by how smooth it is), the low frames and clicks a second, in \
         a corner of the screen."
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
        (0, false) => "Top left",
        (2, false) => "Bottom left",
        (3, false) => "Bottom right",
        (_, false) => "Top right",
        (0, true) => "Trên trái",
        (2, true) => "Dưới trái",
        (3, true) => "Dưới phải",
        (_, true) => "Trên phải",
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
        labels.push(format!("Góc: {}", corner_label(s.corner, vi)));
        labels.push(format!("FPS thấp: {}", if s.lows { on } else { off }));
        labels.push(format!("Số lần bấm (CPS): {}", if s.cps { on } else { off }));
        labels.push(format!("Nền: {}", if s.background { on } else { off }));
    } else {
        labels.push(format!("Corner: {}", corner_label(s.corner, vi)));
        labels.push(format!("Low frames: {}", if s.lows { on } else { off }));
        labels.push(format!("Clicks a second: {}", if s.cps { on } else { off }));
        labels.push(format!("Background: {}", if s.background { on } else { off }));
    }
}

pub(super) fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.corner = (s.corner + 1) % 4,
        1 => s.lows = !s.lows,
        2 => s.cps = !s.cps,
        3 => s.background = !s.background,
        _ => return,
    }
    store(game, s);
}
