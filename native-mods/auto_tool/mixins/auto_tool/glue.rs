// Auto Tool in the game: while the attack button is held or a block is breaking, the hotbar
// switches to the stack that breaks the aimed block fastest among the ones that may harvest
// it — the game's own tool rules decide (mining_speed / correct_for_drops), so a pickaxe
// takes stone, an axe a log, and nothing switches where the bare hand is already enough.
// Written for Horizon PE's HNMod channel; the behaviour is the classic Auto Tool mod's, the
// code is this mod's own.
use super::Game;
use horizon_client::mod_api::NativeMod;
use horizon_client::text::Text;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub(super) const ID: &str = "auto_tool";
const NAME: &str = "Auto Tool";
const VERSION: &str = "1.0.0";
const KEY: &str = "toggle";
const DEFAULT_KEY: &str = "key.keyboard.g";

/// The left button's state as `native_key` last heard it: the switch runs as the press goes
/// down, before the first tick of the break.
static LEFT_DOWN: AtomicBool = AtomicBool::new(false);

// ---- settings -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    /// The mod on at all (the Auto Tool key and this page's button flip it).
    pub enabled: bool,
    /// The action bar names the tool a switch picked.
    pub notify: bool,
}

impl Default for Settings {
    fn default() -> Self {
        // The mod is available but opt-in: simply installing/enabling it must not change the
        // player's hotbar while mining.
        Self { enabled: false, notify: true }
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
        notify: flag(game, "notify", d.notify),
    };
    *kept = Some(s);
    s
}

fn store(game: &mut Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "enabled", b(s.enabled));
    game.native_set_setting(ID, "notify", b(s.notify));
}

fn vietnamese() -> bool {
    horizon_client::lang::code().to_ascii_lowercase().starts_with("vi")
}

// ---- the switch ---------------------------------------------------------------------

/// One frame of the switch: only while the attack is down or a block is breaking, only at a
/// block (not air), and only when a hotbar stack both may harvest it and beats the hand.
pub(super) fn frame(game: &mut Game<'_>) {
    if !game.native_on(ID) || game.player.is_none() || !game.native_playing() {
        return;
    }
    let s = settings(game);
    if !s.enabled {
        return;
    }
    if !LEFT_DOWN.load(Ordering::Relaxed) && game.mining.is_none() {
        return;
    }
    let Some((_, hit)) = game.view_hit() else {
        return;
    };
    let state = game.world.block(hit.block_x, hit.block_y, hit.block_z);
    let facts = game.res.facts().get(state);
    let name: &str = &facts.name;
    if name == "minecraft:air" {
        return;
    }
    let items = game.res.items();
    let hand = items.mining_speed(None, name);
    let mut best: Option<(f32, usize)> = None;
    for (slot, stack) in game.inventory.iter().take(9).enumerate() {
        let Some(stack) = stack else {
            continue;
        };
        if facts.requires_tool && !items.correct_for_drops(Some(stack), name) {
            continue;
        }
        let speed = items.mining_speed(Some(stack), name);
        if speed > hand && best.is_none_or(|(b, _)| speed > b) {
            best = Some((speed, slot));
        }
    }
    let Some((_, slot)) = best else {
        return;
    };
    if slot == game.selected || game.select_hotbar_slot(slot as u8).is_err() {
        return;
    }
    if !s.notify {
        return;
    }
    // The action bar names what was picked: "Auto Tool → diamond pickaxe".
    let Some(uuid) = game.lan_acting_uuid else {
        return;
    };
    let tool = game.inventory[slot].as_ref().map_or(String::new(), |st| st.item.to_string());
    let short = tool.strip_prefix("minecraft:").unwrap_or(&tool).replace('_', " ");
    game.native_action_bar(uuid, Text::literal(format!("Auto Tool → {short}")));
}

// ---- the mod's row and page ---------------------------------------------------------

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    let description = if vietnamese() {
        "Tự chuyển sang công cụ tốt nhất trên thanh hotbar khi bắt đầu đục một khối, theo đúng \
         luật công cụ của game (đúng loại được phép khai thác trước, rồi nhanh nhất). Nhấn phím \
         Auto Tool (mặc định G, hoặc gán một nút cảm ứng) bật/tắt."
    } else {
        "Switches to the best tool in the hotbar as you start breaking a block, judged by the \
         game's own tool rules (a tool that may harvest it first, then the fastest). The Auto \
         Tool key (G by default, or a touch button bound to it) turns it on and off."
    };
    let label = if vietnamese() { "Bật/tắt Auto Tool" } else { "Toggle Auto Tool" };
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
    if vi {
        labels.push(format!("Tự đổi công cụ: {}", if s.enabled { on } else { off }));
        labels.push(format!("Báo công cụ đã chuyển: {}", if s.notify { on } else { off }));
    } else {
        labels.push(format!("Auto Tool: {}", if s.enabled { on } else { off }));
        labels.push(format!("Show the picked tool: {}", if s.notify { on } else { off }));
    }
}

pub(super) fn page_click(game: &mut Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.enabled = !s.enabled,
        1 => s.notify = !s.notify,
        _ => return,
    }
    store(game, s);
}

/// Keys: the left button's state for the switch, and the Auto Tool key.
pub(super) fn key(game: &mut Game<'_>, key: &str, pressed: bool) {
    if key == "key.mouse.left" {
        LEFT_DOWN.store(pressed, Ordering::Relaxed);
    }
    if pressed && key == game.native_mod_key(ID, KEY, DEFAULT_KEY) && game.native_playing() {
        let mut s = settings(game);
        s.enabled = !s.enabled;
        store(game, s);
    }
}
