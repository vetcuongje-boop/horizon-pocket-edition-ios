//! Horizon PE: the touch controls' microphone button for a native mod's voice chat (Horizon
//! Voice Chat, the Simple Voice Chat client in native-mods/voicechat), while the game's own
//! voice chat is off (starling/mobile_controls).
//!
//! The mod says each frame whether the button is there and whether its microphone is live
//! (`native_voice_button`), so a mod that is off or gone leaves no button behind; a tap is kept
//! for it until then. The sound itself the mod opens through the game's API
//! (native-mods/voicechat/mixins/voicechat/sound.rs), which releases before this button had
//! already: a mod built for one of those has no button (its `NoVoiceButton`).
use super::Game;
use std::cell::Cell;
use std::time::{Duration, Instant};

/// The touch controls' microphone button for the mod, as the mod last said; and whether it
/// was tapped since. The window's thread alone asks.
#[derive(Clone, Copy, Default)]
struct Button {
    /// Some(live) while the mod's voice chat is connected; when the mod said so.
    state: Option<(bool, Instant)>,
    tapped: bool,
}

thread_local! {
    static BUTTON: Cell<Button> = const { Cell::new(Button { state: None, tapped: false }) };
}

/// A state the mod didn't repeat for this long is gone (the mod was turned off).
const BUTTON_KEPT_FOR: Duration = Duration::from_millis(500);

/// The mod's button, when there is one: whether the microphone is live. (Asked by the touch
/// controls, so not by a build without them.)
#[allow(dead_code)]
pub(in crate::game) fn button() -> Option<bool> {
    let state = BUTTON.get().state?;
    (state.1.elapsed() < BUTTON_KEPT_FOR).then_some(state.0)
}

/// The mod's button tapped. (Called by the touch controls, so not by a build without them.)
#[allow(dead_code)]
pub(in crate::game) fn tap() {
    BUTTON.set(Button {
        tapped: true,
        ..BUTTON.get()
    });
}

impl Game<'_> {
    /// Each frame, by a mod with a voice chat: its microphone button's state (None: not
    /// connected, no button), and whether the player tapped it since. (Called by the mod, so
    /// not by a build without it.)
    #[allow(dead_code)]
    pub(in crate::game) fn native_voice_button(&mut self, state: Option<bool>) -> bool {
        let mut button = BUTTON.get();
        button.state = state.map(|live| (live, Instant::now()));
        let tapped = std::mem::take(&mut button.tapped) && state.is_some();
        BUTTON.set(button);
        tapped
    }
}
