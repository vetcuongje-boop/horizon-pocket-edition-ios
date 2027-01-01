// game-module-cfg: any(target_os = "android", target_os = "ios")
//! Starling: a touch button's key reaches the mods as a keyboard's does.
//!
//! A mod made with the mod API hears keys through `key_input` (native_key_mappings.rs): its key
//! mappings and its `input_key` hook. The window's key events go there and the control socket's;
//! the touch buttons' keys went to the game alone, so a mod's key could not be held or pressed on
//! a phone (`sunrise_client::touch_mod_keys`). Here they go there too:
//!
//! - a key button of the touch layout, and its Sneak and Sprint action buttons, when pressed and
//!   when let go of (mobile_controls/mod.rs `android_dispatch_custom_token`);
//! - the sneak key for as long as a touch control has the player sneak, whichever control it is
//!   (the Sneak button in hold or toggle mode, a key button), looked at each frame
//!   (`mobile_frame`).
//!
//! The mods made for the old hooks hear a key button already (`native_panel_key_event`).
use crate::game::ClientGame;
use sunrise_gameplay_common::game::Screen;
use sunrise_client::touch_mod_keys::Held;
use std::cell::RefCell;
use winit::keyboard::{KeyCode, PhysicalKey};

thread_local! {
    /// The keys the touch buttons hold for the mods. The window's thread alone asks.
    static HELD: RefCell<Held> = const { RefCell::new(Held::new()) };
}

impl ClientGame<'_> {
    /// A touch button pressed (`down`) or let go of `key`.
    pub(in crate::game) fn touch_key_for_mods(&mut self, key: KeyCode, down: bool) {
        if HELD.with_borrow_mut(|held| held.edge(key, down)) {
            self.mods_hear_touch_key(key, down);
        }
    }

    /// A custom touch binding still owns this key: Android's mobile controls judge it;
    /// iOS's touch controls have no custom bindings to hold one.
    #[cfg(target_os = "android")]
    fn custom_key_held(&self, key: KeyCode) -> bool {
        self.android_custom_key_held(key)
    }

    #[cfg(not(target_os = "android"))]
    fn custom_key_held(&self, _key: KeyCode) -> bool {
        false
    }

    /// Each frame: the sneak key is down for the mods while a touch control has the player
    /// sneak, and a key nothing holds any more is let go of.
    pub(in crate::game) fn touch_keys_for_mods_frame(&mut self) {
        let sneak = KeyCode::ShiftLeft;
        // A keyboard's own Shift was heard from the window already.
        let touch = self.custom_key_held(sneak);
        let keyboard = self.client.physical_keys.contains(&sneak) && !touch;
        if self.client.screen == Screen::Playing && self.client.keys.raw(&sneak) && !keyboard {
            self.touch_key_for_mods(sneak, true);
        }
        let gone = HELD.with_borrow_mut(|held| {
            held.let_go(|key| self.custom_key_held(key) || self.client.keys.raw(&key))
        });
        for key in gone {
            self.mods_hear_touch_key(key, false);
        }
    }

    /// The key event as the window's goes to the mods: their mappings, then `input_key`.
    fn mods_hear_touch_key(&mut self, key: KeyCode, down: bool) {
        let name = sunrise_client::keybinds::key_name(key);
        let raw = sunrise_client::keybinds::raw_key_code(PhysicalKey::Code(key));
        let action = if down {
            mod_api::KeyAction::Press
        } else {
            mod_api::KeyAction::Release
        };
        let modifiers = super::key_codes::glfw_modifiers(self.client.modifiers);
        self.with_user_input(true, |game| {
            if game.here.is_some() {
                game.with_here(|g, lp| g.key_input(lp, name, name, raw, action, modifiers));
            }
        });
    }
}
