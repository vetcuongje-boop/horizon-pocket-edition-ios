// A click on the mod's page.
fn gyro_settings_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::gyro::page_click(game, mod_id, button);
}
