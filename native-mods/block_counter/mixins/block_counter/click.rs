// A click on the mod's page.
fn block_counter_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::block_counter_glue::page_click(game, mod_id, button);
}
