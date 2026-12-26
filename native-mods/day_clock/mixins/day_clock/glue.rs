// Day Clock in the game: the world's day and its time of day (as a clock item would read it)
// in a box in a corner, with the real time too if wanted, as Day Counter and Better Clock do.
// Written anew for Starling.
use super::Game;
use horizon_client::extras::Corner;
use horizon_client::extras_hud::Corners;
use horizon_client::hud::HudBatch;
use horizon_client::mod_api::NativeMod;
use std::sync::Mutex;

pub(super) const ID: &str = "day_clock";
const NAME: &str = "Day Clock";
const VERSION: &str = "1.0.0";
const BACKGROUND: u32 = 0x7800_0000;
const INK: u32 = 0xFFFF_FFFF;
const DIM_INK: u32 = 0xFFAA_AAAA;

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    /// 0 top left, 1 top right, 2 bottom left, 3 bottom right.
    pub corner: u8,
    /// Hours to 24 rather than AM and PM.
    pub hours24: bool,
    /// The real time as a second line.
    pub real: bool,
    /// The day's number.
    pub day: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { corner: 1, hours24: true, real: false, day: true }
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
        hours24: flag(game, "hours24", d.hours24),
        real: flag(game, "real", d.real),
        day: flag(game, "day", d.day),
    };
    *kept = Some(s);
    s
}

fn store(game: &mut Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "corner", &s.corner.to_string());
    game.native_set_setting(ID, "hours24", b(s.hours24));
    game.native_set_setting(ID, "real", b(s.real));
    game.native_set_setting(ID, "day", b(s.day));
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

// ---- the clock ----------------------------------------------------------------------

/// The day's number (the first is 1) and the hour and minute of `day_time`: tick 0 is
/// sunrise, 06:00, and a day is 24000 ticks.
pub(super) fn reading(day_time: i64) -> (i64, u32, u32) {
    let day = day_time.div_euclid(24_000) + 1;
    let of_day = (day_time.rem_euclid(24_000) + 6_000) % 24_000;
    let hour = (of_day / 1_000) as u32;
    let minute = (of_day % 1_000 * 60 / 1_000) as u32;
    (day, hour, minute)
}

pub(super) fn time_text(hour: u32, minute: u32, hours24: bool) -> String {
    if hours24 {
        return format!("{hour:02}:{minute:02}");
    }
    let half = if hour < 12 { "AM" } else { "PM" };
    let h = match hour % 12 {
        0 => 12,
        h => h,
    };
    format!("{h}:{minute:02} {half}")
}

/// The box: the day and the world's time (the time only where the sun goes round), and the
/// real time.
pub(super) fn hud(game: &mut Game<'_>, batch: &mut HudBatch, corners: &mut Corners) {
    if !game.native_on(ID) {
        return;
    }
    let s = settings(game);
    if !game.native_corner_shown(corner(s)) {
        return;
    }
    let Some(clock) = game.native_clock() else {
        return;
    };
    let vi = vietnamese();
    let (day, hour, minute) = reading(clock.day_time);
    let overworld = game.native_player().is_none_or(|p| p.dimension == "minecraft:overworld");
    let mut first = String::new();
    if s.day {
        first = if vi { format!("Ngày {day}") } else { format!("Day {day}") };
    }
    if overworld {
        if !first.is_empty() {
            first.push_str("  ");
        }
        first.push_str(&time_text(hour, minute, s.hours24));
    }
    let mut lines: Vec<(String, u32)> = Vec::with_capacity(2);
    if !first.is_empty() {
        lines.push((first, INK));
    }
    if s.real {
        let now = chrono::Local::now();
        let real = if s.hours24 {
            now.format("%H:%M").to_string()
        } else {
            now.format("%-I:%M %p").to_string()
        };
        let label = if vi { "Giờ thực" } else { "Real" };
        lines.push((format!("{label}: {real}"), DIM_INK));
    }
    if lines.is_empty() {
        return;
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
        "Đồng hồ ngày: số ngày của thế giới và giờ trong game (như đồng hồ trong game chỉ) \
         ở một góc màn hình, có thể kèm giờ thực."
    } else {
        "The world's day and its time of day (as a clock item reads it) in a corner, with the \
         real time too if wanted."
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
        labels.push(format!("Kiểu giờ: {}", if s.hours24 { "24 giờ" } else { "12 giờ (AM/PM)" }));
        labels.push(format!("Giờ thực: {}", if s.real { on } else { off }));
        labels.push(format!("Số ngày: {}", if s.day { on } else { off }));
    } else {
        labels.push(format!("Corner: {}", corner_label(s.corner, vi)));
        labels.push(format!("Hours: {}", if s.hours24 { "24" } else { "12 (AM/PM)" }));
        labels.push(format!("Real time: {}", if s.real { on } else { off }));
        labels.push(format!("Day number: {}", if s.day { on } else { off }));
    }
}

pub(super) fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.corner = (s.corner + 1) % 4,
        1 => s.hours24 = !s.hours24,
        2 => s.real = !s.real,
        3 => s.day = !s.day,
        _ => return,
    }
    store(game, s);
}
