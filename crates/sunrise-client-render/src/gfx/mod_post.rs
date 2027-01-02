//! A mod's post-processing pass (capability `render`, docs/mods.md): the mod's WGSL fragment shader, after
//! `mod_post.wgsl`, drawn over the world's own target (its colour and depth) into a picture of its own, which a
//! shader pack's post-processing or the copy onto the screen then takes in place of the world's.
//!
//! A pass may also be drawn in two stages (docs/mods.md, "A half-size stage"): with an `fs_half` and an `fs_join`
//! besides `fs_main`, `fs_half` is drawn into one or two RGBA16F pictures of half the width and height, and `fs_join`
//! (which reads them at bindings 6 and 7, declared by the pass itself) over the world in place of `fs_main`. A build
//! without the stages, or a pass without them, draws `fs_main` alone: the declarations are only the pass's, so the
//! same source compiles and runs on either.
//!
//! The source is built when its version is new, on a thread of its own (`Passes`): naga and then the driver take from
//! a tenth of a second to a minute and more for a big pass with nothing in the driver's cache, and no frame waits for
//! them (but on macOS, where a mod has to see a compiler crash fall inside the frame that asked for the pass). Until a
//! pass is ready the frame is drawn without it, or with a ready pass of the same kind (see below). What is built is
//! kept (the `KEPT` last asked for), so going back to one costs nothing. The two pipelines of a half-size stage are
//! built at once, on two threads.
//!
//! One pass is built at a time (`BUILDS`): the driver's work on a big pass with nothing in its cache takes gigabytes
//! of the game's memory while it lasts, and a build can't be stopped part way. So the newest pass asked for wins: one
//! asked for while another is being built waits for that build to end (what it made is then let go: nobody asked for
//! it any more), and one that waited and was never started is forgotten when a newer one comes. Passes handed over one
//! after another never pile up builds.
//!
//! Two sources of which one is the other with more after it are taken for one pass at two qualities: a mod that
//! leaves the half-size stage off the end of its source for full quality gives exactly that. While one of the two is
//! being built (or was refused) the other, if it is ready, is drawn in its place, since the parameters mean the same
//! to both; no other pass ever stands in, since another pass would read them as its own. With
//! `HORIZON_MOD_POST_AHEAD=1`, once a pass with a half-size stage is ready its `fs_main` is built too, behind
//! everything else (`Ahead`): that is the pipeline of the same source without the stage, so a switch to it costs only
//! naga's check of it. It is off unless asked for: it is a second build of the driver's, as heavy as the first, for a
//! quality the player may never pick, and the other quality stands in meanwhile anyway.
//!
//! One that does not validate is logged and skipped until the mod gives a new one. One the driver fails to build
//! (wgpu's internal and out-of-memory errors: on Metal, its shader compiler service dropping the connection on a large
//! pass) is logged and skipped too, and tried again a few seconds and then half a minute later, since the next try may
//! work; never a device fault that ends the game. `HORIZON_DEBUG_MOD_POST_FAIL=N` makes the first N builds fail that
//! way, to try this on any machine.
//!
//! The mod's data (`render.set-data`) is a read-only storage buffer, `mod_data`: one word, 0,
//! until it gives some, uploaded again only when its version changes.
//!
//! A mod with capability `atlas` (docs/mods.md, "Block textures in a post pass") is also given the block sprite
//! arrays the terrain samples, as they are (animated layers at their current frame, mip levels as the Mipmap Levels
//! option leaves them): the first at binding 8, the terrain's sampler at 9 and the other seven arrays at 10 to 16
//! (a 1-layer stand-in where the game has fewer). As with bindings 6 and 7 the pass declares them itself, so a pass
//! that doesn't sample them compiles and runs everywhere; one that does is refused (logged) by a game without them,
//! or for a mod without the capability.
//!
//! A mod that asked for a history (`render.set-history`) is also given its own previous picture, the pass's output
//! of the frame before, at binding 17 (`history_picture`), and the previous frame's camera (`frame.previous_view`,
//! `previous_projection`, `previous_camera_position`, whose w says whether the history is valid): feedback, trails
//! and temporal reprojection. Two pictures swap each frame (the second is made the first time a history is asked
//! for), so the cost is one more picture of memory and one more texture read.
use bytemuck::{Pod, Zeroable};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

/// What a mod's pass is given before its own source.
#[allow(dead_code)]
pub const PRELUDE: &str = include_str!("mod_post.wgsl");

/// The `Frame` uniform of `mod_post.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
pub struct FrameUniform {
    pub view: [[f32; 4]; 4],
    pub projection: [[f32; 4]; 4],
    pub inverse_view: [[f32; 4]; 4],
    pub inverse_projection: [[f32; 4]; 4],
    pub camera_position: [f32; 4],
    pub resolution: [f32; 4],
    pub time: [f32; 4],
    pub sun: [f32; 4],
    pub sky_color: [f32; 4],
    pub fog_color: [f32; 4],
    pub view_params: [f32; 4],
    pub mod_params: [[f32; 4]; 4],
    /// What `camera_position` (f32) leaves out of where the camera is: its rounding, far from the world's origin.
    pub camera_rest: [f32; 4],
    /// The previous frame's camera, for reprojecting `history_picture` (a pass with a history; else the current's).
    pub previous_view: [[f32; 4]; 4],
    pub previous_projection: [[f32; 4]; 4],
    /// xyz: where the camera was the frame before; w: 1 when `history_picture` holds the pass's previous frame, 0
    /// when it does not (the first frame, a gap of a quarter second or more since the pass last ran, a resize).
    pub previous_camera_position: [f32; 4],
}

/// The history picture's binding.
#[allow(dead_code)]
pub const HISTORY_BINDING: u32 = 17;
/// A history older than this (the pass did not run for this long) is not valid.
#[allow(dead_code)]
const HISTORY_MAX_AGE: Duration = Duration::from_millis(250);

/// The atlas's bindings: the first sprite array, the sampler, then the other arrays.
#[allow(dead_code)]
pub const ATLAS_ARRAY: u32 = 8;
#[allow(dead_code)]
pub const ATLAS_SAMPLER: u32 = 9;
#[allow(dead_code)]
pub const ATLAS_MORE: std::ops::RangeInclusive<u32> = 10..=16;
/// The sprite arrays the atlas bindings hold (terrain.wgsl's `SPRITE_ARRAYS` bindings).
#[allow(dead_code)]
pub const ATLAS_ARRAYS: usize = 8;

/// The half-size stage's format (both its pictures).
#[allow(dead_code)]
const HALF_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

#[allow(dead_code)]
struct Output {
    size: [u32; 2],
    view: wgpu::TextureView,
    /// With a history: the picture of the frame before (`view` and this swap each frame), and whether it was drawn.
    spare: Option<wgpu::TextureView>,
    /// The half-size stage's pictures, made the first time a pass with one runs at this size.
    half: Option<[wgpu::TextureView; 2]>,
}

/// A pass's pipelines: `fs_main` alone, or the half-size stage (`fs_half`, writing `extra` + 1 pictures) and the
/// join over the world (`fs_join`).
#[derive(Clone)]
#[allow(dead_code)]
enum Pipelines {
    Whole(wgpu::RenderPipeline),
    Split {
        half: wgpu::RenderPipeline,
        join: wgpu::RenderPipeline,
        extra: bool,
    },
}

/// A pass built: its pipelines, and its module while its `fs_main` may still be built ahead (a pass with a half-size
/// stage: `Ahead`).
#[derive(Clone)]
#[allow(dead_code)]
struct Pass {
    pipelines: Pipelines,
    module: Option<wgpu::ShaderModule>,
}

/// A build thread's stack: naga walks a big pass deeply, and the render thread's stack is no guide.
#[allow(dead_code)]
const BUILD_STACK: usize = 64 << 20;

/// How long after each driver failure a pass is tried again; once these are used up it waits for a new source.
#[allow(dead_code)]
const RETRY_AFTER: [Duration; 2] = [Duration::from_secs(5), Duration::from_secs(30)];

/// Why a pass's pipelines could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum Failure {
    /// The source is at fault: it does not validate, or wgpu refuses its pipelines (a validation error, such as a
    /// binding the layout lacks). The same source fails the same way, so it waits for a new one.
    Invalid(String),
    /// The driver failed to make them (wgpu's internal and out-of-memory errors). On Metal the shader compiler
    /// service can drop its connection (XPC_ERROR_CONNECTION_INTERRUPTED) on a large pass, more so while it is busy
    /// with the game's own pipelines at startup; the next try may work.
    Driver(String),
}

#[allow(dead_code)]
impl Failure {
    /// The failure the error scopes caught, if any (a validation error first: it is the source's fault).
    fn caught(
        validation: Option<wgpu::Error>,
        internal: Option<wgpu::Error>,
        out_of_memory: Option<wgpu::Error>,
    ) -> Option<Self> {
        match (validation, internal.or(out_of_memory)) {
            (Some(e), _) => Some(Self::Invalid(e.to_string())),
            (None, Some(e)) => Some(Self::Driver(e.to_string())),
            (None, None) => None,
        }
    }
}

/// What tells one built pass from another: its source's version, and the bind group layouts it is built for (the same
/// source with the atlas or without, with a history or without, is another pass).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
struct Key {
    version: u64,
    atlas: bool,
    history: bool,
}

/// How many passes are kept (the least lately asked for goes first). Each holds its pipelines in the driver: for a
/// big pass some 50 MiB of the game's memory and 30 to 100 MiB of video memory (measured on an RTX 4070 with a
/// mod's passes of 140 to 260 KiB), so a mod with dozens of them must not keep them all for the whole session. One
/// let go of is quick to have again: the driver's own cache builds it in some 50 ms, off the frame.
#[allow(dead_code)]
const KEPT: usize = 4;
/// How many builds may be under way at once (one asked for meanwhile waits for room): one. The driver's work on a big
/// pass with nothing in its cache takes gigabytes of memory while it lasts; two at once take twice that.
#[allow(dead_code)]
const BUILDS: usize = 1;

/// What a build's thread sends back: the pipelines or why there are none, how long it took, and on what.
#[allow(dead_code)]
struct Done<P> {
    result: Result<P, Failure>,
    took: Duration,
    detail: String,
}

#[allow(dead_code)]
impl<P> Done<P> {
    /// A build whose thread went without a word.
    fn stopped() -> Self {
        Self {
            result: Err(Failure::Driver("its build stopped".into())),
            took: Duration::ZERO,
            detail: String::new(),
        }
    }
}

type Finished<P> = mpsc::Receiver<Done<P>>;

/// What became of a pass asked for.
#[allow(dead_code)]
enum State<P> {
    /// Its build is not started: too many are under way.
    Waiting,
    /// On a thread of its own; `failures` driver failures before this try.
    Building {
        done: Finished<P>,
        failures: u32,
    },
    /// Its pipeline is the `fs_main` that pass `from` is having built ahead (`Ahead`): waiting for that.
    Borrowing {
        from: Key,
    },
    Ready(P),
    /// Invalid: skipped until the mod gives another source.
    Refused,
    /// The driver failed `failures` times, the last at `at`: tried again `RETRY_AFTER[failures - 1]` after it.
    Failed {
        failures: u32,
        at: Instant,
    },
}

/// The `fs_main` of a pass with a half-size stage, built once the pass itself is ready and nothing asked for is being
/// built: the pipeline of the same source without the stage, so a pass that is that (`Passes::want`) need not build it.
#[allow(dead_code)]
enum Ahead<P> {
    No,
    Building(Finished<P>),
    Ready(P),
    Failed,
}

#[allow(dead_code)]
struct Entry<P> {
    key: Key,
    source: Arc<str>,
    state: State<P>,
    ahead: Ahead<P>,
    /// The passes of the same kind (`Passes::want`): what may be drawn in this one's place.
    like: Vec<Key>,
    /// When it was last asked for (`Passes::clock`).
    used: u64,
    /// A newer pass, not of its kind, was asked for while this one was being built: what the build makes is let go
    /// as it lands (a build can't be stopped part way; the driver's own cache keeps what it compiled).
    abandoned: bool,
}

/// The passes asked for so far and what became of each: being built, built and kept, refused. Generic in `P` (a pass's
/// pipelines) and fed by channels, so it is tested without a device or a thread.
#[allow(dead_code)]
struct Passes<P> {
    entries: Vec<Entry<P>>,
    clock: u64,
}

#[allow(dead_code)]
impl<P: Clone> Passes<P> {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
            clock: 0,
        }
    }

    fn entry(&self, key: Key) -> Option<&Entry<P>> {
        self.entries.iter().find(|e| e.key == key)
    }

    fn entry_mut(&mut self, key: Key) -> Option<&mut Entry<P>> {
        self.entries.iter_mut().find(|e| e.key == key)
    }

    /// `key` is asked for, with `source`: noted as the last asked for, and taken in if it is new. A new one of which
    /// a pass held is the same source with more after it, or with less, is of that pass's kind; and if the longer one
    /// is ready and has (or can have) its `fs_main` built ahead, the new one waits for that instead of a build of its
    /// own.
    fn want(&mut self, key: Key, source: &str, can_lend: impl Fn(&P) -> bool) {
        self.clock += 1;
        if let Some(e) = self.entries.iter_mut().find(|e| e.key == key) {
            e.used = self.clock;
            e.abandoned = false;
            self.abandon_all_but(key);
            return;
        }
        let alike = |e: &Entry<P>| {
            e.key.atlas == key.atlas
                && e.key.history == key.history
                && !source.is_empty()
                && !e.source.is_empty()
                && (e.source.starts_with(source) || source.starts_with(&*e.source))
        };
        let like: Vec<Key> = self
            .entries
            .iter()
            .filter(|e| alike(e))
            .map(|e| e.key)
            .collect();
        let lends = |e: &&Entry<P>| {
            like.contains(&e.key)
                && e.source.len() > source.len()
                && match (&e.state, &e.ahead) {
                    (State::Ready(_), Ahead::Building(_) | Ahead::Ready(_)) => true,
                    (State::Ready(p), Ahead::No) => can_lend(p),
                    _ => false,
                }
        };
        let from = self
            .entries
            .iter()
            .filter(lends)
            .max_by_key(|e| e.used)
            .map(|e| e.key);
        for e in &mut self.entries {
            if like.contains(&e.key) {
                e.like.push(key);
            }
        }
        self.entries.push(Entry {
            key,
            source: Arc::from(source),
            state: from.map_or(State::Waiting, |from| State::Borrowing { from }),
            ahead: Ahead::No,
            like,
            used: self.clock,
            abandoned: false,
        });
        self.abandon_all_but(key);
    }

    /// The newest pass asked for wins: the others not started yet are forgotten, and those being built that are not
    /// of its kind are let go of as they land (`abandoned`; one of its kind is kept: it stands in for this one). So
    /// passes handed over one after another never pile up builds, and none is built that nobody wants any more.
    /// Passes already built stay kept (`KEPT`).
    fn abandon_all_but(&mut self, key: Key) {
        let like = self.entry(key).map(|e| e.like.clone()).unwrap_or_default();
        let gone: Vec<Key> = self
            .entries
            .iter()
            .filter(|e| e.key != key)
            .filter(|e| matches!(e.state, State::Waiting | State::Borrowing { .. }))
            .map(|e| e.key)
            .collect();
        for e in &mut self.entries {
            if e.key != key && !like.contains(&e.key) && matches!(e.state, State::Building { .. }) {
                e.abandoned = true;
            }
        }
        self.forget(&gone);
    }

    /// Lets go of these passes' entries altogether.
    fn forget(&mut self, gone: &[Key]) {
        if gone.is_empty() {
            return;
        }
        self.entries.retain(|e| !gone.contains(&e.key));
        for e in &mut self.entries {
            e.like.retain(|k| !gone.contains(k));
            if let State::Borrowing { from } = e.state
                && gone.contains(&from)
            {
                e.state = State::Waiting;
            }
        }
    }

    /// Whether `key`'s build is over: built, refused, or failed in the driver (tried again later, drawn if that
    /// works).
    fn settled(&self, key: Key) -> bool {
        self.entry(key).is_some_and(|e| {
            matches!(
                e.state,
                State::Ready(_) | State::Refused | State::Failed { .. }
            )
        })
    }

    /// What `render.post-ready` answers for `key`: a frame given it is drawn with it by now (the pass itself, or the
    /// same pass at its other quality standing in while it is built), or never will be (refused, failed in the
    /// driver). A mod waiting on it never waits for a pass that will not come, nor for one whose stand-in draws.
    fn answered(&self, key: Key) -> bool {
        self.settled(key) || self.drawn(key).is_some()
    }

    fn building(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| matches!(e.state, State::Building { .. }))
            .count()
    }

    /// Whether `key`'s build is to start now, and if so after how many driver failures and with which pipelines lent
    /// to it (the `fs_main` built ahead for a longer pass of its kind: the build is then naga's check alone). It is
    /// new and there is room, or it failed in the driver and its next try is due, or what it waited to borrow is
    /// ready, or will never be.
    fn next(
        &self,
        key: Key,
        now: Instant,
        can_lend: impl Fn(&P) -> bool,
    ) -> Option<(u32, Option<P>)> {
        let room = self.building() < BUILDS;
        match &self.entry(key)?.state {
            State::Waiting => room.then_some((0, None)),
            State::Failed { failures, at } => {
                let due = RETRY_AFTER
                    .get(*failures as usize - 1)
                    .is_some_and(|&wait| now >= *at + wait);
                (room && due).then_some((*failures, None))
            }
            State::Borrowing { from } => match self.entry(*from).map(|l| (&l.state, &l.ahead)) {
                Some((State::Ready(_), Ahead::Ready(p))) => Some((0, Some(p.clone()))),
                Some((State::Ready(_), Ahead::Building(_))) => None,
                Some((State::Ready(p), Ahead::No)) if can_lend(p) => None,
                _ => room.then_some((0, None)),
            },
            State::Building { .. } | State::Ready(_) | State::Refused => None,
        }
    }

    /// A pass asked for earlier whose build can start now though no frame may ask for it any more (a mod has a pass
    /// built ahead by giving it for a frame): one that waited for room, or for what it borrows. The last asked for
    /// first. (One that failed in the driver is tried again only when it is asked for.)
    fn idle_due(&self, now: Instant, can_lend: impl Fn(&P) -> bool) -> Option<Key> {
        self.entries
            .iter()
            .filter(|e| matches!(e.state, State::Waiting | State::Borrowing { .. }))
            .filter(|e| self.next(e.key, now, &can_lend).is_some())
            .max_by_key(|e| e.used)
            .map(|e| e.key)
    }

    /// `key`'s build is under way.
    fn started(&mut self, key: Key, done: Finished<P>, failures: u32) {
        if let Some(e) = self.entry_mut(key) {
            e.state = State::Building { done, failures };
        }
    }

    /// `key`'s build could not start: as a driver failure.
    fn not_started(&mut self, key: Key, failures: u32, now: Instant) {
        if let Some(e) = self.entry_mut(key) {
            e.state = State::Failed {
                failures: failures + 1,
                at: now,
            };
        }
    }

    /// Takes in the builds that have finished, logging each; `wait`: after waiting for that pass's (and for the one
    /// it waits to borrow from).
    fn poll(&mut self, now: Instant, wait: Option<Key>) {
        let lender = wait.and_then(|k| match self.entry(k)?.state {
            State::Borrowing { from } => Some(from),
            _ => None,
        });
        let mut dropped = Vec::new();
        for e in &mut self.entries {
            if let State::Building { done, failures } = &e.state {
                let got = if wait == Some(e.key) {
                    Some(done.recv().unwrap_or_else(|_| Done::stopped()))
                } else {
                    match done.try_recv() {
                        Ok(d) => Some(d),
                        Err(mpsc::TryRecvError::Empty) => None,
                        Err(mpsc::TryRecvError::Disconnected) => Some(Done::stopped()),
                    }
                };
                if let Some(done) = got {
                    if e.abandoned {
                        match &done.result {
                            Ok(_) => log::info!(
                                "Horizon: a mod's post pass built in {} ms, no longer asked for: let go",
                                done.took.as_millis()
                            ),
                            Err(Failure::Invalid(why) | Failure::Driver(why)) => {
                                log::warn!(
                                    "Horizon: a mod's post pass did not compile (no longer asked for): {why}"
                                );
                            }
                        }
                        dropped.push(e.key);
                        continue;
                    }
                    e.state = Self::landed(done, *failures, now);
                }
            }
            if let Ahead::Building(done) = &e.ahead {
                let got = if lender == Some(e.key) {
                    Some(done.recv().unwrap_or_else(|_| Done::stopped()))
                } else {
                    match done.try_recv() {
                        Ok(d) => Some(d),
                        Err(mpsc::TryRecvError::Empty) => None,
                        Err(mpsc::TryRecvError::Disconnected) => Some(Done::stopped()),
                    }
                };
                e.ahead = match got {
                    None => continue,
                    Some(Done {
                        result: Ok(p),
                        took,
                        ..
                    }) => {
                        log::info!(
                            "Horizon: a mod's post pass's fs_main built ahead in {} ms (the pass without its half-size stage)",
                            took.as_millis()
                        );
                        Ahead::Ready(p)
                    }
                    Some(Done {
                        result: Err(Failure::Invalid(e) | Failure::Driver(e)),
                        ..
                    }) => {
                        log::info!("Horizon: a mod's post pass's fs_main was not built ahead: {e}");
                        Ahead::Failed
                    }
                };
            }
        }
        self.forget(&dropped);
    }

    /// What became of a build that came to `done` at `now`, after `failures` driver failures; logged.
    fn landed(done: Done<P>, failures: u32, now: Instant) -> State<P> {
        match done.result {
            Ok(p) => {
                if failures > 0 {
                    log::info!(
                        "Horizon: a mod's post pass compiled on try {}",
                        failures + 1
                    );
                }
                log::info!(
                    "Horizon: a mod's post pass built in {} ms{}",
                    done.took.as_millis(),
                    done.detail
                );
                State::Ready(p)
            }
            Err(Failure::Invalid(e)) => {
                log::warn!(
                    "Horizon: a mod's post pass did not compile: {e}\n\
                     The pass is skipped until the mod gives another."
                );
                State::Refused
            }
            Err(Failure::Driver(e)) => {
                let tries = failures + 1;
                match RETRY_AFTER.get(failures as usize) {
                    Some(wait) => log::warn!(
                        "Horizon: a mod's post pass did not compile/link in the driver (try {tries}): {e}\n\
                         The pass is skipped, and tried again in {} s.",
                        wait.as_secs()
                    ),
                    None => log::warn!(
                        "Horizon: a mod's post pass did not compile/link in the driver (try {tries}): {e}\n\
                         The pass is skipped until the mod gives another."
                    ),
                }
                State::Failed {
                    failures: tries,
                    at: now,
                }
            }
        }
    }

    /// The pass to draw when `key` is asked for: itself if it is ready, else the ready pass of its kind asked for
    /// last (the same source with the half-size stage or without: the parameters mean the same to it), else none.
    fn drawn(&self, key: Key) -> Option<Key> {
        let e = self.entry(key)?;
        if matches!(e.state, State::Ready(_)) {
            return Some(key);
        }
        e.like
            .iter()
            .filter_map(|k| self.entry(*k))
            .filter(|l| matches!(l.state, State::Ready(_)))
            .max_by_key(|l| l.used)
            .map(|l| l.key)
    }

    fn get(&self, key: Key) -> Option<&P> {
        match &self.entry(key)?.state {
            State::Ready(p) => Some(p),
            _ => None,
        }
    }

    /// The pass whose `fs_main` is to be built ahead now, one at a time: the one a pass waits to borrow from first;
    /// else, and only while nothing asked for is being built, the ready pass asked for last that can lend
    /// (`can_lend`: it has a half-size stage) and has no shorter pass of its kind held already.
    fn ahead_due(&self, can_lend: impl Fn(&P) -> bool) -> Option<Key> {
        if self
            .entries
            .iter()
            .any(|e| matches!(e.ahead, Ahead::Building(_)))
        {
            return None;
        }
        let lends = |e: &Entry<P>| matches!((&e.state, &e.ahead), (State::Ready(p), Ahead::No) if can_lend(p));
        let borrowed = self
            .entries
            .iter()
            .filter_map(|e| match e.state {
                State::Borrowing { from } => self.entry(from),
                _ => None,
            })
            .find(|l| lends(l));
        if let Some(l) = borrowed {
            return Some(l.key);
        }
        if self
            .entries
            .iter()
            .any(|e| matches!(e.state, State::Waiting | State::Building { .. }))
        {
            return None;
        }
        let has_shorter = |e: &Entry<P>| {
            e.like
                .iter()
                .filter_map(|k| self.entry(*k))
                .any(|l| l.source.len() < e.source.len())
        };
        self.entries
            .iter()
            .filter(|e| lends(e) && !has_shorter(e))
            .max_by_key(|e| e.used)
            .map(|e| e.key)
    }

    /// `key`'s `fs_main` is being built ahead (none: its build could not start).
    fn ahead_started(&mut self, key: Key, done: Option<Finished<P>>) {
        if let Some(e) = self.entry_mut(key) {
            e.ahead = done.map_or(Ahead::Failed, Ahead::Building);
        }
    }

    /// Lets go of the passes least lately asked for beyond `KEPT`, but `keep` and those with a build under way.
    fn trim(&mut self, keep: Key) {
        while self.entries.len() > KEPT {
            let idle = |e: &Entry<P>| {
                e.key != keep
                    && !matches!(e.state, State::Building { .. })
                    && !matches!(e.ahead, Ahead::Building(_))
            };
            let Some(i) = (0..self.entries.len())
                .filter(|&i| idle(&self.entries[i]))
                .min_by_key(|&i| self.entries[i].used)
            else {
                break;
            };
            let gone = self.entries.swap_remove(i).key;
            for e in &mut self.entries {
                e.like.retain(|k| *k != gone);
            }
        }
    }
}

/// What `validate` found in a pass: whether it has a half-size stage, and if so whether `fs_half` writes a second
/// picture (location 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
enum Stages {
    Whole,
    Split { extra: bool },
}

/// A pass's bind group layouts: the whole pass's (and the half-size stage's), and the join's (the same, and the
/// half-size stage's two pictures at 6 and 7).
#[allow(dead_code)]
struct Layouts {
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    join_layout: wgpu::BindGroupLayout,
    join_pipeline_layout: wgpu::PipelineLayout,
}

pub struct ModPost {
    format: wgpu::TextureFormat,
    /// Without the atlas, and with it (bindings 8 to 16); each without a history and with one (binding 17): indexed
    /// `atlas + 2 * history`.
    layouts: [Layouts; 4],
    /// The block sprite arrays and their sampler, for a pass with the atlas (`set_atlas`).
    atlas: Option<([wgpu::TextureView; ATLAS_ARRAYS], wgpu::Sampler)>,
    /// The pass this frame draws (`prepare`): the one asked for, or one of its kind standing in for it.
    drawing: Option<Key>,
    /// The previous frame's camera and when the pass last ran (a history's reprojection and validity).
    previous: Option<([[f32; 4]; 4], [[f32; 4]; 4], [f32; 4], Instant)>,
    /// Whether the spare picture holds a frame the pass drew.
    history_drawn: bool,
    linear: wgpu::Sampler,
    nearest: wgpu::Sampler,
    uniform: wgpu::Buffer,
    /// `mod_data`, and the version of the mod's data in it (0: none, the one word 0).
    data: wgpu::Buffer,
    data_version: u64,
    /// The passes asked for so far: built, being built, refused.
    passes: Passes<Pass>,
    /// Builds still to fail as the driver would (`HORIZON_DEBUG_MOD_POST_FAIL`).
    fail_builds: u32,
    /// Whether a pass with a half-size stage has its `fs_main` built ahead (`HORIZON_MOD_POST_AHEAD=1`; else not).
    ahead: bool,
    output: Option<Output>,
    started: std::time::Instant,
    frames: u32,
}

impl ModPost {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let fragment = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let texture = |binding, sample_type| {
            fragment(
                binding,
                wgpu::BindingType::Texture {
                    sample_type,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            )
        };
        let entries = [
            texture(0, wgpu::TextureSampleType::Float { filterable: true }),
            texture(1, wgpu::TextureSampleType::Depth),
            fragment(
                2,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
            fragment(
                3,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
            ),
            fragment(
                4,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
            fragment(
                5,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
            texture(6, wgpu::TextureSampleType::Float { filterable: true }),
            texture(7, wgpu::TextureSampleType::Float { filterable: true }),
        ];
        let array = |binding| {
            fragment(
                binding,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
            )
        };
        let atlas: Vec<_> = std::iter::once(array(ATLAS_ARRAY))
            .chain([fragment(
                ATLAS_SAMPLER,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            )])
            .chain(ATLAS_MORE.map(array))
            .collect();
        let history = fragment(
            HISTORY_BINDING,
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
        );
        let layouts = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            });
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[Some(&layout)],
                ..Default::default()
            });
            (layout, pipeline_layout)
        };
        let both = |with_atlas: bool, with_history: bool| {
            let extra: Vec<_> = (if with_atlas { &atlas[..] } else { &[] })
                .iter()
                .copied()
                .chain(with_history.then_some(history))
                .collect();
            let whole: Vec<_> = entries[..6].iter().chain(&extra).copied().collect();
            let join: Vec<_> = entries.iter().chain(&extra).copied().collect();
            let (layout, pipeline_layout) = layouts("Horizon mod post", &whole);
            let (join_layout, join_pipeline_layout) = layouts("Horizon mod post join", &join);
            Layouts {
                layout,
                pipeline_layout,
                join_layout,
                join_pipeline_layout,
            }
        };
        let sampler = |label, filter| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some(label),
                mag_filter: filter,
                min_filter: filter,
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                ..Default::default()
            })
        };
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Horizon mod post frame"),
            size: std::mem::size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            format,
            layouts: [
                both(false, false),
                both(true, false),
                both(false, true),
                both(true, true),
            ],
            atlas: None,
            drawing: None,
            previous: None,
            history_drawn: false,
            linear: sampler("Horizon mod post linear", wgpu::FilterMode::Linear),
            nearest: sampler("Horizon mod post nearest", wgpu::FilterMode::Nearest),
            uniform,
            data: data_buffer(device, &[0]),
            data_version: 0,
            passes: Passes::new(),
            fail_builds: std::env::var("HORIZON_DEBUG_MOD_POST_FAIL")
                .ok()
                .and_then(|n| n.trim().parse().ok())
                .unwrap_or(0),
            ahead: ahead_asked(std::env::var("HORIZON_MOD_POST_AHEAD").ok().as_deref()),
            output: None,
            started: std::time::Instant::now(),
            frames: 0,
        }
    }

    /// The mod's data for `mod_data` (none: the one word 0), uploaded when its version is new: written into the
    /// buffer when it is the same size, else in a new buffer of its size (the bind group is made each frame).
    pub fn set_data(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        data: Option<(&[u32], u64)>,
    ) {
        let (words, version) = match data {
            Some((words, version)) if !words.is_empty() => (words, version),
            _ => (&[0u32][..], 0),
        };
        if version == self.data_version {
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(words);
        if self.data.size() == bytes.len() as u64 {
            queue.write_buffer(&self.data, 0, bytes);
        } else {
            self.data = data_buffer(device, words);
        }
        self.data_version = version;
    }

    /// The block sprite arrays (each a `D2Array` view; the game's first, then the others or a 1-layer stand-in) and
    /// the sampler the terrain samples them with, for a pass with the atlas. Given again when the views change (the
    /// Mipmap Levels option).
    pub fn set_atlas(&mut self, arrays: &[wgpu::TextureView], sampler: &wgpu::Sampler) {
        let Some(first) = arrays.first() else {
            return;
        };
        let views = std::array::from_fn(|i| arrays.get(i).unwrap_or(first).clone());
        self.atlas = Some((views, sampler.clone()));
    }

    /// What `render.post-ready` answers for `version` (`Passes::answered`): a frame given it is drawn with it or
    /// with its other quality, or its build failed.
    pub fn settled(&self, version: u64, atlas: bool, history: bool) -> bool {
        self.passes.answered(Key {
            version,
            atlas,
            history,
        })
    }

    /// Has `source` (without the prelude) built if `version` is new, or if it failed in the driver and its next try
    /// is due, on a thread of its own; with the atlas's bindings when `atlas` (the mod has capability `atlas`). True
    /// when there is a pass to draw: this one, or while it is not ready one of its kind that is (`Passes::drawn`).
    /// While there is none the frame is drawn without it. Only on macOS does the frame wait for the build.
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        version: u64,
        source: &str,
        atlas: bool,
        history: bool,
    ) -> bool {
        let wait = cfg!(target_os = "macos");
        self.prepare_at(
            device,
            version,
            source,
            atlas,
            history,
            wait,
            Instant::now(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_at(
        &mut self,
        device: &wgpu::Device,
        version: u64,
        source: &str,
        atlas: bool,
        history: bool,
        wait: bool,
        now: Instant,
    ) -> bool {
        self.drawing = None;
        if atlas && self.atlas.is_none() {
            self.tend_at(device, now);
            return false;
        }
        let key = Key {
            version,
            atlas,
            history,
        };
        let lends = |p: &Pass| p.module.is_some();
        self.passes.want(key, source, lends);
        // (a frame that waits: for the build; or for what the pass borrows, then for naga's check of it)
        for _ in 0..4 {
            self.passes.poll(now, wait.then_some(key));
            self.build_ahead(device);
            match self.passes.next(key, now, lends) {
                Some((failures, lend)) => self.start(device, key, failures, lend, now),
                None => {
                    let under_way = self.passes.entry(key).is_some_and(|e| {
                        matches!(e.state, State::Building { .. } | State::Borrowing { .. })
                    });
                    if !under_way {
                        break;
                    }
                }
            }
            if !wait {
                break;
            }
        }
        self.start_idle(device, now);
        self.forget_modules();
        self.passes.trim(key);
        self.drawing = self.passes.drawn(key);
        self.drawing.is_some()
    }

    /// Starts the builds of the passes asked for on earlier frames that could not start then (`Passes::idle_due`).
    fn start_idle(&mut self, device: &wgpu::Device, now: Instant) {
        let lends = |p: &Pass| p.module.is_some();
        while let Some(key) = self.passes.idle_due(now, lends) {
            let Some((failures, lend)) = self.passes.next(key, now, lends) else {
                break;
            };
            self.start(device, key, failures, lend, now);
        }
    }

    /// A frame without a pass: the builds under way are taken in (and logged) all the same, and what is due is
    /// started: an `fs_main` to be built ahead, a pass asked for earlier that waited for room.
    pub fn tend(&mut self, device: &wgpu::Device) {
        self.tend_at(device, Instant::now());
    }

    fn tend_at(&mut self, device: &wgpu::Device, now: Instant) {
        self.passes.poll(now, None);
        self.build_ahead(device);
        self.start_idle(device, now);
        self.forget_modules();
    }

    /// A pass whose `fs_main` was built ahead, or could not be, has no more use for its module.
    fn forget_modules(&mut self) {
        for e in &mut self.passes.entries {
            if matches!(e.ahead, Ahead::Ready(_) | Ahead::Failed)
                && let State::Ready(p) = &mut e.state
            {
                p.module = None;
            }
        }
    }

    /// Starts `key`'s build on a thread of its own: naga's check of the source, then its pipelines; or, with `lend`
    /// (the `fs_main` built ahead for the same source with a half-size stage after it), the check alone, if it finds
    /// no stage in this one.
    fn start(
        &mut self,
        device: &wgpu::Device,
        key: Key,
        failures: u32,
        lend: Option<Pass>,
        now: Instant,
    ) {
        let Some(source) = self.passes.entry(key).map(|e| e.source.clone()) else {
            return;
        };
        let fail = lend.is_none() && self.fail_builds > 0;
        if fail {
            self.fail_builds -= 1;
        }
        let layouts = &self.layouts[usize::from(key.atlas) + 2 * usize::from(key.history)];
        let (whole, join) = (
            layouts.pipeline_layout.clone(),
            layouts.join_pipeline_layout.clone(),
        );
        let (device, format, keep_module) = (device.clone(), self.format, self.ahead);
        let lent = lend.is_some();
        let (send, done) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("mod post pass".into())
            .stack_size(BUILD_STACK)
            .spawn(move || {
                // (behind the frames and the ticks: neither waits for this)
                sunrise_threads::behind_server();
                let started = Instant::now();
                let full = format!("{PRELUDE}\n{source}");
                let mut detail = String::new();
                let result = validate(&full)
                    .map_err(Failure::Invalid)
                    .and_then(|stages| {
                        let checked = started.elapsed();
                        match (stages, lend) {
                            (Stages::Whole, Some(pass)) => {
                                detail =
                                    " (naga's check alone: its fs_main was built ahead)".into();
                                Ok(pass)
                            }
                            _ => build(
                                &device,
                                [&whole, &join],
                                format,
                                &full,
                                stages,
                                keep_module,
                                fail,
                                checked,
                                &mut detail,
                            ),
                        }
                    });
                let _ = send.send(Done {
                    result,
                    took: started.elapsed(),
                    detail,
                });
            });
        match thread {
            Ok(_) => {
                if !lent {
                    log::info!(
                        "Horizon: a mod's post pass is being built ({} KiB; the frames go on without it)",
                        self.passes.entry(key).map_or(0, |e| e.source.len() >> 10)
                    );
                }
                self.passes.started(key, done, failures);
            }
            Err(e) => {
                log::warn!("Horizon: a mod's post pass was not built: {e}");
                self.passes.not_started(key, failures, now);
            }
        }
    }

    /// Starts the build of the `fs_main` due to be built ahead (`Passes::ahead_due`), if any, on a thread of its own.
    fn build_ahead(&mut self, device: &wgpu::Device) {
        if !self.ahead {
            return;
        }
        let Some(key) = self.passes.ahead_due(|p: &Pass| p.module.is_some()) else {
            return;
        };
        let Some(module) = self.passes.get(key).and_then(|p| p.module.clone()) else {
            return;
        };
        let layouts = &self.layouts[usize::from(key.atlas) + 2 * usize::from(key.history)];
        let (device, whole, format) =
            (device.clone(), layouts.pipeline_layout.clone(), self.format);
        let (send, done) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("mod post pass ahead".into())
            .stack_size(BUILD_STACK)
            .spawn(move || {
                sunrise_threads::behind_server();
                let started = Instant::now();
                let result = scoped(&device, || {
                    pipeline(&device, &module, &whole, "fs_main", &[target(format)])
                })
                .map(|p| Pass {
                    pipelines: Pipelines::Whole(p),
                    module: None,
                });
                let _ = send.send(Done {
                    result,
                    took: started.elapsed(),
                    detail: String::new(),
                });
            });
        self.passes
            .ahead_started(key, thread.is_ok().then_some(done));
    }

    /// Draw the pass `prepare` found to draw over the world's `color` and `depth` (`size` pixels), and return its
    /// picture. Call after `prepare` said there is one.
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        color: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        size: [u32; 2],
        mut frame: FrameUniform,
    ) -> &wgpu::TextureView {
        if self.output.as_ref().is_none_or(|o| o.size != size) {
            let view = picture(device, "Horizon mod post picture", size, self.format);
            self.output = Some(Output {
                size,
                view,
                spare: None,
                half: None,
            });
            self.history_drawn = false;
        }
        let now = Instant::now();
        let drawing = self.drawing.unwrap_or(Key {
            version: 0,
            atlas: false,
            history: false,
        });
        if drawing.history {
            let output = self.output.as_mut().expect("made above");
            // (the picture drawn last frame becomes the history, and the other is drawn into)
            let spare = output.spare.get_or_insert_with(|| {
                picture(device, "Horizon mod post history", size, self.format)
            });
            std::mem::swap(&mut output.view, spare);
            let fresh = self
                .previous
                .is_some_and(|(.., at)| now.duration_since(at) < HISTORY_MAX_AGE);
            let valid = self.history_drawn && fresh;
            let (pv, pp, pc) = match self.previous {
                Some((v, p, c, _)) => (v, p, c),
                None => (frame.view, frame.projection, frame.camera_position),
            };
            frame.previous_view = pv;
            frame.previous_projection = pp;
            frame.previous_camera_position = [pc[0], pc[1], pc[2], if valid { 1.0 } else { 0.0 }];
            self.history_drawn = true;
        }
        self.previous = Some((frame.view, frame.projection, frame.camera_position, now));
        let pipelines = self.passes.get(drawing).map(|p| &p.pipelines);
        let split = matches!(pipelines, Some(Pipelines::Split { .. }));
        let output = self.output.as_mut().expect("made above");
        if split && output.half.is_none() {
            // (half the width and height, rounded up: each of its pixels stands for two by two of the world's)
            let half = [size[0].div_ceil(2), size[1].div_ceil(2)];
            output.half = Some([
                picture(device, "Horizon mod post half", half, HALF_FORMAT),
                picture(device, "Horizon mod post half extra", half, HALF_FORMAT),
            ]);
        }
        let output = self.output.as_ref().expect("made above");
        let (w, h) = (size[0] as f32, size[1] as f32);
        frame.resolution = [w, h, 1.0 / w, 1.0 / h];
        frame.time[0] = self.started.elapsed().as_secs_f32();
        frame.time[1] = self.frames as f32;
        self.frames = self.frames.wrapping_add(1);
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&frame));
        let mut entries = vec![
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(color),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(depth),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&self.linear),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(&self.nearest),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: self.uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: self.data.as_entire_binding(),
            },
        ];
        let layouts = &self.layouts[usize::from(drawing.atlas) + 2 * usize::from(drawing.history)];
        if drawing.history
            && let Some(spare) = &output.spare
        {
            entries.push(wgpu::BindGroupEntry {
                binding: HISTORY_BINDING,
                resource: wgpu::BindingResource::TextureView(spare),
            });
        }
        if drawing.atlas
            && let Some((arrays, sampler)) = &self.atlas
        {
            let bindings = std::iter::once(ATLAS_ARRAY).chain(ATLAS_MORE);
            entries.extend(
                bindings
                    .zip(arrays)
                    .map(|(binding, view)| wgpu::BindGroupEntry {
                        binding,
                        resource: wgpu::BindingResource::TextureView(view),
                    }),
            );
            entries.push(wgpu::BindGroupEntry {
                binding: ATLAS_SAMPLER,
                resource: wgpu::BindingResource::Sampler(sampler),
            });
        }
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Horizon mod post"),
            layout: &layouts.layout,
            entries: &entries,
        });
        let draw = |encoder: &mut wgpu::CommandEncoder,
                    targets: &[Option<&wgpu::TextureView>],
                    pipeline: &wgpu::RenderPipeline,
                    group: &wgpu::BindGroup| {
            let attachments: Vec<_> = targets
                .iter()
                .map(|t| {
                    t.map(|view| wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })
                })
                .collect();
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Horizon mod post"),
                color_attachments: &attachments,
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        };
        match pipelines {
            Some(Pipelines::Whole(pipeline)) => {
                draw(encoder, &[Some(&output.view)], pipeline, &group);
            }
            Some(Pipelines::Split { half, join, extra }) => {
                let [first, second] = output.half.as_ref().expect("made above");
                draw(
                    encoder,
                    &[Some(first), extra.then_some(second)],
                    half,
                    &group,
                );
                entries.extend([
                    wgpu::BindGroupEntry {
                        binding: 6,
                        resource: wgpu::BindingResource::TextureView(first),
                    },
                    wgpu::BindGroupEntry {
                        binding: 7,
                        resource: wgpu::BindingResource::TextureView(second),
                    },
                ]);
                let join_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Horizon mod post join"),
                    layout: &layouts.join_layout,
                    entries: &entries,
                });
                draw(encoder, &[Some(&output.view)], join, &join_group);
            }
            _ => {}
        }
        &output.view
    }
}

/// Whether `HORIZON_MOD_POST_AHEAD` asks for the `fs_main` of a pass with a half-size stage to be built ahead: only
/// when it says so (1), since that is a second heavy build of the driver's for every such pass.
fn ahead_asked(var: Option<&str>) -> bool {
    var.is_some_and(|v| v.trim() == "1")
}

fn target(format: wgpu::TextureFormat) -> Option<wgpu::ColorTargetState> {
    Some(wgpu::ColorTargetState {
        format,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    })
}

/// The pipeline of a pass's fragment entry point `entry`, drawing into `targets`.
fn pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    entry: &str,
    targets: &[Option<wgpu::ColorTargetState>],
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Horizon mod post"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("horizon_mod_post_vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            targets,
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// What `make` makes on the device, under error scopes for every kind of error: a pass whose bindings do not match
/// the layout, or one the driver fails to compile, is an error to log, not a device fault (with no scope wgpu's
/// default handler panics, which ends the game). The scopes are the calling thread's own (wgpu keeps them by thread),
/// so each thread of a build has its own.
pub(super) fn scoped<T>(device: &wgpu::Device, make: impl FnOnce() -> T) -> Result<T, Failure> {
    // popped in the reverse order
    let out_of_memory = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let made = make();
    let validation = pollster::block_on(validation.pop());
    let internal = pollster::block_on(internal.pop());
    let out_of_memory = pollster::block_on(out_of_memory.pop());
    match Failure::caught(validation, internal, out_of_memory) {
        Some(failure) => Err(failure),
        None => Ok(made),
    }
}

/// A pass's module and pipelines from its whole `source` (the prelude included), on the calling thread: a build's
/// own. The two pipelines of a half-size stage are made at once, `fs_half` on one more thread: the driver's work on
/// each is most of a big pass's build. `layouts`: the whole pass's (and the half-size stage's) and the join's.
/// `detail` is given what took how long, for the log.
#[allow(clippy::too_many_arguments)]
fn build(
    device: &wgpu::Device,
    [whole, join]: [&wgpu::PipelineLayout; 2],
    format: wgpu::TextureFormat,
    source: &str,
    stages: Stages,
    keep_module: bool,
    fail: bool,
    checked: Duration,
    detail: &mut String,
) -> Result<Pass, Failure> {
    let at = Instant::now();
    let module = scoped(device, || {
        device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Horizon mod post"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        })
    })?;
    let naga = (checked + at.elapsed()).as_millis();
    let timed =
        |entry: &str, layout: &wgpu::PipelineLayout, targets: &[Option<wgpu::ColorTargetState>]| {
            let at = Instant::now();
            scoped(device, || pipeline(device, &module, layout, entry, targets))
                .map(|p| (p, at.elapsed().as_millis()))
        };
    let pipelines = match stages {
        Stages::Whole => {
            let (main, took) = timed("fs_main", whole, &[target(format)])?;
            *detail = format!(" (naga {naga} ms, fs_main {took} ms)");
            Pipelines::Whole(main)
        }
        Stages::Split { extra } => {
            let half_targets = [target(HALF_FORMAT), target(HALF_FORMAT).filter(|_| extra)];
            let (half, joined) = if cfg!(target_os = "ios") {
                // On iOS, build sequentially on this worker thread so MTLCompilerService never
                // compiles two giant raymarch stages simultaneously under mobile Jetsam limits.
                let half = timed("fs_half", whole, &half_targets);
                let joined = if half.is_ok() {
                    timed("fs_join", join, &[target(format)])
                } else {
                    Err(Failure::Driver("skipped after fs_half failure".into()))
                };
                (half, joined)
            } else {
                std::thread::scope(|s| {
                    let half = std::thread::Builder::new()
                        .name("mod post pass half".into())
                        .stack_size(BUILD_STACK)
                        .spawn_scoped(s, || {
                            sunrise_threads::behind_server();
                            timed("fs_half", whole, &half_targets)
                        });
                    let joined = timed("fs_join", join, &[target(format)]);
                    let half = match half {
                        Ok(half) => half
                            .join()
                            .unwrap_or_else(|_| Err(Failure::Driver("its build stopped".into()))),
                        // (no thread to be had: here, after the other)
                        Err(_) => timed("fs_half", whole, &half_targets),
                    };
                    (half, joined)
                })
            };
            let ((half, half_took), (join, join_took)) = (half?, joined?);
            *detail =
                format!(" (naga {naga} ms, fs_half {half_took} ms beside fs_join {join_took} ms)");
            Pipelines::Split { half, join, extra }
        }
    };
    if fail {
        return Err(Failure::Driver(
            "HORIZON_DEBUG_MOD_POST_FAIL: a driver failure, as on Metal: \
             Compilation failed due to an interrupted connection: XPC_ERROR_CONNECTION_INTERRUPTED"
                .into(),
        ));
    }
    let module = (keep_module && matches!(stages, Stages::Split { .. })).then_some(module);
    Ok(Pass { pipelines, module })
}

/// A picture a pass draws into and a later one reads.
fn picture(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                // (the tests read the pictures back)
                | if cfg!(test) {
                    wgpu::TextureUsages::COPY_SRC
                } else {
                    wgpu::TextureUsages::empty()
                },
            view_formats: &[],
        })
        .create_view(&Default::default())
}

/// A storage buffer holding `words` (at least one).
fn data_buffer(device: &wgpu::Device, words: &[u32]) -> wgpu::Buffer {
    use wgpu::util::DeviceExt;
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Horizon mod post data"),
        contents: bytemuck::cast_slice(words),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    })
}

/// Parse and validate a whole pass (prelude included) before wgpu sees it, so a broken one is an error, not a
/// device fault; and find whether it has a half-size stage.
fn validate(source: &str) -> Result<Stages, String> {
    let module = naga::front::wgsl::parse_str(source).map_err(|e| e.emit_to_string(source))?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .map_err(|e| e.emit_to_string(source))?;
    let entry = |name: &str| {
        module
            .entry_points
            .iter()
            .position(|e| e.name == name && e.stage == naga::ShaderStage::Fragment)
    };
    if entry("fs_main").is_none() {
        return Err("no `@fragment fn fs_main`".into());
    }
    let half = match (entry("fs_half"), entry("fs_join")) {
        (None, None) => return Ok(Stages::Whole),
        (Some(half), Some(_)) => half,
        _ => {
            return Err(
                "a half-size stage needs both `@fragment fn fs_half` and `fn fs_join`".into(),
            );
        }
    };
    // the half-size stage writes its pictures at locations 0 and (if it likes) 1, and cannot read them
    let locations = match &module.entry_points[half].function.result {
        Some(naga::FunctionResult {
            binding: Some(naga::Binding::Location { location, .. }),
            ..
        }) => vec![*location],
        Some(naga::FunctionResult { ty, binding: None }) => match &module.types[*ty].inner {
            naga::TypeInner::Struct { members, .. } => members
                .iter()
                .filter_map(|m| match m.binding {
                    Some(naga::Binding::Location { location, .. }) => Some(location),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    if !locations.contains(&0) || locations.iter().any(|&l| l > 1) {
        return Err("`fs_half` writes location 0 and at most location 1".into());
    }
    let uses = info.get_entry_point(half);
    for (handle, var) in module.global_variables.iter() {
        if !uses[handle].is_empty()
            && var
                .binding
                .as_ref()
                .is_some_and(|b| b.group == 0 && (b.binding == 6 || b.binding == 7))
        {
            return Err("`fs_half` reads the pictures it draws (bindings 6 and 7)".into());
        }
    }
    Ok(Stages::Split {
        extra: locations.contains(&1),
    })
}
