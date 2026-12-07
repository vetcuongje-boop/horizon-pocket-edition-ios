fn punchy_command(game: &mut crate::game::Game<'_>, command: &str, ran: &mut bool) {
    crate::game::punchy::run_command(game, command, ran);
}
