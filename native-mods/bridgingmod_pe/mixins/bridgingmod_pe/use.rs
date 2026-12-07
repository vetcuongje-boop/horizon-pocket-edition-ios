// remote::Game::remote_use HEAD (pinned): a use with the crosshair on nothing goes to the
// bridge's block side (the glue runs the use itself, aimed there, and the original is skipped).
fn bridgingmod_pe_use(game: &mut crate::game::Game<'_>, attempt: mod_api::InteractionAttempt) -> ::core::ops::ControlFlow<()> {
    if crate::game::bridgingmod_pe_glue::use_now(game, attempt) {
        ::core::ops::ControlFlow::Break(())
    } else {
        ::core::ops::ControlFlow::Continue(())
    }
}
