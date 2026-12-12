// The toggle key: Spatial GUI on or off.
fn spatial_key(game: &mut crate::game::Game<'_>, key: &str, pressed: bool) {
    crate::game::spatial_gui::key(game, key, pressed);
}
