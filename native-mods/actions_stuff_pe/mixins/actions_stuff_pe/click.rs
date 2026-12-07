// Actions & Stuff PE: a click on the mod's page.
fn actions_stuff_pe_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::actions_stuff_glue::page_click(game, mod_id, button);
}
