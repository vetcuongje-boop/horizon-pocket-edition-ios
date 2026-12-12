// Horizon PE: Horizon Physics in Vietnamese.
// The mod's own text stays English (its tests read it); while the game's language is Vietnamese,
// its row in Options > Mods and its settings buttons are said in Vietnamese from the tables
// below. Whatever they lack stays English.
//
// The values a button shows are the mod's own words (`On`, `Off`, `Ragdoll`, `Earth`, `Calm`),
// which the tables carry too: a `Name: value` button says both halves in Vietnamese.

/// Whether the game's language is Vietnamese (`vi_vn`).
fn on() -> bool {
    horizon_client::lang::code()
        .to_ascii_lowercase()
        .starts_with("vi")
}

/// The mod's description in Vietnamese.
const DESCRIPTION: &str =
    "Mọi thứ đều có vật lý: khối vỡ vụn, vật phẩm rơi, khói lửa, vết chân trên tuyết, sóng nước, \
    cây cối đung đưa và gió thổi. Mỗi thứ bật tắt riêng, kèm trọng lực, gió và số mảnh vỡ.";

/// Whole texts, and the parts of a `Name: value` button, in Vietnamese.
const PHRASES: &[(&str, &str)] = &[
    // Names of the settings buttons.
    ("Crumbling blocks", "Khối vỡ vụn"),
    ("Mob deaths", "Cái chết của sinh vật"),
    ("Item physics", "Vật lý vật phẩm"),
    ("Explosions", "Vụ nổ"),
    ("Smoke and fire", "Khói và lửa"),
    ("Snow footprints", "Vết chân trên tuyết"),
    ("Leads and fishing lines", "Dây dắt và dây câu"),
    ("Cloth capes", "Áo choàng vải"),
    ("Water waves (shader pack)", "Sóng nước (gói shader)"),
    ("Swaying plants (shader pack)", "Cây cối đung đưa (gói shader)"),
    ("Liquids (beta)", "Chất lỏng (thử nghiệm)"),
    ("Wind", "Gió"),
    ("Gravity", "Trọng lực"),
    ("Pieces per block", "Số mảnh mỗi khối"),
    ("Pieces stay for", "Mảnh tồn tại"),
    ("Block pieces", "Mảnh của khối"),
    ("Collapsing structures", "Kết cấu sụp đổ"),
    ("Weather particles", "Hạt thời tiết"),
    // Buttons that are actions.
    ("Clear all pieces", "Xoá hết mảnh vỡ"),
    ("Run the quick setup again", "Chạy lại thiết lập nhanh"),
    // Values.
    ("On", "Bật"),
    ("Off", "Tắt"),
    ("Ragdoll", "Mềm nhũn"),
    ("Blocky", "Khối vuông"),
    ("Fractured", "Nứt vỡ"),
    ("Particles", "Hạt"),
    ("Crumbled voxel", "Voxel vụn"),
    ("Earth", "Trái Đất"),
    ("Moon", "Mặt Trăng"),
    ("Mars", "Sao Hoả"),
    ("Pluto", "Sao Diêm Vương"),
    ("Zero", "Không"),
    ("Few", "Ít"),
    ("Normal", "Vừa"),
    ("Many", "Nhiều"),
    ("Calm", "Lặng"),
    ("Breeze", "Gió nhẹ"),
    ("Strong", "Gió mạnh"),
];

/// Texts with a number or a unit in them: what comes before and after it in English, then in
/// Vietnamese. The part between is said on its own.
const PATTERNS: &[(&str, &str, &str, &str)] = &[
    // `Pieces stay for: 30 s`, `10 s` and `5 min` are values of their own.
    ("", " s", "", " giây"),
    ("", " min", "", " phút"),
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
        (!middle.is_empty() && middle.len() < en.len())
            .then(|| format!("{vi_before}{}{vi_after}", label(middle)))
    })
}

/// One text of the mod in Vietnamese: the whole of it, else `Name: value` part by part, its
/// leading spaces kept.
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
pub fn buttons(buttons: &mut [String]) {
    if on() {
        for button in buttons {
            *button = label(button);
        }
    }
}

/// The mod's row it just added to Options > Mods, in Vietnamese while the game is.
pub fn rows(rows: &mut [crate::game::native_hooks::NativeMod]) {
    if on() {
        for row in rows {
            row.description = DESCRIPTION.to_owned();
            for key in &mut row.keys {
                key[1] = label(&key[1]);
            }
        }
    }
}
