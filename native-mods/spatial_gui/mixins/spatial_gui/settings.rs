// The mod's page (Options > Mods > Spatial GUI).
fn spatial_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::spatial_gui::page(game, mod_id, buttons);
}
