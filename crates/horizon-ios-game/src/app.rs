//! The app's start, and the event loop's handler: the launcher or the game, while one runs.
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

/// The stack every event-loop callback runs on, and how much of it must be left before one.
/// The desktop's and Android's main threads reserve 136 MiB from 0.9.0 (horizon-guest-stack, for
/// wasm mods, which iOS does not run); 64 MiB is address space only, used as far as the game goes
/// (built-in mods run on it), and the same as the integrated server's thread here.
const GAME_STACK: usize = 64 << 20;
const GAME_STACK_LEFT: usize = 8 << 20;

/// The mark that says this program is the game, kept in it as the desktop's main.rs keeps it
/// (horizon-official).
static GAME_IDENTITY: [u8; sunrise_mod_package::game_identity::MARK.len()] =
    sunrise_mod_package::game_identity::MARK;

/// What the desktop's mod host installs before the engine starts (horizon-mod-host's
/// `main_with`), in its order, as Starling's Android library does (android_lib.rs
/// `install_platform`): the engine's seal, the mods' instrumentation, the engine platform socket
/// (packages, registration data, parts, profiler) and the render points. Without these the game
/// stops at its first mod guard ("engine platform socket is not installed").
fn install_platform() -> Result<(), String> {
    sunrise_mod_host::install_platform()?;
    mod_render::render::install();
    Ok(())
}

fn on_game_stack<R>(callback: impl FnOnce() -> R) -> R {
    stacker::maybe_grow(GAME_STACK_LEFT, GAME_STACK, callback)
}

/// The game folder (Documents) and the private one (Library/Application Support/Starling).
fn folders() -> (PathBuf, PathBuf) {
    let home = std::env::var_os("HOME").map_or_else(std::env::temp_dir, PathBuf::from);
    sunrise_client::ha_launcher::runtime_folders(
        home.join("Documents"),
        home.join("Library/Application Support/Starling"),
    )
}

/// Everything the app prints, into the one log a player sends: the game folder's
/// `logs/latestlog` — standard output and standard error together, and the file logger's
/// own file too ([`sunrise_client::logging::set_log_names`]), so the launcher's lines, the
/// game's lines and what a crash leaves there (a panic, a native abort's message) are one
/// file. The last run's is kept beside it as `logs/latestlogold`; older builds'
/// `stderr.log` pair is folded into that file once, on the first start that finds it, and
/// removed.
fn capture_stderr(home: &Path) {
    use std::io::Write as _;
    use std::os::fd::AsRawFd;
    sunrise_client::logging::set_log_names("latestlog", "latestlogold");
    let dir = home.join("logs");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let old = dir.join("latestlogold");
    let _ = std::fs::remove_file(&old);
    if std::fs::rename(dir.join("latestlog"), &old).is_err() {
        let _ = std::fs::rename(dir.join("stderr.log"), &old);
    }
    for legacy in ["stderr.log", "previous-stderr.log"] {
        let path = dir.join(legacy);
        if let Ok(text) = std::fs::read_to_string(&path) {
            if !text.is_empty()
                && let Ok(mut folded) = std::fs::OpenOptions::new()
                    .write(true)
                    .create(true)
                    .append(true)
                    .open(&old)
            {
                let _ = writeln!(folded, "\n===== {legacy} (folded into latestlogold) =====\n{text}");
            }
            let _ = std::fs::remove_file(&path);
        }
    }
    if let Ok(file) = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .append(true)
        .open(dir.join("latestlog"))
    {
        // SAFETY: the descriptor is open; dup2 points standard output and standard error at
        // the file (append mode, like the file logger's own open, so the two writers take
        // turns at the end of the file instead of overwriting each other), and it stays open
        // through them once `file` closes its own descriptor.
        unsafe {
            libc::dup2(file.as_raw_fd(), libc::STDOUT_FILENO);
            libc::dup2(file.as_raw_fd(), libc::STDERR_FILENO);
        }
    }
}

/// The game's command line and environment, as Android's (android.rs `command_line`):
/// `--resources` in the private folder, then `horizon-args.txt` there, which may override it: one
/// argument per line, or `NAME=value` for an environment variable.
fn command_line(private: &Path) -> (Vec<String>, Vec<(String, String)>) {
    let mut args = vec![
        "--resources".to_owned(),
        private.join("resources").display().to_string(),
    ];
    let mut env = Vec::new();
    let text = std::fs::read_to_string(private.join("horizon-args.txt")).unwrap_or_default();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line.split_once('=') {
            Some((name, value))
                if !name.is_empty()
                    && name
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_') =>
            {
                env.push((name.to_owned(), value.to_owned()))
            }
            _ => args.push(line.to_owned()),
        }
    }
    (args, env)
}

/// The one-shot engine hand-off: Play with the 26.4.1 engine picked writes this marker in
/// the private folder and reopens the app; the next start (process start, before any event
/// loop) reads and removes it and runs the bundled 26.4.1 engine there (see
/// `start_engine264`). One-shot: the start after a 26.4.1 session is the launcher again,
/// picker and all, as a restart's launch request is consumed once.
const ENGINE264_NEXT: &str = "engine264-next.txt";

/// The 26.4.1 engine library: the one the launcher downloaded into the private folder
/// (`engine264/libhorizon_ios.dylib`, the normal case: the IPA does not bundle it), or the
/// bundle's copy in a build that still packs it. The 26.4.1 tree's game as a framework
/// with one C entry point (`horizon_ios_run`), loaded only when Play asks for that engine.
fn engine264_library(private: &Path) -> Option<PathBuf> {
    let downloaded = private.join("engine264/libhorizon_ios.dylib");
    if downloaded.is_file() {
        return Some(downloaded);
    }
    let app = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let library = app.join("Frameworks/libhorizon_ios.dylib");
    library.is_file().then_some(library)
}

/// The 26.4.1 engine's home for an instance: its saves never mix with 26.3's (the world
/// formats differ), so they live beside the instances under `26.4.1/<name>`.
fn engine264_home(folder: &Path, instance: &Path) -> PathBuf {
    let name = if instance == folder {
        "default"
    } else {
        instance
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("default")
    };
    folder.join("26.4.1").join(name)
}

/// Unpacks the 26.4.1 game data into the private folder, once, and returns the folder the
/// 26.4.1 engine reads as its `--resources`: the zip the launcher downloaded to
/// `engine264/` when it fetched the engine, or the bundle's `assets/engine-data264.zip`
/// in a build that still packs it (both come from the same prepare that packs 26.3's).
/// `None` when neither is present, so the caller falls back to the 26.3 game.
fn engine264_resources(private: &Path) -> Option<PathBuf> {
    let dest = private.join("resources264");
    if dest.join(".unpacked").is_file() {
        return Some(dest);
    }
    let app = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let downloaded = private.join("engine264/engine-data264.zip");
    let source = if downloaded.is_file() {
        downloaded
    } else {
        app.join("assets/engine-data264.zip")
    };
    let file = std::fs::File::open(source).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    std::fs::create_dir_all(&dest).ok()?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).ok()?;
        let Some(name) = entry.enclosed_name() else {
            continue;
        };
        let out = dest.join(name);
        if entry.is_dir() {
            std::fs::create_dir_all(&out).ok()?;
        } else {
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).ok()?;
            }
            let mut written = std::fs::File::create(&out).ok()?;
            std::io::copy(&mut entry, &mut written).ok()?;
        }
    }
    std::fs::write(dest.join(".unpacked"), b"26.4.1\n").ok()?;
    Some(dest)
}

/// Runs the bundled 26.4.1 engine in this process, as upstream's host app does: load the
/// library and call its `horizon_ios_run` on the main thread (it starts the game the way
/// horizon-client's `main` does, and never returns). Its homes are its own (above), its
/// resources the unpacked 26.4.1 data, and the player's `horizon-args.txt` lines ride
/// along. `false` when this build carries no 26.4.1 engine or data: the caller then starts
/// the 26.3 game as usual, so Play never dead-ends on an absent picker choice.
fn start_engine264(instance: &Path, folder: &Path, private: &Path) -> bool {
    let Some(library) = engine264_library(private) else {
        return false;
    };
    let Some(resources) = engine264_resources(private) else {
        return false;
    };
    let home = engine264_home(folder, instance);
    let launcher_home = private.join("engine264");
    if std::fs::create_dir_all(&home).is_err() || std::fs::create_dir_all(&launcher_home).is_err() {
        return false;
    }
    let mut args: Vec<String> = vec![
        "--resources".to_owned(),
        resources.display().to_string(),
    ];
    let text = std::fs::read_to_string(private.join("horizon-args.txt")).unwrap_or_default();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') || line.contains('=') {
            continue;
        }
        args.push(line.to_owned());
    }
    // SAFETY: no other thread of this program runs yet; the engine reads these afterwards.
    unsafe {
        std::env::set_var("HORIZON_HOME", &home);
        std::env::set_var("HORIZON_LAUNCHER_HOME", &launcher_home);
        std::env::set_var("XDG_DATA_HOME", home.join("data"));
        std::env::set_var("XDG_CONFIG_HOME", home.join("config"));
        std::env::set_var("HORIZON_TELEMETRY_URL", "off");
        std::env::set_var("HORIZON_NO_DISCORD", "1");
    }
    if std::env::set_current_dir(&home).is_err() {
        return false;
    }
    let Ok(c_library) = std::ffi::CString::new(library.display().to_string()) else {
        return false;
    };
    // SAFETY: dlopen/dlsym are the system's loader; the symbol is the library's one C entry.
    let entry: unsafe extern "C" fn(libc::c_int, *const *const libc::c_char) -> ! = unsafe {
        let handle = libc::dlopen(c_library.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
        if handle.is_null() {
            return false;
        }
        let symbol = libc::dlsym(handle, b"horizon_ios_run\0".as_ptr().cast());
        if symbol.is_null() {
            return false;
        }
        // Kept open for the process's life: the engine runs until it ends the app.
        let _ = handle;
        std::mem::transmute(symbol)
    };
    let c_args: Vec<std::ffi::CString> = args
        .into_iter()
        .map(|arg| std::ffi::CString::new(arg).unwrap_or_default())
        .collect();
    let argv: Vec<*const libc::c_char> = c_args.iter().map(|arg| arg.as_ptr()).collect();
    log::info!(
        "Horizon: starting the bundled 26.4.1 engine in {} (resources {})",
        home.display(),
        resources.display()
    );
    // SAFETY: the engine's documented call -- main thread, `argc` arguments without a
    // program name, never returns.
    unsafe { entry(c_args.len() as libc::c_int, argv.as_ptr()) }
}

/// The RAM limit Starling's governor keeps the game under (ram_limit.rs: far terrain off, then a
/// lower render distance, before the game would hold more), in MiB: 85% of what iOS lets this
/// app hold, which iOS enforces by ending the app without a word. Empty when iOS doesn't say.
fn ram_limit_mb() -> String {
    // What the app holds now (its start: little), and what iOS lets it take beyond that.
    let held = 64 << 20;
    horizon_gamecontroller::available_memory()
        .filter(|&available| available > 0)
        .map_or_else(String::new, |available| {
            (((available + held) / 100 * 85) >> 20).to_string()
        })
}

pub fn main() {
    // The start's clock, for the log's lines of how long each step took (startup_clock.rs).
    sunrise_client::startup_clock::begin();
    std::hint::black_box(&GAME_IDENTITY);
    let (folder, private) = folders();
    let _ = std::fs::create_dir_all(&folder);
    let _ = std::fs::create_dir_all(&private);
    // The private folder is where the launcher's launch request and its downloads live:
    // name it, or `private_home()` resolves somewhere else and a Play's restart marker is
    // written where the next start never looks — the launcher opens again instead of the
    // game, on every start.
    // SAFETY: no other thread of this program runs yet.
    unsafe {
        std::env::set_var("SUNRISE_PRIVATE", &private);
        std::env::set_var("SUNRISE_HOME", &folder);
    }
    // The launcher, or the game in the instance it chose: one of them a process, as Android's
    // (`ha_launcher::start`). The game phase runs in the instance's folder.
    // Diagnostics for the reopen loop (Play -> "open again" -> launcher): stash what
    // `start` will decide on, before it consumes the markers, and say it in the log once
    // stderr is captured into it below.
    let dbg_play = private.join("launcher-play").is_file();
    let dbg_open = private.join("launcher-open").is_file();
    let dbg_owner = sunrise_client::accounts::has_owner_in(&private.join("accounts"));
    let (home, phase) = match sunrise_client::ha_launcher::start(&private, &folder) {
        sunrise_client::ha_launcher::Start::Game(instance) => (instance, Phase::Game),
        sunrise_client::ha_launcher::Start::Launcher => (folder.clone(), Phase::Launcher),
    };
    capture_stderr(&home);
    eprintln!(
        "Horizon: start inputs play={dbg_play} open={dbg_open} owner={dbg_owner} private={}",
        private.display()
    );
    // The 26.4.1 hand-off: Play with that engine picked wrote the one-shot marker and
    // reopened the app (see `ENGINE264_NEXT`); this start is that reopen, before any event
    // loop exists, so the bundled 26.4.1 engine takes the process here. It never returns:
    // a 26.4.1 session ends the process, and the start after it is the launcher again. A
    // build without the library or its data falls through to the 26.3 game.
    if matches!(phase, Phase::Game)
        && std::fs::remove_file(private.join(ENGINE264_NEXT)).is_ok()
    {
        sunrise_client::ha_launcher::acknowledge_play(&private);
        if start_engine264(&home, &folder, &private) {
            std::process::exit(0); // never reached: the engine does not return
        }
        log::warn!("Horizon: the 26.4.1 engine is not in this build: starting 26.3 instead");
    }
    let (args, env) = command_line(&private);
    let ram_limit = ram_limit_mb();
    // SAFETY: no other thread of this program runs yet; the game reads these from its threads
    // afterwards.
    unsafe {
        std::env::set_var("HORIZON_HOME", &home);
        std::env::set_var("HORIZON_PRIVATE", &private);
        for (name, value) in &env {
            std::env::set_var(name, value);
        }
        // As Starling's Android app: no telemetry unless the test arguments ask, and no Discord
        // on a phone.
        for (name, value) in [
            ("HORIZON_TELEMETRY_URL", "off"),
            ("HORIZON_NO_DISCORD", "1"),
            ("HORIZON_MEMORY_LIMIT_MB", ram_limit.as_str()),
        ] {
            if std::env::var_os(name).is_none() && !value.is_empty() {
                std::env::set_var(name, value);
            }
        }
    }
    if let Err(e) = std::env::set_current_dir(&home) {
        eprintln!("Horizon: cannot enter {}: {e}", home.display());
    }
    // Before the game makes a sound: music from another app plays on beside it.
    if !horizon_gamecontroller::audio_session::play_beside_others() {
        eprintln!("Horizon: the audio session is not shared: other apps' sound will stop");
    }
    sunrise_client::ios::install();
    crate::ai_control::install_ios_hook();
    sunrise_protocol::install_system_srv_lookup(crate::dns::query_srv);
    sunrise_client::ios::set_args(args);
    // The engine's seal, the mods' instrumentation, the friends resolver and the diagnostics
    // are the game phase's (start_game): the launcher runs without them, as Android's does.
    let event_loop = match EventLoop::new() {
        Ok(event_loop) => event_loop,
        Err(e) => {
            eprintln!("Horizon: no event loop: {e}");
            return;
        }
    };
    let mut app = App {
        home,
        folder,
        private,
        handler: None,
        parked: None,
        phase,
        started: false,
        closing: false,
        autoplay_done: false,
        pending_game: false,
    };
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("Horizon: the event loop failed: {e}");
    }
}

/// What this start of the app runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Launcher,
    Game,
}

/// The event loop's handler.
struct App {
    /// The phase's home: the game folder for the launcher, the instance for the game.
    home: PathBuf,
    /// The game folder (Documents).
    folder: PathBuf,
    private: PathBuf,
    /// The launcher or game the start made, while it runs.
    handler: Option<Box<dyn ApplicationHandler>>,
    parked: Option<Box<dyn ApplicationHandler>>,
    phase: Phase,
    /// The first start happened (at the first `resumed`).
    started: bool,
    /// The launcher or game ended to hand over or start again, which takes a new process:
    /// the app closes once the notice that says so is answered.
    closing: bool,
    /// The Simulator's autoplay pressed Play already (HORIZON_LAUNCHER_AUTOPLAY).
    autoplay_done: bool,
    /// The game's start is deferred from the first `resumed` to the first `about_to_wait`: iOS
    /// gives a foreground app a wall-clock allowance (~19.5 s) to create its scene and ends it
    /// (SIGKILL, no log) when the main thread is still in the game's start — reading the compiled
    /// mod packages blocks it past that. The scene is active by `about_to_wait`, so the start runs
    /// there instead. Set once, consumed once.
    pending_game: bool,
}

impl App {
    /// The launcher's start at the first `resumed`: its own log, then the launcher it hands
    /// over to this loop.
    fn start_launcher(&mut self, event_loop: &ActiveEventLoop) {
        let (folder, private) = (self.folder.clone(), self.private.clone());
        // One log for the launcher and the game alike (`logs/latestlog`, set by
        // `capture_stderr`): the game's lines follow the launcher's in the same file.
        if self.parked.is_none() {
            sunrise_client::logging::init(&folder, "Launcher");
        }
        log::info!(
            "Horizon: iOS, launcher over game folder {}, private files {}",
            folder.display(),
            private.display()
        );
        on_game_stack(|| {
            sunrise_client::ha_launcher::run(folder);
        });
        let Some(mut launcher) = sunrise_client::ios::started_launcher() else {
            log::error!("Horizon: the launcher ended before it started");
            return;
        };
        on_game_stack(|| {
            launcher.new_events(event_loop, StartCause::Init);
            launcher.resumed(event_loop);
        });
        self.handler = Some(launcher);
        horizon_gamecontroller::pocket::ui(9, Some(&self.private));
    }

    /// Starling's start, as the desktop binary's `main` makes it, up to the game it hands over.
    fn start_game(&mut self, event_loop: &ActiveEventLoop) {
        sunrise_client::ha_launcher::preload::game_started();
        horizon_gamecontroller::pocket::ui(10, Some(&self.private));
        let (home, folder, private) =
            (self.home.clone(), self.folder.clone(), self.private.clone());
        let instance = home.clone();
        // The engine's seal, the mods' instrumentation and platform socket, before anything
        // registers: once a process.
        if let Err(error) = install_platform() {
            eprintln!("Horizon: {error}");
            return;
        }
        // Play with Friends' joining side: without it no invite code joins, and the title's
        // Friends button stays off. The desktop's program registers it too (horizon-official).
        if let Err(error) = sunrise_hooks::register(&sunrise_friends::game::HOOKS) {
            eprintln!("Horizon: Play with Friends did not register: {error}");
        }
        // What the launcher's settings ask of the game's run, as Android's start does.
        sunrise_client::ha_launcher::game_started(&folder);
        // Options > Diagnostics, as Android's: the session's checkpoints, from the start.
        if let Err(error) = sunrise_client::diagnostics::initialize(
            &private,
            serde_json::json!({"abi": std::env::consts::ARCH, "system": "ios"}),
        ) {
            eprintln!("Horizon: could not initialize diagnostics: {error}");
        }
        let game = on_game_stack(|| {
            sunrise_client::entry::set_after_log(move || {
                log::info!(
                    "Horizon: iOS, game folder {}, private files {}, arguments {:?}",
                    home.display(),
                    private.display(),
                    sunrise_client::ios::args()
                );
                // The Simulator's check of voice chat's calls into the system
                // (tools/ci/ios_simulator_smoke.sh sets this; no player's phone does).
                if std::env::var_os("HORIZON_VOICE_SELFTEST").is_some() {
                    for line in horizon_gamecontroller::voice::selftest() {
                        log::info!("Horizon voice self-test: {line}");
                    }
                }
                // Read from the app's bundle (`assets/`), as Android's from the APK.
                sunrise_client::preparer::put_shader_pack(&home);
                // The saved Microsoft sign-in renews while the game loads.
                sunrise_client::accounts::resume();
            });
            // The code mods are the ones this app was built with (iOS runs no code it did not
            // ship with), loaded as the desktop's mod host loads the ones beside its program.
            let (entries, native) = crate::built_mods::built();
            sunrise_client::entry::start(
                native,
                move |native, launch| sunrise_mod_host::load_code(entries, native, launch),
                sunrise_client::entry::prepare(),
            );
            sunrise_client::ios::started_game()
        });
        let Some(mut game) = game else {
            let why = sunrise_client::ios::take_failure()
                .unwrap_or_else(|| "the game ended before it started".to_owned());
            eprintln!("Horizon: the game did not start in this process: {why}");
            log::error!("Horizon: {why}");
            return;
        };
        // The game is on its way: the launch request is kept no longer, so a start that never
        // reaches the game falls back to the launcher instead of retrying the game. (`private`
        // moved into the start's log line above; the field holds the same folder.)
        sunrise_client::ha_launcher::acknowledge_play(&self.private);
        on_game_stack(|| {
            game.new_events(event_loop, StartCause::Init);
            game.resumed(event_loop);
        });
        self.handler = Some(game);
    }

    fn resume_parked(&mut self, event_loop: &ActiveEventLoop) {
        sunrise_client::ha_launcher::preload::discard();
        sunrise_threads::release_free_memory();
        sunrise_client::ha_launcher::clear_window();
        sunrise_client::ha_launcher::acknowledge_play(&self.private);
        // Do not start the performance recorder or register engine hooks twice.
        sunrise_client::ha_launcher::RETURNED.store(true, std::sync::atomic::Ordering::Release);
        self.phase = Phase::Game;
        horizon_gamecontroller::pocket::ui(10, Some(&self.private));
        self.handler = self.parked.take();
        horizon_gamecontroller::pocket::ui(8, Some(&self.private));
        if let Some(game) = self.handler.as_mut() {
            on_game_stack(|| game.resumed(event_loop));
        }
    }

    /// After each callback: a launcher or game that asked to end (Quit, the exit question),
    /// to start again, or to hand over (Play, the Launcher button) ends here, saving what
    /// it holds, as the desktop's does when its loop returns. Play starts the game in this
    /// process; returning to the same instance resumes the parked game.
    fn after_callback(&mut self, event_loop: &ActiveEventLoop) {
        // The Simulator's smoke check drives Play itself (nothing taps there): once the
        // launcher drew, press it, and the game's start is read too.
        if matches!(self.phase, Phase::Launcher)
            && !self.autoplay_done
            && self.handler.is_some()
            && std::env::var_os("HORIZON_LAUNCHER_AUTOPLAY").is_some()
            && self.launcher_drew()
        {
            self.autoplay_done = true;
            let _ = sunrise_client::ha_launcher::play(false);
        }
        let exit = winit::platform::ios::take_exit_request();
        let restart = sunrise_client::ios::take_restart();
        let play = sunrise_client::ios::take_play_request();
        let to_launcher =
            matches!(self.phase, Phase::Game) && sunrise_client::ha_launcher::launcher_next();
        if to_launcher {
            // Keep process-global hooks and the renderer alive. Only the title
            // may hand over; an open world first completes its normal save.
            sunrise_client::ha_launcher::consume_launcher(&self.private);
            horizon_gamecontroller::pocket::ui(7, Some(&self.private));
            self.parked = self.handler.take();
            if let Some(game) = self.parked.as_mut() {
                on_game_stack(|| game.suspended(event_loop));
            }
            self.phase = Phase::Launcher;
            self.start_launcher(event_loop);
            if self.handler.is_none() || winit::platform::ios::take_exit_request() {
                if let Some(mut launcher) = self.handler.take() {
                    on_game_stack(|| launcher.exiting(event_loop));
                }
                self.resume_parked(event_loop);
            }
            return;
        }
        if !exit && !restart && !play {
            return;
        }
        if let Some(mut handler) = self.handler.take() {
            on_game_stack(|| {
                handler.exiting(event_loop);
                drop(handler);
            });
        }
        let name = sunrise_client::APP_NAME;
        if matches!(self.phase, Phase::Game) {
            // The game ended as it meant to: its hooks hear it, the recording stops and the
            // session is marked clean.
            sunrise_client::ios::game_ended();
            sunrise_client::performance::stop();
            if !restart {
                sunrise_client::diagnostics::finish();
            }
        }
        if play {
            // Play in the launcher: the launcher is done (dropped above), and the game starts
            // now, in this process and on this loop. None of the game's once-a-process start
            // ran yet (that is start_game's), so unlike a restart this needs no new process.
            log::info!("Horizon: Play pressed: starting the game in this process");
            sunrise_client::ha_launcher::clear_window();
            sunrise_threads::release_free_memory();
            let choice = sunrise_client::ha_launcher::start_from_play(&self.private, &self.folder);
            let instance = match choice {
                sunrise_client::ha_launcher::Start::Game(instance) => instance,
                // Play wrote the launch request just now and nothing cleared it, so the choice
                // is the game's; if it ever is not, reopening retries it.
                sunrise_client::ha_launcher::Start::Launcher => {
                    self.play_reopen();
                    return;
                }
            };
            // The launcher's engine picker: 26.4.1 picked and the library in this build
            // hands over at the next start (the one-shot marker above, then the reopen this
            // start already uses for a game that cannot start here). That engine runs its
            // own process-long session from there; a parked 26.3 game does not survive the
            // switch (it saved on suspend, and iOS keeps one such run at a time here).
            if sunrise_client::ha_launcher::engine264_at_play(&self.folder)
                && engine264_library(&self.private).is_some()
            {
                let _ = std::fs::write(
                    self.private.join(ENGINE264_NEXT),
                    instance.display().to_string(),
                );
                self.play_reopen();
                return;
            }
            if self.parked.is_some() {
                if instance != self.home || sunrise_client::entry::waits_for_start(&instance) {
                    // Never repoint a running engine's workers at another save directory; and a
                    // mod turned on since the game started is not loaded in it.
                    self.play_reopen();
                    return;
                }
                self.resume_parked(event_loop);
                return;
            }
            self.home = instance;
            // As the start did for a game start: the game's folder is the current one, and the
            // game reads it from the environment. Standard error stays the launcher's
            // (Documents/logs): one log a process, which the smoke check reads.
            //
            // SAFETY: the launcher's threads are its log writer and a finished cleanup, which
            // hold absolute paths and read no environment; the game's threads start after this.
            if let Err(error) = std::env::set_current_dir(&self.home) {
                log::warn!("Horizon: cannot enter {}: {error}", self.home.display());
            }
            if self.home != self.folder {
                unsafe {
                    std::env::set_var("HORIZON_HOME", &self.home);
                }
            }
            self.phase = Phase::Game;
            self.start_game(event_loop);
            if self.handler.is_none() {
                // The game never made it: the launch request is still written (start_game
                // clears it once the game is on its way), so reopening retries the game.
                log::warn!("Horizon: the game did not start in this process: asking to reopen");
                self.play_reopen();
            }
        } else if restart {
            // The engine registers its mods and seals its tables once a process, so starting
            // again takes a new one, as Android's restart of its activity is. iOS starts no app
            // for another: the player opens it again, and the game goes on from what it left
            // for its next start (the world it was opening, game/starling/world_content.rs).
            // The next start is the game's, not the launcher's.
            sunrise_client::ha_launcher::restart_into_game();
            log::info!("Horizon: the game ended to start again: asking to reopen the app");
            log::logger().flush();
            let shown = horizon_gamecontroller::notice(
                &sunrise_client::lang::get_or("pocket.restart.title", "Open %s again")
                    .replace("%s", name),
                &sunrise_client::lang::get_or(
                    "pocket.restart.message",
                    "Your game is saved. %s has to start again to go on, and iOS lets no app \
                     open itself: tap OK, then open %s again.",
                )
                .replace("%s", name),
                &sunrise_client::lang::get_or("gui.ok", "OK"),
            );
            if !shown {
                std::process::exit(0);
            }
            self.closing = true;
        } else {
            // Quit Game: the game is over and saved, and iOS has no way for an app to ask to
            // be closed, so the process ends here. Without this the app stayed open on an
            // empty screen until it was swiped away.
            log::info!("Horizon: the game ended (Quit Game): closing the app");
            log::logger().flush();
            std::process::exit(0);
        }
    }

    /// The game could not start in this process: the notice that asks to open the app again,
    /// into the game the launch request still names.
    fn play_reopen(&mut self) {
        sunrise_client::ha_launcher::restart_into_game();
        let name = sunrise_client::APP_NAME;
        log::info!("Horizon: asking to reopen the app into the game");
        log::logger().flush();
        let shown = horizon_gamecontroller::notice(
            &sunrise_client::lang::get_or("pocket.play.title", "Starting the game"),
            &sunrise_client::lang::get_or(
                "pocket.play.message",
                "The launcher is done. %s has to start again to play, and iOS lets no app \
                 open itself: tap OK, then open %s again.",
            )
            .replace("%s", name),
            &sunrise_client::lang::get_or("gui.ok", "OK"),
        );
        if !shown {
            std::process::exit(0);
        }
        self.closing = true;
    }

    /// Whether the launcher drew its first frame (its own log says so): the autoplay's cue.
    fn launcher_drew(&self) -> bool {
        std::fs::read_to_string(self.folder.join("logs/latestlog"))
            .or_else(|_| std::fs::read_to_string(self.private.join("launcher/logs/latest.log")))
            .is_ok_and(|log| log.contains("Horizon: the launcher drew its first frame"))
    }

    /// `callback` with the launcher or game on its stack, then what it asked for.
    fn with_handler(
        &mut self,
        event_loop: &ActiveEventLoop,
        callback: impl FnOnce(&mut dyn ApplicationHandler),
    ) {
        if let Some(game) = self.handler.as_deref_mut() {
            on_game_stack(|| callback(game));
            self.after_callback(event_loop);
        }
    }

    /// Runs one event-loop callback with the launcher or game, catching a panic before it
    /// reaches winit's iOS scene methods (which are not wrapped in `catch_unwind`): a Rust panic
    /// crossing that Objective-C boundary aborts the process (SIGABRT), which is what crashed the
    /// app at start-up. The panic's message is already in `logs/latestlog` (the default hook
    /// writes it); here the handler is dropped, a notice says it stopped, and the app closes.
    fn guard(
        &mut self,
        event_loop: &ActiveEventLoop,
        callback: impl FnOnce(&mut App, &ActiveEventLoop),
    ) {
        if let Err(payload) = panic::catch_unwind(AssertUnwindSafe(|| callback(self, event_loop))) {
            self.crash(payload);
        }
    }

    /// What the app does once a callback panicked: the game is gone, so it is let go, the player
    /// is told, and the app closes (its next start opens a new process, as a restart does).
    fn crash(&mut self, payload: Box<dyn std::any::Any + Send>) {
        let message = if let Some(text) = payload.downcast_ref::<&str>() {
            (*text).to_owned()
        } else if let Some(text) = payload.downcast_ref::<String>() {
            text.clone()
        } else {
            "no message".to_owned()
        };
        log::error!("Horizon: the game panicked and cannot go on: {message}");
        log::logger().flush();
        crate::ai_control::on_app_panic();
        self.handler = None;
        let name = sunrise_client::APP_NAME;
        let shown = horizon_gamecontroller::notice(
            &sunrise_client::lang::get_or("pocket.crashed.title", "%s stopped").replace("%s", name),
            &sunrise_client::lang::get_or(
                "pocket.crashed.message",
                "The game ran into something it cannot recover from and has to close. Your game \
                 is saved; open %s again to go on. If it keeps happening, the log in the app's \
                 Documents/logs folder says what went wrong.",
            )
            .replace("%s", name),
            &sunrise_client::lang::get_or("gui.ok", "OK"),
        );
        if !shown {
            std::process::exit(0);
        }
        self.closing = true;
    }

    fn new_events_inner(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.with_handler(event_loop, |game| game.new_events(event_loop, cause));
    }

    fn resumed_inner(&mut self, event_loop: &ActiveEventLoop) {
        if !self.started {
            self.started = true;
            // A 120 Hz screen runs an app at 60 unless the app asks for more.
            if let Some(rate) = horizon_gamecontroller::request_high_frame_rate() {
                log::info!("Horizon: asked iOS for {rate} frames a second");
            }
            match self.phase {
                Phase::Game => {
                    // The scene must be created and active before the game's heavy start: iOS
                    // gives a foreground app ~19.5 s of wall clock to create its scene and ends it
                    // (SIGKILL, no log) when the main thread is still in the game's start — reading
                    // the compiled mod packages blocks it past that. `about_to_wait` runs once the
                    // scene is active, so the start goes there instead.
                    self.pending_game = true;
                }
                Phase::Launcher => self.start_launcher(event_loop),
            }
            self.after_callback(event_loop);
            return;
        }
        self.with_handler(event_loop, |game| game.resumed(event_loop));
    }

    fn user_event_inner(&mut self, event_loop: &ActiveEventLoop, event: ()) {
        self.with_handler(event_loop, |game| game.user_event(event_loop, event));
    }

    fn window_event_inner(
        &mut self,
        event_loop: &ActiveEventLoop,
        id: WindowId,
        event: WindowEvent,
    ) {
        self.with_handler(event_loop, |game| game.window_event(event_loop, id, event));
    }

    fn device_event_inner(
        &mut self,
        event_loop: &ActiveEventLoop,
        id: DeviceId,
        event: DeviceEvent,
    ) {
        self.with_handler(event_loop, |game| game.device_event(event_loop, id, event));
    }

    fn about_to_wait_inner(&mut self, event_loop: &ActiveEventLoop) {
        // Files other apps handed this one ("Open in", the share sheet): into the import inbox,
        // which the game installs from.
        for file in winit::platform::ios::take_opened_files() {
            sunrise_client::ios::put_in_inbox(&file.path);
        }
        // The scene is active now, so the deferred game start runs (see `pending_game`): its heavy
        // read of the compiled mod packages must not block the scene's creation on the main thread.
        if self.pending_game {
            self.pending_game = false;
            self.start_game(event_loop);
            if self.handler.is_none() {
                // The game never made it: ask to reopen into the game (the launch request the
                // launcher wrote is still there for the next start to find).
                log::warn!("Horizon: the game did not start in this process: asking to reopen");
                self.play_reopen();
            }
            self.after_callback(event_loop);
            return;
        }
        if self.closing {
            // The notice was answered: the app closes, and its next start goes on.
            if !horizon_gamecontroller::presenting() {
                std::process::exit(0);
            }
            event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(
                std::time::Instant::now() + std::time::Duration::from_millis(100),
            ));
            return;
        }
        self.with_handler(event_loop, |game| game.about_to_wait(event_loop));
    }

    fn suspended_inner(&mut self, event_loop: &ActiveEventLoop) {
        crate::ai_control::on_app_suspended();
        self.with_handler(event_loop, |game| game.suspended(event_loop));
    }

    fn exiting_inner(&mut self, event_loop: &ActiveEventLoop) {
        crate::ai_control::on_app_exit();
        if let Some(mut game) = self.parked.take() {
            on_game_stack(|| game.exiting(event_loop));
        }
        if let Some(mut game) = self.handler.take() {
            on_game_stack(|| game.exiting(event_loop));
        }
    }

    fn memory_warning_inner(&mut self, event_loop: &ActiveEventLoop) {
        log::warn!("Horizon: iOS is short of memory: freeing what the game does not use");
        sunrise_client::ha_launcher::preload::discard();
        sunrise_threads::release_free_memory();
        if let Some(game) = self.parked.as_mut() {
            on_game_stack(|| game.memory_warning(event_loop));
        }
        self.with_handler(event_loop, |game| game.memory_warning(event_loop));
    }
}

impl ApplicationHandler for App {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.guard(event_loop, |app, event_loop| {
            app.new_events_inner(event_loop, cause)
        });
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.guard(event_loop, App::resumed_inner);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: ()) {
        self.guard(event_loop, |app, event_loop| {
            app.user_event_inner(event_loop, event)
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.guard(event_loop, |app, event_loop| {
            app.window_event_inner(event_loop, id, event)
        });
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        self.guard(event_loop, |app, event_loop| {
            app.device_event_inner(event_loop, id, event)
        });
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.guard(event_loop, App::about_to_wait_inner);
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.guard(event_loop, App::suspended_inner);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.guard(event_loop, App::exiting_inner);
    }

    /// iOS is short of memory: the allocators give back every free page now, before iOS ends
    /// the app for what they keep.
    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        self.guard(event_loop, App::memory_warning_inner);
    }
}
