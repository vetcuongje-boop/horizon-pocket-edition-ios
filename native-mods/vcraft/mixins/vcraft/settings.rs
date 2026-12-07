fn vcraft_settings(game: &crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id == crate::game::vcraft::ID {
        crate::game::vcraft::settings_buttons(game, buttons);
    }
}
