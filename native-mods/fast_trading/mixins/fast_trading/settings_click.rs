// A click on the mod's page.
fn fast_trading_settings_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::fast_trading::page_click(game, mod_id, button);
}
