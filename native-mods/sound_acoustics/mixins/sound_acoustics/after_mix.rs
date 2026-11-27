// Called by the RETURN injection after the audio mixer has filled its output buffer.
// Keep this hook tiny: it runs on the real-time audio callback.
fn sound_acoustics_after_mix(data: &mut [f32], channels: usize, rate: u32) {
    crate::audio::sound_acoustics::apply_mix_output(data, channels, rate);
}
