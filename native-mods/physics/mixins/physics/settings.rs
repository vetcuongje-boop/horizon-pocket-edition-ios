// The mod's page (Options > Mods > Physics).
fn physics_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::physics_glue::page(game, mod_id, buttons);
}
