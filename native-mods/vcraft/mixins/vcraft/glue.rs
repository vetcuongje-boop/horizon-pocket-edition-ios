// Clean-room Rust runtime, VI/EN settings & `/vcraft` command for VCraft Reborn 2.0.6 on Horizon PE.
use super::Game;
use horizon_core::chat::{ChatColor, Text};

pub(super) const ID: &str = "vcraft";
pub(super) const VERSION: &str = "2.0.6";

#[derive(Clone, Copy)]
pub(super) struct Settings {
    pub enabled: bool,
    pub sounds: bool,
    pub sound_volume: u8,
    pub place_anim: bool,
    pub projectile_tumble: bool,
    pub hit_flash: u8,
    pub combat_fx: bool,
    pub explosion_style: u8,
    pub kill_fx: u8,
    pub bubble_pops: bool,
    pub interact_fx: bool,
    pub visuality: bool,
    pub hotbar_glide: bool,
    pub pickup_feed: bool,
    pub hud_fx: bool,
    pub ui_motion: bool,
}

impl Settings {
    pub(super) fn sound_gain(self) -> f32 {
        (f32::from(self.sound_volume) / 100.0).clamp(0.0, 1.5)
    }
}

pub(super) fn is_vi(game: &Game<'_>) -> bool {
    game.settings.language.starts_with("vi")
}

fn read_bool(game: &Game<'_>, key: &str, default: bool) -> bool {
    match game.native_setting(ID, key).as_deref() {
        Some("true" | "1" | "on") => true,
        Some("false" | "0" | "off") => false,
        _ => default,
    }
}

fn read_u8(game: &Game<'_>, key: &str, default: u8, max: u8) -> u8 {
    game.native_setting(ID, key)
        .and_then(|v| v.parse::<u8>().ok())
        .map_or(default, |v| v.min(max))
}

pub(super) fn settings(game: &Game<'_>) -> Settings {
    Settings {
        enabled: read_bool(game, "enabled", true),
        sounds: read_bool(game, "sounds", true),
        sound_volume: read_u8(game, "sound_volume", 100, 150),
        place_anim: read_bool(game, "place_anim", true),
        projectile_tumble: read_bool(game, "projectile_tumble", true),
        hit_flash: read_u8(game, "hit_flash", 1, 3),
        combat_fx: read_bool(game, "combat_fx", true),
        explosion_style: read_u8(game, "explosion_style", 1, 4),
        kill_fx: read_u8(game, "kill_fx", 1, 2),
        bubble_pops: read_bool(game, "bubble_pops", true),
        interact_fx: read_bool(game, "interact_fx", true),
        visuality: read_bool(game, "visuality", true),
        hotbar_glide: read_bool(game, "hotbar_glide", true),
        pickup_feed: read_bool(game, "pickup_feed", true),
        hud_fx: read_bool(game, "hud_fx", true),
        ui_motion: read_bool(game, "ui_motion", true),
    }
}

pub(super) fn title() -> String {
    format!("VCraft Reborn {VERSION}")
}

pub(super) fn description() -> &'static str {
    "Clean-room Rust port of VCraft Reborn 2.0.6: PlaceAnimator, ProjectileTumble, HitFlash, SweepSlash/HitSparks, ShieldDisable, BubblePops, ExplosionVisuals, Visuality, HotbarGlide, PickupFeed, HeartSparks & ScreenPopups."
}

fn on_off(vi: bool, v: bool) -> &'static str {
    match (vi, v) {
        (true, true) => "BẬT",
        (true, false) => "TẮT",
        (false, true) => "ON",
        (false, false) => "OFF",
    }
}

fn hit_flash_label(vi: bool, mode: u8) -> &'static str {
    match (vi, mode) {
        (true, 0) => "Mặc định",
        (true, 1) => "VCraft Trắng-Đỏ",
        (true, 2) => "Chớp Trắng",
        (true, _) => "Neon Hồng",
        (false, 0) => "Vanilla",
        (false, 1) => "VCraft Crisp",
        (false, 2) => "Pure White",
        (false, _) => "Neon Magenta",
    }
}

fn explosion_label(vi: bool, mode: u8) -> &'static str {
    match (vi, mode) {
        (true, 0) => "TẮT",
        (true, 1) => "Cổ điển (Classic)",
        (true, 2) => "Neon",
        (true, 3) => "Anime",
        (true, _) => "Pixel",
        (false, 0) => "OFF",
        (false, 1) => "Classic",
        (false, 2) => "Neon",
        (false, 3) => "Anime",
        (false, _) => "Pixel",
    }
}

fn kill_fx_label(vi: bool, mode: u8) -> &'static str {
    match (vi, mode) {
        (true, 0) => "TẮT",
        (true, 1) => "Tia sáng vàng",
        (true, _) => "Hạt đỏ thẫm",
        (false, 0) => "OFF",
        (false, 1) => "Golden Sparks",
        (false, _) => "Crimson Drops",
    }
}

pub(super) fn settings_buttons(game: &Game<'_>, buttons: &mut Vec<String>) {
    let vi = is_vi(game);
    let c = settings(game);
    if vi {
        buttons.push(format!("VCraft Reborn: {}", on_off(true, c.enabled)));
        buttons.push(format!(
            "Âm thanh VCraft (Bọt nước & Tương tác): {} ({}%)",
            on_off(true, c.sounds),
            c.sound_volume
        ));
        buttons.push(format!(
            "Đặt khối nảy 3D (PlaceAnimator): {}",
            on_off(true, c.place_anim)
        ));
        buttons.push(format!(
            "Vật ném xoay 3D (ProjectileTumble): {}",
            on_off(true, c.projectile_tumble)
        ));
        buttons.push(format!(
            "Chớp sát thương (HitFlash): {}",
            hit_flash_label(true, c.hit_flash)
        ));
        buttons.push(format!(
            "Kiếm chém & Tia lửa khiên: {}",
            on_off(true, c.combat_fx)
        ));
        buttons.push(format!(
            "Hiệu ứng Nổ (ExplosionVisuals): {}",
            explosion_label(true, c.explosion_style)
        ));
        buttons.push(format!(
            "Hiệu ứng Hạ gục: {}",
            kill_fx_label(true, c.kill_fx)
        ));
        buttons.push(format!(
            "Bọt nước & Tương tác & Visuality: {}",
            on_off(true, c.bubble_pops && c.visuality)
        ));
        buttons.push(format!(
            "HUD Mượt (HotbarGlide, PickupFeed, Tim & Lửa): {}",
            on_off(true, c.hotbar_glide && c.pickup_feed && c.hud_fx)
        ));
    } else {
        buttons.push(format!("VCraft Reborn: {}", on_off(false, c.enabled)));
        buttons.push(format!(
            "VCraft Audio (BubblePops & Tactile FX): {} ({}%)",
            on_off(false, c.sounds),
            c.sound_volume
        ));
        buttons.push(format!(
            "3D Block Place Bounce (PlaceAnimator): {}",
            on_off(false, c.place_anim)
        ));
        buttons.push(format!(
            "3D Thrown Item Spin (ProjectileTumble): {}",
            on_off(false, c.projectile_tumble)
        ));
        buttons.push(format!(
            "Damage HitFlash: {}",
            hit_flash_label(false, c.hit_flash)
        ));
        buttons.push(format!(
            "SweepSlash & Shield Sparks: {}",
            on_off(false, c.combat_fx)
        ));
        buttons.push(format!(
            "Explosion Visuals: {}",
            explosion_label(false, c.explosion_style)
        ));
        buttons.push(format!(
            "Mob Kill Burst: {}",
            kill_fx_label(false, c.kill_fx)
        ));
        buttons.push(format!(
            "BubblePops, InteractFX & Visuality: {}",
            on_off(false, c.bubble_pops && c.visuality)
        ));
        buttons.push(format!(
            "Smooth HUD (HotbarGlide, PickupFeed, Hearts & LowFire): {}",
            on_off(false, c.hotbar_glide && c.pickup_feed && c.hud_fx)
        ));
    }
}

pub(super) fn settings_click(game: &mut Game<'_>, button: usize) {
    let mut c = settings(game);
    match button {
        0 => {
            c.enabled = !c.enabled;
            game.native_set_setting(ID, "enabled", if c.enabled { "true" } else { "false" });
        }
        1 => {
            let next_vol = match (c.sounds, c.sound_volume) {
                (true, 100) => (true, 130),
                (true, 130) => (true, 60),
                (true, _) => (false, 100),
                (false, _) => (true, 100),
            };
            game.native_set_setting(ID, "sounds", if next_vol.0 { "true" } else { "false" });
            game.native_set_setting(ID, "sound_volume", &next_vol.1.to_string());
        }
        2 => {
            c.place_anim = !c.place_anim;
            game.native_set_setting(ID, "place_anim", if c.place_anim { "true" } else { "false" });
        }
        3 => {
            c.projectile_tumble = !c.projectile_tumble;
            game.native_set_setting(
                ID,
                "projectile_tumble",
                if c.projectile_tumble { "true" } else { "false" },
            );
        }
        4 => {
            let next = (c.hit_flash + 1) % 4;
            game.native_set_setting(ID, "hit_flash", &next.to_string());
        }
        5 => {
            c.combat_fx = !c.combat_fx;
            game.native_set_setting(ID, "combat_fx", if c.combat_fx { "true" } else { "false" });
        }
        6 => {
            let next = (c.explosion_style + 1) % 5;
            game.native_set_setting(ID, "explosion_style", &next.to_string());
        }
        7 => {
            let next = (c.kill_fx + 1) % 3;
            game.native_set_setting(ID, "kill_fx", &next.to_string());
        }
        8 => {
            let next = !(c.bubble_pops && c.visuality);
            let s = if next { "true" } else { "false" };
            game.native_set_setting(ID, "bubble_pops", s);
            game.native_set_setting(ID, "interact_fx", s);
            game.native_set_setting(ID, "visuality", s);
        }
        9 => {
            let next = !(c.hotbar_glide && c.pickup_feed && c.hud_fx);
            let s = if next { "true" } else { "false" };
            game.native_set_setting(ID, "hotbar_glide", s);
            game.native_set_setting(ID, "pickup_feed", s);
            game.native_set_setting(ID, "hud_fx", s);
            game.native_set_setting(ID, "ui_motion", s);
        }
        _ => {}
    }
}

pub(super) fn register_commands(_game: &mut Game<'_>, commands: &mut Vec<mod_api::Command>) {
    let mut root = mod_api::Command::new("vcraft");
    root.push(mod_api::Command::new("fxtest"));
    root.push(mod_api::Command::new("explosion"));
    root.push(mod_api::Command::new("hitflash"));
    root.push(mod_api::Command::new("blood"));
    commands.push(root);
}

pub(super) fn run_command(game: &mut Game<'_>, command: &str, ran: &mut bool) {
    let trimmed = command.trim().strip_prefix('/').unwrap_or(command.trim());
    let mut parts = trimmed.split_whitespace();
    if parts.next() != Some("vcraft") {
        return;
    }
    *ran = true;
    let vi = is_vi(game);
    match parts.next() {
        Some("fxtest") => {
            if let Some(eye) = game.eye_position() {
                let yr = game.yaw.to_radians();
                let target = [
                    eye[0] - f64::from(yr.sin()) * 3.5,
                    eye[1] - 0.3,
                    eye[2] + f64::from(yr.cos()) * 3.5,
                ];
                super::vcraft_world::trigger_explosion_fx(game, target, 1.5);
                super::vcraft_world::on_level_sound(game, "item.shield.break", target, 1.0);
                super::vcraft_hud::on_player_pickup(
                    game,
                    Some(&horizon_client::items::ItemStack::new("minecraft:diamond", 3)),
                    0,
                );
            }
            let msg = if vi {
                "[VCraft] Đã kích hoạt trình diễn hiệu ứng 3D, Âm thanh & HUD!"
            } else {
                "[VCraft] Triggered live 3D visual, spatial sound & HUD showcase!"
            };
            game.add_chat(Text::literal(msg).color(ChatColor::Aqua));
        }
        Some("explosion") => {
            let next = (settings(game).explosion_style + 1) % 5;
            game.native_set_setting(ID, "explosion_style", &next.to_string());
            let msg = format!(
                "[VCraft] ExplosionVisuals -> {}",
                explosion_label(vi, next)
            );
            game.add_chat(Text::literal(msg).color(ChatColor::Gold));
        }
        Some("hitflash") => {
            let next = (settings(game).hit_flash + 1) % 4;
            game.native_set_setting(ID, "hit_flash", &next.to_string());
            let msg = format!("[VCraft] HitFlash -> {}", hit_flash_label(vi, next));
            game.add_chat(Text::literal(msg).color(ChatColor::LightPurple));
        }
        Some("blood") => {
            let next = (settings(game).kill_fx + 1) % 3;
            game.native_set_setting(ID, "kill_fx", &next.to_string());
            let msg = format!("[VCraft] KillFX -> {}", kill_fx_label(vi, next));
            game.add_chat(Text::literal(msg).color(ChatColor::Red));
        }
        _ => {
            let c = settings(game);
            let msg = if vi {
                format!(
                    "[VCraft Reborn {VERSION}] Trạng thái: {} | Nổ: {} | HitFlash: {} | Lệnh: /vcraft <fxtest|explosion|hitflash|blood>",
                    on_off(true, c.enabled),
                    explosion_label(true, c.explosion_style),
                    hit_flash_label(true, c.hit_flash),
                )
            } else {
                format!(
                    "[VCraft Reborn {VERSION}] Status: {} | Explosion: {} | HitFlash: {} | Usage: /vcraft <fxtest|explosion|hitflash|blood>",
                    on_off(false, c.enabled),
                    explosion_label(false, c.explosion_style),
                    hit_flash_label(false, c.hit_flash),
                )
            };
            game.add_chat(Text::literal(msg).color(ChatColor::Green));
        }
    }
}

pub(super) fn reset() {
    super::vcraft_world::reset();
    super::vcraft_hud::reset();
}
