// Once a client tick: settings and the eye pose.
fn spatial_tick(game: &mut crate::game::Game<'_>) {
    crate::game::spatial_gui::tick(game);
}
