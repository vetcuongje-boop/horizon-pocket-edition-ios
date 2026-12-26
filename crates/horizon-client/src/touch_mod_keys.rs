//! Starling: the keys the touch buttons hold, as the mods hear of them.
//!
//! A mod made with the mod API hears keys on one route (`key_input`): its own key mappings
//! (`is_down`, `consume_click`) and its `input_key` hook. A keyboard's keys take that route and
//! the control socket's do; a touch button's did not. Its key reached the game alone, so on a
//! phone a mod's key was never held: VeinSweep waits for the sneak key to be down while a block
//! breaks, and with the Sneak button held it saw no key and did nothing.
//!
//! This keeps which keys the touch buttons hold for the mods, so that each is pressed once and
//! let go of once however many buttons and routes say so (a mod that switches something on a
//! press would switch it twice), and so that a key whose button is gone is let go of.
use winit::keyboard::KeyCode;

/// The keys touch buttons hold down, as the mods were told.
#[derive(Debug, Default)]
pub struct Held(Vec<KeyCode>);

impl Held {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// A touch button pressed (`down`) or let go of `key`: whether the mods are to hear it.
    /// A key already held is not pressed again, and one not held is not let go of.
    pub fn edge(&mut self, key: KeyCode, down: bool) -> bool {
        let at = self.0.iter().position(|held| *held == key);
        match (down, at) {
            (true, None) => {
                self.0.push(key);
                true
            }
            (false, Some(at)) => {
                self.0.swap_remove(at);
                true
            }
            _ => false,
        }
    }

    /// The keys nothing holds any more (`still` says which are held): taken out, for the mods
    /// to hear them let go of. A button that went away without a release (its layout changed,
    /// a screen opened over it) leaves no key down behind it.
    pub fn let_go(&mut self, still: impl Fn(KeyCode) -> bool) -> Vec<KeyCode> {
        let mut gone = Vec::new();
        self.0.retain(|key| {
            let held = still(*key);
            if !held {
                gone.push(*key);
            }
            held
        });
        gone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_pressed_once_and_let_go_of_once() {
        let mut held = Held::new();
        assert!(held.edge(KeyCode::ShiftLeft, true));
        // The Sneak button and a Shift key button both hold it: one press for the mods.
        assert!(!held.edge(KeyCode::ShiftLeft, true));
        assert!(held.edge(KeyCode::KeyV, true));
        assert!(held.edge(KeyCode::ShiftLeft, false));
        assert!(!held.edge(KeyCode::ShiftLeft, false), "let go of already");
        assert!(held.edge(KeyCode::ShiftLeft, true), "pressed again");
    }

    #[test]
    fn a_key_never_pressed_is_not_let_go_of() {
        let mut held = Held::new();
        assert!(!held.edge(KeyCode::KeyG, false));
        assert!(held.let_go(|_| false).is_empty());
    }

    #[test]
    fn keys_whose_button_is_gone_are_let_go_of_and_the_rest_stay() {
        let mut held = Held::new();
        for key in [KeyCode::ShiftLeft, KeyCode::KeyV, KeyCode::KeyM] {
            assert!(held.edge(key, true));
        }
        let gone = held.let_go(|key| key == KeyCode::KeyV);
        assert_eq!(gone, [KeyCode::ShiftLeft, KeyCode::KeyM]);
        assert!(held.let_go(|key| key == KeyCode::KeyV).is_empty());
        assert!(!held.edge(KeyCode::KeyV, true), "V is still held");
        assert!(held.edge(KeyCode::KeyM, true), "M can be pressed again");
    }
}
