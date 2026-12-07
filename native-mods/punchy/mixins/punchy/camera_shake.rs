fn punchy_camera_shake(game: &crate::game::Game<'_>, partial: f32, shake: &mut mod_api::Shake) {
    crate::game::punchy::camera_shake(game, partial, shake);
}
