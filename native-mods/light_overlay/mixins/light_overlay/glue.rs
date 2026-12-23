// Light Overlay in the game: the light level of the block the crosshair is on, drawn in a
// corner — red where a mob could spawn (light at or under the spawn threshold), yellow one
// above it, green safe. Written for Starling's HNMod channel; the behaviour is the well-
// known F7-style light overlay's, the code is this mod's own.
use super::Game;
use horizon_client::extras::Corner;
use horizon_client::extras_hud::Corners;
use horizon_client::hud::HudBatch;
use horizon_client::mod_api::NativeMod;
use std::sync::Mutex;

pub(super) const ID: &str = "light_overlay";
const NAME: &str = "Light Overlay";
const VERSION: &str = "1.0.0";
const KEY: &str = "toggle";
const DEFAULT_KEY: &str = "key.keyboard.f7";
const BACKGROUND: u32 = 0x7800_0000;
const GOOD: u32 = 0xFF55_FF55;
const FAIR: u32 = 0xFFFF_FF55;
const POOR: u32 = 0xFFFF_5555;

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    /// 0 top left, 1 top right, 2 bottom left, 3 bottom right.
    pub corner: u8,
    /// Light at or under this many levels is drawn red (a mob could spawn there).
    pub threshold: u8,
    /// A box behind the text.
    pub background: bool,
    /// The readout itself, off with the Light Overlay key or its page's button.
    pub visible: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { corner: 2, threshold: 0, background: true, visible: true }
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
        threshold: game
            .native_setting(ID, "threshold")
            .and_then(|v| v.trim().parse::<u8>().ok())
            .filter(|v| *v <= 15)
            .unwrap_or(d.threshold),
        background: flag(game, "background", d.background),
        visible: flag(game, "visible", d.visible),
    };
    *kept = Some(s);
    s
}

fn store(game: &mut Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "corner", &s.corner.to_string());
    game.native_set_setting(ID, "threshold", &s.threshold.to_string());
    game.native_set_setting(ID, "background", b(s.background));
    game.native_set_setting(ID, "visible", b(s.visible));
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

// ---- the box ------------------------------------------------------------------------

pub(super) fn hud(game: &mut Game<'_>, batch: &mut HudBatch, corners: &mut Corners) {
    if !game.native_on(ID) || game.player.is_none() {
        return;
    }
    let s = settings(game);
    if !s.visible || !game.native_corner_shown(corner(s)) {
        return;
    }
    let Some((_, hit)) = game.view_hit() else {
        return;
    };
    let (block_light, sky_light) =
        game.native_light([hit.block_x, hit.block_y, hit.block_z]);
    let level = block_light.max(sky_light);
    let color = if level <= s.threshold {
        POOR
    } else if level == s.threshold + 1 {
        FAIR
    } else {
        GOOD
    };
    let line = if vietnamese() {
        format!("Ánh sáng: {level}")
    } else {
        format!("Light: {level}")
    };
    let w = game.native_text_width(&line) + 4.0;
    let h = 12.0;
    let (x, y) = corners.place(corner(s), w, h);
    if s.background {
        game.native_fill(batch, [x, y, w, h], BACKGROUND);
    }
    game.native_text(batch, &line, [x + 2.0, y + 1.0], color, true);
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Mức sáng của khối mà tâm ngắm đang nhìn, ở một góc màn hình: đỏ nơi quái có thể sinh, \
         vàng sát ngưỡng, xanh an toàn. Nhấn phím Light Overlay (mặc định F7, hoặc gán một nút \
         cảm ứng) ẩn/hiện."
    } else {
        "The light level of the block the crosshair is on, in a corner of the screen: red where \
         a mob could spawn, yellow one above the threshold, green safe. The Light Overlay key \
         (F7 by default, or a touch button bound to it) hides and shows it."
    };
    let label = if vietnamese() { "Bật/tắt Light Overlay" } else { "Toggle Light Overlay" };
    mods.push(NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: description.into(),
        keys: vec![[KEY.into(), label.into(), DEFAULT_KEY.into()]],
    });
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
        labels.push(format!("Đỏ khi sáng ≤ {}", s.threshold));
        labels.push(format!("Nền: {}", if s.background { on } else { off }));
        labels.push(format!("Hiện: {}", if s.visible { on } else { off }));
    } else {
        labels.push(format!("Corner: {}", corner_label(s.corner, vi)));
        labels.push(format!("Red at light ≤ {}", s.threshold));
        labels.push(format!("Background: {}", if s.background { on } else { off }));
        labels.push(format!("Visible: {}", if s.visible { on } else { off }));
    }
}

pub(super) fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.corner = (s.corner + 1) % 4,
        1 => s.threshold = (s.threshold + 1) % 16,
        2 => s.background = !s.background,
        3 => s.visible = !s.visible,
        _ => return,
    }
    store(game, s);
}

/// The Light Overlay key: show or hide the readout.
pub(super) fn key(game: &mut Game<'_>, key: &str, pressed: bool) {
    if !pressed || key != game.native_mod_key(ID, KEY, DEFAULT_KEY) || !game.native_playing() {
        return;
    }
    let mut s = settings(game);
    s.visible = !s.visible;
    store(game, s);
}
