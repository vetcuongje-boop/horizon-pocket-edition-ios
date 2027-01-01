//! iOS import boundary. Only rewrite private staging files, never the picked file.
use sunrise_mod_package::{Content, Manifest, Package, manifest::MANIFEST};
use std::{fs, io::Read, path::Path};

use crate::extras::local;

/// Whether the archive at `path` carries desktop wasm code: Sunrise's manifests have no
/// `wasm` field (a wasm package's manifest does not parse here at all), so the entries say.
fn carries_wasm(path: &Path) -> bool {
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let Ok(mut zip) = zip::ZipArchive::new(file) else {
        return false;
    };
    (0..zip.len()).any(|i| {
        zip.by_index(i)
            .map(|e| {
                e.name()
                    .map(|n| n.to_ascii_lowercase().ends_with(".wasm"))
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    })
}

pub(crate) fn portable_mod(home: &std::path::Path, source: &std::path::Path) -> u8 {
    use sunrise_mod_package::Package;
    use std::{fs, io::Read};
    // The Files inbox and the launcher picker can run on separate workers.
    static IMPORT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = IMPORT.lock().unwrap_or_else(|e| e.into_inner());
    let dir = home.join(sunrise_mod_package::mod_list::DIR);
    let stage = dir.join(".portable-import.part");
    if fs::create_dir_all(&dir).is_err() {
        return 4;
    }
    let _ = fs::remove_file(&stage);
    let install = || -> Option<u8> {
        let mut file = fs::File::create_new(&stage).ok()?;
        let mut input = fs::File::open(source).ok()?.take((32 << 20) + 1);
        if std::io::copy(&mut input, &mut file).ok()? > 32 << 20 {
            return None;
        }
        drop(file);
        match diamond(&stage, home) {
            Ok(true) => return Some(10),
            Err(_) => return Some(6),
            Ok(false) => {}
        }
        prepare(&stage).ok()?;
        if let Ok(package) = Package::read(&stage)
            && !package.is_native()
        {
            // The desktop wasm host is not linked by the iOS game.
            if carries_wasm(&stage) {
                return Some(9);
            }
            let id = validate_content(&stage).ok()?;
            let destination = dir.join(format!("{id}.smod"));
            if destination.parent() != Some(dir.as_path()) {
                return None;
            }
            if destination.exists()
                || sunrise_mod_package::find(&dir).iter().any(|other| {
                    Package::read(other).is_ok_and(|existing| existing.manifest.id == id)
                })
            {
                return Some(7);
            }
            fs::rename(&stage, &destination).ok()?;
            return Some(if enable_content(&destination).unwrap_or(false) {
                12
            } else {
                5
            });
        }
        // A native archive can select an exact signed-in implementation, never
        // supply an executable. Do not enable an unrelated version by id alone.
        match native_file(&stage, home) {
            Ok(Some(status)) => return Some(status),
            Err(_) => return Some(6),
            Ok(None) => {}
        }
        if crate::mobs::punchy_motion::valid_archive(&stage) && import_motion(home, &stage, false) {
            return Some(3);
        }
        if crate::mobs::punchy_motion::valid_archive(&stage) && import_motion(home, &stage, true) {
            return Some(2);
        }
        Some(6)
    };
    let status = install().unwrap_or(4);
    let _ = fs::remove_file(stage);
    status
}

pub(super) const LOCAL_TOOLS: &[(u32, &str, &str)] = &[
    (
        local::SMART_F3,
        "F3 gọn · ẩn khoảng trống và gợi ý phím",
        "Compact F3 · hide gaps and key hints",
    ),
    (local::COORDS_HUD, "Tọa độ XYZ", "Coordinates"),
    (local::DAY_CLOCK, "Ngày và giờ trong game", "Day clock"),
    (local::FPS_HUD, "Bộ đếm FPS", "FPS counter"),
    (local::WAYMAP, "Bản đồ nhỏ", "Minimap"),
    (local::ZOOM, "Thu phóng cảm ứng", "Touch zoom"),
    (local::ARMOR_STATUS, "Độ bền giáp", "Armour status"),
    (
        local::STATUS_EFFECT_HUD,
        "Hiệu ứng và thời gian còn lại",
        "Status effects and timers",
    ),
    (
        local::LOW_HEALTH_ALERT,
        "Cảnh báo máu thấp",
        "Low health warning",
    ),
    (
        local::DURABILITY_NOTIFIER,
        "Cảnh báo độ bền dưới 10%",
        "Durability warning at 10%",
    ),
    (local::APPLESKIN, "Đói và độ no", "Hunger and saturation"),
    (local::DYNAMICLIGHTS, "Ánh sáng động", "Dynamic lights"),
    (local::LIGHT_OVERLAY, "Ánh sáng tại chân", "Light at feet"),
    (local::BIOMECOMPASS, "Quần xã hiện tại", "Current biome"),
    (
        local::DEATH_COORDS,
        "Vị trí chết gần nhất",
        "Last death coordinates",
    ),
    (
        local::ENCHANTMENTHINTS,
        "Gợi ý phù phép",
        "Enchantment hints",
    ),
    (
        local::SHULKER_PEEK,
        "Xem hộp Shulker theo ô",
        "Shulker slot preview",
    ),
    (
        local::TOGGLE_SPRINT,
        "Chạm để bật/tắt chạy",
        "Touch sprint toggle",
    ),
    (local::JADE, "Khối đang ngắm", "Target block"),
    (
        local::BLOCK_COUNTER,
        "Khối đã đào trong phiên",
        "Blocks mined this session",
    ),
    (local::AUTO_TOOL, "Chọn công cụ khi đào", "Auto tool"),
    (
        local::FOOTSTEPS,
        "Âm bước chân theo nhịp",
        "Alternating footfalls",
    ),
    (
        local::SOUND_PHYSICS,
        "Giảm âm khi có vật cản",
        "Sound occlusion",
    ),
    (
        local::LIVELY,
        "Nhịp tay góc nhìn thứ nhất",
        "First-person hand motion",
    ),
];

// First-party switches, independent of downloaded native manifests.
pub(crate) const BUILTIN_HUD: &[(&str, u32, &str)] = &[
    ("speedometer", local::SPEEDOMETER, "Tốc độ ngang ước tính"),
    ("compass_hud", local::COMPASS_HUD, "La bàn 8 hướng"),
    ("chunk_hud", local::CHUNK_HUD, "Chunk và ô trong chunk"),
    (
        "portal_coords",
        local::PORTAL_COORDS,
        "Quy đổi tọa độ cổng hai chiều",
    ),
    ("health_hud", local::HEALTH_HUD, "Máu dạng số"),
    (
        "moon_clock",
        local::MOON_CLOCK,
        "Thời gian đến mốc ngày hoặc đêm",
    ),
];

pub(super) const ADAPTERS: &[(&str, &str, u32)] = &[
    ("smartf3", "0.1.0", local::SMART_F3),
    ("coords_hud", "2.0.0", local::COORDS_HUD),
    ("day_clock", "1.0.0", local::DAY_CLOCK),
    ("fps_hud", "1.0.0", local::FPS_HUD),
    ("waymap", "0.2.1", local::WAYMAP),
    ("zoom", "2.0.0", local::ZOOM),
    ("zoomify", "1.1.1", local::ZOOM),
    ("armor_status", "1.0.0", local::ARMOR_STATUS),
    ("status_effect_hud", "1.0.0", local::STATUS_EFFECT_HUD),
    ("low_health_alert", "1.0.0", local::LOW_HEALTH_ALERT),
    ("durability_notifier", "1.0.0", local::DURABILITY_NOTIFIER),
    ("appleskin", "0.1.3", local::APPLESKIN),
    ("dynamiclights", "1.0.3", local::DYNAMICLIGHTS),
    ("light_overlay", "1.0.0", local::LIGHT_OVERLAY),
    ("biomecompass", "0.2.2", local::BIOMECOMPASS),
    ("death_coords", "1.0.0", local::DEATH_COORDS),
    ("enchantmenthints", "0.1.0", local::ENCHANTMENTHINTS),
    ("shulker_peek", "0.1.0", local::SHULKER_PEEK),
    ("toggle_sprint", "1.0.1", local::TOGGLE_SPRINT),
    ("jade", "26.3.8", local::JADE),
    ("block_counter", "1.0.0", local::BLOCK_COUNTER),
    ("auto_tool", "1.0.0", local::AUTO_TOOL),
    ("lively_hands", "1.0.0", local::LIVELY),
    ("lively_hands", "1.0.1", local::LIVELY),
    ("footsteps", "1.0.0", local::FOOTSTEPS),
    ("sound_physics", "1.1.0", local::SOUND_PHYSICS),
    ("classic_zoom", "2.0.0", local::ZOOM),
];

pub(super) fn bundled() -> &'static [(String, String)] {
    static BUILT: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    BUILT.get_or_init(crate::game::ios_bundled_mods)
}

pub(crate) fn fallback(id: &str) -> Option<u32> {
    if bundled().iter().any(|(key, _)| key == id) {
        return None;
    }
    BUILTIN_HUD
        .iter()
        .find(|row| row.0 == id)
        .map(|row| row.1)
        .or_else(|| {
            ADAPTERS
                .iter()
                .find(|&&(key, _, _)| key == id)
                .map(|row| row.2)
        })
}

pub(crate) fn description(id: &str, vi: bool) -> Option<&'static str> {
    if let Some(row) = BUILTIN_HUD.iter().find(|row| row.0 == id) {
        return Some(row.2);
    }
    let mask = fallback(id)?;
    LOCAL_TOOLS
        .iter()
        .find(|row| row.0 == mask)
        .map(|row| if vi { row.1 } else { row.2 })
}

/// One switch per implementation, including aliases like Zoom and Zoomify.
pub(crate) fn switches() -> impl Iterator<Item = (&'static str, u32, &'static str)> {
    LOCAL_TOOLS.iter().filter_map(|&(mask, vi, _)| {
        let &(id, _, _) = ADAPTERS
            .iter()
            .find(|&&(key, _, bit)| bit == mask && fallback(key).is_some())?;
        Some((id, mask, vi))
    })
}

// Shortcuts to real game options, not downloadable native packages.
pub(super) const EXTRAS: &[(&str, &str, &str)] = &[
    (
        "ownNameTag",
        "Own Name Tag",
        "Hiện tên của bạn ở góc nhìn thứ ba",
    ),
    (
        "hideBlockParticles",
        "No Block Particles",
        "Ẩn hạt khi đào và phá khối",
    ),
    (
        "chatAnimation",
        "Chat Animation",
        "Hiệu ứng tin nhắn trong game",
    ),
];

pub(super) fn extra_enabled(e: &crate::extras::Extras, key: &str) -> Option<bool> {
    Some(match key {
        "ownNameTag" => e.own_name_tag,
        "hideBlockParticles" => e.hide_block_particles,
        "chatAnimation" => e.chat_animation,
        _ => return None,
    })
}

pub(super) fn toggle_extra(home: &Path, key: &str) -> std::io::Result<bool> {
    let _guard = PROFILE_IO.lock().unwrap_or_else(|e| e.into_inner());
    fs::create_dir_all(home)?;
    let file = home.join(crate::extras::FILE);
    let old = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let next = !extra_enabled(&crate::extras::Extras::parse(&old), key)
        .ok_or(std::io::ErrorKind::InvalidInput)?;
    let mut text = String::new();
    for line in old.lines() {
        if !line.split_once(':').is_some_and(|(k, _)| k.trim() == key) {
            text.push_str(line);
            text.push('\n');
        }
    }
    text.push_str(&format!("{key}:{next}\n"));
    let tmp = home.join(".launcher-extra.part");
    let _ = fs::remove_file(&tmp);
    let mut out = fs::File::create_new(&tmp)?;
    std::io::Write::write_all(&mut out, text.as_bytes())?;
    fs::rename(tmp, file)?;
    Ok(next)
}

/// The iOS launcher's engine pick: `engine264:true` in the extras file (a text line, like
/// the other portable-only keys Sunrise's parsed `Extras` does not carry). Play in the iOS
/// app starts the bundled 26.4.1 engine when this is set (`ha_launcher::engine264_chosen`).
#[cfg(target_os = "ios")]
pub(crate) fn engine264_line(home: &Path) -> bool {
    fs::read_to_string(home.join(crate::extras::FILE))
        .map_or(false, |text| legacy_bool(&text, "engine264"))
}

/// The engine pick's setter (the launcher picker's tap): rewrites the extras file keeping
/// every other line, as `change_tool` does.
/// The 26.3 engine's install flag: installed unless the extras file says
/// `engine263:false` (the setup dialog's pick). An absent line is installed, as before
/// the choice existed.
#[cfg(target_os = "ios")]
pub(crate) fn engine263_line(home: &Path) -> bool {
    fs::read_to_string(home.join(crate::extras::FILE))
        .map_or(true, |text| !text.lines().any(|l| l.trim() == "engine263:false"))
}

/// Writes one portable-only extras flag line (`key:true/false`), keeping every other
/// line, as `change_tool` does.
#[cfg(target_os = "ios")]
fn set_legacy_flag(home: &Path, key: &str, on: bool) -> Result<(), String> {
    let _guard = PROFILE_IO.lock().unwrap_or_else(|e| e.into_inner());
    let path = home.join(crate::extras::FILE);
    let old = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    let mut text = String::new();
    for line in old.lines() {
        if !line.split_once(':').is_some_and(|(k, _)| k.trim() == key) {
            text.push_str(line);
            text.push('\n');
        }
    }
    text.push_str(&format!("{key}:{on}\n"));
    fs::create_dir_all(home).map_err(|e| e.to_string())?;
    let tmp = home.join(format!(".{key}.part"));
    let _ = fs::remove_file(&tmp);
    let mut file = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
    std::io::Write::write_all(&mut file, text.as_bytes())
        .and_then(|()| fs::rename(tmp, path))
        .map_err(|e| e.to_string())
}

#[cfg(target_os = "ios")]
pub(crate) fn set_engine264(home: &Path, on: bool) -> Result<(), String> {
    set_legacy_flag(home, "engine264", on)
}

#[cfg(target_os = "ios")]
pub(crate) fn set_engine263(home: &Path, on: bool) -> Result<(), String> {
    set_legacy_flag(home, "engine263", on)
}

/// Where the downloaded 26.4.1 payload lives: the IPA no longer bundles the second
/// engine (library + game data together would double its size), so the launcher fetches
/// both from the project's rolling `engine264` release when the player picks that engine
/// (setup dialog or Play), verifies them against the release's checksums, and the app's
/// hand-over (horizon-ios-game's `app.rs`) loads them from here.
#[cfg(target_os = "ios")]
const ENGINE264_URL: &str =
    "https://github.com/vetcuongje-boop/starling-ios/releases/download/engine264";

#[cfg(target_os = "ios")]
pub(crate) fn engine264_payload_dir() -> std::path::PathBuf {
    sunrise_client::logging::private_home().join("engine264")
}

/// Whether both payload files are on this device (each checksum-verified when fetched).
#[cfg(target_os = "ios")]
pub(crate) fn engine264_ready() -> bool {
    let dir = engine264_payload_dir();
    dir.join("libhorizon_ios.dylib").is_file() && dir.join("engine-data264.zip").is_file()
}

#[cfg(target_os = "ios")]
fn engine264_status_path() -> std::path::PathBuf {
    sunrise_client::logging::private_home().join("engine264-download.txt")
}

/// The Play page's download line while the payload downloads (the file the worker rewrites
/// as it goes); `None` when no download is running or failed-and-acknowledged empty.
#[cfg(target_os = "ios")]
pub(crate) fn engine264_download_status() -> Option<String> {
    let text = std::fs::read_to_string(engine264_status_path()).ok()?;
    let line = text.trim();
    (!line.is_empty()).then(|| line.to_owned())
}

/// Starts the payload download on a worker thread, once (a status line younger than two
/// minutes counts as running). The worker rewrites the status file as it goes and clears
/// it (empty) when the payload verifies; a failure leaves a press-Play-to-retry line.
#[cfg(target_os = "ios")]
pub(crate) fn start_engine264_download() {
    if engine264_ready() {
        return;
    }
    let status = engine264_status_path();
    if let Ok(meta) = std::fs::metadata(&status) {
        let fresh = meta
            .modified()
            .map_or(false, |t| t.elapsed().map_or(false, |d| d.as_secs() < 120));
        let running = fresh
            && std::fs::read_to_string(&status)
                .map_or(false, |s| s.starts_with("Downloading"));
        if running {
            return;
        }
    }
    std::thread::spawn(engine264_download_worker);
}

#[cfg(target_os = "ios")]
fn sha256_of(path: &Path) -> Option<String> {
    use sha2::{Digest, Sha256};
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(format!("{:x}", hasher.finalize()))
}

#[cfg(target_os = "ios")]
fn engine264_download_worker() {
    let status = engine264_status_path();
    let set = |line: &str| {
        let _ = std::fs::write(&status, line);
    };
    let work = || -> Result<(), String> {
        let dir = engine264_payload_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let sums = ureq::get(&format!("{ENGINE264_URL}/engine264-sha256.txt"))
            .call()
            .map_err(|e| e.to_string())?
            .into_string()
            .map_err(|e| e.to_string())?;
        for (index, name) in ["libhorizon_ios.dylib", "engine-data264.zip"]
            .into_iter()
            .enumerate()
        {
            let want = sums
                .lines()
                .find_map(|l| {
                    let mut parts = l.split_whitespace();
                    let (hash, file) = (parts.next()?, parts.next()?);
                    (file == name).then(|| hash.to_owned())
                })
                .ok_or_else(|| format!("no checksum for {name} in the release"))?;
            let dest = dir.join(name);
            if dest.is_file() && sha256_of(&dest).as_deref() == Some(want.as_str()) {
                continue;
            }
            set(&format!("Downloading the 26.4.1 engine… {name}"));
            let mut resp = ureq::get(&format!("{ENGINE264_URL}/{name}"))
                .call()
                .map_err(|e| e.to_string())?;
            let total: u64 = resp
                .header("content-length")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let part = dir.join(format!("{name}.part"));
            let mut out = std::fs::File::create(&part).map_err(|e| e.to_string())?;
            let mut reader = resp.into_reader();
            let mut buf = [0u8; 64 * 1024];
            let mut read_total: u64 = 0;
            let mut last_pct = 0u64;
            loop {
                let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                std::io::Write::write_all(&mut out, &buf[..n]).map_err(|e| e.to_string())?;
                read_total += n as u64;
                if total > 0 {
                    let pct = (index as u64 * 100 + read_total * 100 / total) / 2;
                    if pct != last_pct {
                        last_pct = pct;
                        set(&format!("Downloading the 26.4.1 engine… {pct}%"));
                    }
                }
            }
            drop(out);
            if sha256_of(&part).as_deref() != Some(want.as_str()) {
                return Err(format!("{name} did not match its release checksum"));
            }
            std::fs::rename(&part, &dest).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    match work() {
        Ok(()) => set(""),
        Err(error) => {
            log::warn!("Launcher: the 26.4.1 engine download failed: {error}");
            set("26.4.1 download failed — press Play to try again.");
        }
    }
}

pub(super) fn rows() -> &'static [(&'static str, &'static str, &'static str)] {
    static ROWS: std::sync::OnceLock<Vec<(&str, &str, &str)>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows: Vec<(&str, &str, &str)> = bundled()
            .iter()
            .map(|(id, v)| (id.as_str(), id.as_str(), v.as_str()))
            .collect();
        for &(id, _, mask) in ADAPTERS {
            if rows.iter().any(|row| row.0 == id) {
                continue;
            }
            if let Some(&(_, vi, _)) = LOCAL_TOOLS.iter().find(|row| row.0 == mask) {
                rows.push((id, id, vi));
            }
        }
        for &(id, _, description) in BUILTIN_HUD {
            if !rows.iter().any(|row| row.0 == id) {
                rows.push((id, id, description));
            }
        }
        rows.extend_from_slice(EXTRAS);
        rows.sort_by_key(|row| row.0);
        rows
    })
}

pub(super) fn available(id: &str) -> bool {
    bundled().iter().any(|(key, _)| key == id) || ADAPTERS.iter().any(|&(key, _, _)| key == id)
}

/// Keep other settings (including third-party lines) intact. Serialize imports
/// from Files, URL and Installed; never modify the selected source archive.
pub(crate) fn set_tool(home: &Path, mask: u32, enabled: bool) -> Result<(), String> {
    change_tool(home, mask, Some(enabled))
}

static PROFILE_IO: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(super) fn uninstall(home: &Path, mask: u32) -> Result<(), String> {
    change_tool(home, mask, None)
}

fn change_tool(home: &Path, mask: u32, enabled: Option<bool>) -> Result<(), String> {
    let _guard = PROFILE_IO.lock().unwrap_or_else(|e| e.into_inner());
    let path = home.join(crate::extras::FILE);
    let old = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    let e = crate::extras::Extras::parse(&old);
    let bits = e.local_tools;
    let installed_tools: u32 = old
        .lines()
        .find_map(|l| l.strip_prefix("iosInstalledTools:"))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0);
    let installed = installed_tools | bits;
    let installed = if enabled.is_some() {
        installed | mask
    } else {
        installed & !mask
    };
    let next = if enabled == Some(true) {
        bits | mask
    } else {
        bits & !mask
    };
    let mut text = String::new();
    for line in old
        .lines()
        .filter(|l| !l.starts_with("iosLocalTools:") && !l.starts_with("iosInstalledTools:"))
    {
        text.push_str(line);
        text.push('\n');
    }
    text.push_str(&format!(
        "iosInstalledTools:{installed}\niosLocalTools:{next}\n"
    ));
    fs::create_dir_all(home).map_err(|e| e.to_string())?;
    let tmp = home.join(".local-tools.part");
    let _ = fs::remove_file(&tmp);
    let mut file = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
    std::io::Write::write_all(&mut file, text.as_bytes())
        .and_then(|()| fs::rename(tmp, path))
        .map_err(|e| e.to_string())
}

fn enable(home: &Path, id: &str) -> Result<(), String> {
    let mut list = crate::mod_list::ModList::load(home);
    list.disabled.remove(id);
    list.enabled.insert(id.to_owned());
    fs::create_dir_all(home).map_err(|e| e.to_string())?;
    list.save(home);
    let saved = crate::mod_list::ModList::load(home);
    if !saved.enabled.contains(id) || saved.disabled.contains(id) {
        return Err("Cannot save mod selection".into());
    }
    Ok(())
}

/// Only opt in after a successful data-only install; do not grant capabilities.
pub(super) fn enable_content(path: &Path) -> Result<bool, String> {
    let package = Package::read(path)?;
    if package.is_native()
        || carries_wasm(path)
        || !package.manifest.capabilities.is_empty()
    {
        return Ok(false);
    }
    let home = path
        .parent()
        .and_then(Path::parent)
        .ok_or("Invalid mod directory")?;
    enable(home, &package.manifest.id)?;
    Ok(true)
}

pub(super) fn activate(home: &Path, id: &str, version: Option<&str>) -> Result<u8, String> {
    if bundled()
        .iter()
        .any(|(key, v)| key == id && version.is_none_or(|want| want == v))
    {
        enable(home, id)?;
        log::info!("[Mods] stage=selection route=bundled id={id} state=enabled apply=play");
        return Ok(8);
    }
    if let Some(&(_, _, mask)) = ADAPTERS
        .iter()
        .find(|&&(key, v, _)| key == id && version.is_none_or(|want| want == v))
    {
        set_tool(home, mask, true)?;
        log::info!("[Mods] stage=selection route=adapter id={id} state=enabled apply=play");
        return Ok(11);
    }
    Err(format!("{id}: chưa có bản tương thích trong ứng dụng này"))
}

pub(super) fn native_file(stage: &Path, home: &Path) -> Result<Option<u8>, String> {
    let Ok(bundle) = sunrise_mod_package::index::native::Any::read(stage) else {
        return Ok(None);
    };
    let id = bundle.id();
    let version = bundle.version();
    let exact = bundled().iter().any(|(key, v)| key.as_str() == id && v.as_str() == version.as_str());
    if !exact
        && id == "punchy"
        && matches!(version.as_str(), "0.1.5" | "0.1.9")
        && !bundled().iter().any(|(key, _)| key == id)
        && import_motion(home, stage, false)
    {
        set_tool(home, local::LIVELY, true)?;
        log::info!(
            "[Mods] stage=import id=punchy version={version} route=animation-data apply=restart"
        );
        return Ok(Some(3));
    }
    if !exact && let Some((_, installed)) = bundled().iter().find(|(key, _)| key == id) {
        log::warn!(
            "[Mods] stage=import id={id} requested={version} bundled={installed} reason=version_mismatch"
        );
        return Err(format!(
            "{id}: gói {version} khác bản {installed} trong IPA. Bật bản tích hợp ở Horizon Mods."
        ));
    }
    activate(home, id, Some(version.as_str())).map(Some).inspect_err(|_| {
        log::warn!("[Mods] stage=import id={id} version={version} reason=no_implementation action=check_Horizon_Mods");
    })
}

pub(super) fn import_motion(home: &std::path::Path, source: &std::path::Path, spa: bool) -> bool {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let folder = home.join("animations");
    let name = if spa {
        "smooth.jar"
    } else {
        "punchy-code.hnmod"
    };
    let limit = if spa { 16_u64 << 20 } else { 8_u64 << 20 };
    let Ok(input) = fs::File::open(source) else {
        return false;
    };
    if fs::create_dir_all(&folder).is_err() {
        return false;
    }
    let tmp = folder.join(format!(".{name}.part"));
    let _ = fs::remove_file(&tmp);
    let Ok(mut output) = fs::File::create_new(&tmp) else {
        return false;
    };
    let copied = std::io::copy(&mut input.take(limit + 1), &mut output);
    drop(output);
    let valid = copied.is_ok_and(|n| n <= limit)
        && if spa {
            crate::mobs::punchy_motion::valid_archive(&tmp)
        } else {
            crate::mobs::punchy_motion::valid_archive(&tmp)
        };
    if valid && fs::rename(&tmp, folder.join(name)).is_ok() {
        return true;
    }
    let _ = fs::remove_file(tmp);
    false
}

const LIMIT: u64 = 32 << 20;

/// One flat package, one enclosing directory, or an explicit portable payload
/// bundled alongside an Android/desktop implementation. No path is extracted.
fn payload<R: Read + std::io::Seek>(
    zip: &mut zip::ZipArchive<R>,
) -> Result<Option<Vec<u8>>, String> {
    if zip.len() > 4096 {
        return Err("Too many entries".into());
    }
    let mut names = std::collections::BTreeSet::new();
    let mut wrapper = None;
    let mut fallback = None;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().map_err(|e| e.to_string())?.into_owned();
        if name.contains(['\\', '\0'])
            || name.starts_with('/')
            || name
                .trim_end_matches('/')
                .split('/')
                .any(|part| matches!(part, "" | "." | ".."))
            || !names.insert(name.clone())
        {
            return Err("Invalid or duplicate archive path".into());
        }
        if entry.is_dir() {
            continue;
        }
        let mode = entry.unix_mode().unwrap_or(0);
        if !matches!(mode & 0o170000, 0 | 0o100000) {
            return Err("Unsupported file type".into());
        }
        if name == "ios/content.hmod" {
            fallback = Some(i);
        }
        if let Some((prefix, MANIFEST)) = name.split_once('/')
            && wrapper.replace(format!("{prefix}/")).is_some()
        {
            return Err("Multiple mod folders".into());
        }
    }
    let read = |entry: &mut dyn Read, limit: u64| -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        entry
            .take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > limit {
            return Err("Mod payload too large".into());
        }
        Ok(bytes)
    };
    if let Some(i) = fallback {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        return read(&mut entry, LIMIT).map(Some);
    }
    if names.contains(MANIFEST) || names.contains("horizon-native.json") {
        return Ok(None);
    }
    let Some(prefix) = wrapper else {
        return Ok(None);
    };
    let mut remaining = LIMIT;
    let mut files = Vec::new();
    let mut manifest = None;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map_err(|e| e.to_string())?.into_owned();
        if name.starts_with("__MACOSX/") || name.ends_with(".DS_Store") {
            continue;
        }
        let file = name
            .strip_prefix(&prefix)
            .ok_or("Unrelated files outside mod folder")?;
        if entry.unix_mode().unwrap_or(0) & 0o111 != 0 {
            return Err("Executable entry".into());
        }
        let bytes = read(&mut entry, remaining.min(16 << 20))?;
        remaining -= bytes.len() as u64;
        if file == MANIFEST {
            manifest = Some(String::from_utf8(bytes).map_err(|e| e.to_string())?);
        } else {
            files.push((file.to_owned(), bytes));
        }
    }
    let text = manifest.ok_or("Missing manifest")?;
    let parsed = Manifest::parse(&text)?;
    if parsed.native.is_some()
        || files
            .iter()
            .any(|(n, _)| n.to_ascii_lowercase().ends_with(".wasm"))
    {
        return Err("Expected a data-only mod".into());
    }
    let refs: Vec<_> = files
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    Package::write_files(&text, &refs).map(Some)
}

pub(super) fn prepare(stage: &Path) -> Result<(), String> {
    let file = fs::File::open(stage).map_err(|e| e.to_string())?;
    if file.metadata().map_err(|e| e.to_string())?.len() > LIMIT {
        return Err("Mod exceeds 32 MiB".into());
    }
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    if let Some(bytes) = payload(&mut zip)? {
        drop(zip);
        if bytes.len() as u64 > LIMIT {
            return Err("Mod exceeds 32 MiB".into());
        }
        fs::write(stage, bytes).map_err(|e| e.to_string())?;
        validate_content(stage)?;
    }
    Ok(())
}

pub(super) fn validate_content(path: &Path) -> Result<String, String> {
    let package = Package::read(path)?;
    if package.is_native() || carries_wasm(path) {
        return Err(
            "This mod needs code. Supply ios/content.hmod or use a matching built-in mod.".into(),
        );
    }
    Content::read(path, &package.manifest)?;
    Ok(package.manifest.id)
}

/// Diamond's Mouse Tweaks module only registers buttons and calls the host.
/// Validate the settings protocol once before binding Rust inventory hooks.
const KEYS: [&str; 8] = [
    "mt_rmb",
    "mt_wheel",
    "mt_lmb_item",
    "mt_lmb_shift",
    "mt_wheel_search_order",
    "mt_wheel_scroll_direction",
    "mt_scroll_item_scaling",
    "mt_debug",
];

const MOUSE_MODULE: &str = "diamond-mouse.bin";

fn write_profile_file(home: &Path, name: &str, data: &[u8]) -> Result<(), String> {
    let tmp = home.join(".diamond-mouse.part");
    let _ = fs::remove_file(&tmp);
    let mut file = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
    std::io::Write::write_all(&mut file, data)
        .and_then(|()| fs::rename(&tmp, home.join(name)))
        .map_err(|e| e.to_string())
}

/// A legacy extras line (`mouseTweaks:true`) as the file keeps it: Sunrise's parsed
/// `Extras` carries mouse tweaks only as `diamondMouse` bits, so the legacy bools are
/// read from the file text these functions already hold.
fn legacy_bool(text: &str, key: &str) -> bool {
    text.lines().any(|l| l.trim() == format!("{key}:true"))
}

/// A legacy profile may predate module storage. Keep its native settings until reimport.
pub(crate) fn mouse_change(home: &Path, change: Option<(u8, bool)>) -> Result<(), String> {
    let _guard = PROFILE_IO.lock().unwrap_or_else(|e| e.into_inner());
    let text = fs::read_to_string(home.join(crate::extras::FILE)).map_err(|e| e.to_string())?;
    let e = crate::extras::Extras::parse(&text);
    let mut bits = e.diamond_mouse.ok_or("Mouse Tweaks is not installed")?;
    let mut enabled = legacy_bool(&text, "mouseTweaks");
    bits = (bits & !2) | (u8::from(legacy_bool(&text, "mouseTweaksWheel")) << 1);
    let mut out = String::new();
    for line in text.lines().filter(|s| {
        !matches!(
            s.split(':').next(),
            Some("diamondMouse" | "mouseTweaks" | "mouseTweaksWheel")
        )
    }) {
        out.push_str(line);
        out.push('\n');
    }
    if let Some((mask, on)) = change {
        if mask == 0 {
            enabled = on;
        } else if mask.is_power_of_two() {
            bits = if on { bits | mask } else { bits & !mask };
        } else {
            return Err("Invalid Diamond switch".into());
        }
        if enabled {
            match fs::File::open(home.join(MOUSE_MODULE)) {
                Ok(file) => {
                    let mut data = Vec::new();
                    file.take(65538)
                        .read_to_end(&mut data)
                        .map_err(|e| e.to_string())?;
                    let (&defaults, module) = data.split_first().ok_or("Missing Diamond module")?;
                    bits =
                        sunrise_mod_package::diamond::mouse_settings(module, &KEYS, defaults, bits)
                            .ok_or("Diamond settings rejected; reimport the DMOD")?;
                }
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => (),
                Err(err) => return Err(err.to_string()),
            }
        }
        out.push_str(&format!(
            "mouseTweaks:{enabled}\nmouseTweaksWheel:{}\ndiamondMouse:{bits}\n",
            bits & 2 != 0
        ));
    } else {
        out.push_str("mouseTweaks:false\nmouseTweaksWheel:false\n");
    }
    write_profile_file(home, crate::extras::FILE, out.as_bytes())?;
    if change.is_none() {
        let _ = fs::remove_file(home.join(MOUSE_MODULE));
    }
    Ok(())
}

pub(super) fn diamond(stage: &Path, home: &Path) -> Result<bool, String> {
    let file = fs::File::open(stage).map_err(|e| e.to_string())?;
    if file.metadata().map_err(|e| e.to_string())?.len() > LIMIT {
        return Err("Mod exceeds 32 MiB".into());
    }
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    if zip.index_for_name("dmod.json").is_none() {
        return Ok(false);
    }
    let mut member = |name: &str, max: u64| -> Result<Vec<u8>, String> {
        let entry = zip.by_name(name).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        entry
            .take(max + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > max {
            return Err("Diamond entry too large".into());
        }
        Ok(bytes)
    };
    let meta: serde_json::Value =
        serde_json::from_slice(&member("dmod.json", 65536)?).map_err(|e| e.to_string())?;
    if meta["id"] != "mouse_tweaks" || meta["entry"] != "mod.wasm" {
        return Err("No native iOS adapter for this Diamond mod".into());
    }
    let module = member("mod.wasm", 65536)?;
    let settings = meta["settings"]
        .as_array()
        .ok_or("Missing Diamond settings")?;
    if settings.len() != KEYS.len() {
        return Err("Invalid settings count".into());
    }
    let mut bits = 0u8;
    for (i, key) in KEYS.iter().enumerate() {
        let item = settings
            .iter()
            .find(|v| v["key"] == *key && v["type"] == "toggle")
            .ok_or("Missing toggle")?;
        if item["default"].as_bool().ok_or("Invalid toggle")? {
            bits |= 1 << i;
        }
    }
    sunrise_mod_package::diamond::mouse_profile(&module, &KEYS, bits)
        .ok_or("Unsupported Diamond settings protocol")?;
    let _guard = PROFILE_IO.lock().unwrap_or_else(|e| e.into_inner());
    fs::create_dir_all(home).map_err(|e| e.to_string())?;
    let defaults = bits;
    // Preserve unrelated settings (including entries owned by third-party hooks).
    let path = home.join(crate::extras::FILE);
    let old = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    // Re-importing a known adapter must not reset the player’s custom toggles.
    let previous = crate::extras::Extras::parse(&old);
    let wheel = if let Some(saved) = previous.diamond_mouse {
        bits = saved;
        legacy_bool(&old, "mouseTweaksWheel")
    } else {
        bits & 2 != 0
    };
    let mut lines = String::new();
    for line in old.lines() {
        if !matches!(
            line.split(':').next().unwrap_or_default().trim(),
            "diamondMouse" | "mouseTweaks" | "mouseTweaksWheel"
        ) {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    lines.push_str(&format!(
        "mouseTweaks:true\nmouseTweaksWheel:{wheel}\ndiamondMouse:{bits}\n"
    ));
    let mut cache = vec![defaults];
    cache.extend_from_slice(&module);
    write_profile_file(home, MOUSE_MODULE, &cache)?;
    write_profile_file(home, crate::extras::FILE, lines.as_bytes())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    fn adapt(entries: &[(&str, &[u8])]) -> Result<Option<Vec<u8>>, String> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in entries {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(data).unwrap();
        }
        let mut data = writer.finish().unwrap();
        data.set_position(0);
        payload(&mut zip::ZipArchive::new(data).unwrap())
    }
    #[test]
    fn wrapped_content_and_explicit_fallback() {
        let manifest =
            b"id='violet'\nname='Violet'\nversion='1'\napi='0.2'\ncapabilities=['registries']\n";
        let bytes = adapt(&[("violet/sunrise-mod.toml", manifest)])
            .unwrap()
            .unwrap();
        let inner = adapt(&[("ios/content.hmod", &bytes), ("android/lib.so", b"ignored")])
            .unwrap()
            .unwrap();
        assert_eq!(inner, bytes);
        assert!(adapt(&[("../ios/content.hmod", b"bad")]).is_err());
        assert!(
            adapt(&[
                ("a/sunrise-mod.toml", manifest),
                ("b/sunrise-mod.toml", manifest)
            ])
            .is_err()
        );
    }
}

#[cfg(test)]
mod switch_tests {
    use super::*;

    #[test]
    fn legacy_mouse_settings_survive_upgrade_and_reject_a_broken_guest() {
        let home = std::env::temp_dir().join(format!("starling-mouse-{}", std::process::id()));
        fs::create_dir_all(&home).unwrap();
        let path = home.join(crate::extras::FILE);
        fs::write(
            &path,
            "external:keep\ndiamondMouse:31\nmouseTweaks:true\nmouseTweaksWheel:true\n",
        )
        .unwrap();
        mouse_change(&home, Some((2, false))).unwrap();
        let e = crate::extras::Extras::load(&home);
        assert_eq!(e.diamond_mouse, Some(29));
        assert!(!legacy_bool(&fs::read_to_string(&path).unwrap(), "mouseTweaksWheel"));
        fs::write(home.join(MOUSE_MODULE), b"invalid").unwrap();
        assert!(mouse_change(&home, Some((1, false))).is_err());
        assert_eq!(crate::extras::Extras::load(&home), e);
        mouse_change(&home, None).unwrap();
        assert!(!home.join(MOUSE_MODULE).exists());
        assert!(crate::extras::Extras::load(&home).diamond_mouse.is_none());
        assert!(fs::read_to_string(&path).unwrap().contains("external:keep"));
        fs::remove_file(path).unwrap();
        fs::remove_dir(home).unwrap();
    }

    #[test]
    fn import_switches_are_idempotent_and_profile_local() {
        let home = std::env::temp_dir().join(format!("horizon-switch-{}", std::process::id()));
        fs::create_dir_all(&home).unwrap();
        let path = home.join(crate::extras::FILE);
        fs::write(&path, "external:keep\niosLocalTools:1\n").unwrap();
        for _ in 0..2 {
            set_tool(&home, local::LIVELY, true).unwrap();
        }
        assert_eq!(
            crate::extras::Extras::load(&home).local_tools,
            1 | local::LIVELY
        );
        set_tool(&home, local::LIVELY, false).unwrap();
        let off = crate::extras::Extras::load(&home);
        assert_eq!(
            fs::read_to_string(&path)
                .unwrap()
                .lines()
                .find_map(|l| l.strip_prefix("iosInstalledTools:"))
                .and_then(|v| v.trim().parse::<u32>().ok()),
            Some(1 | local::LIVELY)
        );
        assert_eq!(off.local_tools, 1);
        uninstall(&home, local::LIVELY).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "external:keep\niosInstalledTools:1\niosLocalTools:1\n"
        );
        assert!(activate(&home, "actions_stuff_pe", Some("bad-version")).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(home).unwrap();
    }
}
