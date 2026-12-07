// Hook helper: native_mods
fn status_effect_hud_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    let vi_from = mods.len();
    crate::game::mod_status_effect_hud_glue::on_list(mods);
    // Horizon PE: in Vietnamese while the game is (hz_vi_status_effect_hud).
    crate::game::hz_vi_status_effect_hud::rows(&mut mods[vi_from..]);
}
