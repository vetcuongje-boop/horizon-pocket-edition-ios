fn vcraft_command(game: &mut crate::game::Game<'_>, command: &str, ran: &mut bool) {
    crate::game::vcraft::run_command(game, command, ran);
}
