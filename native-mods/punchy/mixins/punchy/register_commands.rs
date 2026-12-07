fn punchy_register_commands(
    game: &mut crate::game::Game<'_>,
    commands: &mut Vec<mod_api::Command>,
) {
    crate::game::punchy::register_commands(game, commands);
}
