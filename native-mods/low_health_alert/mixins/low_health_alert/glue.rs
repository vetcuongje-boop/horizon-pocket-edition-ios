// Low Health Alert in the game: while the player's health is at or under a threshold, the edges
// of the screen pulse red; when it first drops there, a line in the action bar and a heartbeat
// sound say so. Written for Horizon PE's HNMod channel.
use super::Game;
use horizon_client::extras_hud::Corners;
use horizon_client::hud::HudBatch;
use horizon_client::mod_api::NativeMod;
use horizon_client::text::Text;
use std::sync::Mutex;
use std::time::Duration;

pub(super) const ID: &str = "low_health_alert";
const NAME: &str = "Low Health Alert";
const VERSION: &str = "1.0.0";
const RED: u32 = 0xFF_3030;
/// The thresholds the page steps through, in health points (2 a heart).
const THRESHOLDS: [u8; 5] = [4, 6, 8, 10, 12];
/// The heartbeat repeats this often while health stays low (when the repeat is on).
const BEAT_EVERY: Duration = Duration::from_millis(1500);

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    /// Health points at or under which the alert shows.
    pub threshold: u8,
    /// The red edges.
    pub edges: bool,
    /// The heartbeat sound.
    pub sound: bool,
    /// The heartbeat keeps beating while health is low, not only when it drops.
    pub repeat: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { threshold: 6, edges: true, sound: true, repeat: false }
    }
}

/// What the alert remembers between frames: whether health was low, the time it pulses by,
/// and the time since the last beat.
struct State {
    low: bool,
    clock: Duration,
    since_beat: Duration,
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);
static STATE: Mutex<State> =
    Mutex::new(State { low: false, clock: Duration::ZERO, since_beat: Duration::ZERO });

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
        threshold: game
            .native_setting(ID, "threshold")
            .and_then(|v| v.trim().parse::<u8>().ok())
            .filter(|v| THRESHOLDS.contains(v))
            .unwrap_or(d.threshold),
        edges: flag(game, "edges", d.edges),
        sound: flag(game, "sound", d.sound),
        repeat: flag(game, "repeat", d.repeat),
    };
    *kept = Some(s);
    s
}

fn store(game: &mut Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "threshold", &s.threshold.to_string());
    game.native_set_setting(ID, "edges", b(s.edges));
    game.native_set_setting(ID, "sound", b(s.sound));
    game.native_set_setting(ID, "repeat", b(s.repeat));
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

/// The player's health when it can be hurt and is alive: None in creative or spectator, out
/// of a world, or dead.
fn health(game: &Game<'_>) -> Option<f32> {
    if game.creative {
        return None;
    }
    let p = game.player.as_ref()?;
    if p.spectator || p.invulnerable || p.health.dead_or_dying() {
        return None;
    }
    Some(p.health.health())
}

/// Whether `health` is low for `threshold`.
pub(super) fn is_low(health: f32, threshold: u8) -> bool {
    health > 0.0 && health <= f32::from(threshold)
}

/// The pulse's strength, 0 to 1, at `clock`: about one beat a second, faster the lower the
/// health.
pub(super) fn pulse(clock: Duration, health: f32, threshold: u8) -> f32 {
    let share = (health / f32::from(threshold.max(1))).clamp(0.0, 1.0);
    let rate = 1.0 + (1.0 - share) * 1.5;
    let phase = clock.as_secs_f32() * rate * std::f32::consts::TAU;
    0.55 + 0.45 * phase.sin()
}

// ---- the alert ----------------------------------------------------------------------

fn beat(game: &mut Game<'_>) {
    if let Some(p) = game.native_player() {
        game.native_play_local_sound("minecraft:block.note_block.basedrum", [p.x, p.y, p.z], 1.0, 0.6, 0);
        game.native_play_local_sound("minecraft:block.note_block.basedrum", [p.x, p.y, p.z], 0.8, 0.5, 5);
    }
}

pub(super) fn frame(game: &mut Game<'_>, elapsed: Duration) {
    if !game.native_on(ID) {
        return;
    }
    let s = settings(game);
    let health = health(game);
    let low = health.is_some_and(|h| is_low(h, s.threshold));
    let (dropped, beat_due) = {
        let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
        st.clock += elapsed;
        st.since_beat += elapsed;
        let dropped = low && !st.low;
        st.low = low;
        let due = low && (dropped || (s.repeat && st.since_beat >= BEAT_EVERY));
        if due {
            st.since_beat = Duration::ZERO;
        }
        (dropped, due)
    };
    if dropped {
        let hearts = health.unwrap_or(0.0) / 2.0;
        let line = if vietnamese() {
            format!("Máu thấp! Còn {hearts:.1} tim")
        } else {
            format!("Low health! {hearts:.1} hearts left")
        };
        game.native_client_action_bar(Text::literal(line).with_color(RED), false);
    }
    if beat_due && s.sound {
        beat(game);
    }
}

/// The red edges: three bands at each edge, fainter inwards, pulsing.
pub(super) fn hud(game: &mut Game<'_>, batch: &mut HudBatch, _corners: &mut Corners) {
    if !game.native_on(ID) {
        return;
    }
    let s = settings(game);
    if !s.edges {
        return;
    }
    let Some(health) = health(game).filter(|h| is_low(*h, s.threshold)) else {
        return;
    };
    let clock = STATE.lock().unwrap_or_else(|e| e.into_inner()).clock;
    let strength = pulse(clock, health, s.threshold);
    let (w, h) = (batch.width, batch.height);
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let band = (w.min(h) * 0.025).clamp(3.0, 10.0);
    for (i, alpha) in [0.55_f32, 0.32, 0.15].into_iter().enumerate() {
        let a = (alpha * strength * 255.0).round().clamp(0.0, 255.0) as u32;
        let color = a << 24 | RED;
        let o = band * i as f32;
        let (iw, ih) = (w - 2.0 * o, h - 2.0 * o);
        if iw <= 2.0 * band || ih <= 2.0 * band {
            break;
        }
        game.native_fill(batch, [o, o, iw, band], color);
        game.native_fill(batch, [o, h - o - band, iw, band], color);
        game.native_fill(batch, [o, o + band, band, ih - 2.0 * band], color);
        game.native_fill(batch, [w - o - band, o + band, band, ih - 2.0 * band], color);
    }
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Cảnh báo máu thấp: khi máu xuống dưới mức bạn chọn, viền màn hình nhấp nháy đỏ, có \
         dòng nhắc và tiếng tim đập."
    } else {
        "When your health drops under the level you choose, the screen's edges pulse red, with a \
         line and a heartbeat."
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
    let hearts = f32::from(s.threshold) / 2.0;
    if vi {
        labels.push(format!("Mức báo: {hearts} tim trở xuống"));
        labels.push(format!("Viền đỏ: {}", if s.edges { on } else { off }));
        labels.push(format!("Tiếng tim đập: {}", if s.sound { on } else { off }));
        labels.push(format!("Đập liên tục: {}", if s.repeat { on } else { off }));
    } else {
        labels.push(format!("Alert at: {hearts} hearts or less"));
        labels.push(format!("Red edges: {}", if s.edges { on } else { off }));
        labels.push(format!("Heartbeat: {}", if s.sound { on } else { off }));
        labels.push(format!("Keep beating: {}", if s.repeat { on } else { off }));
    }
}

pub(super) fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => {
            let at = THRESHOLDS.iter().position(|t| *t == s.threshold).unwrap_or(0);
            s.threshold = THRESHOLDS[(at + 1) % THRESHOLDS.len()];
        }
        1 => s.edges = !s.edges,
        2 => s.sound = !s.sound,
        3 => s.repeat = !s.repeat,
        _ => return,
    }
    store(game, s);
}
