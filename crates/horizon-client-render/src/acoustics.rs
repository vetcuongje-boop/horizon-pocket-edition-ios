//! Small, allocation-free delay/reverb primitive for the sound mixer.
//!
//! This is an experimental DSP building block. It is not wired into `mix()` yet:
//! doing that safely also needs a per-voice acoustics setting and mixer tests.

/// One-channel feedback delay. Create it when a voice starts, not in the audio callback.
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
    /// Make a short echo. Inputs are clamped to conservative values suitable for mobile.
    /// `delay_ms` is limited to 400 ms; feedback and wet mix are limited to 0..=0.6.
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

    /// Process one mono sample. Keep this on the audio thread; it performs no allocation.
    #[inline]
    pub fn process(&mut self, input: f32) -> f32 {
        let dry = if input.is_finite() { input } else { 0.0 };
        let delayed = self.delay[self.cursor];
        // A one-pole low-pass in the feedback path makes later repeats less bright.
        self.filtered += (delayed - self.filtered) * (1.0 - self.damping);
        self.delay[self.cursor] = (dry + self.filtered * self.feedback).clamp(-1.0, 1.0);
        self.cursor += 1;
        if self.cursor == self.delay.len() {
            self.cursor = 0;
        }
        (dry + self.filtered * self.wet).clamp(-1.0, 1.0)
    }

    /// Clear the tail when a voice is stopped or reused.
    pub fn clear(&mut self) {
        self.delay.fill(0.0);
        self.cursor = 0;
        self.filtered = 0.0;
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
