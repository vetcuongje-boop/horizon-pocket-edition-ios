// A player breaks a block.
fn block_counter_destroy(game: &mut crate::game::Game<'_>, pos: [i32; 3], canceled: &mut bool) {
    crate::game::block_counter_glue::destroy(game, pos, canceled);
}
