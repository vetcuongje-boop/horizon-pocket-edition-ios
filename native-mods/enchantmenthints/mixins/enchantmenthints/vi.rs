// Horizon PE: Enchantment Hints in Vietnamese.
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
    "Một gợi ý ngắn dưới mỗi phù phép trong chú thích vật phẩm (luôn hiện, hoặc khi giữ \
    Shift).";

/// Whole texts, and the parts of a `Name: value` button, in Vietnamese.
const PHRASES: &[(&str, &str)] = &[
    ("Show hints", "Hiện gợi ý"),
    ("always", "luôn luôn"),
    ("while Shift is held", "khi giữ Shift"),
    ("Hold-Shift reminder", "Nhắc giữ Shift"),
    ("Colour", "Màu"),
    ("dark gray", "xám đậm"),
    ("gray", "xám"),
    ("white", "trắng"),
    ("yellow", "vàng"),
    ("gold", "vàng kim"),
    ("green", "xanh lá"),
    ("dark green", "xanh lá đậm"),
    ("aqua", "xanh nhạt"),
    ("dark aqua", "xanh lơ đậm"),
    ("blue", "xanh dương"),
    ("dark blue", "xanh dương đậm"),
    ("light purple", "tím nhạt"),
    ("dark purple", "tím đậm"),
    ("red", "đỏ"),
    ("dark red", "đỏ đậm"),
    ("Line width", "Độ rộng dòng"),
    ("no wrapping", "không xuống dòng"),
    ("Items", "Vật phẩm"),
    ("books and gear", "sách và trang bị"),
    ("enchanted books only", "chỉ sách phù phép"),
    ("Reset to defaults", "Khôi phục mặc định"),
];

/// Texts with a number or a name in them: what comes before and after it in English, then in
/// Vietnamese. The part between is said on its own (a number stays as it is).
const PATTERNS: &[(&str, &str, &str, &str)] = &[
    ("", " (click to reload)", "", " (bấm để đọc lại)"),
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
