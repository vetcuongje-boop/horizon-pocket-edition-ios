// Actions & Stuff PE: the mod's page (Options > Mods > Actions & Stuff PE).
fn actions_stuff_pe_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::actions_stuff_glue::page(game, mod_id, buttons);
}
