// Durability Notifier in the game: when a tool, weapon or piece of armour the player has on
// wears down past a share of its durability (and again when it is about to break), a line in
// the action bar and a sound say so, as the Durability Notifier and Durability Ping mods do.
// Written anew for Starling.
use super::Game;
use horizon_client::mod_api::NativeMod;
use horizon_client::text::Text;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

pub(super) const ID: &str = "durability_notifier";
const NAME: &str = "Durability Notifier";
const VERSION: &str = "1.0.0";
const LOW_COLOR: u32 = 0xFF_AA00;
const CRITICAL_COLOR: u32 = 0xFF_5555;

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    /// Warned at this share of the durability left, in percent.
    pub percent: u8,
    /// A sound with the line.
    pub sound: bool,
    /// The armour worn too, besides the hands.
    pub armor: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { percent: 10, sound: true, armor: true }
    }
}

const PERCENTS: [u8; 4] = [5, 10, 15, 25];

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
        percent: game
            .native_setting(ID, "percent")
            .and_then(|v| v.trim().parse::<u8>().ok())
            .filter(|v| PERCENTS.contains(v))
            .unwrap_or(d.percent),
        sound: flag(game, "sound", d.sound),
        armor: flag(game, "armor", d.armor),
    };
    *kept = Some(s);
    s
}

fn store(game: &mut Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "percent", &s.percent.to_string());
    game.native_set_setting(ID, "sound", b(s.sound));
    game.native_set_setting(ID, "armor", b(s.armor));
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

// ---- the watch ----------------------------------------------------------------------

/// How worn a stack is: 0 fine, 1 low (at the share or under), 2 about to break.
pub(super) fn level(damage: u32, max_damage: u32, percent: u8) -> u8 {
    if max_damage == 0 {
        return 0;
    }
    let left = max_damage.saturating_sub(damage);
    let critical = (max_damage / 100).max(3);
    if left <= critical {
        2
    } else if u64::from(left) * 100 <= u64::from(max_damage) * u64::from(percent) {
        1
    } else {
        0
    }
}

/// What each watched slot held at the last look: the item and how worn it was. The main hand,
/// the off hand, then the armour from the head down.
static SEEN: Mutex<[Option<(Arc<str>, u8)>; 6]> = Mutex::new([None, None, None, None, None, None]);
/// Time since the last look; the slots are looked at a few times a second.
static SINCE: Mutex<Duration> = Mutex::new(Duration::ZERO);

/// Each frame: a slot whose item wore down to a worse level than before warns.
pub(super) fn frame(game: &mut Game<'_>, elapsed: Duration) {
    {
        let mut since = SINCE.lock().unwrap_or_else(|e| e.into_inner());
        *since += elapsed;
        if *since < Duration::from_millis(200) {
            return;
        }
        *since = Duration::ZERO;
    }
    if !game.native_on(ID) || game.player.is_none() {
        return;
    }
    let s = settings(game);
    let mut now: [Option<(Arc<str>, u8)>; 6] = Default::default();
    {
        let items = game.items();
        let mut look = |slot: usize, stack: Option<&horizon_items::items::ItemStack>| {
            if let Some(stack) = stack {
                let max = items.get(&stack.item).map_or(0, |i| i.max_damage);
                now[slot] = Some((stack.item.clone(), level(stack.damage, max, s.percent)));
            }
        };
        look(0, game.inventory.get(game.selected).and_then(Option::as_ref));
        look(1, game.offhand.as_ref());
        if s.armor {
            for (i, piece) in game.armor.iter().enumerate() {
                look(2 + i, piece.as_ref());
            }
        }
    }
    let mut warn: Option<(Arc<str>, u8)> = None;
    {
        let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        for (before, after) in seen.iter_mut().zip(now) {
            if let (Some((was, lvl_before)), Some((item, lvl))) = (before.as_ref(), after.as_ref())
                && *was == *item
                && *lvl > *lvl_before
                && warn.as_ref().is_none_or(|(_, w)| *lvl > *w)
            {
                warn = Some((item.clone(), *lvl));
            }
            *before = after;
        }
    }
    let Some((item, lvl)) = warn else {
        return;
    };
    let vi = vietnamese();
    let key = format!("item.{}", item.replace(':', "."));
    let name = Text::translate(&key, &[]);
    let (said, color) = match (lvl, vi) {
        (2, false) => (" is about to break!", CRITICAL_COLOR),
        (2, true) => (" sắp hỏng!", CRITICAL_COLOR),
        (_, false) => (" is wearing out", LOW_COLOR),
        (_, true) => (" sắp hết độ bền", LOW_COLOR),
    };
    let line = name.append(Text::literal(said)).with_color(color);
    game.native_client_action_bar(line, false);
    if s.sound
        && let Some(p) = game.native_player()
    {
        let pitch = if lvl == 2 { 2.0 } else { 1.4 };
        game.native_play_local_sound(
            "minecraft:block.note_block.pling",
            [p.x, p.y, p.z],
            0.8,
            pitch,
            0,
        );
    }
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Báo độ bền: khi dụng cụ, vũ khí hay giáp đang dùng sắp hết độ bền (và khi sắp \
         hỏng hẳn), một dòng chữ trên thanh hành động cùng âm thanh sẽ nhắc bạn."
    } else {
        "When a tool, weapon or piece of armour in use wears down past a share of its \
         durability (and again when it is about to break), a line in the action bar and a \
         sound say so."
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
    if vi {
        labels.push(format!("Báo khi còn: {}%", s.percent));
        labels.push(format!("Âm thanh: {}", if s.sound { on } else { off }));
        labels.push(format!("Theo dõi giáp: {}", if s.armor { on } else { off }));
    } else {
        labels.push(format!("Warn at: {}% left", s.percent));
        labels.push(format!("Sound: {}", if s.sound { on } else { off }));
        labels.push(format!("Watch armour: {}", if s.armor { on } else { off }));
    }
}

pub(super) fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => {
            let i = PERCENTS.iter().position(|v| *v == s.percent).unwrap_or(1);
            s.percent = PERCENTS[(i + 1) % PERCENTS.len()];
        }
        1 => s.sound = !s.sound,
        2 => s.armor = !s.armor,
        _ => return,
    }
    store(game, s);
}
