// Horizon PE: BiomeCompass in Vietnamese.
// The mod's own text stays English (its tests read it); while the game's language is Vietnamese,
// its row in Options > Mods, its keys and its settings buttons are said in Vietnamese from the
// tables below. Whatever they lack stays English.
use crate::game::native_hooks::NativeMod;

/// Whether the game's language is Vietnamese (`vi_vn`).
fn on() -> bool {
    horizon_client::lang::code()
        .to_ascii_lowercase()
        .starts_with("vi")
}

/// The mod's description in Vietnamese.
const DESCRIPTION: &str =
    "Một chiếc La bàn quần xã chế tạo được: nhấp chuột phải, chọn một quần xã và kim sẽ \
    chỉ tới nơi gần nhất.";

/// Whole texts, and the parts of a `Name: value` button, in Vietnamese.
const PHRASES: &[(&str, &str)] = &[
    ("Search radius", "Bán kính tìm kiếm"),
    ("Sample spacing", "Khoảng cách lấy mẫu"),
    ("Samples per tick", "Số mẫu mỗi tick"),
    ("Heights searched", "Độ cao tìm kiếm"),
    ("every 64 blocks (caves too)", "mỗi 64 khối (cả hang động)"),
    ("yours only", "chỉ độ cao của bạn"),
    ("Compass HUD", "HUD la bàn"),
    ("top left", "trên cùng bên trái"),
    ("top right", "trên cùng bên phải"),
    ("bottom left", "dưới cùng bên trái"),
    ("bottom right", "dưới cùng bên phải"),
    ("Only while holding a compass", "Chỉ khi cầm la bàn"),
    ("Action bar while holding the Biome Compass", "Thanh thông báo khi cầm La bàn quần xã"),
    ("Teleport (/biomecompass tp)", "Dịch chuyển (/biomecompass tp)"),
    ("operators", "chỉ quản trị viên"),
    ("Reset to defaults", "Khôi phục mặc định"),
    ("Read config.txt again", "Đọc lại config.txt"),
];

/// Texts with a number or a name in them: what comes before and after it in English, then in
/// Vietnamese. The part between is said on its own (a number stays as it is).
const PATTERNS: &[(&str, &str, &str, &str)] = &[
    ("", " blocks", "", " khối"),
];

/// A text this mod says in a shape the tables cannot: none.
fn special(_en: &str) -> Option<String> {
    None
}

/// A whole text, or one of `PATTERNS`, in Vietnamese.
fn phrase(en: &str) -> Option<String> {
    if let Some(vi) = special(en) {
        return Some(vi);
    }
    if let Some((_, vi)) = PHRASES.iter().find(|(e, _)| *e == en) {
        return Some((*vi).to_owned());
    }
    PATTERNS.iter().find_map(|(before, after, vi_before, vi_after)| {
        let middle = en.strip_prefix(before)?.strip_suffix(after)?;
        // Shorter each time: the part between is said with `label` again.
        (!middle.is_empty() && middle.len() < en.len())
            .then(|| format!("{vi_before}{}{vi_after}", label(middle)))
    })
}

/// One text of the mod in Vietnamese: the whole of it, else `Name: value` part by part, its
/// leading spaces kept. `ON` and `OFF` stay: the page shows them as the game's own On and Off.
pub fn label(en: &str) -> String {
    let text = en.trim_start();
    let indent = &en[..en.len() - text.len()];
    if let Some(vi) = phrase(text) {
        return format!("{indent}{vi}");
    }
    match text.rsplit_once(": ") {
        Some((name, value)) => {
            let value = phrase(value).unwrap_or_else(|| value.to_owned());
            format!("{indent}{}: {value}", label(name))
        }
        None => en.to_owned(),
    }
}

/// The settings buttons the mod just added, in Vietnamese while the game is.
#[allow(dead_code)]
pub fn buttons(buttons: &mut [String]) {
    if on() {
        for button in buttons {
            *button = label(button);
        }
    }
}

/// The mod's row it just added to Options > Mods, in Vietnamese while the game is.
#[allow(dead_code)]
pub fn rows(rows: &mut [NativeMod]) {
    if on() {
        for row in rows {
            row.description = DESCRIPTION.to_owned();
            for key in &mut row.keys {
                key[1] = label(&key[1]);
            }
        }
    }
}
