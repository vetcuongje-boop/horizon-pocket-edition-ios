// A click on the mod's page.
fn accurate_block_placement_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::accurate_block_placement_glue::page_click(game, mod_id, button);
}
