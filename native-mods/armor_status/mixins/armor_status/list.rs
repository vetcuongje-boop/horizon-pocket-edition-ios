// Register Armor Status in Options > Mods.
fn armor_status_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    let vi_from = mods.len();
    crate::game::mod_armor_status_glue::on_list(mods);
    // Horizon PE: in Vietnamese while the game is (hz_vi_armor_status).
    crate::game::hz_vi_armor_status::rows(&mut mods[vi_from..]);
}
