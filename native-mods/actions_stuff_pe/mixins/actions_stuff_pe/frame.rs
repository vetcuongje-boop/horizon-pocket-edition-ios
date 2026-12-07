// Actions & Stuff PE: each frame, the hands' pose from what the player does.
fn actions_stuff_pe_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    crate::game::actions_stuff_glue::frame(game, elapsed);
}
