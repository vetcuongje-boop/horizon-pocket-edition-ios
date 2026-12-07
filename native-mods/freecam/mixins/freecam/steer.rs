// remote::Game::stick_steer HEAD (pinned): no steering while the camera flies, so the stick
// flies the camera (its keys and its own vector) and the player neither turns nor walks.
fn freecam_steer(stick: Option<[f32; 2]>) -> core::ops::ControlFlow<Option<f32>> {
    if crate::game::freecam_glue::steer(stick) {
        core::ops::ControlFlow::Break(None)
    } else {
        core::ops::ControlFlow::Continue(())
    }
}
