//! Starling: the game's sound beside other apps', on iPhone and iPad.
//!
//! An app that never names its audio session's category gets "solo ambient": the moment it makes
//! a sound, the system stops whatever else was playing. That is why music from another app (a
//! player's own, a podcast) went silent when the game was opened.
//!
//! The category this sets is "play and record" with the others mixed in and the output on the
//! speaker: the other app plays on with the game's sound over it (what "ambient" gave), the
//! game's sound still goes to the speaker and headphones (DefaultToSpeaker), and — what
//! "ambient" could not give — the microphone has an input to open, so a native voice mod's cpal
//! stream and the game's own voice chat capture real sound. The permission prompt is the
//! system's, asked the first time anything records.
//!
//! How loud the two are is the player's: the game's own sliders (Options > Music & Sounds) set
//! the game's side, and the other app's volume is that app's and the phone's buttons'. One app
//! may not set another's volume.
//!
//! Elsewhere this answers "nothing": only an iPhone has a session to set.

/// Puts the session where the game's sound and a microphone both work: other apps' sound plays
/// on, the game's own goes to the speaker, and an input stream can open. Called once, before the
/// game opens its own sound. False where there is no session to set, or the system refused.
pub fn play_beside_others() -> bool {
    #[cfg(target_os = "ios")]
    {
        ios::play_beside_others()
    }
    #[cfg(not(target_os = "ios"))]
    {
        false
    }
}

/// Starling: with `on`, the game's sound plays with the ring switch on silent, still beside other
/// apps' ("Play sound on silent", on Options > Music & Sounds); off, as [`play_beside_others`] has
/// it, the switch silences the game. False where there is no session to set, or the system
/// refused.
pub fn play_with_silent_switch(on: bool) -> bool {
    #[cfg(target_os = "ios")]
    {
        ios::play_with_silent_switch(on)
    }
    #[cfg(not(target_os = "ios"))]
    {
        let _ = on;
        false
    }
}

#[cfg(target_os = "ios")]
mod ios {
    use objc2::{class, msg_send, rc::Retained, runtime::AnyObject};
    use objc2_foundation::NSString;

    // AVAudioSession lives in AVFAudio.
    #[link(name = "AVFAudio", kind = "framework")]
    unsafe extern "C" {}

    /// MixWithOthers | DefaultToSpeaker | AllowBluetoothA2DP: other apps keep playing, the
    /// game's sound goes to the speaker (and Bluetooth headphones for playback).
    const OPTIONS: usize = 0x1 | 0x8 | 0x20;
    /// The "playback" category, which the ring switch does not silence, with the option to mix
    /// with other apps' sound (`AVAudioSessionCategoryOptionMixWithOthers`, 1).
    pub fn play_with_silent_switch(on: bool) -> bool {
        if !on {
            return play_beside_others();
        }
        // SAFETY: a class method returning the shared session; any thread may call it.
        let session: Option<Retained<AnyObject>> =
            unsafe { msg_send![class!(AVAudioSession), sharedInstance] };
        let Some(session) = session else {
            return false;
        };
        let category = NSString::from_str("AVAudioSessionCategoryPlayback");
        // SAFETY: `setCategory:withOptions:error:` with a category's name, an option set of
        // NSUInteger and no error wanted (the BOOL says enough).
        unsafe {
            msg_send![
                &*session,
                setCategory: &*category,
                withOptions: 1usize,
                error: std::ptr::null_mut::<*mut AnyObject>()
            ]
        }
    }
    pub fn play_beside_others() -> bool {
        // SAFETY: a class method returning the shared session; any thread may call it.
        let session: Option<Retained<AnyObject>> =
            unsafe { msg_send![class!(AVAudioSession), sharedInstance] };
        let Some(session) = session else {
            return false;
        };
        let category = NSString::from_str("AVAudioSessionCategoryPlayAndRecord");
        let mode = NSString::from_str("AVAudioSessionModeDefault");
        // SAFETY: `setCategory:mode:options:error:` with two strings, the options' bits and no
        // error wanted (the BOOL says enough).
        unsafe {
            msg_send![
                &*session,
                setCategory: &*category,
                mode: &*mode,
                options: OPTIONS,
                error: std::ptr::null_mut::<*mut AnyObject>()
            ]
        }
    }
}
