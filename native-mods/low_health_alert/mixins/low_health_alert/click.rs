// A click on the mod's page.
fn low_health_alert_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::low_health_alert_glue::page_click(game, mod_id, button);
}
