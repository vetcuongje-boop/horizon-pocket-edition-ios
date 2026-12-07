// Punchy PE: each frame, the hands' pose from what the player does.
fn punchy_pe_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    crate::game::punchy_pe_glue::frame(game, elapsed);
}
