// Punchy PE: a click on the mod's page.
fn punchy_pe_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::punchy_pe_glue::page_click(game, mod_id, button);
}
