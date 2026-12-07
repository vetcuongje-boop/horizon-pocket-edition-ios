// The mod's page (Options > Mods > FPS & CPS HUD).
fn fps_hud_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::fps_hud_glue::page(game, mod_id, buttons);
}
