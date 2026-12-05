// native_hooks::Game::native_settings (a hook point): SmartF3's settings page.
fn smartf3_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    let vi_from = buttons.len();
    if mod_id == crate::game::smartf3::ID {
        buttons.extend(game.smartf3_settings());
    }
    // Horizon PE: in Vietnamese while the game is (hz_vi_smartf3).
    crate::game::hz_vi_smartf3::buttons(&mut buttons[vi_from..]);
}
