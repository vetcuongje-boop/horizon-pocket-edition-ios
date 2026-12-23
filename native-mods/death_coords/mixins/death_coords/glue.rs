// Death Coordinates in the game: when the player dies, where it happened is kept (for this
// world), told in the chat and shown in a corner with the distance to it, as the Death
// Coordinates and Death Finder mods do. Written anew for Starling.
use super::{Game, Screen};
use horizon_client::extras::Corner;
use horizon_client::extras_hud::Corners;
use horizon_client::hud::HudBatch;
use horizon_client::mod_api::NativeMod;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub(super) const ID: &str = "death_coords";
const NAME: &str = "Death Coordinates";
const VERSION: &str = "1.0.0";
const BACKGROUND: u32 = 0x7800_0000;
const INK: u32 = 0xFFFF_FFFF;
const TITLE_INK: u32 = 0xFFFF_5555;

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    /// The box in a corner.
    pub hud: bool,
    /// A line in the chat on dying.
    pub chat: bool,
    /// 0 top left, 1 top right, 2 bottom left, 3 bottom right.
    pub corner: u8,
    /// Hidden again once the player is this close to the place (0: never).
    pub hide_near: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self { hud: true, chat: true, corner: 0, hide_near: 4 }
    }
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

fn flag(game: &Game<'_>, key: &str, default: bool) -> bool {
    game.native_setting(ID, key).map_or(default, |v| v.trim() != "false")
}

fn number(game: &Game<'_>, key: &str, most: u8, default: u8) -> u8 {
    game.native_setting(ID, key)
        .and_then(|v| v.trim().parse::<u8>().ok())
        .filter(|v| *v <= most)
        .unwrap_or(default)
}

pub(super) fn settings(game: &Game<'_>) -> Settings {
    let mut kept = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = *kept {
        return s;
    }
    let d = Settings::default();
    let s = Settings {
        hud: flag(game, "hud", d.hud),
        chat: flag(game, "chat", d.chat),
        corner: number(game, "corner", 3, d.corner),
        hide_near: number(game, "hide_near", 32, d.hide_near),
    };
    *kept = Some(s);
    s
}

fn store(game: &mut Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "hud", b(s.hud));
    game.native_set_setting(ID, "chat", b(s.chat));
    game.native_set_setting(ID, "corner", &s.corner.to_string());
    game.native_set_setting(ID, "hide_near", &s.hide_near.to_string());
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

// ---- the place ----------------------------------------------------------------------

/// Where the player last died: the block, its dimension and the world it was in.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Place {
    pub world: String,
    pub dimension: String,
    pub pos: [i32; 3],
}

impl Place {
    /// As kept in the settings: `world|dimension|x y z`.
    fn write(&self) -> String {
        let [x, y, z] = self.pos;
        format!("{}|{}|{x} {y} {z}", self.world, self.dimension)
    }

    fn read(text: &str) -> Option<Place> {
        let mut parts = text.trim().rsplitn(3, '|');
        let pos = parts.next()?;
        let dimension = parts.next()?.to_owned();
        let world = parts.next()?.to_owned();
        let mut numbers = pos.split_whitespace().map(|n| n.parse::<i32>().ok());
        let pos = [numbers.next()??, numbers.next()??, numbers.next()??];
        Some(Place { world, dimension, pos })
    }
}

/// The world this is: its folder's name, or the server's for a world elsewhere.
fn world_name(game: &Game<'_>) -> String {
    game.native_world_dir()
        .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "server".to_owned())
        .replace('|', "_")
}

static PLACE: Mutex<Option<Option<Place>>> = Mutex::new(None);
/// On the death screen at the last frame.
static DEAD: AtomicBool = AtomicBool::new(false);

fn place(game: &Game<'_>) -> Option<Place> {
    let mut kept = PLACE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = kept.as_ref() {
        return p.clone();
    }
    let p = game.native_setting(ID, "place").and_then(|t| Place::read(&t));
    *kept = Some(p.clone());
    p
}

fn set_place(game: &mut Game<'_>, p: Option<Place>) {
    let text = p.as_ref().map(Place::write).unwrap_or_default();
    game.native_set_setting(ID, "place", &text);
    *PLACE.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
}

fn dimension_name(id: &str, vi: bool) -> String {
    match (id, vi) {
        ("minecraft:overworld", false) => "Overworld".into(),
        ("minecraft:overworld", true) => "Thế giới chính".into(),
        ("minecraft:the_nether", _) => "Nether".into(),
        ("minecraft:the_end", _) => "The End".into(),
        _ => id.strip_prefix("minecraft:").unwrap_or(id).to_owned(),
    }
}

/// Each frame: the first frame of the death screen keeps where the player is.
pub(super) fn frame(game: &mut Game<'_>, _elapsed: Duration) {
    let dead = game.screen == Screen::Dead;
    let was = DEAD.swap(dead, Ordering::Relaxed);
    if !dead || was || !game.native_on(ID) {
        return;
    }
    let Some(p) = game.native_player() else {
        return;
    };
    let pos = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
    let here = Place { world: world_name(game), dimension: p.dimension.to_owned(), pos };
    let [x, y, z] = pos;
    let vi = vietnamese();
    let line = if vi {
        format!("Bạn đã chết tại {x} {y} {z} ({})", dimension_name(p.dimension, vi))
    } else {
        format!("You died at {x} {y} {z} ({})", dimension_name(p.dimension, vi))
    };
    set_place(game, Some(here));
    if settings(game).chat {
        game.native_chat(&line);
    }
}

/// The box: the place, and how far it is while in its dimension.
pub(super) fn hud(game: &mut Game<'_>, batch: &mut HudBatch, corners: &mut Corners) {
    if !game.native_on(ID) {
        return;
    }
    let s = settings(game);
    if !s.hud || !game.native_corner_shown(corner(s)) {
        return;
    }
    let Some(at) = place(game) else {
        return;
    };
    let Some(p) = game.native_player() else {
        return;
    };
    if at.world != world_name(game) {
        return;
    }
    let vi = vietnamese();
    let [x, y, z] = at.pos;
    let mut lines = vec![
        (if vi { "Nơi chết gần nhất" } else { "Last death" }.to_owned(), TITLE_INK),
        (format!("{x} {y} {z}"), INK),
    ];
    if at.dimension == p.dimension {
        let dx = f64::from(x) + 0.5 - p.x;
        let dy = f64::from(y) - p.y;
        let dz = f64::from(z) + 0.5 - p.z;
        let far = (dx * dx + dy * dy + dz * dz).sqrt();
        if s.hide_near > 0 && far <= f64::from(s.hide_near) && game.screen != Screen::Dead {
            return;
        }
        let way = compass(dx, dz);
        let label = if vi { "Cách" } else { "Distance" };
        lines.push((format!("{label}: {} m ({way})", far.round() as i64), INK));
    } else {
        lines.push((format!("({})", dimension_name(&at.dimension, vi)), INK));
    }
    let w = lines.iter().map(|(l, _)| game.native_text_width(l)).fold(0.0, f32::max) + 4.0;
    let h = 10.0 * lines.len() as f32 + 2.0;
    let (bx, by) = corners.place(corner(s), w, h);
    game.native_fill(batch, [bx, by, w, h], BACKGROUND);
    for (i, (line, ink)) in lines.iter().enumerate() {
        game.native_text(batch, line, [bx + 2.0, by + 2.0 + 10.0 * i as f32], *ink, true);
    }
}

/// Which way the place is, as a compass reads: north is -z, east +x.
fn compass(dx: f64, dz: f64) -> &'static str {
    const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let bearing = dx.atan2(-dz).to_degrees().rem_euclid(360.0);
    POINTS[((bearing + 22.5) / 45.0) as usize % 8]
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Tọa độ khi chết: khi bạn chết, nơi đó được ghi nhớ (theo từng thế giới), báo trong \
         khung chat và hiện ở một góc màn hình cùng khoảng cách và hướng đi tới đó."
    } else {
        "When the player dies, where it happened is remembered (for each world), told in the \
         chat and shown in a corner with the distance and the way back to it."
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

const HIDE_NEAR: [u8; 4] = [0, 4, 8, 16];

pub(super) fn page(game: &Game<'_>, mod_id: &str, labels: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let s = settings(game);
    let vi = vietnamese();
    let (on, off) = if vi { ("BẬT", "TẮT") } else { ("ON", "OFF") };
    let at = place(game).map_or_else(
        || if vi { "chưa có".to_owned() } else { "none".to_owned() },
        |p| format!("{} {} {}", p.pos[0], p.pos[1], p.pos[2]),
    );
    let near = if s.hide_near == 0 {
        if vi { "Không".to_owned() } else { "Never".to_owned() }
    } else {
        format!("{} m", s.hide_near)
    };
    if vi {
        labels.push(format!("Hiện trên màn hình: {}", if s.hud { on } else { off }));
        labels.push(format!("Báo trong chat: {}", if s.chat { on } else { off }));
        labels.push(format!("Góc: {}", corner_label(s.corner, vi)));
        labels.push(format!("Ẩn khi tới gần: {near}"));
        labels.push(format!("Xóa điểm đã lưu ({at})"));
    } else {
        labels.push(format!("Show on screen: {}", if s.hud { on } else { off }));
        labels.push(format!("Tell in chat: {}", if s.chat { on } else { off }));
        labels.push(format!("Corner: {}", corner_label(s.corner, vi)));
        labels.push(format!("Hide when near: {near}"));
        labels.push(format!("Forget the place ({at})"));
    }
}

pub(super) fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.hud = !s.hud,
        1 => s.chat = !s.chat,
        2 => s.corner = (s.corner + 1) % 4,
        3 => {
            let i = HIDE_NEAR.iter().position(|v| *v == s.hide_near).unwrap_or(0);
            s.hide_near = HIDE_NEAR[(i + 1) % HIDE_NEAR.len()];
        }
        4 => {
            set_place(game, None);
            return;
        }
        _ => return,
    }
    store(game, s);
}
