//! Starling: every code mod's page in Options > Mods has settings, as a Java mod's config
//! screen does (Mod Menu with Cloth Config's auto config). Besides the settings a mod registers
//! (`Registrar::register_setting`) or its old buttons (`native_settings`), the page shows each
//! value of the mod's own config files in `config/` (the files `ConfigPath::owned_by` gives it:
//! `<id>.toml`, `<id>-client.toml`, `<id>.json`, `<id>.properties`, `<id>/…`):
//!
//! - `true`/`false` as a switch;
//! - a number as a slider, its range from the file's comment when it says one (NeoForge's
//!   `# Range: 0 ~ 100`, `# Range: > 1`), else around its value;
//! - a string with `# Allowed Values: A, B, C` as a choice; `#RRGGBB` as a colour;
//! - any other string shown as it is.
//!
//! A change is written back into the file at once (a TOML or `.properties` line keeps its
//! comments; JSON is written again whole), and the game's config watcher hands the mod the new
//! text within a second (`native_configs.rs`), as an edit by hand would.
//!
//! A mod that has neither settings nor config files still gets a page: its On switch (the same
//! as the Mods list's), so no mod is left without one.
use crate::game::ClientGame;
use sunrise_client::mod_list::{NativeSetting, NativeSettingValue};
use sunrise_gameplay_common::game::native_hooks::base::BaseGameExt1 as _;
use std::path::{Path, PathBuf};

/// The keys of the settings this file adds, so that a change on the page comes back here.
const ACTION: &str = "horizon_pe.auto.action.";
fn shortcuts(id: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    match id {
        "ans_beyond" => &[("animations", "Animation studio", "Tuỳ chỉnh hoạt ảnh")],
        "musica" => &[
            ("lyrics", "Music & lyrics", "Nhạc và lời bài hát"),
            ("lyrics list", "Playlist", "Danh sách phát"),
            ("lyrics play", "Play / stop", "Phát / dừng"),
            ("lyrics next", "Next track", "Bài tiếp theo"),
            ("lyrics previous", "Previous track", "Bài trước"),
            (
                "lyrics toggle",
                "Show / hide lyrics",
                "Hiện / ẩn lời bài hát",
            ),
            (
                "lyrics sooner",
                "Lyrics 100 ms earlier",
                "Lời sớm hơn 100 ms",
            ),
            ("lyrics later", "Lyrics 100 ms later", "Lời trễ hơn 100 ms"),
            (
                "lyrics pause",
                "Pause / resume external lyrics",
                "Tạm dừng / tiếp tục lời nhạc ngoài",
            ),
        ],
        "building_generator" => &[
            ("buildgen", "Building editor", "Thiết kế công trình"),
            (
                "buildgen here",
                "Move preview in front",
                "Đặt bản xem trước ở phía trước",
            ),
        ],
        "cpm_horizon" => &[
            ("modelmenu", "Gestures", "Cử chỉ"),
            ("modelnext", "Next model", "Mẫu tiếp theo"),
            ("modelshow", "Show / hide models", "Hiện / ẩn mô hình"),
        ],
        "voicechat_client" => &[
            ("svc", "Voice & microphone", "Giọng nói và micro"),
            ("svc mute", "Mute microphone", "Tắt micro"),
        ],
        "gliders" => &[(
            "glide",
            "Equipped glider: open / fold",
            "Đeo dù trước · Mở / gập",
        )],
        "iceandfire_rust" => &[
            (
                "dragon fire",
                "Mounted: breath (1 s)",
                "Cưỡi rồng: phun lửa 1 giây",
            ),
            ("dragon bite", "Mounted: bite", "Cưỡi rồng: cắn"),
            (
                "dragon down",
                "Mounted: descend (1 s)",
                "Cưỡi rồng: hạ thấp 1 giây",
            ),
        ],
        _ => &[],
    }
}
const AUTO: &str = "horizon_pe.auto.";
/// A config value: `AUTO` + `cfg.` + file + `\u{1f}` + the value's path (dotted for TOML and
/// JSON, the key for `.properties`).
const CFG: &str = "horizon_pe.auto.cfg.";
/// A config file's title row (no value: an action of nothing).
const HEADER: &str = "horizon_pe.auto.header";
/// The mod's On switch.
const ENABLED: &str = "horizon_pe.auto.enabled";
/// The most values one page shows (a huge config would make a page nobody scrolls).
const MOST: usize = 240;
/// The longest string value shown.
const LONGEST: usize = 48;
/// A config file's title row's tooltip: key, English, Vietnamese.
const FILE_TIP: (&str, &str, &str) = (
    "horizon_pe.auto_settings.file.tooltip",
    "Changes are written into the file at once; the mod reads them within a second.",
    "Thay đổi được ghi ngay vào tệp; mod đọc lại trong vòng một giây.",
);
/// The On switch's tooltip: key, English, Vietnamese.
const ENABLED_TIP: (&str, &str, &str) = (
    "horizon_pe.auto_settings.enabled.tooltip",
    "The same switch as on the Mods list. This mod has no other settings or config files.",
    "Giống công tắc ở danh sách Mods. Mod này chưa có cài đặt hay tệp cấu hình nào khác.",
);

fn vietnamese() -> bool {
    sunrise_client::lang::code()
        .to_ascii_lowercase()
        .starts_with("vi")
}

/// `key`'s translation when the language has one, else this edition's English or Vietnamese.
fn say(key: &str, en: &str, vi: &str) -> String {
    let fallback = if vietnamese() { vi } else { en };
    sunrise_client::lang::get_or(key, fallback)
}

/// The kinds of file the page reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Format {
    Toml,
    Json,
    Properties,
}

fn format_of(path: &Path) -> Option<Format> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "toml" => Some(Format::Toml),
        "json" => Some(Format::Json),
        "properties" | "cfg" | "ini" | "txt" => Some(Format::Properties),
        _ => None,
    }
}

/// One value of a config file.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
}

/// What a value's comment says of it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Hint {
    range: Option<(f64, f64)>,
    allowed: Vec<String>,
    comment: Option<String>,
}

/// A value found in a file: where, what and what its comment says.
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    path: Vec<String>,
    value: Value,
    hint: Hint,
}

/// The files of `config_dir` mod `mod_id` owns, by their paths in it, in name order.
fn owned_files(config_dir: &Path, mod_id: &str) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(dir) = std::fs::read_dir(config_dir) else {
        return found;
    };
    for entry in dir.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        if path.is_dir() {
            if name != mod_id {
                continue;
            }
            let Ok(inner) = std::fs::read_dir(&path) else {
                continue;
            };
            for file in inner.flatten() {
                let inner_name = file.file_name().to_string_lossy().to_string();
                if file.path().is_file() && format_of(&file.path()).is_some() {
                    found.push(format!("{name}/{inner_name}"));
                }
            }
        } else if path.is_file()
            && format_of(&path).is_some()
            && mod_api::ConfigPath::new(&name).is_ok_and(|p| p.owned_by(mod_id))
        {
            found.push(name);
        }
    }
    found.sort();
    found
}

// ---- reading --------------------------------------------------------------------------------

/// A TOML value as written on its line, if it is one this page shows.
fn toml_scalar(raw: &str) -> Option<Value> {
    let table: toml::Table = toml::from_str(&format!("v = {raw}")).ok()?;
    match table.get("v")? {
        toml::Value::Boolean(b) => Some(Value::Bool(*b)),
        toml::Value::Integer(i) => Some(Value::Int(*i)),
        toml::Value::Float(f) => Some(Value::Float(*f)),
        toml::Value::String(s) => Some(Value::Text(s.clone())),
        _ => None,
    }
}

/// A line's key: bare, or quoted.
fn unquote_key(key: &str) -> String {
    let key = key.trim();
    key.strip_prefix('"')
        .and_then(|k| k.strip_suffix('"'))
        .or_else(|| key.strip_prefix('\'').and_then(|k| k.strip_suffix('\'')))
        .unwrap_or(key)
        .to_owned()
}

/// A `[section.sub]` header's path.
fn section_path(header: &str) -> Vec<String> {
    header
        .split('.')
        .map(unquote_key)
        .filter(|s| !s.is_empty())
        .collect()
}

/// Where a value ends on its line, before a trailing comment (a `#` outside quotes).
fn value_end(rest: &str) -> usize {
    let (mut quote, mut escaped) = (None, false);
    for (i, c) in rest.char_indices() {
        match quote {
            Some(q) => {
                if escaped {
                    escaped = false;
                } else if c == '\\' && q == '"' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
            }
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '#' => return i,
            None => {}
        }
    }
    rest.len()
}

/// What the comment lines above a value say of it.
fn hint_of(comments: &[String]) -> Hint {
    let mut hint = Hint::default();
    let mut text = Vec::new();
    for line in comments {
        let lower = line.to_ascii_lowercase();
        if let Some(at) = lower.find("range:") {
            hint.range = parse_range(&line[at + 6..]);
            continue;
        }
        if let Some(at) = lower.find("allowed values:") {
            hint.allowed = line[at + 15..]
                .split(',')
                .map(|s| s.trim().trim_matches('"').to_owned())
                .filter(|s| !s.is_empty())
                .collect();
            continue;
        }
        if !line.trim().is_empty() && !lower.starts_with("default:") {
            text.push(line.trim().to_owned());
        }
    }
    if !text.is_empty() {
        hint.comment = Some(text.join(" "));
    }
    hint
}

/// `0 ~ 100`, `0.0 ~ 1.0`, `> 1`, `< 10`, `[0, 100]`, `0-100` as (min, max): an open end is
/// None's side filled in later.
fn parse_range(text: &str) -> Option<(f64, f64)> {
    let text = text.trim().trim_start_matches('[').trim_end_matches(']');
    let number = |s: &str| {
        s.trim()
            .trim_end_matches(['d', 'f', 'D', 'F'])
            .parse::<f64>()
            .ok()
    };
    if let Some(min) = text.strip_prefix('>') {
        let min = number(min.trim_start_matches('='))?;
        return Some((min, f64::INFINITY));
    }
    if let Some(max) = text.strip_prefix('<') {
        let max = number(max.trim_start_matches('='))?;
        return Some((f64::NEG_INFINITY, max));
    }
    for separator in ["~", ",", " to ", ".."] {
        if let Some((a, b)) = text.split_once(separator) {
            return Some((number(a)?, number(b)?));
        }
    }
    None
}

/// A TOML file's values, line by line (a value on one line, under its `[section]`), each with
/// the comments just above it.
fn read_toml(text: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let (mut section, mut in_array, mut comments) = (Vec::new(), false, Vec::<String>::new());
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            comments.clear();
            continue;
        }
        if let Some(comment) = trimmed.strip_prefix('#') {
            comments.push(comment.trim().to_owned());
            continue;
        }
        if trimmed.starts_with("[[") {
            in_array = true;
            comments.clear();
            continue;
        }
        if let Some(header) = trimmed.strip_prefix('[') {
            let header = &header[..value_end(header)];
            let header = header.trim().trim_end_matches(']');
            section = section_path(header);
            in_array = false;
            comments.clear();
            continue;
        }
        let Some((key, rest)) = trimmed.split_once('=') else {
            comments.clear();
            continue;
        };
        let value_text = rest[..value_end(rest)].trim();
        if !in_array && let Some(value) = toml_scalar(value_text) {
            let mut path = section.clone();
            path.extend(section_path(key));
            entries.push(Entry {
                path,
                value,
                hint: hint_of(&comments),
            });
        }
        comments.clear();
    }
    entries
}

/// A JSON file's values, every scalar under objects (arrays left out).
fn read_json(text: &str) -> Vec<Entry> {
    fn walk(value: &serde_json::Value, path: &mut Vec<String>, out: &mut Vec<Entry>) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, v) in map {
                    path.push(key.clone());
                    walk(v, path, out);
                    path.pop();
                }
            }
            serde_json::Value::Bool(b) => out.push(Entry {
                path: path.clone(),
                value: Value::Bool(*b),
                hint: Hint::default(),
            }),
            serde_json::Value::Number(n) => {
                let value = match n.as_i64() {
                    Some(i) => Value::Int(i),
                    None => Value::Float(n.as_f64().unwrap_or(0.0)),
                };
                out.push(Entry {
                    path: path.clone(),
                    value,
                    hint: Hint::default(),
                });
            }
            serde_json::Value::String(s) => out.push(Entry {
                path: path.clone(),
                value: Value::Text(s.clone()),
                hint: Hint::default(),
            }),
            _ => {}
        }
    }
    let mut out = Vec::new();
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        walk(&value, &mut Vec::new(), &mut out);
    }
    out
}

/// A `.properties` value as its text says it.
fn property_value(raw: &str) -> Value {
    let raw = raw.trim();
    match raw.to_ascii_lowercase().as_str() {
        "true" => return Value::Bool(true),
        "false" => return Value::Bool(false),
        _ => {}
    }
    if let Ok(i) = raw.parse::<i64>() {
        return Value::Int(i);
    }
    if let Ok(f) = raw.parse::<f64>()
        && f.is_finite()
    {
        return Value::Float(f);
    }
    Value::Text(raw.to_owned())
}

/// A `key=value` (or `key: value`) file's values, each with the comments above it.
fn read_properties(text: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut comments = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            comments.clear();
            continue;
        }
        if let Some(c) = trimmed
            .strip_prefix('#')
            .or_else(|| trimmed.strip_prefix('!'))
        {
            comments.push(c.trim().to_owned());
            continue;
        }
        if trimmed.starts_with('[') {
            comments.clear();
            continue;
        }
        let Some(at) = trimmed.find(['=', ':']) else {
            comments.clear();
            continue;
        };
        let (key, raw) = (trimmed[..at].trim(), &trimmed[at + 1..]);
        if !key.is_empty() {
            entries.push(Entry {
                path: vec![key.to_owned()],
                value: property_value(raw),
                hint: hint_of(&comments),
            });
        }
        comments.clear();
    }
    entries
}

fn read_entries(format: Format, text: &str) -> Vec<Entry> {
    match format {
        Format::Toml => read_toml(text),
        Format::Json => read_json(text),
        Format::Properties => read_properties(text),
    }
}

// ---- as the page shows them -----------------------------------------------------------------

/// `renderDistance`, `render_distance`, `render-distance` as `Render Distance`.
fn humanize(key: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut previous_lower = false;
    for c in key.chars() {
        if c == '_' || c == '-' || c == ' ' || c == '.' {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            previous_lower = false;
            continue;
        }
        if c.is_uppercase() && previous_lower && !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
        previous_lower = c.is_lowercase() || c.is_ascii_digit();
        word.push(c);
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
        .iter()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A slider's ends for a number with no range said: the decade around its value (5 on 0 to
/// 10, 64 on 0 to 100), which stays the same while the player moves it within it.
fn guessed_range(value: f64, integer: bool) -> (f64, f64) {
    let magnitude = value.abs().max(if integer { 1.0 } else { 0.5 });
    let top = 10f64
        .powf((magnitude + f64::EPSILON).log10().ceil())
        .max(if integer { 10.0 } else { 1.0 });
    let top = if top <= magnitude { top * 10.0 } else { top };
    if value < 0.0 { (-top, top) } else { (0.0, top) }
}

/// A slider's ends and step for a number.
fn slider(value: f64, integer: bool, hint: &Hint) -> (f64, f64, f64) {
    let (guess_min, guess_max) = guessed_range(value, integer);
    let (mut min, mut max) = match hint.range {
        Some((a, b)) => (
            if a.is_finite() {
                a
            } else {
                guess_min.min(b - guess_max.abs())
            },
            if b.is_finite() {
                b
            } else {
                a.max(0.0) + guess_max.max(value * 2.0)
            },
        ),
        None => (guess_min, guess_max),
    };
    if min.is_nan() || max.is_nan() || min >= max {
        (min, max) = (guess_min, guess_max);
    }
    // A range NeoForge writes as the type's limits (`-2147483648 ~ 2147483647`) is no slider:
    // the decade around the value instead.
    if max - min > 1.0e6 {
        let (a, b) = guessed_range(value, integer);
        min = min.max(a);
        max = max.min(b.max(min + 1.0));
    }
    let step = if integer {
        ((max - min) / 1000.0).ceil().max(1.0)
    } else {
        let raw = (max - min) / 100.0;
        let tens = 10f64.powf(raw.log10().floor());
        (raw / tens).round().max(1.0) * tens
    };
    (min, max, step)
}

/// `#RRGGBB` or `0xRRGGBB` as a colour.
fn colour(text: &str) -> Option<u32> {
    let hex = text
        .strip_prefix('#')
        .or_else(|| text.strip_prefix("0x"))
        .or_else(|| text.strip_prefix("0X"))?;
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

/// An entry as a row of the page.
fn setting_of(file: &str, entry: &Entry) -> Option<NativeSetting> {
    // These are already wired to the native hand controls, not generic text rows.
    if file == "ans_beyond.txt"
        && entry.path.len() == 1
        && matches!(
            entry.path[0].as_str(),
            "held_items" | "first_person_items_follow_arm"
        )
    {
        return None;
    }
    let value = match &entry.value {
        Value::Bool(b) => NativeSettingValue::Toggle(*b),
        Value::Int(i) => {
            let (min, max, step) = slider(*i as f64, true, &entry.hint);
            NativeSettingValue::Range {
                min,
                max,
                step,
                value: (*i as f64).clamp(min, max),
            }
        }
        Value::Float(f) => {
            let (min, max, step) = slider(*f, false, &entry.hint);
            NativeSettingValue::Range {
                min,
                max,
                step,
                value: f.clamp(min, max),
            }
        }
        Value::Text(text) => {
            if let Some(index) = entry.hint.allowed.iter().position(|a| a == text) {
                NativeSettingValue::Choice {
                    options: entry.hint.allowed.clone(),
                    index,
                }
            } else if let Some(rgb) = colour(text) {
                NativeSettingValue::Color(rgb)
            } else if text.chars().count() <= LONGEST && !text.is_empty() {
                NativeSettingValue::Choice {
                    options: vec![text.clone()],
                    index: 0,
                }
            } else {
                return None;
            }
        }
    };
    let names: Vec<String> = entry.path.iter().map(|p| humanize(p)).collect();
    let label = match names.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, parents)) => format!("{} › {last}", parents.join(" › ")),
        None => return None,
    };
    Some(NativeSetting {
        category: None,
        visible_when: None,
        key: format!("{CFG}{file}\u{1f}{}", entry.path.join("\u{1e}")),
        label,
        tooltip: entry.hint.comment.clone(),
        value,
    })
}

// ---- writing --------------------------------------------------------------------------------

/// A value as TOML writes it.
fn toml_text(value: &Value) -> String {
    match value {
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => {
            let text = format!("{f}");
            if text.contains(['.', 'e', 'E']) || !f.is_finite() {
                text
            } else {
                format!("{text}.0")
            }
        }
        Value::Text(s) => toml::Value::String(s.clone()).to_string(),
    }
}

/// `text` (a TOML file) with the value at `path` set to `value`, its comments and layout kept.
fn write_toml(text: &str, path: &[String], value: &Value) -> Option<String> {
    let (mut section, mut in_array, mut done) = (Vec::<String>::new(), false, false);
    let mut out = String::with_capacity(text.len() + 16);
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        let mut replaced = None;
        let skip = done || trimmed.is_empty() || trimmed.starts_with('#');
        if skip {
            // Nothing to look at on this line.
        } else if trimmed.starts_with("[[") {
            in_array = true;
        } else if let Some(header) = trimmed.strip_prefix('[') {
            let header = &header[..value_end(header)];
            section = section_path(header.trim().trim_end_matches(']'));
            in_array = false;
        } else if !in_array && let Some((key, rest)) = line.split_once('=') {
            let mut full = section.clone();
            full.extend(section_path(key));
            if full == path {
                let end = value_end(rest);
                let (value_part, tail) = rest.split_at(end);
                let lead = &value_part[..value_part.len() - value_part.trim_start().len()];
                let trail = &value_part[value_part.trim_end().len()..];
                let newline = if line.ends_with('\n') && !tail.ends_with('\n') {
                    "\n"
                } else {
                    ""
                };
                let tail = if tail.is_empty() {
                    trail.trim_end_matches(['\n', '\r'])
                } else {
                    tail
                };
                replaced = Some(format!(
                    "{key}={lead}{}{}{tail}{newline}",
                    toml_text(value),
                    if tail.starts_with('#') { " " } else { "" }
                ));
                done = true;
            }
        }
        match replaced {
            Some(new) => out.push_str(&new),
            None => out.push_str(line),
        }
    }
    done.then_some(out)
}

/// `text` (a JSON file) with the value at `path` set to `value`, written again.
fn write_json(text: &str, path: &[String], value: &Value) -> Option<String> {
    let mut root: serde_json::Value = serde_json::from_str(text).ok()?;
    let mut at = &mut root;
    for key in path {
        at = at.as_object_mut()?.get_mut(key)?;
    }
    *at = match value {
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Int(i) => serde_json::Value::from(*i),
        Value::Float(f) => serde_json::Value::from(*f),
        Value::Text(s) => serde_json::Value::String(s.clone()),
    };
    serde_json::to_string_pretty(&root).ok().map(|s| s + "\n")
}

/// `text` (a `.properties` file) with `key`'s value set to `value`, the rest kept.
fn write_properties(text: &str, key: &str, value: &Value) -> Option<String> {
    let shown = match value {
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => format!("{f}"),
        Value::Text(s) => s.clone(),
    };
    let mut done = false;
    let mut out = String::with_capacity(text.len() + 8);
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if !done
            && !trimmed.starts_with(['#', '!', '['])
            && let Some(at) = line.find(['=', ':'])
            && line[..at].trim() == key
        {
            let newline = if line.ends_with("\r\n") {
                "\r\n"
            } else if line.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            let separator = &line[at..at + 1];
            out.push_str(&format!("{}{separator}{shown}{newline}", &line[..at]));
            done = true;
        } else {
            out.push_str(line);
        }
    }
    done.then_some(out)
}

/// The page's value of a setting as the file's value, of the kind the file had.
fn value_from(setting: &NativeSettingValue, was: &Value) -> Option<Value> {
    use NativeSettingValue as V;
    Some(match (setting, was) {
        (V::Toggle(on), _) => Value::Bool(*on),
        (V::Range { value, .. }, Value::Int(_)) => Value::Int(value.round() as i64),
        (V::Range { value, .. }, _) => Value::Float(*value),
        (V::Choice { options, index }, _) => Value::Text(options.get(*index)?.clone()),
        (V::Color(rgb), Value::Text(old)) => {
            let prefix = if old.starts_with('#') { "#" } else { "0x" };
            Value::Text(format!("{prefix}{rgb:06X}"))
        }
        (V::Color(rgb), _) => Value::Int(i64::from(*rgb)),
    })
}

impl ClientGame<'_> {
    /// `config/` in the game folder.
    fn auto_config_dir() -> PathBuf {
        Self::game_dir().join("config")
    }

    /// Mod `mod_id`'s page with this file's rows after its own `settings`: its config files'
    /// values, and its On switch when it would otherwise have nothing.
    pub(in crate::game) fn auto_settings(&self, mod_id: &str, settings: &mut Vec<NativeSetting>) {
        settings.retain(|s| !s.key.starts_with(AUTO));
        let vi = vietnamese();
        #[cfg(target_os = "ios")]
        let needs_pack = mod_id == "ans_beyond" && !self.ans_loaded();
        for &(action, en, vn) in shortcuts(mod_id).iter().rev() {
            #[cfg(target_os = "ios")]
            if needs_pack {
                let status = match (vi, self.client.ans_download.is_some()) {
                    (true, true) => "Đang tải…",
                    (false, true) => "Downloading…",
                    (true, false) => "Tải và bật · 38 MB",
                    (false, false) => "Install & enable · 38 MB",
                };
                settings.insert(
                    0,
                    NativeSetting {
                        category: None,
                        visible_when: None,
                        key: format!("{ACTION}install_ans"),
                        label: "Actions & Beyond 1.2.0".into(),
                        tooltip: None,
                        value: NativeSettingValue::Choice {
                            options: vec![status.into()],
                            index: 0,
                        },
                    },
                );
                return;
            }
            let selected = self
                .client
                .pending_mod_action
                .as_ref()
                .is_some_and(|(id, cmd)| id == mod_id && cmd == action);
            let status = match (vi, selected) {
                (true, true) => "Về game để chạy · Nhấn huỷ",
                (true, false) => "Chọn",
                (false, true) => "Resume to run · Tap to cancel",
                (false, false) => "Select",
            };
            settings.insert(
                0,
                NativeSetting {
                    category: None,
                    visible_when: None,
                    key: format!("{ACTION}{action}"),
                    label: (if vi { vn } else { en }).into(),
                    tooltip: Some(
                        (if vi {
                            "Bật mod rồi trở lại thế giới để thực hiện."
                        } else {
                            "Enable the mod and return to play to run this action."
                        })
                        .into(),
                    ),
                    value: NativeSettingValue::Choice {
                        options: vec![status.into()],
                        index: 0,
                    },
                },
            );
        }
        let dir = Self::auto_config_dir();
        if mod_id == "kungfukitty" && !dir.is_symlink() {
            use std::io::Write;
            let path = dir.join("kungfukitty-server.toml");
            if !path.exists()
                && std::fs::create_dir_all(&dir).is_ok()
                && let Ok(mut file) = std::fs::File::create_new(path)
            {
                let _ = file.write_all(
                    b"# Protect and assist owner. Off: self-defense only.\nwolfLikeCats = true\n",
                );
            }
        }
        let mut shown = 0;
        for file in owned_files(&dir, mod_id) {
            let path = dir.join(&file);
            let readable = format_of(&path).zip(std::fs::read_to_string(&path).ok());
            let Some((format, text)) = readable else {
                continue;
            };
            let rows: Vec<NativeSetting> = read_entries(format, &text)
                .iter()
                .filter_map(|entry| setting_of(&file, entry))
                .take(MOST.saturating_sub(shown))
                .collect();
            if rows.is_empty() {
                continue;
            }
            shown += rows.len();
            settings.push(NativeSetting {
                category: None,
                visible_when: None,
                key: HEADER.into(),
                label: format!(
                    "— {} {file} —",
                    say(
                        "horizon_pe.auto_settings.file",
                        "Config file",
                        "Tệp cấu hình"
                    )
                ),
                tooltip: Some(say(FILE_TIP.0, FILE_TIP.1, FILE_TIP.2)),
                value: NativeSettingValue::Choice {
                    options: vec![String::new()],
                    index: 0,
                },
            });
            settings.extend(rows);
        }
        if settings.iter().all(|s| s.key.starts_with(ACTION)) {
            settings.push(NativeSetting {
                category: None,
                visible_when: None,
                key: ENABLED.into(),
                label: say("horizon_pe.auto_settings.enabled", "Enabled", "Bật mod"),
                tooltip: Some(say(ENABLED_TIP.0, ENABLED_TIP.1, ENABLED_TIP.2)),
                value: NativeSettingValue::Toggle(self.on(mod_id)),
            });
        }
    }

    /// Setting `j` of the mod in row `i` changed on the page: when it is one of this file's,
    /// written into its config file (or the mod turned on or off). Whether it was one.
    pub(in crate::game) fn auto_setting_event(&mut self, i: usize, j: usize) -> bool {
        let Some(row) = self.client.settings.mods.installed.get(i) else {
            return false;
        };
        let Some(setting) = row.native.as_ref().and_then(|page| page.settings.get(j)) else {
            return false;
        };
        if !setting.key.starts_with(AUTO) {
            return false;
        }
        let (id, key, value) = (row.id.clone(), setting.key.clone(), setting.value.clone());
        if let Some(action) = key.strip_prefix(ACTION) {
            #[cfg(target_os = "ios")]
            if id == "ans_beyond" && action == "install_ans" {
                self.install_ans();
                return true;
            }
            if shortcuts(&id).iter().any(|item| item.0 == action) {
                if !self.native_on(&id) {
                    self.client.chat_ui.options.mods_note = Some(if vietnamese() {
                        format!("{id}: Bật mod trước khi sử dụng")
                    } else {
                        format!("{id}: Enable this mod first")
                    });
                    return true;
                }
                let next = (id, action.to_owned());
                self.client.pending_mod_action =
                    (self.client.pending_mod_action.as_ref() != Some(&next)).then_some(next);
            }
            return true;
        }
        if key == ENABLED {
            if matches!(value, NativeSettingValue::Toggle(on) if on != self.on(&id)) {
                self.client.settings.mods.toggle(i);
                self.client.settings.save(&Self::options_path());
                self.mod_toggled(i);
            }
            return true;
        }
        let place = key.strip_prefix(CFG).and_then(|k| k.split_once('\u{1f}'));
        let Some((file, path)) = place else {
            return true;
        };
        let path: Vec<String> = path.split('\u{1e}').map(str::to_owned).collect();
        let dir = Self::auto_config_dir();
        let owned = mod_api::ConfigPath::new(file).is_ok_and(|p| p.owned_by(&id));
        let full = dir.join(file);
        let readable = format_of(&full).zip(std::fs::read_to_string(&full).ok());
        let Some((format, text)) = readable.filter(|_| owned) else {
            return true;
        };
        let Some(was) = read_entries(format, &text)
            .into_iter()
            .find(|e| e.path == path)
            .map(|e| e.value)
        else {
            return true;
        };
        let Some(new) = value_from(&value, &was) else {
            return true;
        };
        if new == was {
            return true;
        }
        let written = match format {
            Format::Toml => write_toml(&text, &path, &new),
            Format::Json => write_json(&text, &path, &new),
            Format::Properties => write_properties(&text, path.first().map_or("", |k| k), &new),
        };
        match written.map(|t| std::fs::write(&full, t)) {
            Some(Ok(())) => {}
            Some(Err(e)) => log::warn!("Starling: {file} was not written: {e}"),
            None => log::warn!("Starling: {file} has no {} to change", path.join(".")),
        }
        true
    }

    /// The page of the mod in row `i` opened or changed: this file's rows read again.
    pub(in crate::game) fn auto_settings_refresh(&mut self, i: usize) {
        let Some(row) = self.client.settings.mods.installed.get(i) else {
            return;
        };
        let Some(page) = row.native.as_ref() else {
            return;
        };
        let (id, mut settings) = (row.id.clone(), page.settings.clone());
        self.auto_settings(&id, &mut settings);
        if let Some(page) = self
            .client
            .settings
            .mods
            .installed
            .get_mut(i)
            .and_then(|row| row.native.as_mut())
        {
            page.settings = settings;
        }
    }

    /// Every code mod's page with this file's rows, as the Mods page opens.
    pub(in crate::game) fn auto_settings_all(&mut self) {
        for i in 0..self.client.settings.mods.installed.len() {
            self.auto_settings_refresh(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEOFORGE: &str = "\
[client]
\t#Whether the HUD shows
\tshowHud = true
\t# Range: 0 ~ 100
\topacity = 75 # how much
\t# Range: 0.0 ~ 1.0
\tscale = 0.5
\t#Allowed Values: LEFT, RIGHT
\tcorner = \"LEFT\"
\tcolor = \"#FF0000\"

[[entries]]
\tname = \"skip\"
";

    #[test]
    fn a_toml_file_reads_as_rows() {
        let entries = read_toml(NEOFORGE);
        assert_eq!(entries.len(), 5);
        assert_eq!(entries[0].path, ["client", "showHud"]);
        assert_eq!(entries[0].value, Value::Bool(true));
        assert_eq!(entries[1].hint.range, Some((0.0, 100.0)));
        assert_eq!(entries[3].hint.allowed, ["LEFT", "RIGHT"]);
        let rows: Vec<_> = entries
            .iter()
            .filter_map(|e| setting_of("x.toml", e))
            .collect();
        assert_eq!(rows[0].label, "Client › Show Hud");
        assert_eq!(
            rows[1].value,
            NativeSettingValue::Range {
                min: 0.0,
                max: 100.0,
                step: 1.0,
                value: 75.0
            }
        );
        assert!(matches!(
            rows[3].value,
            NativeSettingValue::Choice { index: 0, .. }
        ));
        assert_eq!(rows[4].value, NativeSettingValue::Color(0xFF0000));
    }

    #[test]
    fn a_toml_change_keeps_the_rest_of_the_file() {
        let path = ["client".to_owned(), "opacity".to_owned()];
        let new = write_toml(NEOFORGE, &path, &Value::Int(40)).unwrap();
        assert!(new.contains("\topacity = 40 # how much\n"));
        assert_eq!(new.lines().count(), NEOFORGE.lines().count());
        let path = ["client".to_owned(), "corner".to_owned()];
        let new = write_toml(&new, &path, &Value::Text("RIGHT".into())).unwrap();
        assert!(new.contains("\tcorner = \"RIGHT\"\n"));
        assert_eq!(read_toml(&new)[3].value, Value::Text("RIGHT".into()));
    }

    #[test]
    fn json_and_properties_change_too() {
        let json = "{\"a\": {\"on\": false, \"n\": 3}}";
        let new = write_json(json, &["a".into(), "on".into()], &Value::Bool(true)).unwrap();
        let on = read_json(&new).into_iter().find(|e| e.path == ["a", "on"]);
        assert_eq!(on.map(|e| e.value), Some(Value::Bool(true)));
        let props = "# x\nspeed=2\nname=hi\n";
        let new = write_properties(props, "speed", &Value::Int(5)).unwrap();
        assert_eq!(new, "# x\nspeed=5\nname=hi\n");
    }

    #[test]
    fn names_and_ranges() {
        assert_eq!(humanize("renderDistance"), "Render Distance");
        assert_eq!(humanize("show_hud"), "Show Hud");
        assert_eq!(guessed_range(5.0, true), (0.0, 10.0));
        assert_eq!(guessed_range(64.0, true), (0.0, 100.0));
        assert_eq!(guessed_range(0.5, false), (0.0, 1.0));
        assert_eq!(parse_range(" > 1"), Some((1.0, f64::INFINITY)));
    }
}

#[cfg(target_os = "ios")]
impl ClientGame<'_> {
    fn ans_loaded(&self) -> bool {
        let src =
            sunrise_client::client_resources::ClientResources::new(self.common.options.resources.clone());
        [
            "assets/ans/entity/_settings.json",
            "assets/ans/entity/player.json",
        ]
        .iter()
        .all(|path| src.read(path).is_some_and(|data| !data.is_empty()))
    }

    /// Download a community pack as pocket's `catalog::fetch_community_pack` does:
    /// check the catalog metadata (a plain file name, a github.com URL, a size, a
    /// SHA-256), download beside it under a stamp, check the size and digest, then
    /// hard-link it into `resourcepacks/` next to the other packs. The A&B pack is
    /// also opened to check it carries the two files the game reads. (Pocket first
    /// re-packs it with `content_files::animation_resources`; Sunrise has no such
    /// step, and the entries check stands in for its validate.)
    fn fetch_ans_community_pack(game: &Path, project: &serde_json::Value) -> Result<String, String> {
        use sha2::{Digest, Sha256};
        use std::io::Read as _;
        let asset = &project["versions"][0]["file"];
        let name = asset["name"].as_str().ok_or("Missing package name")?;
        let digest = asset["sha256"].as_str().ok_or("Missing SHA-256")?;
        let url = asset["url"].as_str().ok_or("Missing URL")?;
        let size = asset["size"].as_u64().ok_or("Missing package size")?;
        let plain = !name.is_empty()
            && name != ".."
            && !name.contains('/')
            && !name.contains('\\');
        if !plain
            || !url.starts_with("https://github.com/")
            || size == 0
            || digest.len() != 64
            || !digest.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("Invalid community package metadata".into());
        }
        let dir = game.join("resourcepacks");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        if dir.is_symlink() {
            return Err("Refusing a linked folder".into());
        }
        let target = dir.join(name);
        if target.exists() {
            return Err(format!("{name} already exists"));
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let tmp = dir.join(format!(".community-{stamp}"));
        std::fs::create_dir(&tmp).map_err(|e| e.to_string())?;
        let result = (|| {
            let path = tmp.join(name);
            let resp = ureq::get(url).call().map_err(|e| e.to_string())?;
            let mut bytes = Vec::with_capacity(size as usize);
            resp.into_reader()
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            if bytes.len() as u64 != size {
                return Err(format!("{name}: expected {size} bytes, got {}", bytes.len()));
            }
            let mut hasher = Sha256::new();
            hasher.update(&bytes);
            let got: String = hasher
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if got != digest {
                return Err(format!("{name}: SHA-256 mismatch"));
            }
            if project["id"] == "ans_animation_resources" {
                let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes))
                    .map_err(|e| e.to_string())?;
                for key in [
                    "assets/ans/entity/_settings.json",
                    "assets/ans/entity/player.json",
                ] {
                    zip.by_name(key).map_err(|_| format!("Missing {key}"))?;
                }
            }
            std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
            // Commit only verified files, without replacing a concurrent import.
            std::fs::hard_link(&path, &target).map_err(|e| e.to_string())?;
            Ok(name.to_owned())
        })();
        let _ = std::fs::remove_dir_all(&tmp);
        result
    }

    fn install_ans(&mut self) {
        if self.client.ans_download.is_some() {
            return;
        }
        let game = Self::game_dir();
        let (tx, rx) = std::sync::mpsc::channel();
        self.client.ans_download = Some(rx);
        self.client.chat_ui.options.mods_note = Some("A&B · Downloading 38 MB…".into());
        std::thread::spawn(move || {
            let result = (|| -> Result<String, String> {
                let project = sunrise_sim::mod_builds::community_projects()
                    .iter()
                    .find(|p| p["id"] == "ans_animation_resources")
                    .ok_or("Missing A&B catalog entry")?;
                let name = "ans-resources-1.2.0.zip";
                let path = game.join("resourcepacks").join(name);
                if path.is_file() && !path.is_symlink() {
                    let mut zip =
                        zip::ZipArchive::new(std::fs::File::open(path).map_err(|e| e.to_string())?)
                            .map_err(|e| e.to_string())?;
                    for key in [
                        "assets/ans/entity/_settings.json",
                        "assets/ans/entity/player.json",
                    ] {
                        zip.by_name(key).map_err(|_| format!("Missing {key}"))?;
                    }
                    return Ok(name.into());
                }
                Self::fetch_ans_community_pack(&game, project)
            })();
            let _ = tx.send(result);
        });
    }

    pub(in crate::game) fn refresh_ans_page(&mut self) {
        if let Some(i) = self
            .client
            .settings
            .mods
            .installed
            .iter()
            .position(|m| m.id == "ans_beyond")
        {
            // Pocket also re-asks an old mod's buttons here (`old_native_settings_refresh`,
            // native_compat); Sunrise has no such hook yet, so only the config-driven
            // settings are refreshed.
            self.auto_settings_refresh(i);
        }
    }

    pub(in crate::game) fn poll_ans_download(&mut self, lp: &mut crate::game::ClientTurn) {
        use std::sync::mpsc::TryRecvError;
        let Some(rx) = &self.client.ans_download else { return };
        let result = match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("Download interrupted".to_owned()),
            Ok(result) => result,
        };
        self.client.ans_download = None;
        match result {
            Ok(name) => {
                let id = format!("file/{name}");
                self.client.settings.resource_packs.retain(|p| p != &id);
                self.client.settings.resource_packs.push(id);
                self.client.settings.mods.turn_on("ans_beyond");
                self.client.settings.save(&Self::options_path());
                self.client.chat_ui.options.mods_note = Some("A&B · Reloading…".into());
                self.reload_packs(lp);
            }
            Err(e) => {
                self.client.chat_ui.options.mods_note = Some(format!("A&B: {e}"));
                self.refresh_ans_page();
            }
        }
    }
}
