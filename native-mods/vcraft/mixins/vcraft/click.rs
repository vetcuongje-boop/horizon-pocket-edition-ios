fn vcraft_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id == crate::game::vcraft::ID {
        crate::game::vcraft::settings_click(game, button);
    }
}
