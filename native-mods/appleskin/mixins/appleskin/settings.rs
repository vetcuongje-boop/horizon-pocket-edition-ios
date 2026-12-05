fn official_appleskin_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    use crate::game::official_appleskin as m;
    let vi_from = buttons.len();
    if mod_id != m::ID {
        return;
    }
    buttons.extend(game.appleskin_settings());
    // Horizon PE: in Vietnamese while the game is (hz_vi_appleskin).
    crate::game::hz_vi_appleskin::buttons(&mut buttons[vi_from..]);
}
