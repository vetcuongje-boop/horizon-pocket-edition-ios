//! Opus: 48 kHz mono, 20 ms frames, as Simple Voice Chat codes them.
//!
//! Horizon PE: libopus comes built into the game (the `opus` crate over opusic-sys, the codec
//! the game's own voice chat uses, `crates/horizon-voice`), not loaded from the system at run
//! time: an iPhone has no libopus to load, and an app on it may not load libraries of its own.
//! The API is the one the rest of the engine used with the loaded library.

pub const SAMPLE_RATE: u32 = 48_000;
pub const FRAME: usize = 960;

pub const APPLICATION_VOIP: i32 = 2048;
pub const APPLICATION_AUDIO: i32 = 2049;
pub const APPLICATION_RESTRICTED_LOWDELAY: i32 = 2051;

/// Whether Opus can be used, and why not: it is built in, so always.
pub fn check() -> Result<(), String> {
    Ok(())
}

fn application(application: i32) -> ::opus::Application {
    match application {
        APPLICATION_AUDIO => ::opus::Application::Audio,
        APPLICATION_RESTRICTED_LOWDELAY => ::opus::Application::LowDelay,
        _ => ::opus::Application::Voip,
    }
}

pub struct Encoder {
    inner: ::opus::Encoder,
    max_bytes: usize,
}

impl Encoder {
    /// `max_bytes`: the server's MTU, Opus's 1275 at most.
    pub fn new(application_id: i32, max_bytes: usize) -> Result<Self, String> {
        let inner = ::opus::Encoder::new(SAMPLE_RATE, ::opus::Channels::Mono, application(application_id))
            .map_err(|e| format!("opus_encoder_create failed ({e})"))?;
        Ok(Self { inner, max_bytes: max_bytes.clamp(64, 1275) })
    }

    pub fn encode(&mut self, frame: &[i16; FRAME]) -> Result<Vec<u8>, String> {
        let mut out = vec![0u8; self.max_bytes];
        let n = self
            .inner
            .encode(frame, &mut out)
            .map_err(|e| format!("opus_encode failed ({e})"))?;
        out.truncate(n);
        Ok(out)
    }

    pub fn reset(&mut self) {
        let _ = self.inner.reset_state();
    }
}

pub struct Decoder {
    inner: ::opus::Decoder,
}

impl Decoder {
    pub fn new() -> Result<Self, String> {
        let inner = ::opus::Decoder::new(SAMPLE_RATE, ::opus::Channels::Mono)
            .map_err(|e| format!("opus_decoder_create failed ({e})"))?;
        Ok(Self { inner })
    }

    /// A frame from `packet`; None conceals a lost one, and `fec` rebuilds
    /// the lost frame before `packet` from the redundancy in it.
    pub fn decode(&mut self, packet: Option<&[u8]>, fec: bool) -> Vec<i16> {
        let mut pcm = vec![0i16; FRAME];
        // An empty packet is Opus's lost frame (concealed); forward error correction needs one.
        let data = packet.unwrap_or(&[]);
        let fec = fec && !data.is_empty();
        match self.inner.decode(data, &mut pcm, fec) {
            Ok(n) => {
                pcm.truncate(n);
                pcm.resize(FRAME, 0);
            }
            Err(_) => pcm.fill(0),
        }
        pcm
    }

    pub fn reset(&mut self) {
        let _ = self.inner.reset_state();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_survives_encoding() {
        check().unwrap();
        let mut enc = Encoder::new(APPLICATION_VOIP, 1275).unwrap();
        let mut dec = Decoder::new().unwrap();
        let mut last = Vec::new();
        for f in 0..10 {
            let frame: [i16; FRAME] = std::array::from_fn(|i| {
                let t = (f * FRAME + i) as f32 / SAMPLE_RATE as f32;
                ((t * 440.0 * std::f32::consts::TAU).sin() * 8000.0) as i16
            });
            let packet = enc.encode(&frame).unwrap();
            assert!(!packet.is_empty() && packet.len() <= 1275);
            last = dec.decode(Some(&packet), false);
        }
        let peak = last.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 4000, "peak {peak}");
        assert_eq!(dec.decode(None, false).len(), FRAME);
    }
}
