// The mod's page (Options > Mods > Low Health Alert).
fn low_health_alert_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::low_health_alert_glue::page(game, mod_id, buttons);
}
