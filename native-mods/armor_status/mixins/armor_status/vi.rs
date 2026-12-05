// Horizon PE: Armor Status in Vietnamese.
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
    "Hiện giáp đang mặc và vật trên tay với độ bền chính xác, tô màu giống hệt bản Java \
    gốc (Xanh lá/Vàng/Cam/Đỏ). Kích thước chỉnh được trong cài đặt.";

/// Whole texts, and the parts of a `Name: value` button, in Vietnamese.
const PHRASES: &[(&str, &str)] = &[
    ("Position", "Vị trí"),
    ("Durability", "Độ bền"),
    ("Hand items", "Vật trên tay"),
    ("Box background", "Nền hộp"),
    ("Show stack count", "Hiện số lượng"),
    ("Size", "Kích thước"),
    ("Hotbar left", "Bên trái thanh công cụ"),
    ("Hotbar right", "Bên phải thanh công cụ"),
    ("Top left", "Trên cùng bên trái"),
    ("Bottom left", "Dưới cùng bên trái"),
    ("Top right", "Trên cùng bên phải"),
    ("Bottom right", "Dưới cùng bên phải"),
    ("Remaining (1520)", "Còn lại (1520)"),
    ("Percent (97%)", "Phần trăm (97%)"),
    ("Fraction (1520/1561)", "Phân số (1520/1561)"),
    ("Main & off hand", "Tay chính & tay phụ"),
    ("Main hand only", "Chỉ tay chính"),
    ("Off hand only", "Chỉ tay phụ"),
    ("Off (Armor only)", "Không (chỉ giáp)"),
];

/// Texts with a number or a name in them: what comes before and after it in English, then in
/// Vietnamese. The part between is said on its own (a number stays as it is).
const PATTERNS: &[(&str, &str, &str, &str)] = &[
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
