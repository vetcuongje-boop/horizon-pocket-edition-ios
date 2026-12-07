// native_hooks::Game::native_settings (a hook point): the wrench's settings page.
fn wrench_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    let vi_from = buttons.len();
    if mod_id == crate::game::wrench::ID {
        buttons.extend(game.wrench_settings());
    }
    // Horizon PE: in Vietnamese while the game is (hz_vi_wrench).
    crate::game::hz_vi_wrench::buttons(&mut buttons[vi_from..]);
}
