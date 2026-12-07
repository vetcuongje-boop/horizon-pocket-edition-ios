// The mod's page (Options > Mods > Bridging Mod).
fn bridgingmod_pe_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::bridgingmod_pe_glue::page(game, mod_id, buttons);
}
