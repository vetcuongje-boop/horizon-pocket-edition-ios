// User-adjustable camera aim for third-person framing. Position and player aim remain unchanged.
fn punchy_camera_pose(game: &crate::game::Game<'_>, yaw: &mut f32, pitch: &mut f32) {
    crate::game::punchy::camera_pose(game, yaw, pitch);
}
