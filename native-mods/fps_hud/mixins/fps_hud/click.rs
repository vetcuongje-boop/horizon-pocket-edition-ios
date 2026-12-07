// A click on the mod's page.
fn fps_hud_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::fps_hud_glue::page_click(game, mod_id, button);
}
