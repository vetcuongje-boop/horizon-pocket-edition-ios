// Freecam in the game: the camera leaves the player and flies on its own while the player
// stays where they stood. The movement keys (or the touch stick, jump and sneak) fly it,
// the mouse or a finger turns it, the wheel sets its speed and Ctrl flies faster. The
// Freecam key (U unless changed in Controls, or a touch button bound to it) turns it on
// and off.
//
// The frame is drawn from the flying camera (`camera_view`), the turn moves it instead of
// the player (`turn_player`), the movement keys are taken from the player for it (the old
// movement hook), and the player's body shows while their hands do not.
use super::Game;
use glam::DVec3;
use horizon_client::mod_api::NativeMod;
use std::sync::Mutex;
use std::time::Duration;

pub(super) const ID: &str = "freecam";
const NAME: &str = "Freecam";
const VERSION: &str = "1.0.1";
pub(super) const KEY: &str = "toggle";
pub(super) const DEFAULT_KEY: &str = "key.keyboard.u";

/// Blocks per second at each speed.
const SPEEDS: [f64; 4] = [4.0, 10.0, 22.0, 45.0];

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    pub enabled: bool,
    /// 0..=3, an index of `SPEEDS`.
    pub speed: u8,
    /// Forward flies where the camera looks (up and down too), else level.
    pub look_flight: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: true, speed: 1, look_flight: true }
    }
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

pub(super) fn settings(game: &Game<'_>) -> Settings {
    let mut kept = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = *kept {
        return s;
    }
    let d = Settings::default();
    let s = Settings {
        enabled: game.native_setting(ID, "enabled").map_or(d.enabled, |v| v.trim() != "false"),
        speed: game
            .native_setting(ID, "speed")
            .and_then(|v| v.trim().parse::<u8>().ok())
            .filter(|v| *v <= 3)
            .unwrap_or(d.speed),
        look_flight: game
            .native_setting(ID, "look_flight")
            .map_or(d.look_flight, |v| v.trim() != "false"),
    };
    *kept = Some(s);
    s
}

fn store(game: &Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    game.native_set_setting(ID, "enabled", if s.enabled { "true" } else { "false" });
    game.native_set_setting(ID, "speed", &s.speed.to_string());
    game.native_set_setting(ID, "look_flight", if s.look_flight { "true" } else { "false" });
    if !s.enabled {
        *cam() = None;
    }
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

// ---- the flying camera --------------------------------------------------------------

#[derive(Clone, Copy)]
struct Cam {
    pos: DVec3,
    yaw: f32,
    pitch: f32,
    /// What the movement keys asked for at the last tick: strafe (+left), forward, up.
    input: [f32; 3],
    /// The speed as the wheel set it while flying, in `SPEEDS` steps (fractional).
    speed: f32,
}

static CAM: Mutex<Option<Cam>> = Mutex::new(None);

fn cam() -> std::sync::MutexGuard<'static, Option<Cam>> {
    CAM.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether the camera flies.
pub(super) fn active() -> bool {
    cam().is_some()
}

fn toggle(game: &mut Game<'_>) {
    if cam().take().is_some() {
        return;
    }
    if game.player.is_none() || game.studio.flying() {
        return;
    }
    // Where the player's eye is now (no camera of ours is flying, so the game answers).
    let Some((pos, yaw, pitch)) = game.camera_view(1.0) else {
        return;
    };
    let speed = f32::from(settings(game).speed);
    *cam() = Some(Cam { pos, yaw, pitch, input: [0.0; 3], speed });
}

/// `camera_view`: the flying camera's place and look, while it flies.
pub(super) fn view(game: &Game<'_>) -> Option<(DVec3, f32, f32)> {
    if !game.native_on(ID) || game.studio.flying() {
        return None;
    }
    cam().as_ref().map(|c| (c.pos, c.yaw, c.pitch))
}

/// `turn_player`: the mouse turns the camera, not the player. True when it took the turn.
pub(super) fn turn(xo: f64, yo: f64) -> bool {
    let mut kept = cam();
    let Some(c) = kept.as_mut() else {
        return false;
    };
    c.yaw = (c.yaw + (xo * 0.15) as f32).rem_euclid(360.0);
    c.pitch = (c.pitch + (yo * 0.15) as f32).clamp(-90.0, 90.0);
    true
}

/// The touch stick (or a pad's left stick) of this tick, as the game's steering saw it
/// (`steer`): its own angle and tilt, which the camera flies by instead of the eight directions
/// of the keys it pressed. Taken by `movement`, later in the same tick.
static STICK: Mutex<Option<[f32; 2]>> = Mutex::new(None);

fn stick() -> std::sync::MutexGuard<'static, Option<[f32; 2]>> {
    STICK.lock().unwrap_or_else(|e| e.into_inner())
}

/// `remote::stick_steer`: on a server whose stick steers the player (the stick's "Free"
/// mode), steering would turn the player's body toward the stick and press only Forward, so
/// the player turned while the camera flew straight ahead whichever way the stick pointed.
/// While the camera flies there is no steering: the stick's keys (and its own vector, kept
/// here) reach `movement`, which gives them to the camera. True when it took the steering.
pub(super) fn steer(stick_now: Option<[f32; 2]>) -> bool {
    if !active() {
        return false;
    }
    *stick() = stick_now;
    true
}

/// The movement keys of a tick: kept for the camera, and the player stands still. The keys,
/// the touch stick and a pad all come here (`Keys::with_stick`): a stick flies the camera as
/// the keys do, at its own angle and tilt where the game had them.
pub(super) fn movement(forward: &mut f32, strafe: &mut f32, jump: &mut bool, sneak: &mut bool) {
    let steered = stick().take();
    let mut kept = cam();
    let Some(c) = kept.as_mut() else {
        return;
    };
    let up = f32::from(u8::from(*jump)) - f32::from(u8::from(*sneak));
    let (mut s, mut f) = (*strafe, *forward);
    // The stick's vector, when the keys it pressed lost it (a server's eight directions).
    if let Some([left, ahead]) = steered
        && left.hypot(ahead) > 0.3
    {
        (s, f) = (left, ahead);
    }
    c.input = [s.clamp(-1.0, 1.0), f.clamp(-1.0, 1.0), up];
    *forward = 0.0;
    *strafe = 0.0;
    *jump = false;
    *sneak = false;
}

/// The wheel while flying: faster or slower. True when it took the wheel.
pub(super) fn wheel(steps: f32) -> bool {
    let mut kept = cam();
    let Some(c) = kept.as_mut() else {
        return false;
    };
    c.speed = (c.speed + steps.signum() * 0.5).clamp(0.0, 3.0);
    true
}

fn speed_at(level: f32) -> f64 {
    let low = level.floor().clamp(0.0, 3.0) as usize;
    let high = (low + 1).min(3);
    let t = f64::from(level - low as f32);
    SPEEDS[low] + (SPEEDS[high] - SPEEDS[low]) * t
}

/// Each frame: the camera flies on.
pub(super) fn frame(game: &mut Game<'_>, elapsed: Duration) {
    let s = settings(game);
    if game.player.is_none() || !s.enabled || !game.native_on(ID) || game.studio.flying() {
        *cam() = None;
        return;
    }
    let fast = game.keys.raw(&winit::keyboard::KeyCode::ControlLeft)
        || game.keys.raw(&winit::keyboard::KeyCode::ControlRight);
    let mut kept = cam();
    let Some(c) = kept.as_mut() else {
        return;
    };
    let dt = elapsed.as_secs_f64().min(0.1);
    let [strafe, forward, up] = c.input.map(f64::from);
    let (yaw, pitch) = (f64::from(c.yaw).to_radians(), f64::from(c.pitch).to_radians());
    // Minecraft's look: yaw 0 faces +z, 90 faces -x; pitch down is positive.
    let ahead = if s.look_flight {
        DVec3::new(-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos())
    } else {
        DVec3::new(-yaw.sin(), 0.0, yaw.cos())
    };
    let left = DVec3::new(yaw.cos(), 0.0, yaw.sin());
    let mut way = ahead * forward + left * strafe + DVec3::Y * up;
    if way.length_squared() > 1.0 {
        way = way.normalize();
    }
    let speed = speed_at(c.speed) * if fast { 2.5 } else { 1.0 };
    c.pos += way * speed * dt;
}

/// A key: the toggle key, while playing.
pub(super) fn key(game: &mut Game<'_>, key: &str, pressed: bool) {
    if !pressed || !game.native_on(ID) || !settings(game).enabled {
        return;
    }
    if key != game.native_mod_key(ID, KEY, DEFAULT_KEY) || !game.native_playing() {
        return;
    }
    toggle(game);
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let vi = vietnamese();
    let description = if vi {
        "Camera tự do: bay camera ra khỏi người chơi trong khi nhân vật đứng yên. Phím di \
         chuyển (hoặc cần điều khiển, nút nhảy và ngồi) để bay, chuột hoặc ngón tay để xoay, \
         con lăn để đổi tốc độ, giữ Ctrl để bay nhanh. Nhấn phím Freecam (mặc định U, hoặc \
         gán một nút cảm ứng) để bật/tắt."
    } else {
        "Fly the camera away from the player while they stay put. The movement keys (or the \
         touch stick, jump and sneak) fly it, the mouse or a finger turns it, the wheel sets \
         its speed and Ctrl flies faster. The Freecam key (U by default, or a touch button \
         bound to it) turns it on and off."
    };
    let label = if vi { "Bật/tắt Freecam" } else { "Toggle Freecam" };
    mods.push(NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: description.into(),
        keys: vec![[KEY.into(), label.into(), DEFAULT_KEY.into()]],
    });
}

pub(super) fn page(game: &Game<'_>, mod_id: &str, labels: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let s = settings(game);
    let vi = vietnamese();
    let (on, off) = if vi { ("BẬT", "TẮT") } else { ("ON", "OFF") };
    let speed = format!("{} b/s", SPEEDS[usize::from(s.speed.min(3))]);
    if vi {
        labels.push(format!("Freecam: {}", if s.enabled { on } else { off }));
        labels.push(format!("Tốc độ bay: {speed}"));
        labels.push(format!("Bay theo hướng nhìn: {}", if s.look_flight { on } else { off }));
    } else {
        labels.push(format!("Freecam: {}", if s.enabled { on } else { off }));
        labels.push(format!("Flying speed: {speed}"));
        labels.push(format!("Fly where you look: {}", if s.look_flight { on } else { off }));
    }
}

pub(super) fn page_click(game: &Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.enabled = !s.enabled,
        1 => {
            s.speed = (s.speed + 1) % 4;
            if let Some(c) = cam().as_mut() {
                c.speed = f32::from(s.speed);
            }
        }
        2 => s.look_flight = !s.look_flight,
        _ => return,
    }
    store(game, s);
}
