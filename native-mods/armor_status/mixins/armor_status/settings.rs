// Armor Status settings page buttons in Options > Mods.
fn armor_status_settings(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    let vi_from = buttons.len();
    crate::game::mod_armor_status_glue::on_settings(game, mod_id, buttons);
    // Horizon PE: in Vietnamese while the game is (hz_vi_armor_status).
    crate::game::hz_vi_armor_status::buttons(&mut buttons[vi_from..]);
}
