//! Small, allocation-free delay/reverb primitive for the sound mixer.
//!
//! This is an experimental DSP building block. The mix hook applies a subtle
//! centered echo to the final mixed buffer. It is not a room simulator and does
//! not model block occlusion.

use std::sync::{Mutex, OnceLock};

/// One-channel feedback delay. Construct it before processing audio.
#[derive(Clone, Debug)]
pub struct Echo {
    delay: Vec<f32>,
    cursor: usize,
    feedback: f32,
    wet: f32,
    damping: f32,
    filtered: f32,
}

impl Echo {
    /// Make a short echo. `delay_ms` is limited to 400 ms and the feedback and
    /// wet mix are limited to 0..=0.6 to keep the feedback stable.
    pub fn new(sample_rate: u32, delay_ms: u32, feedback: f32, wet: f32, damping: f32) -> Self {
        let rate = sample_rate.max(8_000);
        let delay_samples = ((u64::from(rate) * u64::from(delay_ms.min(400))) / 1_000)
            .max(1) as usize;
        Self {
            delay: vec![0.0; delay_samples],
            cursor: 0,
            feedback: finite_clamp(feedback, 0.0, 0.6),
            wet: finite_clamp(wet, 0.0, 0.6),
            damping: finite_clamp(damping, 0.0, 1.0),
            filtered: 0.0,
        }
    }

    /// Process one mono sample. This method does not allocate.
    #[inline]
    pub fn process(&mut self, input: f32) -> f32 {
        let dry = if input.is_finite() { input } else { 0.0 };
        let delayed = self.delay[self.cursor];
        // A one-pole low-pass in the feedback path makes later repeats darker.
        self.filtered += (delayed - self.filtered) * (1.0 - self.damping);
        self.delay[self.cursor] = (dry + self.filtered * self.feedback).clamp(-1.0, 1.0);
        self.cursor += 1;
        if self.cursor == self.delay.len() {
            self.cursor = 0;
        }
        (dry + self.filtered * self.wet).clamp(-1.0, 1.0)
    }

    /// Clear the echo tail when a voice or output is reset.
    pub fn clear(&mut self) {
        self.delay.fill(0.0);
        self.cursor = 0;
        self.filtered = 0.0;
    }
}

#[derive(Debug)]
struct OutputEcho {
    sample_rate: u32,
    echo: Echo,
}

static OUTPUT_ECHO: OnceLock<Mutex<OutputEcho>> = OnceLock::new();

/// Apply a low-level centered echo to the final interleaved mixer buffer.
/// The delay line is created once (or on a rare sample-rate change), not once
/// per audio buffer. UI/game channels are not separated by this final-mix hook.
pub fn apply_mix_output(data: &mut [f32], channels: usize, sample_rate: u32) {
    if channels == 0 || data.is_empty() || sample_rate == 0 {
        return;
    }
    let state = OUTPUT_ECHO.get_or_init(|| {
        Mutex::new(OutputEcho {
            sample_rate,
            echo: Echo::new(sample_rate, 115, 0.18, 0.16, 0.72),
        })
    });
    let Ok(mut state) = state.lock() else {
        return;
    };
    if state.sample_rate != sample_rate {
        state.sample_rate = sample_rate;
        state.echo = Echo::new(sample_rate, 115, 0.18, 0.16, 0.72);
    }

    for frame in data.chunks_mut(channels) {
        let dry = frame.iter().copied().sum::<f32>() / frame.len() as f32;
        let wet = state.echo.process(dry) - dry;
        for sample in frame {
            *sample = (*sample + wet).clamp(-1.0, 1.0);
        }
    }
}

fn finite_clamp(value: f32, min: f32, max: f32) -> f32 {
    if value.is_finite() { value.clamp(min, max) } else { min }
}

#[cfg(test)]
mod tests {
    use super::Echo;

    #[test]
    fn delay_returns_a_quiet_repeat_after_the_configured_samples() {
        let mut echo = Echo::new(8_000, 10, 0.25, 0.5, 0.0);
        assert_eq!(echo.process(1.0), 1.0);
        for _ in 1..80 {
            assert_eq!(echo.process(0.0), 0.0);
        }
        assert!(echo.process(0.0) > 0.0);
    }

    #[test]
    fn parameters_and_output_are_bounded_and_clear_resets_the_tail() {
        let mut echo = Echo::new(8_000, 0, 4.0, 4.0, f32::NAN);
        for _ in 0..32 {
            assert!(echo.process(1.0).abs() <= 1.0);
        }
        echo.clear();
        assert_eq!(echo.process(0.0), 0.0);
    }
}
