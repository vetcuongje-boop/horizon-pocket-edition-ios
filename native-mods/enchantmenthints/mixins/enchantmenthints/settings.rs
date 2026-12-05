// native_hooks::Game::native_settings (a hook point): the settings page.
fn enchantmenthints_page(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    let vi_from = buttons.len();
    if mod_id == crate::game::enchantmenthints::ID {
        buttons.extend(game.enchantmenthints_settings());
    }
    // Horizon PE: in Vietnamese while the game is (hz_vi_enchantmenthints).
    crate::game::hz_vi_enchantmenthints::buttons(&mut buttons[vi_from..]);
}
