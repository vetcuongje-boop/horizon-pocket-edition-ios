// The camera pose Spatial GUI swings while a container screen is open.
fn spatial_camera(
    game: &crate::game::Game<'_>,
    partial: f32,
    position: &mut [f64; 3],
    yaw: &mut f32,
    pitch: &mut f32,
) {
    crate::game::spatial_gui::camera_pose(game, partial, position, yaw, pitch);
}
