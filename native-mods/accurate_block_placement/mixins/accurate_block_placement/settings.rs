// The mod's page (Options > Mods > Accurate Block Placement).
fn accurate_block_placement_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::accurate_block_placement_glue::page(game, mod_id, buttons);
}
