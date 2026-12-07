// Punchy PE: the mod's page (Options > Mods > Punchy PE).
fn punchy_pe_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::punchy_pe_glue::page(game, mod_id, buttons);
}
