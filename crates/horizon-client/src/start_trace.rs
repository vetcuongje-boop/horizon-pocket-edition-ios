//! The app's own record of a start, on disk from its first line (iOS: `horizon-ios-game`'s
//! `main` calls [`begin`] before anything else).
//!
//! Until the launcher or the game draws its first frame a player sees an empty window, and a
//! start that ends there leaves little behind: the game's log (`logs/latest.log`) begins when the
//! game's own start reaches the logger, which is after the app has chosen, prepared and opened a
//! window; the launcher's log is in the app's private files, which the Files app does not show.
//! So the app writes this log itself, into the game folder's `logs/` (the Files app's "Horizon
//! PE" folder, `Documents`), one line per step with the milliseconds since the app began
//! ([`startup_clock`]): every start that reached `main` has one, wherever it ended.
//!
//! It also says when a start ended before it showed anything ([`PENDING`]), so the next one can
//! come up where the player can still change something ([`LastStart`]), instead of repeating a
//! start that ends in an empty window.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::sync::PoisonError;

use crate::startup_clock;

/// This start's log, in the game folder's `logs/`.
pub const LOG: &str = "start.log";
/// The start before this one, as it was: kept for a bug report (Android's and the game's own
/// logs are kept the same way, `previous.log` and `previous-stderr.log`).
pub const PREVIOUS_LOG: &str = "previous-start.log";
/// Written when a start begins and removed once it draws its first frame. Found at the next
/// start, it says the last one ended before the player saw anything.
pub const PENDING: &str = "horizon-start-pending";
/// The game's phase, in [`LastStart::phase`] and [`phase`].
pub const GAME: &str = "game";
/// The launcher's.
pub const LAUNCHER: &str = "launcher";

/// What the previous start left: the marker that says it ended before it drew a frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastStart {
    /// [`GAME`] or [`LAUNCHER`], or empty when it ended before it chose one.
    pub phase: String,
    /// Starts in a row, that one included, that ended before a frame.
    pub runs: u32,
}

impl LastStart {
    /// Whether it ended in the game, before the player saw anything of it.
    pub fn died_in_the_game(&self) -> bool {
        self.phase == GAME
    }
}

/// Whether this start runs the launcher where it would have run the game: the one before it
/// chose the game and ended before it drew a frame, so repeating it would only empty the window
/// again. The launcher is where the player can change something and press Play.
pub fn recover_to_launcher(wants_game: bool, last: Option<&LastStart>) -> bool {
    wants_game && last.is_some_and(LastStart::died_in_the_game)
}

/// The open log, the folder holding the marker, and the starts in a row that have ended before
/// a frame, this one included.
struct Trace {
    file: File,
    dir: std::path::PathBuf,
    runs: u32,
}

static TRACE: Mutex<Option<Trace>> = Mutex::new(None);

/// Begins this start's log in `logs_dir` (the game folder's `logs/`), keeping the last one as
/// [`PREVIOUS_LOG`], and answers what that one left: `Some` when it ended before it drew a
/// frame. A second call does nothing and answers `None`.
pub fn begin(logs_dir: &Path) -> Option<LastStart> {
    let mut slot = TRACE.lock().unwrap_or_else(PoisonError::into_inner);
    if slot.is_some() {
        return None;
    }
    let _ = std::fs::create_dir_all(logs_dir);
    let last = last_start(logs_dir);
    let _ = std::fs::rename(logs_dir.join(LOG), logs_dir.join(PREVIOUS_LOG));
    let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(logs_dir.join(LOG))
    else {
        return last;
    };
    // This start's marker at once, with no phase until one is chosen: a start that ends before
    // that is still one the next start finds.
    let runs = last.as_ref().map_or(1, |last| last.runs.saturating_add(1));
    write_pending(logs_dir, "", runs);
    write_line(&mut file, "the app's start");
    *slot = Some(Trace {
        file,
        dir: logs_dir.to_owned(),
        runs,
    });
    last
}

/// One step of the start, with the milliseconds since the app began; nothing when [`begin`] was
/// not called (the desktop starts no app's window this way, and keeps the game's own log).
pub fn milestone(what: &str) {
    let mut slot = TRACE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(trace) = slot.as_mut() {
        write_line(&mut trace.file, what);
    }
}

/// Says which phase the app runs now ([`GAME`] or [`LAUNCHER`]) in `home`, and keeps the marker
/// naming it with the starts in a row that ended before a frame, this one included. Every phase
/// writes it: the launcher's Play starts the game in the same process, and a game that ends
/// there must be one the next start finds (`horizon-ios-game`'s `start_launcher` and
/// `start_game`).
pub fn phase(kind: &str, home: &Path) {
    let mut slot = TRACE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(trace) = slot.as_mut() else {
        return;
    };
    write_pending(&trace.dir, kind, trace.runs);
    write_line(&mut trace.file, &format!("phase: {kind} in {}", home.display()));
}

/// The launcher or the game drew its first frame: the start showed the player something, so the
/// marker that says one ended before it does goes.
pub fn drawn() {
    let mut slot = TRACE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(trace) = slot.as_mut() else {
        return;
    };
    let _ = std::fs::remove_file(trace.dir.join(PENDING));
    write_line(&mut trace.file, "the first frame is drawn");
}

/// One line of the log, with the milliseconds since the app began.
fn write_line(file: &mut File, what: &str) {
    let elapsed = startup_clock::since_begin().map_or(0, |elapsed| elapsed.as_millis());
    let _ = writeln!(file, "[{elapsed:>7} ms] {what}");
}

/// The marker of a start: `phase<TAB>runs`, an empty phase until one is chosen.
fn write_pending(dir: &Path, phase: &str, runs: u32) {
    let _ = std::fs::write(dir.join(PENDING), format!("{phase}\t{runs}\n"));
}

/// The marker the start before this one left, if it left one.
fn last_start(dir: &Path) -> Option<LastStart> {
    let text = std::fs::read_to_string(dir.join(PENDING)).ok()?;
    let text = text.trim_end_matches(['\r', '\n']);
    let (phase, runs) = text.split_once('\t').unwrap_or((text, "1"));
    Some(LastStart {
        phase: phase.trim().to_owned(),
        runs: runs.trim().parse().unwrap_or(1).max(1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder for one test's files.
    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "horizon-start-trace-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        dir
    }

    /// One test, since the log is one per process (`TRACE`): it is the only caller of [`begin`],
    /// so it begins the log itself.
    #[test]
    fn a_start_writes_its_steps_and_the_next_one_keeps_the_last() {
        let dir = folder("steps");
        assert!(begin(&dir).is_none(), "nothing came before the first start");
        milestone("a step of the test's start");
        phase(GAME, Path::new("/games/one"));
        let text = std::fs::read_to_string(dir.join(LOG)).expect("this start's log");
        assert!(text.contains("the app's start"), "{text}");
        assert!(text.contains("a step of the test's start"), "{text}");
        assert!(text.contains("phase: game in /games/one"), "{text}");

        // Nothing is drawn, so the marker stays, naming the game.
        let last = last_start(&dir).expect("the marker of a start that ended");
        assert_eq!(last.phase, GAME);
        assert!(last.died_in_the_game());

        // Drawn, the marker goes: the next start has nothing to report.
        drawn();
        assert!(last_start(&dir).is_none());
        let text = std::fs::read_to_string(dir.join(LOG)).expect("this start's log");
        assert!(text.contains("the first frame is drawn"), "{text}");
    }

    /// Only a game that ended before its first frame brings the launcher up in its place: a start
    /// after one that drew, or after one of the launcher's own, goes where it asked to.
    #[test]
    fn only_a_game_that_ended_before_a_frame_comes_up_in_the_launcher() {
        let game = LastStart {
            phase: GAME.into(),
            runs: 2,
        };
        let launcher = LastStart {
            phase: LAUNCHER.into(),
            runs: 2,
        };
        assert!(recover_to_launcher(true, Some(&game)));
        assert!(!recover_to_launcher(true, Some(&launcher)));
        assert!(!recover_to_launcher(true, None));
        assert!(!recover_to_launcher(false, Some(&game)));
    }
}
