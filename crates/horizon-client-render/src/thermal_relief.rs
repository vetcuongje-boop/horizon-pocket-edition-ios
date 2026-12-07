//! Thermal relief: what a phone gives up while it runs hot.
//!
//! A phone plays well for a few minutes and then throttles: the chip the GPU and the render
//! thread share is held back by the heat they made themselves, the same scene starts missing
//! vsync, and the game stutters. Waiting does not fix it, because drawing more frames is what
//! keeps it hot — the one slow-down whose cure is to draw fewer. The platform already says how
//! hot it is ([`crate::system_stats::Probes::thermal_status`]: Android's `AThermalStatus`, iOS's
//! `NSProcessInfo.thermalState`), and nothing but the Stats overlay listened to it.
//!
//! So while the device reports pressure that lasts, the frame rate is capped at [`RELIEF_FPS`]
//! — half the frames a 60 Hz phone draws and a quarter of a 120 Hz one's, so every frame
//! still lands on a vsync — and the clouds go. Half the work a second lets the chip cool, and
//! a steady 30 fps reads better than 45 or 55 with missed frames. Everything comes back once
//! it is cool.
//!
//! Nothing here changes the player's settings: the cap is applied where the frame rate is
//! decided (`Game::framerate_limit`, as Battery Mode's) and the clouds where the frame reads
//! them, so `options.txt` and `horizon-graphics.txt` keep what the player chose, and the
//! graphics screen goes on showing it.
//!
//! Only what a frame can give up without remeshing or reloading chunks is relieved: the clouds,
//! which cost geometry and fill of their own, and the frame rate. Render distance, resolution
//! and the biome blend are not touched — the first two restart the streamer or the frame's
//! targets and the third meshes every section again, so each would cost a hitch bigger than the
//! relief.
//!
//! The platform is asked once a second ([`SAMPLE_EVERY`]), a state must hold for a while before
//! it acts ([`RELIEF_AFTER`], [`RESTORE_AFTER`]), and each relief after the first waits longer
//! ([`BACKOFF`]), so a phone that throttles again and again is not switched back and forth
//! every couple of minutes.

use std::time::{Duration, Instant};

/// The thermal status from which a device is relieved: Android's `moderate`, iOS's `serious`
/// (which iOS reports as 3, `ios.rs` `thermal_status`).
const HOT: i32 = 2;
/// The status relieved after only [`URGENT_AFTER`]: Android's `critical` and up, iOS's
/// `critical`. A platform already holding the chip back that hard has no half minute to spare.
const URGENT: i32 = 4;
/// The status at which a device counts as cool again: Android's `light`, iOS's `fair`.
const COOL: i32 = 1;
/// How long pressure of at least [`HOT`] must last before the relief starts.
const RELIEF_AFTER: Duration = Duration::from_secs(30);
/// How long pressure of at least [`URGENT`] must last.
const URGENT_AFTER: Duration = Duration::from_secs(10);
/// How long a cool device must stay cool before everything is given back. A phone sheds heat
/// slowly, and going back to full draw too early only makes it throttle again.
const RESTORE_AFTER: Duration = Duration::from_secs(180);
/// Each relief after the first waits this much longer than [`RELIEF_AFTER`].
const BACKOFF: Duration = Duration::from_secs(60);
/// Reliefs the backoff counts: a fourth, at most, and the wait stops growing.
const MAX_BACKOFF_STEPS: u32 = 4;
/// How often the platform is asked. A call into it is cheap but not free, and a thermal state
/// moves in minutes.
const SAMPLE_EVERY: Duration = Duration::from_secs(1);
/// The frame cap while relieved: half of the 60 frames a second phones draw, a quarter of 120,
/// and both are whole vsyncs on a 60 Hz and a 120 Hz screen.
pub const RELIEF_FPS: i32 = 30;

/// What the Clouds option reads as while relieved.
const CLOUDS_OFF: &str = "false";

/// What `observe` changed, for the caller to say in the log and the chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// The device is hot: the frame rate and the clouds are lowered from here on.
    Relief,
    /// The device is cool again: the player's frame rate and clouds are back.
    Restored,
}

/// Whether `since` is at least `span` before `now`.
fn held(since: Option<Instant>, span: Duration, now: Instant) -> bool {
    since.is_some_and(|at| now.duration_since(at) >= span)
}

/// The relief's state: what the platform said, since when, and whether the relief is on.
#[derive(Clone, Debug)]
pub struct ThermalRelief {
    /// When the platform was last asked.
    sampled: Option<Instant>,
    /// Since when the status has held at least [`HOT`], at least [`URGENT`] and at most
    /// [`COOL`]. `None` while it does not.
    hot_since: Option<Instant>,
    urgent_since: Option<Instant>,
    cool_since: Option<Instant>,
    /// The frame rate and the clouds are lowered now.
    active: bool,
    /// Reliefs so far, which the backoff counts.
    reliefs: u32,
}

impl Default for ThermalRelief {
    fn default() -> Self {
        Self::new()
    }
}

impl ThermalRelief {
    pub fn new() -> Self {
        Self {
            sampled: None,
            hot_since: None,
            urgent_since: None,
            cool_since: None,
            active: false,
            reliefs: 0,
        }
    }

    /// Whether the frame rate and the clouds are lowered now.
    pub fn active(&self) -> bool {
        self.active
    }

    /// A frame or a tick: asks `thermal` how hot the device is, at most once a
    /// [`SAMPLE_EVERY`], and answers what that changed (`None` when nothing did).
    ///
    /// A platform that does not say, or stops saying, counts as no pressure: it ends a relief
    /// that is on — a device without a thermal reading is not left capped for good — and
    /// never starts one.
    pub fn observe(
        &mut self,
        now: Instant,
        thermal: impl FnOnce() -> Option<i32>,
    ) -> Option<Change> {
        if self.sampled.is_some_and(|at| now.duration_since(at) < SAMPLE_EVERY) {
            return None;
        }
        self.sampled = Some(now);
        let status = thermal().unwrap_or(0);
        // Each window starts with the first sample that meets it and is dropped by the first
        // that does not, so what is measured is how long a state held without a break.
        if status >= HOT {
            self.hot_since = self.hot_since.or(Some(now));
        } else {
            self.hot_since = None;
        }
        if status >= URGENT {
            self.urgent_since = self.urgent_since.or(Some(now));
        } else {
            self.urgent_since = None;
        }
        if status <= COOL {
            self.cool_since = self.cool_since.or(Some(now));
        } else {
            self.cool_since = None;
        }
        if self.active {
            return self.restore(now);
        }
        let hot = held(self.hot_since, self.relief_after(), now);
        let urgent = held(self.urgent_since, URGENT_AFTER, now);
        if hot || urgent {
            self.active = true;
            self.hot_since = None;
            self.urgent_since = None;
            self.cool_since = None;
            return Some(Change::Relief);
        }
        None
    }

    /// Gives everything back once the device has been cool for [`RESTORE_AFTER`].
    fn restore(&mut self, now: Instant) -> Option<Change> {
        if !held(self.cool_since, RESTORE_AFTER, now) {
            return None;
        }
        self.active = false;
        self.reliefs = self.reliefs.saturating_add(1);
        self.cool_since = None;
        Some(Change::Restored)
    }

    /// How long this device's pressure must last before the next relief: [`RELIEF_AFTER`], and
    /// [`BACKOFF`] longer for every relief that came before it, so a phone that heats up again
    /// and again spends more of its time at full draw.
    fn relief_after(&self) -> Duration {
        RELIEF_AFTER + BACKOFF * self.reliefs.min(MAX_BACKOFF_STEPS)
    }

    /// The frame cap `limit` with the relief applied: a cap is only ever lowered here, never
    /// raised, so a player who asked for fewer frames keeps them.
    pub fn fps(&self, limit: i32) -> i32 {
        if self.active {
            limit.min(RELIEF_FPS)
        } else {
            limit
        }
    }

    /// The Clouds option `setting` as the frame draws it: off while relieved.
    pub fn clouds<'a>(&self, setting: &'a str) -> &'a str {
        if self.active {
            CLOUDS_OFF
        } else {
            setting
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A clock the tests move by hand, and how many times the platform was asked.
    struct Run {
        relief: ThermalRelief,
        now: Instant,
        asked: usize,
    }

    impl Run {
        fn new() -> Self {
            Self {
                relief: ThermalRelief::new(),
                now: Instant::now(),
                asked: 0,
            }
        }

        /// A second further, with `status` as the platform's answer: the change it brought.
        fn second(&mut self, status: Option<i32>) -> Option<Change> {
            self.now += Duration::from_secs(1);
            let asked = &mut self.asked;
            let now = self.now;
            self.relief.observe(now, || {
                *asked += 1;
                status
            })
        }

        /// `seconds` samples of one status: every change they brought.
        fn seconds(&mut self, seconds: u32, status: Option<i32>) -> Vec<Change> {
            (0..seconds).filter_map(|_| self.second(status)).collect()
        }

        /// How many seconds of `status` pass before the relief changes, and what it changed to.
        /// A change that never comes is a failed test.
        fn until_change(&mut self, status: Option<i32>, limit: u32) -> (u32, Change) {
            for second in 1..=limit {
                if let Some(change) = self.second(status) {
                    return (second, change);
                }
            }
            panic!("no change in {limit} s of {status:?}");
        }
    }

    #[test]
    fn moderate_pressure_relieves_after_about_half_a_minute() {
        let mut run = Run::new();
        let (seconds, change) = run.until_change(Some(2), 300);
        assert_eq!(change, Change::Relief);
        assert!((29..=32).contains(&seconds), "{seconds} s");
        assert_eq!(run.relief.fps(60), 30);
        assert_eq!(run.relief.clouds("fast"), CLOUDS_OFF);
    }

    #[test]
    fn critical_pressure_is_relieved_in_ten_seconds() {
        let mut run = Run::new();
        let (seconds, change) = run.until_change(Some(4), 300);
        assert_eq!(change, Change::Relief);
        assert!((9..=12).contains(&seconds), "{seconds} s");
    }

    #[test]
    fn a_cool_device_gets_everything_back_three_minutes_later() {
        let mut run = Run::new();
        run.until_change(Some(4), 300);
        // Still hot: nothing is given back.
        assert!(run.seconds(300, Some(3)).is_empty());
        assert_eq!(run.relief.fps(60), 30);
        // A minute of cool is not enough.
        assert!(run.seconds(60, Some(1)).is_empty());
        let (seconds, change) = run.until_change(Some(1), 400);
        assert_eq!(change, Change::Restored);
        assert!((119..=122).contains(&seconds), "{seconds} s more");
        assert_eq!(run.relief.fps(60), 60);
        assert_eq!(run.relief.clouds("true"), "true");
    }

    #[test]
    fn a_hot_spell_that_comes_and_goes_does_nothing() {
        let mut run = Run::new();
        // Twenty seconds hot, twenty cool, over and over: never half a minute at once.
        for _ in 0..10 {
            assert!(run.seconds(20, Some(2)).is_empty());
            assert!(run.seconds(20, Some(0)).is_empty());
        }
        assert!(!run.relief.active());
        assert_eq!(run.relief.fps(60), 60);
    }

    #[test]
    fn a_platform_that_says_nothing_neither_relieves_nor_holds_a_relief() {
        let mut run = Run::new();
        assert!(run.seconds(3600, None).is_empty());
        assert!(!run.relief.active());
        // A device that stops reporting ends the relief rather than staying capped for good.
        run.until_change(Some(4), 300);
        let (_, change) = run.until_change(None, 400);
        assert_eq!(change, Change::Restored);
        assert_eq!(run.relief.fps(60), 60);
    }

    #[test]
    fn each_relief_waits_longer_than_the_one_before() {
        let mut run = Run::new();
        let (first, _) = run.until_change(Some(2), 300);
        run.until_change(Some(0), 400);
        let (second, change) = run.until_change(Some(2), 400);
        assert_eq!(change, Change::Relief);
        let waited = second - first;
        assert!(waited >= 55, "the second waited {waited} s, the first {first} s");
        run.until_change(Some(0), 600);
        let (third, _) = run.until_change(Some(2), 600);
        assert!(third >= second + 55, "the third took {third} s");
        // Critical pressure is relieved in seconds whenever it comes, backoff or not.
        run.until_change(Some(0), 900);
        let (critical, _) = run.until_change(Some(4), 300);
        assert!((9..=12).contains(&critical), "{critical} s");
    }

    #[test]
    fn the_platform_is_asked_once_a_second() {
        let mut run = Run::new();
        assert!(run.second(Some(0)).is_none());
        assert_eq!(run.asked, 1);
        // Ten calls within the same second of the clock: none reaches the platform.
        let now = run.now;
        let mut asked = 0;
        for _ in 0..10 {
            run.relief.observe(now, || {
                asked += 1;
                Some(0)
            });
        }
        assert_eq!(asked, 0);
        // A second later it is asked again, and once a second from there.
        run.seconds(3, Some(0));
        assert_eq!(run.asked, 4);
    }

    #[test]
    fn the_cap_only_ever_lowers() {
        let mut relief = ThermalRelief::new();
        assert_eq!(relief.fps(60), 60);
        assert_eq!(relief.fps(260), 260, "unlimited stays unlimited");
        relief.active = true;
        assert_eq!(relief.fps(60), 30);
        assert_eq!(relief.fps(260), 30);
        assert_eq!(relief.fps(10), 10, "a cap below the relief's stays");
    }
}
