// Before remote::Game::remote_handle_input in tick_remote_level_body (pinned): the held Use's timer, 0 when the view came to
// a new spot for the block in hand.
fn accurate_block_placement_delay(game: &mut crate::game::Game<'_>) {
    crate::game::accurate_block_placement_glue::before_input(game);
}
