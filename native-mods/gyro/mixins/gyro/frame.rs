// HEAD on Game::render_and_flip: advance the bank once per frame.
// Compiled in the game.rs module, so private Game fields are visible here.
fn gyro_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    crate::game::gyro::frame(game, elapsed);
}
