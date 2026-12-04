// Horizon PE (the iOS edition): the game's microphone and sound output lent to the voice
// chat (engine/src/audio.rs `use_game_devices`).
//
// The engine, made for a computer, opens cpal's default devices itself. On an iPhone that
// records nothing: the audio session has to be switched to recording first (and the player
// asked for the microphone), and a second output beside the game's is cut off when it is. So
// the game lends its own, as its voice chat in shared worlds has them (game/pocket/voice.rs):
//
// - the voices are mixed into what the game plays (`audio::set_stream_source`), whatever the
//   output is and however the system changes it;
// - the microphone is the game's: on an iPhone the session set to record, with the system's
//   echo canceller when sound comes from the speaker, else the client's own capture.
//
// All of it is the game's API of releases 1.1.4 and later, so the mod builds for them as they
// are; the touch controls' microphone button (game/pocket/mod_voice.rs) is only in later ones
// (`NoVoiceButton`).
use crate::game::Game;
#[cfg(target_os = "ios")]
use std::cell::Cell;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[cfg(target_os = "ios")]
use horizon_gamecontroller::voice as phone;

/// The voices, as the mod hands them: added to the output's buffer (`channels` interleaved at
/// `rate`); false when there were none.
pub(in crate::game) type Render = Arc<dyn Fn(&mut [f32], usize, u32) -> bool + Send + Sync>;
/// The microphone's samples for the mod (`channels` interleaved at `rate`).
pub(in crate::game) type Feed = Box<dyn FnMut(&[f32], usize, u32) + Send>;

/// How long the player has to answer the system's question for the microphone, the first time.
#[cfg(target_os = "ios")]
const ASKED_FOR: Duration = Duration::from_secs(60);
/// How long the opened microphone is waited for.
const OPENING_FOR: Duration = Duration::from_secs(10);

/// When the audio session was last switched for the mod: the sound output is watched for a
/// while after it (`watch_output`), as the system may stop it.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
static TOUCHED: Mutex<Option<Instant>> = Mutex::new(None);

#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
fn touched() {
    *TOUCHED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
}

/// The voices in the game's sound output.
struct Voices(Render);

impl horizon_client::audio::StreamSource for Voices {
    fn render(&self, out: &mut [f32], channels: usize, rate: u32) -> bool {
        (self.0)(out, channels, rate)
    }
}

/// What the mod holds while its sound is open: dropped, the microphone closes (on its own
/// thread, as it opened) and the voices leave the output.
struct Lent {
    /// Closing this tells the microphone's thread to let go.
    _close: std::sync::mpsc::Sender<()>,
}

impl Drop for Lent {
    fn drop(&mut self) {
        horizon_client::audio::set_stream_source(None);
    }
}

/// The game's sound for a mod: the voices `render` makes mixed into the output, and the
/// microphone feeding `feed`. Returns what the mod holds while they are open, and the
/// microphone's and the output's names or why they didn't open. Called on the mod's own audio
/// thread: waiting here holds the game up in nothing.
pub(in crate::game) fn open(
    render: Render,
    feed: Feed,
) -> (Box<dyn Send>, Result<String, String>, Result<String, String>) {
    horizon_client::audio::set_stream_source(Some(Arc::new(Voices(render))));
    let output = Ok(horizon_client::lang::get_or(
        "horizon.mod_voice.output",
        "the game's sound",
    ));
    let (close, closed) = std::sync::mpsc::channel::<()>();
    let (answer, opened) = std::sync::mpsc::channel::<Result<String, String>>();
    let started = std::thread::Builder::new()
        .name("horizon-mod-voice-mic".into())
        .spawn(move || {
            match open_mic(feed) {
                Ok((device, name)) => {
                    let _ = answer.send(Ok(name));
                    // Held until the mod lets go (the sender dropped).
                    let _ = closed.recv();
                    drop(device);
                    close_mic();
                }
                Err(e) => {
                    let _ = answer.send(Err(e));
                }
            }
        });
    let input = match started {
        Ok(_) => opened
            .recv_timeout(mic_wait())
            .unwrap_or_else(|_| Err(no_mic_answer())),
        Err(e) => Err(e.to_string()),
    };
    (Box::new(Lent { _close: close }), input, output)
}

/// How long the microphone's thread is waited for: on an iPhone, the player may be asked first.
fn mic_wait() -> Duration {
    #[cfg(target_os = "ios")]
    return ASKED_FOR + OPENING_FOR;
    #[cfg(not(target_os = "ios"))]
    OPENING_FOR
}

fn no_mic_answer() -> String {
    horizon_client::lang::get_or(
        "horizon.mod_voice.mic_timeout",
        "the microphone didn't answer",
    )
}

/// The iPhone's microphone: the permission (asked the first time), the session set to record,
/// and the capture, with the system's echo canceller when sound comes from the speaker (the
/// others' voices kept out of the microphone), without it when that doesn't start.
#[cfg(target_os = "ios")]
fn open_mic(feed: Feed) -> Result<(phone::Capture, String), String> {
    let asked = Instant::now();
    loop {
        match phone::mic_permission() {
            phone::Permission::Granted => break,
            phone::Permission::Denied => {
                return Err(horizon_client::lang::get_or(
                    "horizon.mod_voice.mic_denied",
                    "the microphone isn't allowed: Settings > Privacy > Microphone",
                ));
            }
            phone::Permission::Unknown => {
                if asked.elapsed() >= ASKED_FOR {
                    return Err(no_mic_answer());
                }
                if asked.elapsed() < Duration::from_millis(100) {
                    phone::request_mic_permission();
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
    phone::begin_recording(phone::Choice::Automatic)?;
    touched();
    let open_air = phone::route().is_none_or(|r| r.output.open_air());
    let feed = Arc::new(Mutex::new(feed));
    let start = |processing: bool| {
        let feed = feed.clone();
        phone::start_capture(
            processing,
            Box::new(move |samples, channels, rate| {
                if let Ok(mut feed) = feed.lock() {
                    (*feed)(samples, channels, rate);
                }
            }),
        )
    };
    let capture = start(open_air).or_else(|e| {
        if !open_air {
            return Err(e);
        }
        log::warn!("Voice chat mod: the system's voice processing didn't start ({e})");
        start(false)
    });
    match capture {
        Ok(capture) => {
            let name = phone::route()
                .and_then(|r| r.input.map(|i| i.name))
                .unwrap_or_else(|| {
                    horizon_client::lang::get_or("horizon.mod_voice.mic", "the microphone")
                });
            Ok((capture, name))
        }
        Err(e) => {
            close_mic();
            Err(e)
        }
    }
}

/// The microphone the game's sound library opens (a computer, Android): the system's default.
#[cfg(not(target_os = "ios"))]
fn open_mic(feed: Feed) -> Result<(horizon_client::audio_capture::Capture, String), String> {
    let capture = horizon_client::audio_capture::open("", feed)?;
    let name = horizon_client::lang::get_or("horizon.mod_voice.mic", "the microphone");
    Ok((capture, name))
}

/// The audio session back to playing only, once the microphone closed.
fn close_mic() {
    #[cfg(target_os = "ios")]
    {
        phone::end_recording();
        touched();
    }
}

/// The sound output watched for a while after the session was switched: when it stood still
/// that long it is started again, a few times at most.
#[cfg(target_os = "ios")]
#[derive(Clone, Copy)]
struct Watch {
    until: Instant,
    seen: u64,
    at: Instant,
    kicks: u8,
}

#[cfg(target_os = "ios")]
thread_local! {
    static WATCH: Cell<Option<Watch>> = const { Cell::new(None) };
}

/// Each frame: on an iPhone, a sound output that stopped asking for sound after the session was
/// switched, and didn't start again by itself, started again (game/pocket/voice.rs
/// `voice_platform` does the same for its own).
pub(in crate::game) fn watch_output(game: &mut Game<'_>) {
    #[cfg(target_os = "ios")]
    {
        let now = Instant::now();
        let callbacks = horizon_client::audio::output_callbacks();
        let switched = TOUCHED.lock().unwrap_or_else(|e| e.into_inner()).take();
        if switched.is_some() {
            WATCH.set(Some(Watch {
                until: now + Duration::from_secs(30),
                seen: callbacks,
                at: now,
                kicks: 0,
            }));
        }
        let Some(mut watch) = WATCH.get() else {
            return;
        };
        if callbacks != watch.seen {
            (watch.seen, watch.at) = (callbacks, now);
        } else if now.duration_since(watch.at) >= Duration::from_millis(1500) {
            watch.at = now;
            watch.kicks += 1;
            log::warn!("Voice chat mod: the sound output stood still: starting it again");
            game.audio.suspend_output();
            game.audio.resume_output();
        }
        WATCH.set((now < watch.until && watch.kicks < 5).then_some(watch));
    }
    #[cfg(not(target_os = "ios"))]
    let _ = game;
}

/// A game without the touch controls' microphone button for a mod's voice chat (a release
/// before it, game/pocket/mod_voice.rs): no button. Where the game has its own
/// `native_voice_button`, that one is called: a type's own method comes before a trait's.
#[allow(dead_code)]
pub(in crate::game) trait NoVoiceButton {
    fn native_voice_button(&mut self, state: Option<bool>) -> bool {
        let _ = state;
        false
    }
}

impl NoVoiceButton for Game<'_> {}

/// The touch controls' microphone button for the voice chat, by its state this frame (None:
/// not connected, no button); whether the player tapped it since.
pub(in crate::game) fn button(game: &mut Game<'_>, state: Option<bool>) -> bool {
    game.native_voice_button(state)
}
