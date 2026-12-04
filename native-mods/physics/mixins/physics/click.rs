// A click on the mod's page.
fn physics_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::physics_glue::page_click(game, mod_id, button);
}
