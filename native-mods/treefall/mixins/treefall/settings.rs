// native_hooks::Game::native_settings (a hook point): TreeFall's settings page.
fn treefall_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    let vi_from = buttons.len();
    if mod_id == crate::game::treefall::ID {
        buttons.extend(game.treefall_settings());
    }
    // Horizon PE: in Vietnamese while the game is (hz_vi_treefall).
    crate::game::hz_vi_treefall::buttons(&mut buttons[vi_from..]);
}
