// The mod's page (Options > Mods > Fast Trading).
fn fast_trading_settings(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    crate::game::fast_trading::page(game, mod_id, buttons);
}
