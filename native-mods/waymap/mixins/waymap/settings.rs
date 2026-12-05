// The mod's settings page.
fn waymap_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    let vi_from = buttons.len();
    crate::game::waymap::settings(game, mod_id, buttons);
    // Horizon PE: in Vietnamese while the game is (hz_vi_waymap).
    crate::game::hz_vi_waymap::buttons(&mut buttons[vi_from..]);
}
