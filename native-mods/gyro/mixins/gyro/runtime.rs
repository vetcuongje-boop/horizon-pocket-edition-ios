// Do a Barrel Roll (CGRLabs, MIT) in the game: while gliding, the world
// leans gently into the player's turns, and the pitch (Y) axis can be
// inverted. The author's 1.9.0 `.hmod` did this from its own crate with the
// mod API's settings; here (Horizon PE) the same maths lives in this module,
// the settings are the mod's kept settings (native_setting), and the three
// hooks of the `.hmod` (a frame, the camera's spin, the turn's pitch reads)
// are the injections of horizon-mixin.toml. The numbers are the author's.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

pub(super) const ID: &str = "gyro";
const NAME: &str = "Do a Barrel Roll";
const VERSION: &str = "1.9.0";

/// The most the world ever leans, in degrees (setting `max_bank`).
const MAX_BANK: f32 = 35.0;
/// Degrees of lean per degree-per-second of turn (setting `bank_strength`).
const BANK_PER_RATE: f32 = 0.25;
/// How fast the world levels itself when you land, in degrees a second.
const GROUND_LEVEL_RATE: f32 = 270.0;

/// Setting values, refreshed from the game each frame by the frame hook.
static INVERT_Y: AtomicU32 = AtomicU32::new(0);
static MAX_BANK_BITS: AtomicU32 = AtomicU32::new(MAX_BANK.to_bits());
static BANK_RATE_BITS: AtomicU32 = AtomicU32::new(BANK_PER_RATE.to_bits());
/// The turn's smoothness, 1 to 10 (setting `smooth`, Horizon PE): how fast
/// the lean follows a turn. 10 is a slow,
/// cinematic settle. The bank itself is unchanged, and a full 360° turn
/// banks into the turn the whole way round, as the author's does. At 2 the
/// response is the author's own (10 a second).
static SMOOTH: AtomicU32 = AtomicU32::new(2);

/// The lean's response per second at the current smoothness.
fn bank_response() -> f32 {
    let s = SMOOTH.load(Ordering::Relaxed).clamp(1, 10) as f32;
    12.0 - s
}

/// Current camera bank in degrees. Signed: positive is banked right.
static ROLL_DEGREES: AtomicU32 = AtomicU32::new(0);
/// The heading the last frame saw, so the turn can be measured per frame.
static LAST_YAW: AtomicU32 = AtomicU32::new(0);

fn vietnamese() -> bool {
    horizon_client::lang::code()
        .to_ascii_lowercase()
        .starts_with("vi")
}

/// Read the current settings from the mod's kept settings. A value that is
/// missing or was reset falls back to the author's defaults.
pub(super) fn refresh_settings(game: &crate::game::Game<'_>) {
    let invert = game
        .native_setting(ID, "invert_y")
        .is_some_and(|v| v.trim() == "true");
    INVERT_Y.store(u32::from(invert), Ordering::Relaxed);
    let max = game
        .native_setting(ID, "max_bank")
        .and_then(|v| v.trim().parse::<f32>().ok())
        .unwrap_or(MAX_BANK);
    MAX_BANK_BITS.store(max.clamp(0.0, 90.0).to_bits(), Ordering::Relaxed);
    let strength = game
        .native_setting(ID, "bank_strength")
        .and_then(|v| v.trim().parse::<f32>().ok())
        .unwrap_or(BANK_PER_RATE);
    BANK_RATE_BITS.store(strength.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    let smooth = game
        .native_setting(ID, "smooth")
        .and_then(|v| v.trim().parse::<u32>().ok())
        .unwrap_or(2);
    SMOOTH.store(smooth.clamp(1, 10), Ordering::Relaxed);
}

/// Whether to invert the pitch (Y) mouse axis. Read by the turn hook.
pub(super) fn invert_y() -> bool {
    INVERT_Y.load(Ordering::Relaxed) != 0
}

fn max_bank() -> f32 {
    f32::from_bits(MAX_BANK_BITS.load(Ordering::Relaxed))
}

fn bank_per_rate() -> f32 {
    f32::from_bits(BANK_RATE_BITS.load(Ordering::Relaxed))
}

/// Current camera bank in degrees.
pub(super) fn get_roll() -> f32 {
    f32::from_bits(ROLL_DEGREES.load(Ordering::Relaxed))
}

/// Heading the last frame saw.
fn get_last_yaw() -> f32 {
    f32::from_bits(LAST_YAW.load(Ordering::Relaxed))
}

fn set_last_yaw(yaw: f32) {
    LAST_YAW.store(yaw.to_bits(), Ordering::Relaxed);
}

/// Advance the lean per frame. While gliding the world banks toward a
/// turn-rate target, capped at the Max bank setting; stopping a turn holds
/// the lean; landing levels it.
pub(super) fn tick(gliding: bool, elapsed: Duration, yaw: f32) -> f32 {
    let dt = elapsed.as_secs_f32().clamp(0.001, 0.5);

    let mut turn = yaw - get_last_yaw();
    if turn > 180.0 {
        turn -= 360.0;
    } else if turn < -180.0 {
        turn += 360.0;
    }
    set_last_yaw(yaw);

    let mut roll = get_roll();
    if gliding {
        let rate = turn / dt;
        if rate.abs() > 1.0 {
            let target = (rate * bank_per_rate()).clamp(-max_bank(), max_bank());
            roll += (target - roll) * (dt * bank_response()).min(1.0);
        }
    } else {
        let step = GROUND_LEVEL_RATE * dt;
        roll = if roll.abs() <= step {
            0.0
        } else {
            roll - roll.signum() * step
        };
    }
    ROLL_DEGREES.store(roll.to_bits(), Ordering::Relaxed);
    roll
}

/// The frame hook: refresh the settings, then advance the bank from the
/// local player's turn this frame.
pub(super) fn frame(game: &mut crate::game::Game<'_>, elapsed: Duration) {
    if !game.native_on(ID) {
        return;
    }
    refresh_settings(game);
    let gliding = game.player.as_ref().is_some_and(|p| p.fall_flying);
    let _ = tick(gliding, elapsed, game.yaw);
}

// ---- the mod's row and page -------------------------------------------------

pub(super) fn list(mods: &mut Vec<horizon_client::mod_api::NativeMod>) {
    let description = if vietnamese() {
        "Khi lượn bằng elytra, thế giới nghiêng nhẹ theo hướng bạn rẽ; có thể đảo trục \
         nhìn lên/xuống (Y) và chỉnh độ nghiêng ngay trên trang này."
    } else {
        "While gliding, the world leans gently into your turns; the pitch (Y) axis can be \
         inverted, and the lean tuned, on its page."
    };
    mods.push(horizon_client::mod_api::NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: description.into(),
        keys: Vec::new(),
    });
}

/// The page's values now: Invert Y, Bank strength (0 to 1 in 0.05 steps),
/// Max bank (0 to 90 in 5-degree steps). A click steps to the next value and
/// wraps, as the other pages of this edition do, so a finger can set them.
pub(super) fn page(game: &crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let vi = vietnamese();
    let (on, off) = if vi {
        ("BẬT", "TẮT")
    } else {
        ("ON", "OFF")
    };
    let invert = game
        .native_setting(ID, "invert_y")
        .is_some_and(|v| v.trim() == "true");
    let strength = game
        .native_setting(ID, "bank_strength")
        .and_then(|v| v.trim().parse::<f32>().ok())
        .unwrap_or(BANK_PER_RATE);
    let max = game
        .native_setting(ID, "max_bank")
        .and_then(|v| v.trim().parse::<f32>().ok())
        .unwrap_or(MAX_BANK);
    let smooth = game
        .native_setting(ID, "smooth")
        .and_then(|v| v.trim().parse::<u32>().ok())
        .unwrap_or(2)
        .clamp(1, 10);
    if vi {
        buttons.push(format!("Đảo trục Y: {}", if invert { on } else { off }));
        buttons.push(format!("Lực nghiêng: {strength:.2}"));
        buttons.push(format!("Nghiêng tối đa: {max:.0}°"));
        buttons.push(format!("Độ mượt khi xoay: {smooth}/10"));
    } else {
        buttons.push(format!("Invert Y: {}", if invert { on } else { off }));
        buttons.push(format!("Bank strength: {strength:.2}"));
        buttons.push(format!("Max bank: {max:.0}°"));
        buttons.push(format!("Turn smoothness: {smooth}/10"));
    }
}

pub(super) fn page_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    match button {
        0 => {
            let now = game
                .native_setting(ID, "invert_y")
                .is_some_and(|v| v.trim() == "true");
            game.native_set_setting(ID, "invert_y", if now { "false" } else { "true" });
        }
        1 => {
            let now = game
                .native_setting(ID, "bank_strength")
                .and_then(|v| v.trim().parse::<f32>().ok())
                .unwrap_or(BANK_PER_RATE);
            let next = if now >= 1.0 {
                0.0
            } else {
                (now + 0.05).min(1.0)
            };
            game.native_set_setting(ID, "bank_strength", &format!("{next:.2}"));
        }
        2 => {
            let now = game
                .native_setting(ID, "max_bank")
                .and_then(|v| v.trim().parse::<f32>().ok())
                .unwrap_or(MAX_BANK);
            let next = if now >= 90.0 {
                0.0
            } else {
                (now + 5.0).min(90.0)
            };
            game.native_set_setting(ID, "max_bank", &format!("{next:.0}"));
        }
        3 => {
            let now = game
                .native_setting(ID, "smooth")
                .and_then(|v| v.trim().parse::<u32>().ok())
                .unwrap_or(2)
                .clamp(1, 10);
            let next = if now >= 10 { 1 } else { now + 1 };
            game.native_set_setting(ID, "smooth", &next.to_string());
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_leans_into_a_turn() {
        ROLL_DEGREES.store(0.0f32.to_bits(), Ordering::Relaxed);
        set_last_yaw(0.0);
        let roll = tick(true, Duration::from_secs_f32(0.1), 9.0);
        assert!(roll > 10.0, "a steady turn should lean the world: {roll}");
    }

    #[test]
    fn bank_is_capped() {
        ROLL_DEGREES.store(0.0f32.to_bits(), Ordering::Relaxed);
        set_last_yaw(0.0);
        MAX_BANK_BITS.store(MAX_BANK.to_bits(), Ordering::Relaxed);
        BANK_RATE_BITS.store(BANK_PER_RATE.to_bits(), Ordering::Relaxed);
        let mut roll = 0.0;
        for i in 0..50 {
            roll = tick(true, Duration::from_secs_f32(0.1), (i * 90) as f32);
        }
        assert!(
            roll.abs() <= MAX_BANK + 0.001,
            "bank must stay capped: {roll}"
        );
    }

    #[test]
    fn levels_out_on_ground() {
        ROLL_DEGREES.store(30.0f32.to_bits(), Ordering::Relaxed);
        set_last_yaw(0.0);
        let roll = tick(false, Duration::from_secs_f32(0.5), 0.0);
        assert_eq!(roll, 0.0, "landing should level the world: {roll}");
    }

    #[test]
    fn invert_y_defaults_off_and_toggles() {
        INVERT_Y.store(0, Ordering::Relaxed);
        assert!(!invert_y(), "invert must default off");
        INVERT_Y.store(1, Ordering::Relaxed);
        assert!(invert_y(), "invert must turn on from the setting");
        INVERT_Y.store(0, Ordering::Relaxed);
    }
}
