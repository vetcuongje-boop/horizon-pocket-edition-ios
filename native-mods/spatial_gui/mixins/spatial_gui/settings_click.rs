// A click on the mod's page.
fn spatial_settings_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::spatial_gui::page_click(game, mod_id, button);
}
