// Punchy PE in the game (Horizon PE): first-person animations in the spirit of Punchy!, made
// anew for this edition (Punchy! is ARR: none of its code or clips are used).
//
// - A sword (or an axe, a mace, a trident) swings a three-hit combo: a slash from the right, a
//   slash back from the left and an overhead chop; a hit while falling plays the critical clip.
// - Mining has a start, a loop and an end by tool: a pickaxe swings forward, an axe chops from
//   the side, a shovel digs, a hoe scrapes and a bare hand punches.
// - Eating and drinking chew; placing a block reaches out; switching items dips the hands and
//   brings the new one up; a lantern or a torch swings on the turn and the steps.
// - Standing still with a tool or a weapon for a while, the hand turns it over to look at it.
//
// The pose is worked out here each frame (`frame`) and put on the hands' view space where the
// game builds it (`horizon_client::first_person::punchy_pe`, at the return of
// `HandSway::to_world`). Only the hands move: the world, the camera and what is hit stay.
use super::Game;
use horizon_client::mod_api::NativeMod;
use std::f32::consts::PI;
use std::sync::Mutex;
use std::time::Duration;

pub(super) const ID: &str = "punchy_pe";
const NAME: &str = "Punchy PE";
const VERSION: &str = "1.0.1";

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    pub enabled: bool,
    /// 0 subtle, 1 normal, 2 strong.
    pub strength: u8,
    pub combo: bool,
    pub critical: bool,
    pub mining: bool,
    pub eating: bool,
    pub placing: bool,
    pub switching: bool,
    pub lanterns: bool,
    pub inspect: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            strength: 1,
            combo: true,
            critical: true,
            mining: true,
            eating: true,
            placing: true,
            switching: true,
            lanterns: true,
            inspect: true,
        }
    }
}

impl Settings {
    fn amount(self) -> f32 {
        [0.55, 1.0, 1.5][usize::from(self.strength.min(2))]
    }
}

/// The switches of the page, in order after Enabled and Strength: key, English, Vietnamese.
const SWITCHES: [(&str, &str, &str); 8] = [
    ("combo", "Sword combo", "Combo kiếm"),
    ("critical", "Critical hit clip", "Đòn chí mạng"),
    ("mining", "Mining clips", "Động tác đào"),
    ("eating", "Eating and drinking", "Ăn và uống"),
    ("placing", "Placing reach", "Với tay khi đặt khối"),
    ("switching", "Item switch", "Đổi đồ trên tay"),
    ("lanterns", "Lantern and torch physics", "Lồng đèn, đuốc đung đưa"),
    ("inspect", "Inspect when idle", "Ngắm đồ khi đứng yên"),
];

impl Settings {
    fn switch(&mut self, i: usize) -> Option<&mut bool> {
        Some(match i {
            0 => &mut self.combo,
            1 => &mut self.critical,
            2 => &mut self.mining,
            3 => &mut self.eating,
            4 => &mut self.placing,
            5 => &mut self.switching,
            6 => &mut self.lanterns,
            7 => &mut self.inspect,
            _ => return None,
        })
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

// ---- what is held -------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Held {
    Hand,
    Sword,
    Axe,
    Heavy,
    Pickaxe,
    Shovel,
    Hoe,
    Lantern,
    Torch,
    /// A bow, crossbow, shield, spyglass, horn, rod or brush: their own use, no chewing.
    Gear,
    Item,
}

fn held_kind(item: Option<&str>) -> Held {
    let Some(item) = item else {
        return Held::Hand;
    };
    let name = item.rsplit(':').next().unwrap_or(item);
    if name.ends_with("_sword") {
        Held::Sword
    } else if name.ends_with("_pickaxe") {
        Held::Pickaxe
    } else if name.ends_with("_axe") {
        Held::Axe
    } else if name.ends_with("_shovel") {
        Held::Shovel
    } else if name.ends_with("_hoe") {
        Held::Hoe
    } else if name == "mace" || name == "trident" || name.ends_with("_spear") {
        Held::Heavy
    } else if name.contains("lantern") {
        Held::Lantern
    } else if name.contains("torch") {
        Held::Torch
    } else if ["bow", "crossbow", "shield", "spyglass", "goat_horn", "fishing_rod", "brush"]
        .contains(&name)
        || name.ends_with("_on_a_stick")
    {
        Held::Gear
    } else {
        Held::Item
    }
}

impl Held {
    fn weapon(self) -> bool {
        matches!(self, Held::Sword | Held::Axe | Held::Heavy)
    }
    fn tool(self) -> bool {
        matches!(self, Held::Sword | Held::Axe | Held::Heavy | Held::Pickaxe | Held::Shovel | Held::Hoe)
    }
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
        // A single explicit-Euler step can explode when a mobile frame stalls for 80–100 ms,
        // especially for the placing spring. Substep at 120 Hz and ignore negative/invalid time.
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
    fn placing_spring_stays_bounded_after_a_low_fps_frame() {
        let mut spring = Spring::default();
        spring.step(1.0, 200.0, 18.0, 0.1);
        assert!(spring.x.is_finite() && spring.v.is_finite());
        assert!((0.0..1.5).contains(&spring.x));
        spring.step(0.0, 200.0, 18.0, 0.1);
        assert!(spring.x.is_finite() && spring.v.is_finite());
    }

    #[test]
    fn invalid_or_negative_elapsed_time_does_not_corrupt_the_spring() {
        let mut spring = Spring { x: 0.25, v: -0.5 };
        spring.step(1.0, 200.0, 18.0, f32::NAN);
        spring.step(1.0, 200.0, 18.0, -1.0);
        assert_eq!(spring.x, 0.25);
        assert_eq!(spring.v, -0.5);
    }
}

/// A clip playing: which, how far (0 to 1) and how long it lasts.
#[derive(Clone, Copy, PartialEq)]
enum Clip {
    Slash(u8),
    Critical,
    Inspect,
}

#[derive(Clone, Copy, Default)]
struct Motion {
    time: f32,
    clip: Option<(Clip, f32, f32)>,
    combo: u8,
    last_swing: f32,
    swing: f32,
    /// Mining: how much the loop shows (eased in and out) and its phase.
    mine: f32,
    mine_phase: f32,
    mine_tool: Option<Held>,
    chew: f32,
    reach: Spring,
    dip: Spring,
    pendulum: Spring,
    selected: Option<usize>,
    use_delay: u32,
    look: Option<f32>,
    walk_phase: f32,
    idle: f32,
}

static MOTION: Mutex<Option<Motion>> = Mutex::new(None);

fn wrap(d: f32) -> f32 {
    let d = d.rem_euclid(360.0);
    if d >= 180.0 { d - 360.0 } else { d }
}

fn ease(current: f32, target: f32, seconds: f32, dt: f32) -> f32 {
    current + (target - current) * (1.0 - (-dt / seconds.max(1e-3)).exp())
}

/// A clip's pose at `t` (0 to 1): [x, y, z, pitch, yaw, roll].
fn clip_pose(clip: Clip, t: f32) -> [f32; 6] {
    let t = t.clamp(0.0, 1.0);
    // Up and back down over the clip, and a sweep from one side to the other.
    let env = (t * PI).sin();
    let sweep = -(t * PI).cos();
    // A quick strike after a short wind-up: most of the motion in the first half.
    let strike = (t.powf(0.6) * PI).sin();
    match clip {
        Clip::Slash(0) => [0.06 * sweep * env, 0.01 * env, -0.03 * strike, -6.0 * env, 30.0 * sweep * env, -20.0 * strike],
        Clip::Slash(1) => [-0.06 * sweep * env, 0.01 * env, -0.03 * strike, -6.0 * env, -30.0 * sweep * env, 20.0 * strike],
        Clip::Slash(_) => [0.0, 0.03 * (1.0 - t) * env, -0.07 * strike, 28.0 * -sweep * env, 0.0, -6.0 * env],
        Clip::Critical => [0.0, 0.05 * (1.0 - t) * env, -0.1 * strike, 42.0 * -sweep * env, 6.0 * env, -10.0 * strike],
        Clip::Inspect => {
            // Turned over and back: out to the side, the blade's face, its back, home.
            let turn = (t * 2.0 * PI).sin();
            [-0.05 * env, 0.03 * env, 0.02 * env, 12.0 * env, 38.0 * env, -26.0 * turn * env]
        }
    }
}

/// Each frame: the hands' pose from what the player does.
pub(super) fn frame(game: &mut Game<'_>, elapsed: Duration) {
    let s = settings(game);
    let mut kept = MOTION.lock().unwrap_or_else(|e| e.into_inner());
    let Some(p) = game.player.as_ref().filter(|_| s.enabled && game.native_on(ID)) else {
        *kept = None;
        horizon_client::first_person::punchy_pe::set(None);
        return;
    };
    let dt = elapsed.as_secs_f32().clamp(0.0, 0.1);
    let m = kept.get_or_insert_with(Motion::default);
    let k = s.amount();
    m.time += dt;

    let item = game
        .inventory
        .get(game.selected)
        .and_then(|stack| stack.as_ref())
        .map(|stack| stack.item.clone());
    let held = held_kind(item.as_deref());
    let on_ground = p.ground.on_ground;
    let floating = p.flying || p.swimming || p.fall_flying || p.is_passenger;
    let speed = if on_ground { (p.velocity.x.hypot(p.velocity.z) * 20.0) as f32 } else { 0.0 };
    let vy = (p.velocity.y * 20.0) as f32;
    let mining = game.mining.is_some();
    let using = game.using.is_some();

    // Switching items: the hands dip and the new item comes up.
    if m.selected.is_some_and(|was| was != game.selected) && s.switching {
        m.dip.v -= 1.3;
        m.clip = None;
        m.idle = 0.0;
    }
    m.selected = Some(game.selected);
    m.dip.step(0.0, 120.0, 13.0, dt);

    // A new swing: the next hit of the combo, or the critical clip while falling.
    let swing = game.swing.animation;
    let new_swing = swing > m.swing + 0.01 && m.swing < 0.1;
    m.swing = swing;
    if new_swing {
        m.idle = 0.0;
        if !mining && held.weapon() {
            let falling = !on_ground && !floating && vy < 0.0;
            if falling && s.critical {
                m.clip = Some((Clip::Critical, 0.0, 0.42));
            } else if s.combo {
                m.combo = if m.time - m.last_swing < 0.9 { (m.combo + 1) % 3 } else { 0 };
                m.clip = Some((Clip::Slash(m.combo), 0.0, 0.34));
            }
            m.last_swing = m.time;
        } else if matches!(m.clip, Some((Clip::Inspect, _, _))) {
            m.clip = None;
        }
    }

    // Placing: the game's use delay starts again after a use; with a block or an item that is
    // no tool in hand, the hand reaches out.
    if s.placing && game.use_delay > m.use_delay && !mining && matches!(held, Held::Item | Held::Torch | Held::Lantern) && !using {
        m.reach.v -= 0.9;
        m.idle = 0.0;
    }
    m.use_delay = game.use_delay;
    m.reach.step(0.0, 200.0, 18.0, dt);

    // Mining: start (the tool comes up), loop (the tool's own motion) and end (it settles).
    let mine_target = if mining && s.mining { 1.0 } else { 0.0 };
    m.mine = ease(m.mine, mine_target, if mining { 0.1 } else { 0.18 }, dt);
    if mining {
        m.mine_tool = Some(held);
        m.idle = 0.0;
        m.mine_phase = (m.mine_phase + dt * 2.0 * PI * 3.6) % (2.0 * PI);
    } else if m.mine < 0.02 {
        m.mine_phase = 0.0;
    }

    // Eating and drinking: a chew while the item is used (a bow or a shield has its own pose).
    let chewing = using && s.eating && !matches!(held, Held::Gear) && !held.tool();
    m.chew = ease(m.chew, if chewing { 1.0 } else { 0.0 }, 0.12, dt);

    // Lanterns and torches swing on the turn and the steps.
    let yaw = game.yaw;
    let dyaw = match m.look {
        Some(y) if dt > 0.0 => wrap(yaw - y) / dt,
        _ => 0.0,
    };
    m.look = Some(yaw);
    m.walk_phase = (m.walk_phase + speed.min(9.0) * dt * 1.9) % (2.0 * PI);
    let swinging = s.lanterns && matches!(held, Held::Lantern | Held::Torch);
    let push = if swinging {
        let weight = if held == Held::Lantern { 1.0 } else { 0.5 };
        ((-dyaw * 0.05).clamp(-28.0, 28.0) + m.walk_phase.sin() * speed.min(6.0) * 1.2) * weight
    } else {
        0.0
    };
    m.pendulum.step(push, 28.0, 2.6, dt);

    // Inspect: a tool or a weapon held still for a while is turned over once.
    let still = speed < 0.2 && on_ground && !mining && !using && m.clip.is_none();
    if still && s.inspect && held.tool() {
        m.idle += dt;
        if m.idle > 6.0 {
            m.clip = Some((Clip::Inspect, 0.0, 2.2));
            m.idle = -10.0;
        }
    } else if m.idle < 0.0 {
        // After an inspect, a while before the next one.
        m.idle = (m.idle + dt).min(0.0);
    } else {
        m.idle = 0.0;
    }

    // The pose: the clip, the mining loop, the chew, the reach, the dip and the pendulum.
    let mut pose = [0.0f32; 6];
    let mut add = |part: [f32; 6], w: f32| {
        for (p, v) in pose.iter_mut().zip(part) {
            *p += v * w;
        }
    };
    if let Some((clip, t, length)) = m.clip {
        add(clip_pose(clip, t), 1.0);
        let t = t + dt / length;
        m.clip = (t < 1.0).then_some((clip, t, length));
    }
    if m.mine > 0.001 {
        let w = m.mine;
        let sw = m.mine_phase.sin();
        let up = sw.max(0.0);
        let part = match m.mine_tool.unwrap_or(Held::Hand) {
            Held::Pickaxe => [0.0, 0.01, -0.045 * up, 8.0 - 22.0 * sw, 0.0, -4.0 * up],
            Held::Axe => [0.035 * sw, 0.0, -0.02 * up, 4.0 - 6.0 * up, 20.0 * sw, 14.0 * sw],
            Held::Shovel => [0.0, -0.04 * up, -0.03 * m.mine_phase.cos(), 6.0 + 16.0 * sw, 0.0, 4.0 * sw],
            Held::Hoe => [0.01 * sw, -0.02 * up, -0.025 * up, 4.0 + 10.0 * sw, 6.0 * sw, 0.0],
            Held::Sword | Held::Heavy => [0.0, 0.0, -0.035 * up, 4.0 - 14.0 * sw, 8.0 * sw, -8.0 * sw],
            _ => [0.0, 0.0, -0.05 * up, 2.0 - 9.0 * sw, 0.0, 0.0],
        };
        add(part, w);
    }
    if m.chew > 0.001 {
        let c = (m.time * 15.0).sin();
        add([0.0, 0.007 * c, 0.0, 2.5 * c, 0.0, 1.5 * (m.time * 7.5).sin()], m.chew);
    }
    add([0.0, -0.01 * m.reach.x, 0.09 * m.reach.x, -10.0 * m.reach.x, 0.0, 0.0], 1.0);
    add([0.0, 0.16 * m.dip.x, 0.0, 30.0 * m.dip.x, 0.0, 0.0], 1.0);
    add([0.0015 * m.pendulum.x, 0.0, 0.0, 0.0, 0.0, m.pendulum.x], 1.0);
    let pose = pose.map(|v| v * k);
    let pose = if pose.iter().all(|v| v.is_finite()) { Some(pose) } else { None };
    horizon_client::first_person::punchy_pe::set(pose);
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Hoạt ảnh góc nhìn thứ nhất kiểu Punchy!: combo kiếm 3 nhát và đòn chí mạng khi đang \
         rơi, động tác đào riêng cho cuốc, rìu, xẻng, cuốc đất và tay không (bắt đầu, lặp, kết \
         thúc), nhai khi ăn uống, với tay khi đặt khối, hạ tay khi đổi đồ, lồng đèn và đuốc \
         đung đưa, và tự ngắm vũ khí khi đứng yên. Chỉnh từng phần trong Cài đặt."
    } else {
        "First-person animations in the spirit of Punchy!: a three-hit sword combo and a \
         critical-hit clip while falling, mining clips for pickaxe, axe, shovel, hoe and bare \
         hand (start, loop, end), chewing while eating or drinking, a reach when placing, a dip \
         when switching items, swinging lanterns and torches, and an inspect of the held weapon \
         when standing still. Each part has its own switch in Settings."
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
    let (enabled, strength) = if vi { ("Punchy PE", "Mức độ") } else { ("Punchy PE", "Strength") };
    labels.push(format!("{enabled}: {}", if s.enabled { on } else { off }));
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
