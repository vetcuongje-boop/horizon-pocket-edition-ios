// The third-person distance multiplier for Punchy! Moves' framing controls.
// Horizon still applies the ordinary visual-shape collision rays after this hook.
fn punchy_camera_distance(game: &crate::game::Game<'_>, partial: f32, distance: &mut f32) {
    crate::game::punchy::camera_distance(game, partial, distance);
}
