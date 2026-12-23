//! Window sizing and frame pacing of 26.3: `Window.calculateScale` and
//! `setGuiScale`, `MouseHandler`'s scaled positions, `FramerateLimitTracker`,
//! `FramerateLimiter`, the vsync present-mode choice and the fullscreen
//! request/state pair.

/// `Window.calculateScale`: the largest scale that leaves at least 320x240
/// GUI pixels, capped by `max_scale` (0 = automatic); an odd result is bumped
/// to even when unicode is enforced.
pub fn calculate_scale(framebuffer: [i32; 2], max_scale: i32, enforce_unicode: bool) -> i32 {
    let [width, height] = framebuffer;
    let mut scale = 1;
    while scale != max_scale
        && scale < width
        && scale < height
        && width / (scale + 1) >= 320
        && height / (scale + 1) >= 240
    {
        scale += 1;
    }
    if enforce_unicode && scale % 2 != 0 {
        scale += 1;
    }
    scale
}

/// `Window.setGuiScale`: the GUI-scaled size of a framebuffer.
pub fn gui_scaled_size(framebuffer: [i32; 2], gui_scale: i32) -> [i32; 2] {
    let scaled = |v: i32| (f64::from(v) / f64::from(gui_scale)).ceil() as i32;
    [scaled(framebuffer[0]), scaled(framebuffer[1])]
}

/// The GUI dimensions shared by screen layout and resize notifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSize {
    pub scale: u32,
    pub size: [u32; 2],
}

impl GuiSize {
    pub fn new(framebuffer: [u32; 2], max_scale: u32, enforce_unicode: bool) -> Self {
        let framebuffer = framebuffer.map(|v| v as i32);
        let scale = calculate_scale(framebuffer, max_scale as i32, enforce_unicode);
        Self {
            scale: scale as u32,
            size: gui_scaled_size(framebuffer, scale).map(|v| v as u32),
        }
    }
}

/// `MouseHandler.getScaledXPos`/`getScaledYPos`.
pub fn scaled_pos(pos: f64, gui_scaled: i32, screen: i32) -> f64 {
    pos * f64::from(gui_scaled) / f64::from(screen)
}

/// `InactivityFpsLimit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InactivityFpsLimit {
    Minimized,
    Afk,
}

/// `FramerateLimitTracker.FramerateThrottleReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThrottleReason {
    None,
    WindowIconified,
    LongAfk,
    ShortAfk,
    OutOfLevelMenu,
}

/// What `FramerateLimitTracker` looks at.
#[derive(Clone, Copy, Debug)]
pub struct FrameContext {
    pub inactivity: InactivityFpsLimit,
    pub iconified: bool,
    pub focused: bool,
    pub exclusive_fullscreen: bool,
    pub now_ms: i64,
    pub latest_input_ms: i64,
    pub has_level: bool,
    pub has_screen: bool,
    pub has_overlay: bool,
}

/// `getThrottleReason`.
pub fn throttle_reason(c: FrameContext) -> ThrottleReason {
    if !c.iconified && (c.focused || !c.exclusive_fullscreen) {
        if c.inactivity == InactivityFpsLimit::Afk {
            let afk = c.now_ms - c.latest_input_ms;
            if afk > 600_000 {
                return ThrottleReason::LongAfk;
            }
            if afk > 60_000 {
                return ThrottleReason::ShortAfk;
            }
        }
        if c.has_level || (!c.has_screen && !c.has_overlay) {
            ThrottleReason::None
        } else {
            ThrottleReason::OutOfLevelMenu
        }
    } else {
        ThrottleReason::WindowIconified
    }
}

/// `getFramerateLimit`.
pub fn framerate_limit(option_limit: i32, c: FrameContext) -> i32 {
    match throttle_reason(c) {
        ThrottleReason::None => option_limit,
        ThrottleReason::WindowIconified | ThrottleReason::LongAfk => 10,
        ThrottleReason::ShortAfk => option_limit.min(30),
        ThrottleReason::OutOfLevelMenu => 60,
    }
}

/// `isHeavilyThrottled`.
pub fn heavily_throttled(reason: ThrottleReason) -> bool {
    matches!(
        reason,
        ThrottleReason::WindowIconified | ThrottleReason::LongAfk
    )
}

/// Present modes the renderer can choose between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentMode {
    Fifo,
    Mailbox,
    Immediate,
}

/// `GpuSurface.PresentMode.getSupportedVsyncMode`: vsync means Fifo only,
/// otherwise the first of Immediate, Mailbox, Fifo that is supported.
pub fn vsync_present_mode(supported: &[PresentMode], vsync: bool) -> Option<PresentMode> {
    let preferred: &[PresentMode] = if vsync {
        &[PresentMode::Fifo]
    } else {
        &[
            PresentMode::Immediate,
            PresentMode::Mailbox,
            PresentMode::Fifo,
        ]
    };
    preferred.iter().copied().find(|m| supported.contains(m))
}

/// The present mode for the VSync option and Horizon's present-mode setting
/// (`None` for Auto). VSync on always means Fifo, in a window and in
/// fullscreen alike, as in vanilla; the setting chooses only while VSync is
/// off, when the surface supports it, and otherwise vanilla's choice applies.
pub fn chosen_present_mode(
    supported: &[PresentMode],
    vsync: bool,
    setting: Option<PresentMode>,
) -> Option<PresentMode> {
    setting
        .filter(|m| !vsync && supported.contains(m))
        .or_else(|| vsync_present_mode(supported, vsync))
}

/// `FramerateLimiter.limitDisplayFPS` with an injectable clock so the sleep
/// and spin decisions are testable.
#[derive(Clone, Debug)]
pub struct FramerateLimiter {
    last_frame_time: i64,
    average_overshoot_ns: i64,
    last_framerate_limit: i32,
}

/// Time source of the limiter.
pub trait LimiterClock {
    fn nanos(&mut self) -> i64;
    /// `LockSupport.parkNanos`.
    fn park(&mut self, nanos: i64);
    /// `Thread.onSpinWait`.
    fn spin(&mut self);
    /// `Thread.interrupted`: an interrupted limiter skips that sleep.
    fn interrupted(&mut self) -> bool {
        false
    }
}

/// The real clock: `System.nanoTime` from a fixed origin, sleeping for
/// `LockSupport.parkNanos` and a CPU spin hint for `Thread.onSpinWait`.
#[derive(Clone, Copy, Debug)]
pub struct SystemClock {
    origin: std::time::Instant,
}
impl Default for SystemClock {
    fn default() -> Self {
        Self {
            origin: std::time::Instant::now(),
        }
    }
}
impl LimiterClock for SystemClock {
    fn nanos(&mut self) -> i64 {
        i64::try_from(self.origin.elapsed().as_nanos()).unwrap_or(i64::MAX)
    }
    fn park(&mut self, nanos: i64) {
        let end = self.nanos().saturating_add(nanos);
        park_in_steps(
            end,
            || self.nanos(),
            |step| {
                std::thread::sleep(std::time::Duration::from_nanos(step as u64));
            },
        );
    }
    fn spin(&mut self) {
        std::hint::spin_loop();
    }
}

/// The longest single sleep of [`SystemClock::park`].
const PARK_STEP_NS: i64 = 1_000_000;

/// Sleeps until `now()` reaches `end`, at most [`PARK_STEP_NS`] at a time. macOS lets
/// a sleep run late by a share of its length (timer coalescing: 1.8-3.5 ms on a 14 ms
/// sleep, 0.25 ms on 1 ms), more than the limiter's overshoot margin can learn (capped
/// at 2 ms): a 60 FPS cap gave frames of 17-20 ms. Short steps keep the lateness to
/// the last step's.
fn park_in_steps(end: i64, mut now: impl FnMut() -> i64, mut sleep: impl FnMut(i64)) {
    loop {
        let left = end - now();
        if left <= 0 {
            return;
        }
        sleep(left.min(PARK_STEP_NS));
    }
}

/// The real clock without busy waiting: where vanilla spins on
/// `Thread.onSpinWait` for the last half millisecond, this sleeps in short
/// steps, so a capped frame rate leaves the core idle.
#[derive(Clone, Copy, Debug, Default)]
pub struct SleepingClock(pub SystemClock);
impl LimiterClock for SleepingClock {
    fn nanos(&mut self) -> i64 {
        self.0.nanos()
    }
    fn park(&mut self, nanos: i64) {
        self.0.park(nanos);
    }
    fn spin(&mut self) {
        std::thread::sleep(std::time::Duration::from_micros(50));
    }
}

/// How long after a frame's swapchain image was handed over the next frame may start, on
/// a display that only presents on its refreshes (iOS: there is no way to present without
/// VSync): none when the display alone paces the frames.
///
/// A limiter with a clock of its own and the display's refreshes beat against each other.
/// A cap of 60 on a 60 Hz screen wakes up every 16.67 ms, and whenever that is a moment
/// after a refresh the frame waits for the next one: every frame takes two refreshes, 30
/// frames a second, for as long as the two stay in step (which they do, each frame's wait
/// starting from the last one's). So here the display is the clock: a cap at or above the
/// refresh rate waits for nothing, and a lower one is the nearest whole number of
/// refreshes per frame, the wait ending half a refresh before the one the frame is for.
pub fn display_paced_wait(framerate_limit: i32, refresh_hz: f64) -> Option<std::time::Duration> {
    if !(1..260).contains(&framerate_limit) || refresh_hz < 1.0 {
        return None;
    }
    let refreshes = (refresh_hz / f64::from(framerate_limit)).round();
    (refreshes >= 2.0).then(|| std::time::Duration::from_secs_f64((refreshes - 0.5) / refresh_hz))
}

/// Starling: the refresh rate to ask an iPhone's screen for, `max` being its highest, so the
/// screen itself paces the frame cap wherever it can. A ProMotion screen refreshes at the rate
/// an app asks for, and the swapchain then hands out an image a refresh: the cap is held with
/// no timer of the game's beside it. Waiting on a timer at 120 Hz instead (`display_paced_wait`)
/// left a frame only a quarter of the cap's time to be drawn before its refresh: a cap of 60
/// showed 50 to 58 (the owner's iPhone, 1.1.2's tests). With frame generation, twice the cap:
/// two frames are shown for each one drawn. Never below 60, every iPhone's own rate: a screen
/// without ProMotion runs at 60 whatever is asked, so a lower cap is paced by the timer from 60
/// (`display_paced_wait`, a whole number of refreshes a frame). "Unlimited", a cap at or above
/// the highest rate, and no rate known: the highest.
pub fn display_rate_for(framerate_limit: i32, frame_generation: bool, max: f64) -> f64 {
    if !(1..260).contains(&framerate_limit) || max < 1.0 {
        return max;
    }
    let shown = f64::from(framerate_limit) * if frame_generation { 2.0 } else { 1.0 };
    shown.clamp(60.0_f64.min(max), max)
}

/// `Minecraft.runTick`'s frame-limiter step: only limits below 260
/// (the "unlimited" setting) pace frames.
pub fn end_frame(
    limiter: &mut FramerateLimiter,
    framerate_limit: i32,
    clock: &mut impl LimiterClock,
) {
    if framerate_limit < 260 {
        limiter.limit_display_fps(framerate_limit, clock);
    }
}

/// [`end_frame`] on a fixed grid of frame slots ([`FramerateLimiter::limit_on_grid`]):
/// Horizon's Efficient pacing.
pub fn end_frame_on_grid(
    limiter: &mut FramerateLimiter,
    framerate_limit: i32,
    clock: &mut impl LimiterClock,
) {
    if framerate_limit < 260 {
        limiter.limit_on_grid(framerate_limit, clock);
    }
}

/// Starling: which way an iPhone holds a frame cap that is half its screen's highest rate (a cap
/// of 60 on a 120 Hz screen): [`CapPacing`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CapMode {
    /// The screen asked for the cap's own rate ([`display_rate_for`]): it hands out an image a
    /// refresh, and nothing of the game's waits beside it.
    #[default]
    Screen,
    /// The screen at its highest rate, frames paced by a timer to every other refresh
    /// ([`display_paced_wait`]), as 1.1.1 did.
    Timer,
}

/// No frame counts for this long once a world, a dimension or a pack begins (chunks load, a pack's
/// programs are made).
pub const CAP_WARMUP: std::time::Duration = std::time::Duration::from_secs(10);
/// Nor for this long once a screen over the world closes, the game goes on after a pause, the app
/// comes back to the front, or the way changes.
pub const CAP_SETTLE: std::time::Duration = std::time::Duration::from_secs(1);
/// A choice is made on the frames of this last while.
pub const CAP_WINDOW: std::time::Duration = std::time::Duration::from_secs(3);
/// At the cap's rate, frames miss it once one in five takes more than one and a half refreshes:
/// the screen showed it a refresh late. One hitch (a chunk being made) is not one in five.
pub const CAP_MISS_SHARE: f64 = 0.2;
/// At the timer's, frames are light enough to try the screen's way again once nine in ten took no
/// more than a quarter of the cap's time to get their image: so light that it does not miss.
pub const CAP_LIGHT_SHARE: f64 = 0.25;
/// And not before this long on the timer's way.
pub const CAP_DWELL: std::time::Duration = std::time::Duration::from_secs(15);

/// A frame [`CapPacing`] counted.
#[derive(Clone, Copy, Debug)]
struct PacedFrame {
    at: std::time::Instant,
    /// From the last frame's image to this one's.
    interval: std::time::Duration,
    /// From the frame's start (the end of the last one's wait) to its image: the game's own work,
    /// and the wait for an image while the graphics chip still has the earlier ones.
    busy: std::time::Duration,
}

/// Starling: how an iPhone holds a frame cap of half its screen's highest rate (60 on a 120 Hz
/// screen). Two ways, each right for some frames:
/// - [`CapMode::Screen`]: the screen at the cap's own rate. Exact while frames fit a refresh (the
///   timer's way showed 50 to 58 at a cap of 60 on the owner's iPhone). But iOS then gives the
///   graphics chip only the speed that rate needs, and frames that come close start to miss: each
///   miss waits a whole refresh. With BSL, 60 became 40 (1.1.2).
/// - [`CapMode::Timer`]: the screen at its highest rate, frames paced by a timer. A miss costs half
///   as much and the chip keeps its speed: BSL held 60 at a cap of 60 (1.1.1), and 60 to 70 at a
///   cap of 120 (1.1.2).
///
/// A cap and pack begins with the screen's way and turns to the timer's once its frames miss
/// ([`CAP_MISS_SHARE`] of [`CAP_WINDOW`]); only frames of a world in play count, and none for a
/// while after it begins ([`CAP_WARMUP`], [`CAP_SETTLE`]). The timer's way tries the screen's again
/// only once in a session, when frames are so light that it does not miss ([`CAP_LIGHT_SHARE`],
/// after [`CAP_DWELL`]); if it misses all the same, the timer's way stays. So a way changes seldom
/// and not back and forth. The caps and packs on the timer's way are kept between starts
/// ([`CapPacing::learned`]): with BSL the game begins on it, and nothing changes in play.
#[derive(Debug, Default)]
pub struct CapPacing {
    mode: CapMode,
    /// The screen's way missed this many times for this cap and pack this session.
    misses: u32,
    /// The cap and pack (`""`: none) it is deciding for.
    context: Option<(i32, String)>,
    /// What the other caps and packs ended on this session (or begin on, from the last).
    learned: std::collections::BTreeMap<(i32, String), (CapMode, u32)>,
    /// The world and dimension: another one begins the warm-up again.
    scene: Option<u64>,
    /// No frame counts before this.
    counts_from: Option<std::time::Instant>,
    /// The last frame was a world in play.
    was_counting: bool,
    frames: std::collections::VecDeque<PacedFrame>,
    last_image: Option<std::time::Instant>,
    started: Option<std::time::Instant>,
    /// When this way began.
    since: Option<std::time::Instant>,
}

impl CapPacing {
    /// Whether it decides for `cap`: half the screen's `highest` rate (the timer then holds it
    /// exactly, a frame every other refresh), from 60 up, with no frame generation (which presents
    /// its own frames). Every other cap is paced as before.
    pub fn applies(cap: i32, frame_generation: bool, highest: f64) -> bool {
        !frame_generation
            && (60..260).contains(&cap)
            && (highest / f64::from(cap) - 2.0).abs() < 0.05
    }

    pub fn mode(&self) -> CapMode {
        self.mode
    }

    /// The rate to ask the screen for.
    pub fn rate(&self, cap: i32, frame_generation: bool, highest: f64) -> f64 {
        if Self::applies(cap, frame_generation, highest) && self.mode == CapMode::Timer {
            highest
        } else {
            display_rate_for(cap, frame_generation, highest)
        }
    }

    /// The cap and pack (`""`: none) of this frame: another one takes up the way it ended on, or
    /// the screen's, and waits out a warm-up (a new pack's programs are being made).
    pub fn context(&mut self, cap: i32, pack: &str, at: std::time::Instant) {
        if self
            .context
            .as_ref()
            .is_some_and(|(c, p)| *c == cap && p == pack)
        {
            return;
        }
        if let Some(old) = self.context.take() {
            self.learned.insert(old, (self.mode, self.misses));
        }
        let key = (cap, pack.to_owned());
        let (mode, misses) = self
            .learned
            .get(&key)
            .copied()
            .unwrap_or((CapMode::Screen, 0));
        (self.mode, self.misses) = (mode, misses);
        self.context = Some(key);
        self.since = Some(at);
        self.frames.clear();
        self.counts_from = Some(at + CAP_WARMUP);
    }

    /// The frame starts: its wait is over.
    pub fn started(&mut self, at: std::time::Instant) {
        self.started = Some(at);
    }

    /// A frame was handed its image at `acquired`: `counting` when it is of a world in play (no
    /// screen over it, not paused, the app in front), `scene` its world and dimension. The way to
    /// pace from here when it changes.
    pub fn frame(
        &mut self,
        acquired: std::time::Instant,
        counting: bool,
        scene: u64,
    ) -> Option<CapMode> {
        let before = self.mode;
        let interval = self
            .last_image
            .replace(acquired)
            .map(|at| acquired.saturating_duration_since(at));
        let busy = self
            .started
            .map(|at| acquired.saturating_duration_since(at));
        if self.scene != Some(scene) {
            self.scene = Some(scene);
            self.counts_from = Some(acquired + CAP_WARMUP);
            self.frames.clear();
        }
        if !counting {
            self.was_counting = false;
            self.frames.clear();
            return None;
        }
        if !self.was_counting {
            self.was_counting = true;
            let settled = acquired + CAP_SETTLE;
            self.counts_from = Some(self.counts_from.map_or(settled, |from| from.max(settled)));
        }
        // Tried once this session and missed all the same: the timer's way stays.
        if self.counts_from.is_some_and(|from| acquired < from)
            || (self.mode == CapMode::Timer && self.misses >= 2)
        {
            return None;
        }
        let (Some(interval), Some(busy), Some((cap, _))) = (interval, busy, &self.context) else {
            return None;
        };
        let refresh = std::time::Duration::from_secs_f64(1.0 / f64::from(*cap));
        self.frames.push_back(PacedFrame {
            at: acquired,
            interval,
            busy,
        });
        while self
            .frames
            .front()
            .is_some_and(|f| acquired.saturating_duration_since(f.at) > CAP_WINDOW)
        {
            self.frames.pop_front();
        }
        let span = self.frames.front().map_or(std::time::Duration::ZERO, |f| {
            acquired.saturating_duration_since(f.at)
        });
        if span < CAP_WINDOW.mul_f64(0.9) {
            return None;
        }
        match self.mode {
            CapMode::Screen => {
                let late = refresh.mul_f64(1.5);
                let missed = self.frames.iter().filter(|f| f.interval > late).count();
                if missed as f64 >= CAP_MISS_SHARE * self.frames.len() as f64 {
                    self.misses = self.misses.saturating_add(1);
                    self.turn(CapMode::Timer, acquired);
                }
            }
            CapMode::Timer => {
                let dwelt = self
                    .since
                    .is_none_or(|since| acquired.saturating_duration_since(since) >= CAP_DWELL);
                let mut busy: Vec<std::time::Duration> =
                    self.frames.iter().map(|f| f.busy).collect();
                busy.sort_unstable();
                let ninth = busy[(busy.len() * 9 / 10).min(busy.len() - 1)];
                if dwelt && ninth <= refresh.mul_f64(CAP_LIGHT_SHARE) {
                    self.turn(CapMode::Screen, acquired);
                }
            }
        }
        (self.mode != before).then_some(self.mode)
    }

    fn turn(&mut self, mode: CapMode, at: std::time::Instant) {
        self.mode = mode;
        self.since = Some(at);
        self.frames.clear();
        self.counts_from = Some(at + CAP_SETTLE);
    }

    /// The caps and packs on the timer's way, to keep between starts: a line each,
    /// `cap<TAB>pack`.
    pub fn learned(&self) -> String {
        let mut all = self.learned.clone();
        if let Some(key) = &self.context {
            all.insert(key.clone(), (self.mode, self.misses));
        }
        all.iter()
            .filter(|(_, (mode, _))| *mode == CapMode::Timer)
            .map(|((cap, pack), _)| format!("{cap}\t{pack}\n"))
            .collect()
    }

    /// Begins with what [`learned`](Self::learned) kept: each on the timer's way, with its one try
    /// of the screen's for this session still to come. A line it does not read is left out.
    pub fn from_learned(text: &str) -> Self {
        let mut pacing = Self::default();
        for line in text.lines() {
            let Some((cap, pack)) = line.trim_end_matches('\r').split_once('\t') else {
                continue;
            };
            let Ok(cap) = cap.parse::<i32>() else {
                continue;
            };
            pacing
                .learned
                .insert((cap, pack.to_owned()), (CapMode::Timer, 1));
        }
        pacing
    }
}

#[cfg(test)]
mod cap_pacing {
    use super::{CapMode, CapPacing, display_rate_for};
    use std::time::{Duration, Instant};

    /// A game at a cap of 60 on a 120 Hz screen, its frames handed their images.
    struct Run {
        pacing: CapPacing,
        start: Instant,
        ms: f64,
        /// The world and dimension in play.
        scene: u64,
    }
    impl Run {
        fn new(pacing: CapPacing, pack: &str) -> Self {
            let start = Instant::now();
            let mut run = Self {
                pacing,
                start,
                ms: 0.0,
                scene: 1,
            };
            run.pacing.context(60, pack, start);
            run
        }
        fn at(&self, ms: f64) -> Instant {
            self.start + Duration::from_secs_f64(ms / 1000.0)
        }
        /// `seconds` of frames `intervals` ms apart in turn, each `busy` ms from its start to its
        /// image, of a world in play or not: when the way changed (seconds from the start).
        fn play(
            &mut self,
            seconds: f64,
            intervals: &[f64],
            busy: f64,
            counting: bool,
        ) -> Vec<(f64, CapMode)> {
            let end = self.ms + seconds * 1000.0;
            let mut turns = Vec::new();
            let mut i = 0;
            while self.ms < end {
                self.ms += intervals[i % intervals.len()];
                i += 1;
                let started = self.at(self.ms - busy);
                self.pacing.started(started);
                if let Some(mode) = self.pacing.frame(self.at(self.ms), counting, self.scene) {
                    turns.push((self.ms / 1000.0, mode));
                }
            }
            turns
        }
    }
    const FIT: [f64; 1] = [1000.0 / 60.0];
    /// BSL on the owner's iPhone at the cap's rate: every other frame a refresh late, 40 a second.
    const MISSING: [f64; 2] = [1000.0 / 60.0, 2000.0 / 60.0];

    #[test]
    fn it_decides_only_for_a_cap_of_half_the_screens_highest_rate() {
        assert!(CapPacing::applies(60, false, 120.0));
        assert!(CapPacing::applies(60, false, 120.000_3));
        assert!(!CapPacing::applies(60, true, 120.0), "frame generation");
        assert!(!CapPacing::applies(60, false, 60.0), "a screen of 60");
        for cap in [30, 40, 50, 70, 80, 90, 120, 260, 0] {
            assert!(!CapPacing::applies(cap, false, 120.0), "{cap}");
        }
        // Where it does not decide, the screen is asked for what it was before, whatever it learned.
        let mut timer = CapPacing::from_learned("60\t\n");
        timer.context(60, "", Instant::now());
        assert_eq!(timer.mode(), CapMode::Timer);
        assert_eq!(timer.rate(60, false, 120.0), 120.0);
        for (cap, generated, highest) in [(60, true, 120.0), (80, false, 120.0), (30, false, 120.0)]
        {
            assert_eq!(
                timer.rate(cap, generated, highest),
                display_rate_for(cap, generated, highest)
            );
        }
    }

    #[test]
    fn frames_that_fit_keep_the_screen_at_the_caps_rate() {
        let mut run = Run::new(CapPacing::default(), "");
        assert_eq!(run.play(120.0, &FIT, 5.0, true), []);
        assert_eq!(run.pacing.mode(), CapMode::Screen);
        assert_eq!(run.pacing.rate(60, false, 120.0), 60.0);
    }

    #[test]
    fn frames_that_miss_turn_to_the_timer_once_warmed_up_and_seen_for_a_while() {
        let mut run = Run::new(CapPacing::default(), "BSL_v8.2.09.zip");
        let turns = run.play(60.0, &MISSING, 15.0, true);
        assert_eq!(turns.len(), 1, "{turns:?}");
        let (when, mode) = turns[0];
        assert_eq!(mode, CapMode::Timer);
        // The warm-up (10 s), then most of the window (2.7 s).
        assert!((12.6..13.2).contains(&when), "{when}");
        assert_eq!(run.pacing.rate(60, false, 120.0), 120.0);
        // Heavy frames at the timer's way: it stays, however long.
        assert_eq!(run.play(600.0, &FIT, 14.0, true), []);
    }

    #[test]
    fn a_hitch_a_menu_or_a_new_world_is_no_miss() {
        let mut run = Run::new(CapPacing::default(), "");
        // One frame of 300 ms every two seconds (a chunk being made).
        let mut hitches = vec![1000.0 / 60.0; 119];
        hitches.push(300.0);
        assert_eq!(run.play(60.0, &hitches, 5.0, true), []);
        // Missing frames behind a screen or a pause count for nothing.
        assert_eq!(run.play(30.0, &MISSING, 15.0, false), []);
        // Back in play: a second to settle, then they count.
        let turns = run.play(10.0, &MISSING, 15.0, true);
        assert_eq!(turns.len(), 1, "{turns:?}");
        assert!((93.5..94.5).contains(&turns[0].0), "{turns:?}");
        // A new world or dimension waits out the warm-up again.
        let mut fresh = Run::new(CapPacing::default(), "");
        assert_eq!(fresh.play(20.0, &FIT, 5.0, true), []);
        fresh.scene = 2;
        let turns = fresh.play(20.0, &MISSING, 15.0, true);
        assert_eq!(turns.len(), 1, "{turns:?}");
        assert_eq!(turns[0].1, CapMode::Timer);
        assert!(turns[0].0 >= 20.0 + 10.0 + 2.6, "{turns:?}");
    }

    #[test]
    fn the_screens_way_is_tried_again_once_for_very_light_frames_and_not_after_it_misses() {
        let mut run = Run::new(CapPacing::default(), "");
        let first = run.play(20.0, &MISSING, 15.0, true);
        assert_eq!(first.len(), 1, "{first:?}");
        // Light frames, but not so light: the timer's way stays.
        assert_eq!(run.play(60.0, &FIT, 6.0, true), []);
        // Very light frames: the screen's way again, once they fill the window.
        let back = run.play(30.0, &FIT, 3.0, true);
        assert_eq!(back.len(), 1, "{back:?}");
        assert_eq!(back[0].1, CapMode::Screen);
        assert!((82.6..84.0).contains(&back[0].0), "{back:?}");
        // It misses all the same: the timer's way, and it stays for the session.
        let again = run.play(10.0, &MISSING, 15.0, true);
        assert_eq!(again.len(), 1, "{again:?}");
        assert_eq!(again[0].1, CapMode::Timer);
        assert_eq!(run.play(1200.0, &FIT, 1.0, true), []);
        // Not too soon either: a timer's way just turned to waits out its dwell.
        let mut soon = Run::new(CapPacing::default(), "");
        let turned = soon.play(20.0, &MISSING, 15.0, true)[0].0;
        let back = soon.play(30.0, &FIT, 1.0, true);
        assert_eq!(back.len(), 1, "{back:?}");
        assert!(back[0].0 - turned >= 15.0, "{turned} {back:?}");
    }

    #[test]
    fn each_cap_and_pack_keeps_its_own_way_and_it_is_kept_between_starts() {
        let mut run = Run::new(CapPacing::default(), "BSL_v8.2.09.zip");
        run.play(20.0, &MISSING, 15.0, true);
        assert_eq!(run.pacing.mode(), CapMode::Timer);
        // No pack: the screen's way, its own.
        let now = run.at(run.ms);
        run.pacing.context(60, "", now);
        assert_eq!(run.pacing.mode(), CapMode::Screen);
        // BSL again: the timer's at once.
        run.pacing.context(60, "BSL_v8.2.09.zip", now);
        assert_eq!(run.pacing.mode(), CapMode::Timer);
        // Kept, and read back at the next start: BSL begins on the timer's way.
        let kept = run.pacing.learned();
        assert_eq!(kept, "60\tBSL_v8.2.09.zip\n");
        let mut next = CapPacing::from_learned(&format!("not a line\nx\ty\n{kept}"));
        next.context(60, "BSL_v8.2.09.zip", Instant::now());
        assert_eq!(next.mode(), CapMode::Timer);
        assert_eq!(next.rate(60, false, 120.0), 120.0);
        next.context(60, "", Instant::now());
        assert_eq!(next.mode(), CapMode::Screen);
        // A file written on Windows reads too.
        let mut crlf = CapPacing::from_learned("60\tPack\r\n");
        crlf.context(60, "Pack", Instant::now());
        assert_eq!(crlf.mode(), CapMode::Timer);
        // What begins on the timer's way still has its one try of the screen's this session.
        let mut started = Run::new(CapPacing::from_learned("60\tPack\n"), "Pack");
        let back = started.play(40.0, &FIT, 2.0, true);
        assert_eq!(back.len(), 1, "{back:?}");
        assert_eq!(back[0].1, CapMode::Screen);
    }
}

#[cfg(test)]
mod display_pacing {
    use super::display_paced_wait;
    use std::time::Duration;

    #[test]
    fn the_display_paces_a_cap_it_can_show_and_a_lower_one_waits_short_of_its_refresh() {
        // At or above the refresh rate, and "unlimited": the display alone.
        let alone = [
            (60, 60.0),
            (120, 60.0),
            (120, 120.0),
            (260, 120.0),
            (250, 60.0),
        ];
        for (limit, refresh) in alone {
            assert_eq!(
                display_paced_wait(limit, refresh),
                None,
                "{limit} at {refresh}"
            );
        }
        // Nearer one refresh a frame than two: the display alone.
        assert_eq!(display_paced_wait(90, 120.0), None);
        // Lower: so many refreshes a frame, less half of one.
        let ms = |limit, refresh| {
            let wait: Option<Duration> = display_paced_wait(limit, refresh);
            wait.map(|wait| (wait.as_secs_f64() * 1e5).round() / 100.0)
        };
        assert_eq!(ms(60, 120.0), Some(12.5));
        assert_eq!(ms(30, 60.0), Some(25.0));
        assert_eq!(ms(30, 120.0), Some(29.17));
        assert_eq!(ms(10, 60.0), Some(91.67));
        // Nothing to divide by.
        assert_eq!(display_paced_wait(0, 60.0), None);
        assert_eq!(display_paced_wait(60, 0.0), None);
    }

    #[test]
    fn the_screen_is_asked_for_the_caps_rate_and_then_paces_it_alone() {
        use super::display_rate_for;
        // A cap from 60 to below the screen's highest rate: that rate, which then needs no
        // wait.
        for cap in [60, 80, 90] {
            let rate = display_rate_for(cap, false, 120.0);
            assert_eq!(rate, f64::from(cap));
            assert_eq!(display_paced_wait(cap, rate), None, "{cap}");
        }
        // Below 60, 60: the timer holds the cap to whole refreshes of it.
        let ms = |cap| {
            let wait: Option<Duration> = display_paced_wait(cap, 60.0);
            wait.map(|wait| (wait.as_secs_f64() * 1e5).round() / 100.0)
        };
        for (cap, wait) in [(30, 25.0), (20, 41.67)] {
            assert_eq!(display_rate_for(cap, false, 120.0), 60.0);
            assert_eq!(ms(cap), Some(wait), "{cap}");
        }
        // A screen of 60 alone is never asked for less.
        assert_eq!(display_rate_for(30, false, 60.0), 60.0);
        // Two frames shown for each drawn with frame generation, up to the highest.
        assert_eq!(display_rate_for(60, true, 120.0), 120.0);
        assert_eq!(display_rate_for(40, true, 120.0), 80.0);
        assert_eq!(display_rate_for(90, true, 120.0), 120.0);
        assert_eq!(display_rate_for(20, true, 120.0), 60.0);
        // Unlimited, at or above the highest, and nothing known: the highest.
        assert_eq!(display_rate_for(260, false, 120.0), 120.0);
        assert_eq!(display_rate_for(120, false, 60.0), 60.0);
        assert_eq!(display_rate_for(0, false, 120.0), 120.0);
        assert_eq!(display_rate_for(60, false, 0.0), 0.0);
    }
}

impl FramerateLimiter {
    pub fn new(now_ns: i64) -> Self {
        Self::with_state(now_ns, 0, 0)
    }
    /// The limiter's static state: `lastFrameTime`, `averageOvershootNs`
    /// and `lastFramerateLimit`.
    pub fn with_state(
        last_frame_time: i64,
        average_overshoot_ns: i64,
        last_framerate_limit: i32,
    ) -> Self {
        Self {
            last_frame_time,
            average_overshoot_ns,
            last_framerate_limit,
        }
    }
    pub fn average_overshoot_ns(&self) -> i64 {
        self.average_overshoot_ns
    }
    pub fn last_framerate_limit(&self) -> i32 {
        self.last_framerate_limit
    }
    pub fn limit_display_fps(&mut self, framerate_limit: i32, clock: &mut impl LimiterClock) {
        let target_time_per_frame = 1_000_000_000 / i64::from(framerate_limit);
        let target_time_ns = self.last_frame_time + target_time_per_frame;
        if framerate_limit != self.last_framerate_limit {
            self.average_overshoot_ns = 0;
            self.last_framerate_limit = framerate_limit;
        }
        self.wait_until(target_time_ns, clock);
        self.last_frame_time = clock.nanos();
    }
    /// Horizon's Efficient pacing: [`Self::limit_display_fps`]'s wait, but each frame's
    /// slot starts where the last one's ended (its deadline), not when the thread woke
    /// up. Vanilla's way adds every late wake-up to the frame (on the Mac, 50 us sleeps
    /// running 0.2 ms late made a 144 FPS cap 139); on a fixed grid the cap holds on
    /// average. A frame that ends past its slot, or wakes up more than half a frame
    /// late, starts the grid again from now: no frame is rushed out to catch up.
    pub fn limit_on_grid(&mut self, framerate_limit: i32, clock: &mut impl LimiterClock) {
        let period = 1_000_000_000 / i64::from(framerate_limit);
        if framerate_limit != self.last_framerate_limit {
            self.average_overshoot_ns = 0;
            self.last_framerate_limit = framerate_limit;
        }
        let deadline = self.last_frame_time + period;
        if clock.nanos() >= deadline {
            self.last_frame_time = clock.nanos();
            return;
        }
        self.wait_until(deadline, clock);
        let woke = clock.nanos();
        self.last_frame_time = if woke - deadline > period / 2 {
            woke
        } else {
            deadline
        };
    }
    /// `limitDisplayFPS`'s wait: sleep to within the learned overshoot and half a
    /// millisecond of `target_time_ns`, then spin.
    fn wait_until(&mut self, target_time_ns: i64, clock: &mut impl LimiterClock) {
        loop {
            let remaining = target_time_ns - clock.nanos();
            if remaining <= 0 {
                break;
            }
            if remaining > self.average_overshoot_ns + 500_000 {
                let sleep_start = clock.nanos();
                let expected = remaining - self.average_overshoot_ns - 500_000;
                if !clock.interrupted() {
                    clock.park(expected);
                    let duration = clock.nanos() - sleep_start;
                    let overshoot = duration - expected;
                    if overshoot > 0 && overshoot < 25_000_000 {
                        self.average_overshoot_ns = (0.1 * overshoot as f64
                            + 0.9 * self.average_overshoot_ns as f64)
                            as i64;
                        self.average_overshoot_ns = self.average_overshoot_ns.min(2_000_000);
                    }
                }
            } else {
                clock.spin();
            }
        }
    }
    pub fn last_frame_time(&self) -> i64 {
        self.last_frame_time
    }
}

/// blaze3d `Window`'s `fullscreenRequested` / `fullscreen` pair. The window
/// system has the last word: a change it makes on its own (a compositor
/// shortcut, a window rule) is adopted by the Fullscreen option
/// (`Window.updateFullscreenState` -> `Minecraft.fullscreenStateChanged`), and
/// the window is only asked to change when the option itself changes
/// (`Window.updateFullscreenIfChanged`), never re-forced to the option.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FullscreenState {
    /// The state the window system last reported (`Window.fullscreen`).
    actual: bool,
    /// The state last asked of the window system, or adopted from it.
    requested: bool,
    /// `Window.exclusiveFullscreen`.
    exclusive: bool,
    /// `Window.preferredFullscreenVideoMode`.
    mode: Option<VideoMode>,
    /// `Window.dirty`: the preferred mode changed and the screen has not been left yet.
    mode_dirty: bool,
}

impl FullscreenState {
    /// A window created windowed or, when `requested`, asked to be fullscreen.
    pub fn new(requested: bool) -> Self {
        Self {
            actual: false,
            requested,
            exclusive: false,
            mode: None,
            mode_dirty: false,
        }
    }

    /// `Window.updateFullscreenIfChanged` with the exclusive option and preferred mode: asks the
    /// window to enter, leave or change its fullscreen only when one of them changed.
    /// `in_video_screen` holds a changed mode back until the Video Settings screen closes
    /// (`changeFullscreenVideoMode`).
    pub fn apply(
        &mut self,
        window: &winit::window::Window,
        wanted: bool,
        exclusive: bool,
        preferred: Option<VideoMode>,
        in_video_screen: bool,
    ) {
        let request = self.request(wanted);
        let reapply = self.set_exclusive(exclusive);
        self.set_preferred_mode(preferred);
        let mode_change = !in_video_screen && self.take_mode_change();
        match request {
            Some(false) => window.set_fullscreen(None),
            Some(true) => enter_fullscreen(
                window,
                fullscreen_request(window, exclusive, preferred.as_ref()),
            ),
            None if reapply || mode_change => enter_fullscreen(
                window,
                fullscreen_request(window, exclusive, preferred.as_ref()),
            ),
            None => {}
        }
    }

    /// `Window.setExclusiveFullscreen`: true when the option changed while fullscreen is
    /// requested, so the window has to enter the other kind of fullscreen at once.
    pub fn set_exclusive(&mut self, exclusive: bool) -> bool {
        let changed = self.exclusive != exclusive;
        self.exclusive = exclusive;
        changed && self.requested
    }

    /// `Window.setPreferredFullscreenVideoMode`: a changed mode waits for `take_mode_change`.
    pub fn set_preferred_mode(&mut self, mode: Option<VideoMode>) {
        if self.mode != mode {
            self.mode = mode;
            self.mode_dirty = true;
        }
    }

    /// `Window.changeFullscreenVideoMode` (the Video Settings screen closing): true once when
    /// a changed mode has to be applied to a fullscreen window.
    pub fn take_mode_change(&mut self) -> bool {
        let apply = self.requested && self.mode_dirty;
        if apply {
            self.mode_dirty = false;
        }
        apply
    }

    /// `Window.updateFullscreenIfChanged`: the state to ask of the window
    /// when the option `wanted` differs from what was last asked or adopted.
    pub fn request(&mut self, wanted: bool) -> Option<bool> {
        (wanted != self.requested).then(|| {
            self.requested = wanted;
            wanted
        })
    }

    /// `Window.updateFullscreenState`: the window now reports `now`; returns
    /// it when it changed, for the option to adopt.
    pub fn observe(&mut self, now: bool) -> Option<bool> {
        (now != self.actual).then(|| {
            self.actual = now;
            self.requested = now;
            now
        })
    }
}

/// `VideoMode`: one display mode of a monitor, as `fullscreenResolution` in options.txt keeps it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VideoMode {
    pub width: i32,
    pub height: i32,
    pub red_bits: i32,
    pub green_bits: i32,
    pub blue_bits: i32,
    pub refresh_rate: f32,
}

impl VideoMode {
    /// `VideoMode.read`: the JSON object `write` makes; any other string is None.
    pub fn read(text: &str) -> Option<Self> {
        let number = |key: &str| -> Option<f64> {
            let at = text.find(&format!("\"{key}\""))? + key.len() + 2;
            let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
            let end = rest
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
                .unwrap_or(rest.len());
            rest[..end].parse().ok()
        };
        if !text.trim_start().starts_with('{') {
            return None;
        }
        Some(Self {
            width: number("width")? as i32,
            height: number("height")? as i32,
            red_bits: number("red_bits")? as i32,
            green_bits: number("green_bits")? as i32,
            blue_bits: number("blue_bits")? as i32,
            refresh_rate: number("refresh_rate")? as f32,
        })
    }

    /// `VideoMode.write`: the Codec's JSON through Gson (a float prints as `60.0`).
    pub fn write(&self) -> String {
        let rate = if self.refresh_rate == self.refresh_rate.trunc() {
            format!("{:.1}", self.refresh_rate)
        } else {
            self.refresh_rate.to_string()
        };
        format!(
            "{{\"width\":{},\"height\":{},\"red_bits\":{},\"green_bits\":{},\"blue_bits\":{},\"refresh_rate\":{rate}}}",
            self.width, self.height, self.red_bits, self.green_bits, self.blue_bits
        )
    }

    /// `VideoMode.refreshRateLabel`: a whole rate without decimals, any other with two.
    pub fn refresh_rate_label(&self) -> String {
        if self.refresh_rate == self.refresh_rate.round_ties_even() {
            (self.refresh_rate as i32).to_string()
        } else {
            format!("{:.2}", self.refresh_rate)
        }
    }

    /// The colour depth `options.fullscreen.entry` shows.
    pub fn bits(&self) -> i32 {
        self.red_bits + self.green_bits + self.blue_bits
    }

    /// A winit mode: its depth is the total, split evenly over the channels.
    pub fn from_winit(mode: &winit::monitor::VideoModeHandle) -> Self {
        let depth = i32::from(mode.bit_depth());
        let size = mode.size();
        Self {
            width: size.width as i32,
            height: size.height as i32,
            red_bits: depth / 3,
            green_bits: depth / 3,
            blue_bits: depth - 2 * (depth / 3),
            refresh_rate: mode.refresh_rate_millihertz() as f32 / 1000.0,
        }
    }
}

/// `Monitor.videoModes`: the modes a monitor offers.
pub fn monitor_video_modes(monitor: &winit::monitor::MonitorHandle) -> Vec<VideoMode> {
    monitor
        .video_modes()
        .map(|m| VideoMode::from_winit(&m))
        .collect()
}

/// The video modes of the window's monitor, listed once per monitor. Listing them takes tens of
/// milliseconds on Windows, and settings apply at every step of a dragged slider: listing them
/// each time made the slider stutter.
#[derive(Debug)]
pub struct VideoModeList<M = winit::monitor::MonitorHandle> {
    listed: Option<M>,
}

impl<M> Default for VideoModeList<M> {
    fn default() -> Self {
        Self { listed: None }
    }
}

impl<M: PartialEq> VideoModeList<M> {
    /// The modes of `monitor` when it is not the monitor listed last, else `None` (the list
    /// stands). No monitor lists none.
    pub fn refresh(
        &mut self,
        monitor: Option<M>,
        list: impl FnOnce(&M) -> Vec<VideoMode>,
    ) -> Option<Vec<VideoMode>> {
        if monitor.is_some() && monitor == self.listed {
            return None;
        }
        let modes = monitor.as_ref().map(list).unwrap_or_default();
        self.listed = monitor;
        Some(modes)
    }
}

/// `Monitor.currentMode`: the monitor's desktop mode; winit has no such query, so the mode of
/// the monitor's own size with the highest refresh rate and depth.
fn monitor_current_mode(
    monitor: &winit::monitor::MonitorHandle,
) -> Option<winit::monitor::VideoModeHandle> {
    let size = monitor.size();
    monitor
        .video_modes()
        .filter(|m| m.size() == size)
        .max_by_key(|m| (m.refresh_rate_millihertz(), m.bit_depth()))
}

/// `window.set_fullscreen(Some(fullscreen))`. On Windows a maximized window leaves its maximized
/// state first: winit keeps a maximized window's client area inside the work area, so a
/// borderless fullscreen kept the taskbar over its bottom and pushed its top off screen (#9984).
pub fn enter_fullscreen(window: &winit::window::Window, fullscreen: winit::window::Fullscreen) {
    #[cfg(target_os = "windows")]
    if window.is_maximized() {
        window.set_maximized(false);
    }
    window.set_fullscreen(Some(fullscreen));
}

/// Borderless fullscreen on the window's own monitor (the primary one when it has none).
pub fn borderless_fullscreen(window: &winit::window::Window) -> winit::window::Fullscreen {
    winit::window::Fullscreen::Borderless(
        window
            .current_monitor()
            .or_else(|| window.primary_monitor()),
    )
}

/// A window created fullscreen that the system also marked maximized enters it again
/// unmaximized ([`enter_fullscreen`]); only Windows does that.
pub fn settle_created_fullscreen(window: &winit::window::Window, fullscreen: bool) {
    if cfg!(target_os = "windows") && fullscreen && window.is_maximized() {
        enter_fullscreen(window, borderless_fullscreen(window));
    }
}

/// `Window.applyFullscreen`: the fullscreen the window asks for. Exclusive fullscreen takes
/// `Monitor.getPreferredVideoMode` (the preferred mode if the monitor has it, else the desktop
/// mode); a monitor with no usable mode falls back to borderless, as vanilla does.
pub fn fullscreen_request(
    window: &winit::window::Window,
    exclusive: bool,
    preferred: Option<&VideoMode>,
) -> winit::window::Fullscreen {
    use winit::window::Fullscreen;
    let monitor = window
        .current_monitor()
        .or_else(|| window.primary_monitor());
    if !exclusive {
        return Fullscreen::Borderless(monitor);
    }
    let Some(monitor) = monitor else {
        return Fullscreen::Borderless(None);
    };
    let wanted = preferred.and_then(|p| {
        monitor
            .video_modes()
            .find(|m| VideoMode::from_winit(m) == *p)
    });
    match wanted.or_else(|| monitor_current_mode(&monitor)) {
        Some(mode) => Fullscreen::Exclusive(mode),
        None => Fullscreen::Borderless(Some(monitor)),
    }
}

/// The PNG the windows show as their icon, given once at startup by the layer that brands the
/// game (the engine has none of its own).
static ICON_PNG: std::sync::OnceLock<&'static [u8]> = std::sync::OnceLock::new();

/// Give the windows their icon, a PNG: call it before the first window opens. A second call
/// keeps the first icon.
pub fn set_icon_png(png: &'static [u8]) {
    let _ = ICON_PNG.set(png);
}

/// The icon given to [`set_icon_png`], if any.
pub fn icon_png() -> Option<&'static [u8]> {
    ICON_PNG.get().copied()
}

/// The icon for the window's title bar and the task bar (X11 and Windows; Wayland takes it from
/// the `.desktop` entry, macOS from the app bundle). `None` with no icon given, or one that
/// can't be read.
pub fn icon() -> Option<winit::window::Icon> {
    decode_icon(icon_png()?)
}

fn decode_icon(png: &[u8]) -> Option<winit::window::Icon> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png));
    decoder.ignore_checksums(true);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut bytes = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut bytes).ok()?;
    if info.color_type != png::ColorType::Rgba {
        return None;
    }
    bytes.truncate(info.buffer_size());
    winit::window::Icon::from_rgba(bytes, info.width, info.height).ok()
}

/// Apply the icon given to [`set_icon_png`] to a window. Windows has a separate taskbar icon slot
/// from the small window icon; requiring a given icon to decode there prevents a generic taskbar
/// icon from appearing.
pub fn with_icon(attributes: winit::window::WindowAttributes) -> winit::window::WindowAttributes {
    #[cfg(not(target_os = "windows"))]
    let icon = icon();
    #[cfg(target_os = "windows")]
    let icon =
        icon_png().map(|png| decode_icon(png).expect("the window icon must decode on Windows"));

    let attributes = attributes.with_window_icon(icon.clone());
    #[cfg(target_os = "windows")]
    let attributes =
        winit::platform::windows::WindowAttributesExtWindows::with_taskbar_icon(attributes, icon);
    attributes
}

/// The screen a window is on: its size in physical pixels, its refresh rate where the OS gives
/// it, and its scale. For `horizon-ctl status` and the performance statistics' `system.display`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Display {
    pub width: u32,
    pub height: u32,
    pub refresh_hz: Option<u32>,
    pub scale: f64,
}

/// The screen `window` is on, else the primary one, else the only one: right after the window
/// is made, Wayland doesn't say yet which screen it is on.
pub fn monitor(window: &winit::window::Window) -> Option<winit::monitor::MonitorHandle> {
    let only = || {
        let mut all = window.available_monitors();
        all.next().filter(|_| all.next().is_none())
    };
    window
        .current_monitor()
        .or_else(|| window.primary_monitor())
        .or_else(only)
}

/// [`monitor`]'s size, refresh rate and scale.
pub fn display(window: &winit::window::Window) -> Option<Display> {
    monitor(window).map(|m| Display {
        width: m.size().width,
        height: m.size().height,
        refresh_hz: m.refresh_rate_millihertz().map(|r| r.div_ceil(1000)),
        scale: m.scale_factor(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_gui_size_applies_unicode_and_rounds_up() {
        assert_eq!(
            GuiSize::new([960, 720], 3, false),
            GuiSize {
                scale: 3,
                size: [320, 240]
            }
        );
        assert_eq!(
            GuiSize::new([960, 720], 3, true),
            GuiSize {
                scale: 4,
                size: [240, 180]
            }
        );
        assert_eq!(
            GuiSize::new([1921, 1081], 0, false),
            GuiSize {
                scale: 4,
                size: [481, 271]
            }
        );
        assert_eq!(
            GuiSize::new([853, 479], 0, true),
            GuiSize {
                scale: 2,
                size: [427, 240]
            }
        );
        assert_eq!(
            GuiSize::new([3840, 2160], 0, true),
            GuiSize {
                scale: 10,
                size: [384, 216]
            }
        );
    }

    #[test]
    fn video_mode_round_trips_the_options_json() {
        let mode = VideoMode {
            width: 1920,
            height: 1080,
            red_bits: 8,
            green_bits: 8,
            blue_bits: 8,
            refresh_rate: 60.0,
        };
        let text = mode.write();
        assert_eq!(
            text,
            r#"{"width":1920,"height":1080,"red_bits":8,"green_bits":8,"blue_bits":8,"refresh_rate":60.0}"#
        );
        assert_eq!(VideoMode::read(&text), Some(mode));
        assert_eq!(VideoMode::read("1920x1080"), None);
        assert_eq!(VideoMode::read(r#"{"width":1}"#), None);
    }
    #[test]
    fn refresh_rate_label_is_whole_or_two_decimals() {
        let mut mode = VideoMode::read(
            r#"{"width":1,"height":1,"red_bits":8,"green_bits":8,"blue_bits":8,"refresh_rate":144.0}"#,
        )
        .unwrap();
        assert_eq!(mode.refresh_rate_label(), "144");
        mode.refresh_rate = 59.94;
        assert_eq!(mode.refresh_rate_label(), "59.94");
        assert_eq!(mode.bits(), 24);
    }
    #[test]
    fn the_window_icon_decodes() {
        assert!(decode_icon(horizon_theme::ICON_PNG).is_some());
        assert!(decode_icon(b"not a png").is_none());
    }

    #[test]
    fn exclusive_fullscreen_reapplies_only_while_fullscreen_is_requested() {
        let mut f = FullscreenState::new(false);
        assert!(!f.set_exclusive(true));
        assert!(!f.set_exclusive(true));
        assert_eq!(f.request(true), Some(true));
        assert!(f.set_exclusive(false));
        assert!(!f.set_exclusive(false));
    }
    #[test]
    fn a_changed_video_mode_applies_once_when_fullscreen() {
        let mode = VideoMode::read(
            r#"{"width":1,"height":1,"red_bits":8,"green_bits":8,"blue_bits":8,"refresh_rate":60.0}"#,
        );
        let mut f = FullscreenState::new(false);
        f.set_preferred_mode(mode);
        assert!(!f.take_mode_change());
        f.request(true);
        f.set_preferred_mode(mode);
        assert!(f.take_mode_change());
        assert!(!f.take_mode_change());
    }
    #[test]
    fn fullscreen_follows_the_option_only_when_it_changes() {
        let mut f = FullscreenState::new(false);
        // Settings applied again with nothing changed: the window is left alone.
        assert_eq!(f.request(false), None);
        // The compositor makes the window fullscreen on its own: the option adopts it,
        // and applying the settings afterwards does not undo it.
        assert_eq!(f.observe(true), Some(true));
        assert_eq!(f.request(true), None);
        assert_eq!(f.observe(true), None);
        // F11: one request, not repeated while the compositor catches up.
        assert_eq!(f.request(false), Some(false));
        assert_eq!(f.request(false), None);
        assert_eq!(f.observe(false), Some(false));
        assert_eq!(f.request(false), None);
    }

    #[test]
    fn fullscreen_requests_changed_before_the_compositor_answers() {
        // Created fullscreen from options.txt.
        let mut f = FullscreenState::new(true);
        assert_eq!(f.request(true), None);
        assert_eq!(f.observe(true), Some(true));
        // Toggled twice before any configure: the second request cancels the first.
        assert_eq!(f.request(false), Some(false));
        assert_eq!(f.request(true), Some(true));
        assert_eq!(f.observe(true), None);
        // A compositor that refuses leaves the option where the player put it.
        assert_eq!(f.request(false), Some(false));
        assert_eq!(f.request(false), None);
    }

    struct Virtual {
        now: i64,
        oversleep: i64,
    }
    impl LimiterClock for Virtual {
        fn nanos(&mut self) -> i64 {
            self.now
        }
        fn park(&mut self, nanos: i64) {
            self.now += nanos + self.oversleep;
        }
        fn spin(&mut self) {
            self.now += 1000;
        }
    }

    #[test]
    fn scale_matches_the_320_by_240_rule() {
        assert_eq!(calculate_scale([854, 480], 0, false), 2);
        assert_eq!(calculate_scale([1920, 1080], 0, false), 4);
        assert_eq!(calculate_scale([1920, 1080], 3, false), 3);
        assert_eq!(calculate_scale([1920, 1080], 3, true), 4);
        assert_eq!(gui_scaled_size([1921, 1081], 4), [481, 271]);
    }
    /// A clock whose sleeps run late by a quarter of their length, as macOS's do,
    /// sleeping as [`SystemClock::park`] does.
    struct Coalescing {
        now: std::cell::Cell<i64>,
    }
    impl LimiterClock for Coalescing {
        fn nanos(&mut self) -> i64 {
            self.now.get()
        }
        fn park(&mut self, nanos: i64) {
            let now = &self.now;
            park_in_steps(
                now.get() + nanos,
                || now.get(),
                |step| {
                    now.set(now.get() + step + step / 4);
                },
            );
        }
        fn spin(&mut self) {
            self.now.set(self.now.get() + 1000);
        }
    }
    #[test]
    fn a_frame_cap_holds_when_sleeps_run_late() {
        let mut clock = Coalescing {
            now: std::cell::Cell::new(0),
        };
        let mut limiter = FramerateLimiter::new(0);
        let mut last = 0;
        for frame in 0..120 {
            // The frame's own work.
            clock.now.set(clock.now.get() + 2_000_000);
            limiter.limit_display_fps(60, &mut clock);
            let period = clock.now.get() - last;
            last = clock.now.get();
            assert!(
                (16_666_666..16_666_666 + 100_000).contains(&period),
                "frame {frame}: {period} ns"
            );
        }
    }
    /// A clock whose sleeps and spins each run up to `late` ns late (a different
    /// share each time), as a loaded machine's do.
    struct Late {
        now: i64,
        late: i64,
        seed: u64,
    }
    impl Late {
        fn new(late: i64) -> Self {
            Self {
                now: 0,
                late,
                seed: 0x9e37_79b9_7f4a_7c15,
            }
        }
        fn lateness(&mut self) -> i64 {
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 7;
            self.seed ^= self.seed << 17;
            (self.seed % 1000) as i64 * self.late / 1000
        }
    }
    impl LimiterClock for Late {
        fn nanos(&mut self) -> i64 {
            self.now
        }
        fn park(&mut self, nanos: i64) {
            self.now += nanos + self.lateness();
        }
        fn spin(&mut self) {
            self.now += 50_000 + self.lateness();
        }
    }
    /// Frame periods of 144 FPS frames whose work takes `work(frame)` ns.
    fn grid_periods(late: i64, work: impl Fn(usize) -> i64) -> Vec<i64> {
        let mut clock = Late::new(late);
        let mut limiter = FramerateLimiter::new(0);
        let mut ends = Vec::new();
        for frame in 0..300 {
            clock.now += work(frame);
            limiter.limit_on_grid(144, &mut clock);
            ends.push(clock.now);
        }
        ends.windows(2).map(|w| w[1] - w[0]).collect()
    }
    #[test]
    fn the_grid_holds_the_cap_when_wake_ups_run_late() {
        let period = 1_000_000_000 / 144;
        for late in [0, 50_000, 200_000, 1_000_000] {
            let periods = grid_periods(late, |_| 2_000_000);
            let mean = periods[10..].iter().sum::<i64>() / (periods.len() - 10) as i64;
            assert!(
                (mean - period).abs() < 10_000,
                "{late} ns late: mean period {mean} ns"
            );
            // Each slot waits at least half a frame: the grid never rushes one out.
            assert!(
                periods.iter().all(|&p| p > period / 2),
                "{late} ns late: {periods:?}"
            );
        }
        // Vanilla's way adds the lateness to the frames: the cap isn't held.
        let mut clock = Late::new(400_000);
        let mut limiter = FramerateLimiter::new(0);
        for _ in 0..300 {
            clock.now += 2_000_000;
            limiter.limit_display_fps(144, &mut clock);
        }
        assert!(
            clock.now / 300 > period + 50_000,
            "vanilla: {} ns",
            clock.now / 300
        );
    }
    #[test]
    fn a_long_frame_starts_the_grid_again_without_a_burst() {
        let period = 1_000_000_000 / 144;
        // Frame 100 works 30 ms: four slots go by.
        let periods = grid_periods(
            50_000,
            |frame| if frame == 100 { 30_000_000 } else { 2_000_000 },
        );
        assert!(periods[99] >= 30_000_000);
        for (i, &p) in periods.iter().enumerate().skip(100) {
            // On the grid a slot is a late wake-up (50 us at most) short or long.
            assert!(
                (period - 100_000..period + 100_000).contains(&p),
                "frame {}: {p} ns",
                i + 1
            );
        }
    }
    #[test]
    fn limiter_paces_frames_at_the_target() {
        let mut limiter = FramerateLimiter::new(0);
        let mut clock = Virtual {
            now: 1_000_000,
            oversleep: 200_000,
        };
        limiter.limit_display_fps(100, &mut clock);
        assert!(clock.now >= 10_000_000);
        assert!(clock.now < 10_000_000 + 1_000_000);
    }
    #[test]
    fn vsync_only_uses_fifo() {
        let all = [
            PresentMode::Mailbox,
            PresentMode::Fifo,
            PresentMode::Immediate,
        ];
        assert_eq!(vsync_present_mode(&all, true), Some(PresentMode::Fifo));
        assert_eq!(
            vsync_present_mode(&all, false),
            Some(PresentMode::Immediate)
        );
        assert_eq!(
            vsync_present_mode(&[PresentMode::Fifo], false),
            Some(PresentMode::Fifo)
        );
        // Regression guard: GLES capabilities report [Fifo, Immediate] without Mailbox.
        assert_eq!(
            vsync_present_mode(&[PresentMode::Fifo, PresentMode::Immediate], false),
            Some(PresentMode::Immediate)
        );
    }
    #[test]
    fn vsync_on_waits_for_the_display_whatever_the_present_mode() {
        use PresentMode::*;
        let all = [Mailbox, Fifo, Immediate];
        for setting in [None, Some(Fifo), Some(Mailbox), Some(Immediate)] {
            assert_eq!(chosen_present_mode(&all, true, setting), Some(Fifo));
        }
        assert_eq!(chosen_present_mode(&all, false, None), Some(Immediate));
        assert_eq!(
            chosen_present_mode(&all, false, Some(Mailbox)),
            Some(Mailbox)
        );
        assert_eq!(chosen_present_mode(&all, false, Some(Fifo)), Some(Fifo));
        // Metal has no Mailbox: vanilla's choice instead.
        assert_eq!(
            chosen_present_mode(&[Fifo, Immediate], false, Some(Mailbox)),
            Some(Immediate)
        );
    }

    #[test]
    fn video_modes_are_listed_again_only_for_another_monitor() {
        let mode = |width| VideoMode {
            width,
            height: 1080,
            red_bits: 8,
            green_bits: 8,
            blue_bits: 8,
            refresh_rate: 60.0,
        };
        let mut list = VideoModeList::default();
        let mut listings = 0;
        let mut modes = |monitor: &i32| {
            listings += 1;
            vec![mode(*monitor)]
        };
        assert_eq!(list.refresh(Some(1), &mut modes), Some(vec![mode(1)]));
        assert_eq!(list.refresh(Some(1), &mut modes), None);
        assert_eq!(list.refresh(Some(2), &mut modes), Some(vec![mode(2)]));
        assert_eq!(list.refresh(None, &mut modes), Some(vec![]));
        assert_eq!(list.refresh(Some(2), &mut modes), Some(vec![mode(2)]));
        assert_eq!(listings, 3);
    }
}
