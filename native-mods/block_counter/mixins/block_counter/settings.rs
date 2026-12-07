// The mod's page (Options > Mods > Block Counter).
fn block_counter_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::block_counter_glue::page(game, mod_id, buttons);
}
