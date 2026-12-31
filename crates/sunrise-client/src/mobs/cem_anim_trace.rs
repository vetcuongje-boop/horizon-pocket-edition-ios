//! Slim port of pocket's `cem_anim_trace.rs`: Sunrise's `Animation` has no
//! `trace_vars`, so the per-frame `sample()` and its callers' hooks are omitted;
//! what remains is the trace start and the first-person hand-pose sample the
//! iOS client calls (`cem_anim::trace_hand_pose`).
//! Optional, local-only player trace. Never block the render thread on disk I/O.
use std::{
    cell::Cell,
    io::Write,
    sync::{
        OnceLock,
        mpsc::{SyncSender, sync_channel},
    },
    time::Instant,
};

static TRACE: OnceLock<(Instant, SyncSender<String>)> = OnceLock::new();
const LIMIT: u64 = 2 * 1024 * 1024;

pub fn start(home: &std::path::Path) {
    let dir = home.join("logs/FA");
    if !dir.is_dir() || dir.join(".disabled").exists() || TRACE.get().is_some() {
        return;
    }
    let (tx, rx) = sync_channel::<String>(32);
    let result = std::thread::Builder::new()
        .name("FA trace".into())
        .spawn(move || {
            let path = dir.join("animation.log");
            let mut size = 0;
            let mut file = None;
            for mut line in rx {
                if size + line.len() as u64 + 1 > LIMIT {
                    file = None;
                }
                if file.is_none() {
                    if path.exists() && std::fs::rename(&path, dir.join("previous.log")).is_err() {
                        break;
                    }
                    let Ok(f) = std::fs::File::create_new(&path) else {
                        break;
                    };
                    file = Some(f);
                    size = 0;
                }
                if let Some(f) = &mut file {
                    line.push('\n');
                    if f.write_all(line.as_bytes()).is_err() {
                        break;
                    }
                }
                size += line.len() as u64;
            }
        });
    if result.is_ok() && TRACE.set((Instant::now(), tx)).is_ok() {
        emit("START local player CEM; time=ms; limb rotations=radians".into());
    }
}

fn emit(line: String) {
    if let Some((start, tx)) = TRACE.get() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static LOST: AtomicU64 = AtomicU64::new(0);
        let lost = LOST.swap(0, Ordering::Relaxed);
        let mut msg = format!("{} {line}", start.elapsed().as_millis());
        if lost != 0 {
            msg.push_str(&format!(" dropped={lost}"));
        }
        if tx.try_send(msg).is_err() {
            LOST.fetch_add(lost + 1, Ordering::Relaxed);
        }
    }
}

pub(super) fn enabled() -> bool {
    TRACE.get().is_some()
}

/// Sample final first-person poses even when no custom entity model is installed.
pub fn hand_pose(off: bool, swing: f32, equip: f32, pose: [f32; 7], native: bool) {
    if !enabled() {
        return;
    }
    thread_local! {
        static HANDS: Cell<[Option<Instant>; 2]> = const { Cell::new([None; 2]) };
    }
    let mut last = HANDS.get();
    let slot = usize::from(off);
    let now = Instant::now();
    if last[slot]
        .is_some_and(|t| now.duration_since(t).as_millis() < if swing > 0. { 50 } else { 250 })
    {
        return;
    }
    last[slot] = Some(now);
    HANDS.set(last);
    let side = if off { "off" } else { "main" };
    let flag = if pose.iter().all(|v| v.is_finite()) {
        ""
    } else {
        " WARN=nonfinite"
    };
    emit(format!(
        "hand={side} swing={swing:.3} equip={equip:.3} native_pose={native} xyz_deg_scale={pose:.3?}{flag}"
    ));
}
