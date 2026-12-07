fn vcraft_register_commands(
    game: &mut crate::game::Game<'_>,
    commands: &mut Vec<mod_api::Command>,
) {
    crate::game::vcraft::register_commands(game, commands);
}
