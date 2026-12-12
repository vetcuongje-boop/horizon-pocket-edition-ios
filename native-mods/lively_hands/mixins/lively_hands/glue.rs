// Lively Hands in the game: the first-person hands move with the body, in the spirit of
// Punchy!. They sway and bob with your steps, drop low and lean in when you sprint, sink a
// little when you sneak, float up as you jump and dip with a spring when you land, lag
// behind a quick turn of the head, punch forward with each swing and breathe gently when
// you stand still.
//
// The pose is worked out here each frame from the player (`frame`) and put on the hands'
// view space where the game builds it (`horizon_client::first_person::lively_hands`, at the
// return of `HandSway::to_world`). Only the hands move: the world, the camera and what
// the player hits stay as they were.
use super::Game;
use horizon_client::mod_api::NativeMod;
use std::f32::consts::PI;
use std::sync::Mutex;
use std::time::Duration;

pub(super) const ID: &str = "lively_hands";
const NAME: &str = "Lively Hands";
const VERSION: &str = "1.0.1";

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    pub enabled: bool,
    /// 0 subtle, 1 normal, 2 strong.
    pub strength: u8,
    pub sprint: bool,
    pub punch: bool,
    pub breathing: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: true, strength: 1, sprint: true, punch: true, breathing: true }
    }
}

impl Settings {
    fn amount(self) -> f32 {
        [0.55, 1.0, 1.6][usize::from(self.strength.min(2))]
    }
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

fn flag(game: &Game<'_>, key: &str, default: bool) -> bool {
    game.native_setting(ID, key).map_or(default, |v| v.trim() != "false")
}

pub(super) fn settings(game: &Game<'_>) -> Settings {
    let mut kept = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = *kept {
        return s;
    }
    let d = Settings::default();
    let s = Settings {
        enabled: flag(game, "enabled", d.enabled),
        strength: game
            .native_setting(ID, "strength")
            .and_then(|v| v.trim().parse::<u8>().ok())
            .filter(|v| *v <= 2)
            .unwrap_or(d.strength),
        sprint: flag(game, "sprint", d.sprint),
        punch: flag(game, "punch", d.punch),
        breathing: flag(game, "breathing", d.breathing),
    };
    *kept = Some(s);
    s
}

fn store(game: &Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "enabled", b(s.enabled));
    game.native_set_setting(ID, "strength", &s.strength.to_string());
    game.native_set_setting(ID, "sprint", b(s.sprint));
    game.native_set_setting(ID, "punch", b(s.punch));
    game.native_set_setting(ID, "breathing", b(s.breathing));
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

// ---- the motion ---------------------------------------------------------------------

/// A spring that settles back to rest: position and speed.
#[derive(Clone, Copy, Default)]
struct Spring {
    x: f32,
    v: f32,
}

impl Spring {
    /// Stable at low mobile frame rates: clamp bad deltas and integrate in at most 120 Hz steps.
    fn step(&mut self, target: f32, stiffness: f32, damping: f32, dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        let steps = (dt / (1.0 / 120.0)).ceil().clamp(1.0, 12.0) as usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            let a = (target - self.x) * stiffness - self.v * damping;
            self.v += a * h;
            self.x += self.v * h;
        }
    }
}

#[cfg(test)]
mod spring_tests {
    use super::Spring;

    #[test]
    fn hand_sway_spring_stays_bounded_after_a_low_fps_frame() {
        let mut spring = Spring::default();
        spring.step(1.0, 160.0, 14.0, 0.1);
        assert!(spring.x.is_finite() && spring.v.is_finite());
        assert!((0.0..1.5).contains(&spring.x));
        spring.step(0.0, 160.0, 14.0, 0.1);
        assert!(spring.x.is_finite() && spring.v.is_finite());
    }

    #[test]
    fn invalid_or_negative_elapsed_time_does_not_corrupt_the_spring() {
        let mut spring = Spring { x: 0.25, v: -0.5 };
        spring.step(1.0, 160.0, 14.0, f32::NAN);
        spring.step(1.0, 160.0, 14.0, -1.0);
        assert_eq!(spring.x, 0.25);
        assert_eq!(spring.v, -0.5);
    }
}

#[derive(Clone, Copy, Default)]
struct Motion {
    /// The step cycle, in radians, and how much the player walks (0 still, 1 walking).
    phase: f32,
    walk: f32,
    sprint: f32,
    sneak: f32,
    /// Seconds, for the breathing.
    time: f32,
    look: Option<(f32, f32)>,
    /// The turn's lag, side to side and up and down.
    lag: [Spring; 2],
    /// Up and down: the jump's float and the landing's dip.
    lift: Spring,
    /// Into the screen: the punch.
    punch: Spring,
    swing: f32,
    falling: f32,
    airborne: bool,
}

static MOTION: Mutex<Option<Motion>> = Mutex::new(None);

fn wrap(d: f32) -> f32 {
    let d = d.rem_euclid(360.0);
    if d >= 180.0 { d - 360.0 } else { d }
}

fn ease(current: f32, target: f32, seconds: f32, dt: f32) -> f32 {
    current + (target - current) * (1.0 - (-dt / seconds.max(1e-3)).exp())
}

/// Each frame: the hands' pose from how the player moves.
pub(super) fn frame(game: &mut Game<'_>, elapsed: Duration) {
    let s = settings(game);
    let mut kept = MOTION.lock().unwrap_or_else(|e| e.into_inner());
    let Some(p) = game.player.as_ref().filter(|_| s.enabled && game.native_on(ID)) else {
        *kept = None;
        horizon_client::first_person::lively_hands::set(None);
        return;
    };
    let dt = elapsed.as_secs_f32().clamp(0.0, 0.1);
    let m = kept.get_or_insert_with(Motion::default);
    let k = s.amount();

    let on_ground = p.ground.on_ground;
    let floating = p.flying || p.swimming || p.fall_flying;
    let speed = if on_ground && !floating {
        (p.velocity.x.hypot(p.velocity.z) * 20.0) as f32
    } else {
        0.0
    };
    let vy = (p.velocity.y * 20.0) as f32;
    let sprinting = p.sprinting && on_ground && s.sprint;
    let sneaking = p.shift_key_down;

    m.time += dt;
    m.walk = ease(m.walk, (speed / 4.3).min(1.6), 0.12, dt);
    m.phase = (m.phase + speed.min(9.0) * dt * 1.9) % (2.0 * PI);
    m.sprint = ease(m.sprint, f32::from(u8::from(sprinting)), 0.18, dt);
    m.sneak = ease(m.sneak, f32::from(u8::from(sneaking)), 0.12, dt);

    // The turn: the hands trail behind the head for a moment.
    let (yaw, pitch) = (game.yaw, game.pitch);
    let (dyaw, dpitch) = match m.look {
        Some((y, p)) if dt > 0.0 => (wrap(yaw - y) / dt, (pitch - p) / dt),
        _ => (0.0, 0.0),
    };
    m.look = Some((yaw, pitch));
    m.lag[0].step((-dyaw * 0.00018).clamp(-0.06, 0.06), 90.0, 16.0, dt);
    m.lag[1].step((dpitch * 0.00014).clamp(-0.05, 0.05), 90.0, 16.0, dt);

    // The jump floats the hands up, the landing dips them on a spring.
    if !on_ground && !floating {
        m.airborne = true;
        m.falling = m.falling.min(vy);
    } else if m.airborne {
        m.airborne = false;
        if !floating {
            m.lift.v -= (-m.falling * 0.018).clamp(0.0, 0.5);
        }
        m.falling = 0.0;
    }
    let air = if m.airborne { (-vy * 0.004).clamp(-0.03, 0.04) } else { 0.0 };
    m.lift.step(air, 140.0, 14.0, dt);

    // A new swing punches the hands forward.
    let swing = game.swing.animation;
    if s.punch && swing > m.swing + 0.01 && m.swing < 0.1 {
        m.punch.v -= 0.9;
    }
    m.swing = swing;
    m.punch.step(0.0, 220.0, 20.0, dt);

    let walk = m.walk.min(1.2);
    let still = (1.0 - m.walk).clamp(0.0, 1.0);
    let breath = if s.breathing { (m.time * 1.6).sin() * 0.004 * still } else { 0.0 };
    let bob_side = m.phase.sin() * 0.011 * walk;
    let bob_up = -(m.phase.cos().abs()) * 0.009 * walk;
    let x = (bob_side + m.lag[0].x) * k + m.sprint * 0.025 * k;
    let y = (bob_up + breath + m.lift.x + m.lag[1].x) * k - m.sprint * 0.045 * k - m.sneak * 0.02 * k;
    let z = m.punch.x * 0.08 * k + m.sprint * 0.015 * k;
    let pitch_deg = (-m.sprint * 9.0 + m.lift.v * 4.0 + m.lag[1].x * 60.0) * k;
    let yaw_deg = (m.sprint * 10.0 + m.lag[0].x * 80.0) * k;
    let roll_deg = (m.phase.sin() * 1.4 * walk - m.lag[0].x * 70.0 + m.sprint * 6.0) * k;
    let pose = [x, y, z, pitch_deg, yaw_deg, roll_deg];
    let pose = if pose.iter().all(|v| v.is_finite()) { Some(pose) } else { None };
    horizon_client::first_person::lively_hands::set(pose);
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Tay sống động (kiểu Punchy!): tay ở góc nhìn thứ nhất đung đưa theo bước chân, hạ \
         thấp và nghiêng khi chạy, chùng xuống khi ngồi, bồng lên khi nhảy và nhún khi đáp \
         đất, trễ theo khi quay đầu nhanh, đấm tới trước mỗi cú vung và thở nhẹ khi đứng yên."
    } else {
        "Lively first-person hands (in the spirit of Punchy!): they sway with your steps, drop \
         and lean in when you sprint, sink when you sneak, float up as you jump and dip when \
         you land, trail behind a quick turn, punch forward with each swing and breathe when \
         you stand still."
    };
    mods.push(NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: description.into(),
        keys: Vec::new(),
    });
}

pub(super) fn page(game: &Game<'_>, mod_id: &str, labels: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let s = settings(game);
    let vi = vietnamese();
    let (on, off) = if vi { ("BẬT", "TẮT") } else { ("ON", "OFF") };
    let strengths = if vi { ["Nhẹ", "Vừa", "Mạnh"] } else { ["Subtle", "Normal", "Strong"] };
    let names = if vi {
        ["Tay sống động", "Mức độ", "Tư thế chạy", "Cú đấm", "Thở khi đứng yên"]
    } else {
        ["Lively Hands", "Strength", "Sprint pose", "Punch", "Breathing"]
    };
    labels.push(format!("{}: {}", names[0], if s.enabled { on } else { off }));
    labels.push(format!("{}: {}", names[1], strengths[usize::from(s.strength.min(2))]));
    labels.push(format!("{}: {}", names[2], if s.sprint { on } else { off }));
    labels.push(format!("{}: {}", names[3], if s.punch { on } else { off }));
    labels.push(format!("{}: {}", names[4], if s.breathing { on } else { off }));
}

pub(super) fn page_click(game: &Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.enabled = !s.enabled,
        1 => s.strength = (s.strength + 1) % 3,
        2 => s.sprint = !s.sprint,
        3 => s.punch = !s.punch,
        4 => s.breathing = !s.breathing,
        _ => return,
    }
    store(game, s);
}
