// Horizon PE: TreeFall in Vietnamese.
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
const DESCRIPTION: &str = "Dùng rìu chặt một khúc gỗ của cây tự nhiên là cả cây đổ xuống.";

/// Whole texts, and the parts of a `Name: value` button, in Vietnamese.
const PHRASES: &[(&str, &str)] = &[
    ("Felling", "Chặt cả cây"),
    ("Tool", "Công cụ"),
    ("axe", "rìu"),
    ("any tool", "công cụ bất kỳ"),
    ("anything, bare hands too", "bất cứ thứ gì, cả tay không"),
    ("Sneaking", "Khi ngồi"),
    ("cuts a single log", "chỉ chặt một khúc gỗ"),
    ("needed to fell", "bắt buộc để chặt cả cây"),
    ("makes no difference", "không ảnh hưởng"),
    ("Largest tree", "Cây lớn nhất"),
    ("Leaves needed", "Số lá cần có"),
    ("0 (any log structure)", "0 (mọi cấu trúc gỗ)"),
    ("Break the leaves", "Phá cả lá"),
    ("Cut time", "Thời gian chặt"),
    ("as one log", "như một khúc gỗ"),
    ("grows with the tree", "tăng theo kích thước cây"),
    ("Extra time per log", "Thêm thời gian mỗi khúc gỗ"),
    ("Longest cut", "Thời gian chặt tối đa"),
    ("Tool wear", "Hao mòn công cụ"),
    ("every log", "mỗi khúc gỗ"),
    ("once per tree", "một lần mỗi cây"),
    ("logs x factor", "số khúc gỗ x hệ số"),
    ("none", "không"),
    ("Wear factor", "Hệ số hao mòn"),
    ("Keep durability", "Giữ lại độ bền"),
    ("0 (tool may break)", "0 (công cụ có thể gãy)"),
    ("Hunger", "Đói"),
    ("cut log only", "chỉ khúc gỗ bị chặt"),
    ("Drops at the stump", "Rơi đồ tại gốc cây"),
    ("Replant a sapling", "Trồng lại cây non"),
    ("Huge mushrooms", "Nấm khổng lồ"),
    ("Woods", "Loại gỗ"),
    ("all", "tất cả"),
    ("Reset to defaults (woods kept)", "Khôi phục mặc định (giữ danh sách gỗ)"),
    ("Reset to defaults", "Khôi phục mặc định"),
];

/// Texts with a number or a name in them: what comes before and after it in English, then in
/// Vietnamese. The part between is said on its own (a number stays as it is).
const PATTERNS: &[(&str, &str, &str, &str)] = &[
    ("", " logs", "", " khúc gỗ"),
    ("", "x one log", "", "x một khúc gỗ"),
    ("", " per log", "", " mỗi khúc gỗ"),
    ("", " (config.json, click to reload)", "", " (config.json, bấm để đọc lại)"),
    ("", " (click to reload)", "", " (bấm để đọc lại)"),
    ("all but ", "", "tất cả trừ ", ""),
    ("", " allowed", "", " được phép"),
];

/// The woods lists when both have some: `3 allowed, 2 denied`.
fn special(en: &str) -> Option<String> {
    let (allowed, denied) = en.strip_suffix(" denied")?.split_once(" allowed, ")?;
    let number = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    (number(allowed) && number(denied)).then(|| format!("{allowed} được phép, {denied} bị chặn"))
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
