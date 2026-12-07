// Hook helper: native_settings
fn status_effect_hud_settings(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    let vi_from = buttons.len();
    crate::game::mod_status_effect_hud_glue::on_settings(game, mod_id, buttons);
    // Horizon PE: in Vietnamese while the game is (hz_vi_status_effect_hud).
    crate::game::hz_vi_status_effect_hud::buttons(&mut buttons[vi_from..]);
}
