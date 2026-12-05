// native_hooks::Game::native_settings (a hook point): BiomeCompass's
// settings page.
fn biomecompass_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    let vi_from = buttons.len();
    if mod_id == horizon_client::biomecompass::ID {
        buttons.extend(game.biomecompass_settings());
    }
    // Horizon PE: in Vietnamese while the game is (hz_vi_biomecompass).
    crate::game::hz_vi_biomecompass::buttons(&mut buttons[vi_from..]);
}
