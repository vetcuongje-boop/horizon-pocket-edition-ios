// The mod's page (Options > Mods > Do a Barrel Roll).
fn gyro_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::gyro::page(game, mod_id, buttons);
}
