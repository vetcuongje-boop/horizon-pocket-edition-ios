// Each frame.
fn block_counter_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    crate::game::block_counter_glue::frame(game, elapsed);
}
