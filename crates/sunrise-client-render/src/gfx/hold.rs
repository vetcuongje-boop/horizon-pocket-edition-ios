//! Held-world section gate (`render.hold-world` / `render.hold-world-within`).
//!
//! While a hold is active, newly meshed sections within the hold circles are uploaded into the
//! arena behind what is currently drawn and swapped in together when the hold releases (or hits
//! its safety bounds: 512 MiB of held sections or 60 s).
use std::time::{Duration, Instant};

#[allow(dead_code)]
pub const HELD_UPLOAD_BYTES: u64 = 16 * 1024 * 1024;
#[allow(dead_code)]
const MAX_HELD_BYTES: u64 = 512 * 1024 * 1024;
#[allow(dead_code)]
const MAX_HOLD: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum Action {
    None,
    Swap,
}

/// Whether `within` (circles `(x, z, radius)` in blocks; empty means the whole world) covers the
/// middle of section `key`.
#[allow(dead_code)]
pub(super) fn covers(within: &[(f64, f64, f64)], key: super::SectionKey) -> bool {
    if within.is_empty() {
        return true;
    }
    let (mx, mz) = (f64::from(key.0) * 16.0 + 8.0, f64::from(key.2) * 16.0 + 8.0);
    within.iter().any(|&(x, z, r)| {
        let (dx, dz) = (mx - x, mz - z);
        let r = r.max(0.0);
        dx * dx + dz * dz <= r * r
    })
}

#[derive(Default)]
#[allow(dead_code)]
pub(super) struct Gate {
    since: Option<Instant>,
    bytes: u64,
    tripped: bool,
}

#[allow(dead_code)]
impl Gate {
    pub fn held(&self) -> bool {
        self.since.is_some()
    }

    #[cfg(test)]
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    pub fn ask(&mut self, want: bool, now: Instant) -> Action {
        if !want {
            let was = self.since.take().is_some();
            self.tripped = false;
            return if was { Action::Swap } else { Action::None };
        }
        if self.tripped {
            return Action::None;
        }
        match self.since {
            Some(started) if now.saturating_duration_since(started) >= MAX_HOLD => {
                log::warn!("Horizon: held-world gate released after 60 s safety limit");
                self.since = None;
                self.tripped = true;
                Action::Swap
            }
            Some(_) => Action::None,
            None => {
                self.since = Some(now);
                Action::None
            }
        }
    }

    pub fn spend(&mut self, bytes: u64) -> Action {
        if self.bytes.saturating_add(bytes) > MAX_HELD_BYTES {
            log::warn!("Horizon: held-world gate released after 512 MiB safety limit");
            self.since = None;
            self.tripped = true;
            return Action::Swap;
        }
        Action::None
    }

    pub fn add(&mut self, bytes: u64) {
        self.bytes = self.bytes.saturating_add(bytes);
    }

    pub fn take(&mut self, bytes: u64) {
        self.bytes = self.bytes.saturating_sub(bytes);
    }

    pub fn reset(&mut self) {
        self.since = None;
        self.bytes = 0;
        self.tripped = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hold_covers_circles_or_everything_when_empty() {
        assert!(covers(&[], (100, 0, -200)));
        assert!(covers(&[(8.0, 8.0, 1.0)], (0, 4, 0)));
        assert!(!covers(&[(8.0, 8.0, 1.0)], (2, 4, 0)));
    }

    #[test]
    fn hold_gate_releases_on_ask_false_and_caps() {
        let t0 = Instant::now();
        let mut g = Gate::default();
        assert_eq!(g.ask(true, t0), Action::None);
        assert!(g.held());
        g.add(1024);
        assert_eq!(g.bytes(), 1024);
        assert_eq!(g.ask(true, t0 + MAX_HOLD), Action::Swap);
        assert!(!g.held());
        // Stays tripped until the mod releases `want = false`.
        assert_eq!(g.ask(true, t0 + MAX_HOLD), Action::None);
        assert_eq!(g.ask(false, t0 + MAX_HOLD), Action::None);
        assert_eq!(g.ask(true, t0), Action::None);
        assert!(g.held());
    }
}
