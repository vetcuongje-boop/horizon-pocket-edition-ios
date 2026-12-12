// Actions & Stuff PE in the game (Horizon PE): the first-person actions of the Actions & Stuff
// add-on (Bedrock), made anew for this edition (the add-on is a paid Marketplace pack: none of
// its files are used).
//
// - Climbing a ladder, vines or scaffolding: the hands reach up one after the other.
// - Swimming: breaststrokes; crawling through a one-block gap: the arms pull forward; treading
//   water: a slow bob.
// - Gliding with an elytra: the arms are pulled back and lean into the turn.
// - Falling from high up: the arms flail; landing: a dip on a spring and a shake by the height.
// - Hurt: the hands flinch towards the camera, away from the side the hit came from.
// - Powder snow: a shiver; burning: a flinch; low health: a tremble.
// - Riding: the hands hold the reins and bob with the gait, or row in a boat.
//
// The pose is worked out here each frame (`frame`) and put on the hands' view space where the
// game builds it (`horizon_client::first_person::actions_stuff`, at the return of
// `HandSway::to_world`). Only the hands move: the world, the camera and what is hit stay.
use super::Game;
use horizon_client::mod_api::NativeMod;
use std::f32::consts::PI;
use std::sync::Mutex;
use std::time::Duration;

pub(super) const ID: &str = "actions_stuff_pe";
const NAME: &str = "Actions & Stuff PE";
const VERSION: &str = "1.0.1";

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    pub enabled: bool,
    /// 0 subtle, 1 normal, 2 strong.
    pub strength: u8,
    pub climbing: bool,
    pub swimming: bool,
    pub gliding: bool,
    pub falling: bool,
    pub hurt: bool,
    pub conditions: bool,
    pub riding: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            strength: 1,
            climbing: true,
            swimming: true,
            gliding: true,
            falling: true,
            hurt: true,
            conditions: true,
            riding: true,
        }
    }
}

impl Settings {
    fn amount(self) -> f32 {
        [0.55, 1.0, 1.5][usize::from(self.strength.min(2))]
    }
    fn switch(&mut self, i: usize) -> Option<&mut bool> {
        Some(match i {
            0 => &mut self.climbing,
            1 => &mut self.swimming,
            2 => &mut self.gliding,
            3 => &mut self.falling,
            4 => &mut self.hurt,
            5 => &mut self.conditions,
            6 => &mut self.riding,
            _ => return None,
        })
    }
}

/// The switches of the page, in order after Enabled and Strength: key, English, Vietnamese.
const SWITCHES: [(&str, &str, &str); 7] = [
    ("climbing", "Climbing", "Leo thang, dây leo"),
    ("swimming", "Swimming and crawling", "Bơi và bò"),
    ("gliding", "Elytra gliding", "Bay bằng cánh"),
    ("falling", "Falling and landing", "Rơi và tiếp đất"),
    ("hurt", "Hurt flinch", "Giật mình khi bị đánh"),
    ("conditions", "Cold, fire, low health", "Lạnh, cháy, sắp chết"),
    ("riding", "Riding and rowing", "Cưỡi ngựa, chèo thuyền"),
];

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

fn flag(game: &Game<'_>, key: &str, default: bool) -> bool {
    game.native_setting(ID, key).map_or(default, |v| v.trim() != "false")
}

pub(super) fn settings(game: &Game<'_>) -> Settings {
    let mut kept = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = *kept {
        return s;
    }
    let mut s = Settings::default();
    s.enabled = flag(game, "enabled", s.enabled);
    s.strength = game
        .native_setting(ID, "strength")
        .and_then(|v| v.trim().parse::<u8>().ok())
        .filter(|v| *v <= 2)
        .unwrap_or(s.strength);
    for (i, (key, _, _)) in SWITCHES.iter().enumerate() {
        if let Some(on) = s.switch(i) {
            *on = flag(game, key, *on);
        }
    }
    *kept = Some(s);
    s
}

fn store(game: &Game<'_>, mut s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "enabled", b(s.enabled));
    game.native_set_setting(ID, "strength", &s.strength.to_string());
    for (i, (key, _, _)) in SWITCHES.iter().enumerate() {
        if let Some(on) = s.switch(i) {
            game.native_set_setting(ID, key, b(*on));
        }
    }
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
    fn step(&mut self, target: f32, stiffness: f32, damping: f32, dt: f32) {
        // Keep the arm springs stable on a phone after a long shader/physics frame.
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
    fn action_spring_stays_bounded_after_a_low_fps_frame() {
        let mut spring = Spring::default();
        spring.step(1.0, 140.0, 12.0, 0.1);
        assert!(spring.x.is_finite() && spring.v.is_finite());
        assert!((0.0..1.5).contains(&spring.x));
        spring.step(0.0, 140.0, 12.0, 0.1);
        assert!(spring.x.is_finite() && spring.v.is_finite());
    }

    #[test]
    fn invalid_or_negative_elapsed_time_does_not_corrupt_the_spring() {
        let mut spring = Spring { x: 0.25, v: -0.5 };
        spring.step(1.0, 140.0, 12.0, f32::NAN);
        spring.step(1.0, 140.0, 12.0, -1.0);
        assert_eq!(spring.x, 0.25);
        assert_eq!(spring.v, -0.5);
    }
}

#[derive(Clone, Copy, Default)]
struct Motion {
    time: f32,
    /// How much each action shows (eased in and out) and the phases of their cycles.
    climb: f32,
    climb_phase: f32,
    swim: f32,
    crawl: f32,
    tread: f32,
    stroke_phase: f32,
    glide: f32,
    glide_lean: Spring,
    flail: f32,
    land: Spring,
    shake: f32,
    hurt: Spring,
    hurt_side: f32,
    hurt_time: i32,
    cold: f32,
    burn: f32,
    weak: f32,
    ride: f32,
    row: f32,
    ride_phase: f32,
    look: Option<f32>,
    airborne: bool,
    fall: f64,
}

static MOTION: Mutex<Option<Motion>> = Mutex::new(None);

fn wrap(d: f32) -> f32 {
    let d = d.rem_euclid(360.0);
    if d >= 180.0 { d - 360.0 } else { d }
}

fn ease(current: f32, target: f32, seconds: f32, dt: f32) -> f32 {
    current + (target - current) * (1.0 - (-dt / seconds.max(1e-3)).exp())
}

fn on(b: bool) -> f32 {
    if b { 1.0 } else { 0.0 }
}

/// Each frame: the hands' pose from what the player does.
pub(super) fn frame(game: &mut Game<'_>, elapsed: Duration) {
    let s = settings(game);
    let mut kept = MOTION.lock().unwrap_or_else(|e| e.into_inner());
    let Some(p) = game.player.as_ref().filter(|_| s.enabled && game.native_on(ID)) else {
        *kept = None;
        horizon_client::first_person::actions_stuff::set(None);
        return;
    };
    let dt = elapsed.as_secs_f32().clamp(0.0, 0.1);
    let m = kept.get_or_insert_with(Motion::default);
    let k = s.amount();
    m.time += dt;
    let t = m.time;

    let on_ground = p.ground.on_ground;
    let in_water = p.fluids.was_touching_water;
    let horizontal = (p.velocity.x.hypot(p.velocity.z) * 20.0) as f32;
    let vy = (p.velocity.y * 20.0) as f32;
    let crawling = p.pose == horizon_client::pose::Pose::Swimming && !in_water;
    let swimming = p.swimming && in_water;
    let riding = p.is_passenger;
    let boat = p.fluids.boat.is_some();

    // Climbing: on a ladder, vines or scaffolding, moving up or down off the ground.
    let climbing = s.climbing && p.on_climbable && !on_ground && !p.flying && vy.abs() > 0.3;
    m.climb = ease(m.climb, on(climbing), 0.12, dt);
    if climbing {
        m.climb_phase = (m.climb_phase + vy.abs().min(6.0) * dt * 3.2) % (2.0 * PI);
    }

    // Swimming, crawling and treading water.
    m.swim = ease(m.swim, on(s.swimming && swimming), 0.2, dt);
    m.crawl = ease(m.crawl, on(s.swimming && crawling), 0.15, dt);
    let treading = s.swimming && in_water && !swimming && !on_ground && !riding;
    m.tread = ease(m.tread, on(treading), 0.3, dt);
    let stroke_speed = if swimming { 2.2 + horizontal.min(6.0) * 0.5 } else { horizontal.min(3.0) * 2.4 };
    m.stroke_phase = (m.stroke_phase + stroke_speed * dt) % (2.0 * PI);

    // Gliding: pulled back, leaning into the turn.
    let yaw = game.yaw;
    let dyaw = match m.look {
        Some(y) if dt > 0.0 => wrap(yaw - y) / dt,
        _ => 0.0,
    };
    m.look = Some(yaw);
    m.glide = ease(m.glide, on(s.gliding && p.fall_flying), 0.2, dt);
    let lean = if p.fall_flying { (-dyaw * 0.12).clamp(-30.0, 30.0) } else { 0.0 };
    m.glide_lean.step(lean, 40.0, 9.0, dt);

    // Falling and landing.
    let floating = p.flying || in_water || p.fall_flying || riding || p.on_climbable;
    let flailing = s.falling && !on_ground && !floating && p.fall_distance > 4.0;
    m.flail = ease(m.flail, on(flailing), 0.25, dt);
    if !on_ground && !floating {
        m.airborne = true;
        m.fall = m.fall.max(p.fall_distance);
    } else {
        if m.airborne && on_ground && s.falling && m.fall > 1.5 {
            let height = m.fall as f32;
            m.land.v -= (height * 0.14).min(1.6);
            m.shake = m.shake.max((height * 0.04).min(0.45));
        }
        m.airborne = false;
        m.fall = 0.0;
    }
    m.land.step(0.0, 110.0, 11.0, dt);
    m.shake = (m.shake - dt).max(0.0);

    // Hurt: a new hit (the hurt animation starting again) flinches the hands.
    let hurt_time = p.health.hurt_animation_time;
    if s.hurt && hurt_time > m.hurt_time && hurt_time >= 9 {
        m.hurt.v += 1.1;
        // `hurtDir`: the hit's side, as the camera's tilt reads it.
        let dir = p.health.hurt_dir;
        m.hurt_side = if dir.to_radians().sin() >= 0.0 { 1.0 } else { -1.0 };
    }
    m.hurt_time = hurt_time;
    m.hurt.step(0.0, 140.0, 12.0, dt);

    // Cold, fire and low health.
    let frozen = (p.ticks_frozen as f32 / 140.0).clamp(0.0, 1.0);
    m.cold = ease(m.cold, if s.conditions { frozen } else { 0.0 }, 0.3, dt);
    let burning = s.conditions && p.fire_ticks > 0 && !in_water;
    m.burn = ease(m.burn, on(burning), 0.15, dt);
    let health = p.health.health();
    let weak = if s.conditions && health > 0.0 && health <= 6.0 { 1.0 - health / 6.0 } else { 0.0 };
    m.weak = ease(m.weak, weak, 0.5, dt);

    // Riding: the reins and the gait, or the oars.
    m.ride = ease(m.ride, on(s.riding && riding && !boat), 0.2, dt);
    m.row = ease(m.row, on(s.riding && riding && boat), 0.2, dt);
    let gait = horizontal.max(dyaw.abs() * 0.02).min(10.0);
    m.ride_phase = (m.ride_phase + (1.0 + gait) * dt * if boat { 2.4 } else { 3.0 }) % (2.0 * PI);

    // The pose.
    let mut pose = [0.0f32; 6];
    let mut add = |part: [f32; 6], w: f32| {
        if w > 0.001 {
            for (p, v) in pose.iter_mut().zip(part) {
                *p += v * w;
            }
        }
    };
    let c = m.climb_phase;
    add([0.02 * c.cos(), 0.05 + 0.035 * c.sin(), 0.02, 26.0 + 6.0 * c.sin(), 4.0 * c.cos(), 11.0 * c.sin()], m.climb);
    let st = m.stroke_phase;
    add([0.0, -0.03 + 0.02 * st.cos(), -0.05 * st.sin(), -10.0 + 6.0 * st.cos(), 0.0, 12.0 * st.cos()], m.swim);
    add([0.0, -0.06, -0.04 * st.sin(), 15.0 + 5.0 * st.cos(), 0.0, 8.0 * st.sin()], m.crawl);
    add([0.0, 0.015 * (t * 2.5).sin(), 0.0, 3.0 * (t * 2.5).cos(), 0.0, 4.0 * (t * 1.7).sin()], m.tread);
    add([0.0, -0.08, 0.05, -20.0, 0.0, 0.0], m.glide);
    add([0.002 * m.glide_lean.x, 0.0, 0.0, 0.0, 0.0, m.glide_lean.x], 1.0);
    add([0.0, 0.06, 0.0, 20.0, 4.0 * (t * 15.0).cos(), 6.0 * (t * 18.0).sin()], m.flail);
    add([0.0, 0.08 * m.land.x, 0.0, -18.0 * m.land.x, 0.0, 0.0], 1.0);
    add([0.004 * (t * 41.0).sin(), 0.003 * (t * 37.0).cos(), 0.0, 0.0, 0.0, 8.0 * (t * 40.0).sin()], m.shake);
    add([0.0, -0.03 * m.hurt.x, 0.08 * m.hurt.x, 6.0 * m.hurt.x, 0.0, 12.0 * m.hurt_side * m.hurt.x], 1.0);
    add([0.004 * (t * 45.0).sin(), 0.0, 0.0, 0.0, 0.0, 1.5 * (t * 38.0).sin()], m.cold);
    add([0.0, -0.02, 0.015, 0.0, 0.0, 2.0 * (t * 30.0).sin()], m.burn);
    add([0.0, -0.01, 0.0, 0.6 * (t * 23.0).sin(), 0.0, 0.8 * (t * 25.0).sin()], m.weak);
    let r = m.ride_phase;
    add([0.0, -0.04 + 0.01 * (2.0 * r).sin() * gait.min(4.0) * 0.25, -0.02, 6.0, 0.0, 0.0], m.ride);
    add([0.0, -0.03, -0.05 * r.sin(), 10.0 * r.cos(), 0.0, 4.0 * r.sin()], m.row);
    let pose = pose.map(|v| v * k);
    let pose = if pose.iter().all(|v| v.is_finite()) { Some(pose) } else { None };
    horizon_client::first_person::actions_stuff::set(pose);
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Hoạt ảnh hành động kiểu Actions & Stuff (Bedrock) ở góc nhìn thứ nhất: tay leo \
         thang/dây leo, sải tay khi bơi và bò, kéo tay ra sau khi bay bằng cánh, chới với khi \
         rơi và nhún khi tiếp đất, giật mình khi bị đánh (theo hướng đòn), run khi lạnh, rụt \
         tay khi cháy, run rẩy khi sắp chết, cầm cương khi cưỡi và chèo khi đi thuyền. Chỉnh \
         từng phần trong Cài đặt."
    } else {
        "Actions & Stuff (Bedrock) style first-person actions: hands that climb ladders and \
         vines, swim strokes and crawl, are pulled back while gliding, flail when falling and \
         brace on landing, flinch when hurt (from the hit's side), shiver in the cold, flinch \
         from fire, tremble at low health, hold the reins when riding and row in a boat. Each \
         part has its own switch in Settings."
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
    let mut s = settings(game);
    let vi = vietnamese();
    let (on, off) = if vi { ("BẬT", "TẮT") } else { ("ON", "OFF") };
    let strengths = if vi { ["Nhẹ", "Vừa", "Mạnh"] } else { ["Subtle", "Normal", "Strong"] };
    let strength = if vi { "Mức độ" } else { "Strength" };
    labels.push(format!("{NAME}: {}", if s.enabled { on } else { off }));
    labels.push(format!("{strength}: {}", strengths[usize::from(s.strength.min(2))]));
    for (i, (_, en, vi_name)) in SWITCHES.iter().enumerate() {
        let shown = s.switch(i).is_some_and(|v| *v);
        labels.push(format!("{}: {}", if vi { vi_name } else { en }, if shown { on } else { off }));
    }
}

pub(super) fn page_click(game: &Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.enabled = !s.enabled,
        1 => s.strength = (s.strength + 1) % 3,
        n => match s.switch(n - 2) {
            Some(on) => *on = !*on,
            None => return,
        },
    }
    store(game, s);
}
