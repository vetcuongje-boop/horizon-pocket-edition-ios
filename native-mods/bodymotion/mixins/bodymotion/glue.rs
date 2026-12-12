//! The game-facing half: a per-frame cache of the parsed settings, the
//! current language, the off-hand hiding flags the first-person/item mixins read,
//! and the mutators the settings screen uses (the screen runs in the game's
//! scope, so it writes no settings itself; it marks the cache dirty and the
//! frame hook writes it out).
//!
//! Horizon PE: the author's crate kept its settings in its own config files
//! through the mod API's host. Here they are the mod's kept settings
//! (`native_setting`, the settings' own `bodymotion.*` keys, the two item
//! lists among them as `saved()` writes them), read once at the first frame
//! and written back when the screen marked them dirty.

use std::cell::{Cell, RefCell};

use crate::game::bodymotion_runtime::{self as runtime, Settings};

thread_local! {
    static SETTINGS: RefCell<Option<Settings>> = const { RefCell::new(None) };
    static LANGUAGE: RefCell<String> = const { RefCell::new(String::new()) };
    static DIRTY: Cell<bool> = const { Cell::new(false) };
    static LOADED: Cell<bool> = const { Cell::new(false) };
    static HIDE_OFFHAND: Cell<bool> = const { Cell::new(false) };
    static HIDE_MAIN: Cell<bool> = const { Cell::new(false) };
}

/// The current settings (defaults until the frame hook has loaded them).
pub fn settings() -> Settings {
    SETTINGS.with(|c| c.borrow().clone().unwrap_or_default())
}

pub fn set_settings(s: Settings) {
    SETTINGS.with(|c| *c.borrow_mut() = Some(s));
}

/// A bit mask of the 28 toggles (bit i = toggle i) for diagnostics.
pub fn mask() -> u32 {
    let s = settings();
    (0..28).fold(0u32, |m, i| m | ((s.get(i) as u32) << i))
}

/// The current language (from `Host::client_language`, cached each frame).
pub fn language() -> String {
    let lang = LANGUAGE.with(|c| c.borrow().clone());
    if lang.is_empty() {
        "en_us".into()
    } else {
        lang
    }
}

pub fn set_language(lang: String) {
    LANGUAGE.with(|c| *c.borrow_mut() = lang);
}

/// The settings changed; `Hooks::client_tick_pre` writes them to the host.
pub fn mark_dirty() {
    DIRTY.with(|c| c.set(true));
}

fn dbg_res(_msg: &str) {}

pub fn take_dirty() -> bool {
    DIRTY.with(|c| c.replace(false))
}

fn legacy_names(key: &str) -> &'static [&'static str] {
    match key {
        "bodymotion.master" => &["bodymotion.enabled", "bm.enabled"],
        "bodymotion.consume" => &["bodymotion.eatDrink", "bm.eatDrink"],
        "bodymotion.climb" => &["bodymotion.ladder", "bm.ladder"],
        "bodymotion.align_ladder" => &["bodymotion.rotateToLadder", "bm.rotateToLadder"],
        "bodymotion.climb_swing" => &[
            "bodymotion.ladderAnimationAmplifier",
            "bm.ladderAnimationAmplifier",
        ],
        "bodymotion.climb_reach" => &[
            "bodymotion.ladderAnimationArmHeight",
            "bm.ladderAnimationArmHeight",
        ],
        "bodymotion.climb_pace" => &[
            "bodymotion.ladderAnimationArmSpeed",
            "bm.ladderAnimationArmSpeed",
        ],
        "bodymotion.row" => &["bodymotion.boat", "bm.boat"],
        "bodymotion.handoff" => &["bodymotion.itemSwap", "bm.itemSwap"],
        "bodymotion.alight" => &["bodymotion.burning", "bm.burning"],
        "bodymotion.shiver" => &["bodymotion.freezing", "bm.freezing"],
        "bodymotion.belly" => &["bodymotion.crawling", "bm.crawling"],
        "bodymotion.rest" => &["bodymotion.sleep", "bm.sleep"],
        "bodymotion.map3d" => &["bodymotion.inWorldMapRendering", "bm.inWorldMapRendering"],
        "bodymotion.bow_offhand" => &["bodymotion.offhandHiding", "bm.offhandHiding"],
        "bodymotion.hold_list" => &["bodymotion.holdingItems", "bm.holdingItems"],
        "bodymotion.lamp_list" => &["bodymotion.lanternItems", "bm.lanternItems"],
        "bodymotion.sway_lamps" => &["bodymotion.animateLanterns", "bm.animateLanterns"],
        "bodymotion.embrace" => &["bodymotion.huggingAnimation", "bm.huggingAnimation"],
        "bodymotion.stroke" => &["bodymotion.petAnimation", "bm.petAnimation"],
        "bodymotion.dash" => &["bodymotion.narutoRunning", "bm.narutoRunning"],
        "bodymotion.tumble" => &["bodymotion.fallingAnimation", "bm.fallingAnimation"],
        "bodymotion.ride_horse" => &["bodymotion.enableHorseAnimation", "bm.enableHorseAnimation"],
        "bodymotion.horse_stance" => &[
            "bodymotion.enableHorseLegAnimation",
            "bm.enableHorseLegAnimation",
        ],
        "bodymotion.body_lock" => &[
            "bodymotion.enableRotationLocking",
            "bm.enableRotationLocking",
        ],
        "bodymotion.body_lock_mode" => &["bodymotion.rotationLock", "bm.rotationLock"],
        "bodymotion.lock_first_person" => &[
            "bodymotion.limitRotationLockToFP",
            "bm.limitRotationLockToFP",
        ],
        "bodymotion.lock_remote" => &[
            "bodymotion.applyRotationLockToEveryone",
            "bm.applyRotationLockToEveryone",
        ],
        "bodymotion.head_limit" => &["bodymotion.maxNormalAngle", "bm.maxNormalAngle"],
        "bodymotion.block_head_limit" => &["bodymotion.maxBlockingAngle", "bm.maxBlockingAngle"],
        "bodymotion.bow_clamp" => &[
            "bodymotion.clampCrossbowAnimations",
            "bm.clampCrossbowAnimations",
        ],
        "bodymotion.glide_tweak" => &["bodymotion.tweakElytraAnimation", "bm.tweakElytraAnimation"],
        "bodymotion.smooth" => &[
            "bodymotion.enableAnimationSmoothing",
            "bm.enableAnimationSmoothing",
        ],
        "bodymotion.smooth_legs" => &["bodymotion.disableLegSmoothing", "bm.disableLegSmoothing"],
        "bodymotion.smooth_speed" => &["bodymotion.smoothingSpeed", "bm.smoothingSpeed"],
        "bodymotion.hold_mode" => &["bodymotion.holdUpItemsMode", "bm.holdUpItemsMode"],
        "bodymotion.hold_target" => &["bodymotion.holdUpTarget", "bm.holdUpTarget"],
        "bodymotion.hold_offset_item" => &["bodymotion.holdUpItemOffset", "bm.holdUpItemOffset"],
        "bodymotion.hold_offset_camera" => {
            &["bodymotion.holdUpCameraOffset", "bm.holdUpCameraOffset"]
        }
        "bodymotion.hold_self_only" => &["bodymotion.holdUpOnlySelf", "bm.holdUpOnlySelf"],
        "bodymotion.bed_hands" => &["bodymotion.dontHoldItemsInBed", "bm.dontHoldItemsInBed"],
        _ => &[],
    }
}

/// Read one saved setting from config file. Keys recorded under the
/// earlier `bodymotion.*` or `bm.*` schemas are still honoured.
/// Read one saved setting from the mod's kept settings. Keys recorded
/// under the earlier `bodymotion.*` or `bm.*` schemas are still honoured.
fn read_setting(game: &crate::game::Game<'_>, key: &str) -> Option<String> {
    if let Some(v) = game.native_setting(runtime::ID, key) {
        return Some(v);
    }
    legacy_names(key)
        .iter()
        .find_map(|old| game.native_setting(runtime::ID, old))
}

/// Load the kept settings into the cache once, and flush the screen's edits
/// when it marked them dirty: called at the head of every frame.
pub fn load_flush(game: &mut crate::game::Game<'_>) {
    if !LOADED.with(|c| c.replace(true)) {
        let s = Settings::load(|key| read_setting(game, key));
        set_settings(s);
        set_language(horizon_client::lang::code());
    }
    if take_dirty() {
        for (key, value) in settings().saved() {
            game.native_set_setting(runtime::ID, &key, &value);
        }
    }
}

/// The settings screen's mutators: change the cache and mark it dirty. The
/// writes happen when the tick hook flushes.
pub fn toggle_local(i: usize) {
    let mut s = settings();
    s.click(i);
    let en = s.enabled;
    let lad = s.ladder;
    let mask = tg_mask(&s);
    set_settings(s);
    mark_dirty();
    dbg_res(&format!(
        "toggle_local i={i} mask=0x{mask:08x} enabled={en} ladder={lad}"
    ));
}

fn tg_mask(s: &Settings) -> u32 {
    (0..28).fold(0u32, |m, i| m | ((s.get(i) as u32) << i))
}

pub fn set_slider_local(i: usize, v: f32) {
    let mut s = settings();
    s.set_slider(i, v);
    let amp = s.ladder_amplifier;
    let maxn = s.max_normal_angle;
    set_settings(s);
    mark_dirty();
    dbg_res(&format!(
        "set_slider_local i={i} v={v} amp={amp} maxN={maxn}"
    ));
}

pub fn cycle_choice_local(i: usize) {
    let mut s = settings();
    s.cycle_choice(i);
    set_settings(s);
    mark_dirty();
}

/// Whether the item with the id `id` is in the given tab's list.
pub fn item_on(s: &Settings, tab: usize, id: &str) -> bool {
    s.item_on(tab != runtime::ITEM_TAB_HOLDING, id)
}

/// Toggle the item with the id `id` in the given tab's list.
pub fn toggle_item_local(tab: usize, id: &str) {
    let mut s = settings();
    s.toggle_item(tab != runtime::ITEM_TAB_HOLDING, id);
    set_settings(s);
    mark_dirty();
}

pub fn reset_local() {
    set_settings(Settings::default());
    mark_dirty();
}

/// While the main hand holds a bow or crossbow, the off hand's item hides
/// (OffhandHidingAnimation); `hide_offhand_bm` suppresses its
/// vanilla render for the frame. A shield never hides.
pub fn set_hide_offhand(v: bool) {
    HIDE_OFFHAND.with(|c| c.set(v));
}

pub fn hide_offhand() -> bool {
    HIDE_OFFHAND.with(|c| c.get())
}

pub fn set_hide_main(v: bool) {
    HIDE_MAIN.with(|c| c.set(v));
}

pub fn hide_main() -> bool {
    HIDE_MAIN.with(|c| c.get())
}

/// The mod's row in Options > Mods (Horizon PE): its own config screen (the
/// native_bm_gui screen) opens over that page, as the author's did.
pub fn list(mods: &mut Vec<horizon_client::mod_api::NativeMod>) {
    let vi = horizon_client::lang::code()
        .to_ascii_lowercase()
        .starts_with("vi");
    let description = if vi {
        "Hoạt ảnh người thứ ba mượt và sống động hơn: ăn uống, leo thang, chèo thuyền, cưỡi \
         ngựa, bản đồ cầm tay, đèn lồng đung đưa và nhiều nữa. Mở trang này để vào màn hình \
         cài đặt đầy đủ của mod."
    } else {
        "Smoother and more expressive third-person animations: eating, drinking, climbing, \
         riding, maps, lanterns and more. Open its page for the mod's full settings screen."
    };
    mods.push(horizon_client::mod_api::NativeMod {
        id: runtime::ID.into(),
        title: format!("{} {}", runtime::NAME, runtime::VERSION),
        description: description.into(),
        keys: Vec::new(),
    });
}
