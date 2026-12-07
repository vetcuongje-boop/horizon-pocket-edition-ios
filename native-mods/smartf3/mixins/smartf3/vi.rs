// Horizon PE: SmartF3 in Vietnamese.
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
    "Màn hình gỡ lỗi F3 gọn gàng hơn: vẫn đủ thông tin nhưng chia thành các mô-đun có \
    màu, ẩn và sắp xếp lại được.";

/// Whole texts, and the parts of a `Name: value` button, in Vietnamese.
const PHRASES: &[(&str, &str)] = &[
    ("Debug screen", "Màn hình gỡ lỗi"),
    ("vanilla F3", "F3 gốc"),
    ("Layout", "Bố cục"),
    ("compact", "gọn"),
    ("full", "đầy đủ"),
    ("Text shadow", "Bóng chữ"),
    ("Background", "Nền"),
    ("grey (vanilla)", "xám (gốc)"),
    ("dark", "tối"),
    ("none", "không có"),
    ("Gap between modules", "Khoảng cách giữa các mô-đun"),
    ("Server", "Máy chủ"),
    ("Coordinates", "Tọa độ"),
    ("Facing", "Hướng nhìn"),
    ("World", "Thế giới"),
    ("Biome", "Quần xã"),
    ("Light", "Ánh sáng"),
    ("Chart keys", "Phím biểu đồ"),
    ("System (memory, CPU, GPU)", "Hệ thống (bộ nhớ, CPU, GPU)"),
    ("Rendering", "Kết xuất"),
    ("Targeted block", "Khối đang nhắm"),
    ("Targeted fluid", "Chất lỏng đang nhắm"),
    ("Targeted entity", "Thực thể đang nhắm"),
    ("shown", "hiện"),
    ("hidden", "ẩn"),
    ("Label colour", "Màu nhãn"),
    ("Value colour", "Màu giá trị"),
    ("Column", "Cột"),
    ("left", "trái"),
    ("right", "phải"),
    ("White", "Trắng"),
    ("F3 Grey", "Xám F3"),
    ("Grey", "Xám"),
    ("Dark Grey", "Xám đậm"),
    ("Black", "Đen"),
    ("Red", "Đỏ"),
    ("Gold", "Vàng kim"),
    ("Yellow", "Vàng"),
    ("Green", "Xanh lá"),
    ("Aqua", "Xanh nhạt"),
    ("Blue", "Xanh dương"),
    ("Light Purple", "Tím nhạt"),
    ("Dark Red", "Đỏ đậm"),
    ("Dark Green", "Xanh lá đậm"),
    ("Dark Aqua", "Xanh lơ đậm"),
    ("Dark Blue", "Xanh dương đậm"),
    ("Dark Purple", "Tím đậm"),
    ("Reset to defaults", "Khôi phục mặc định"),
];

/// Texts with a number or a name in them: what comes before and after it in English, then in
/// Vietnamese. The part between is said on its own (a number stays as it is).
const PATTERNS: &[(&str, &str, &str, &str)] = &[
    ("Module ", "", "Mô-đun ", ""),
    ("", " (click for the next)", "", " (bấm để sang mục sau)"),
    ("", " (click to read it again)", "", " (bấm để đọc lại)"),
];

/// The Move buttons: `Move up (3rd of 5 in the left column)`, `Move down (already last in the
/// right column)`.
fn special(en: &str) -> Option<String> {
    let (way, rest) = match en.strip_prefix("Move up (") {
        Some(rest) => ("Dời lên", rest),
        None => ("Dời xuống", en.strip_prefix("Move down (")?),
    };
    let (what, column) = rest.strip_suffix(" column)")?.rsplit_once(" in the ")?;
    let column = match column {
        "left" => "trái",
        "right" => "phải",
        _ => return None,
    };
    let what = match what {
        "already first" => "đã ở đầu".to_owned(),
        "already last" => "đã ở cuối".to_owned(),
        _ => {
            let (place, count) = what.split_once(" of ")?;
            let place: String = place.chars().take_while(char::is_ascii_digit).collect();
            format!("thứ {place}/{count}")
        }
    };
    Some(format!("{way} ({what} trong cột {column})"))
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
