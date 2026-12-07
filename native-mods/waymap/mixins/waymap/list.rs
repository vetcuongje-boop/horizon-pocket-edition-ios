// The mod's row in Options > Mods.
fn waymap_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    let vi_from = mods.len();
    crate::game::waymap::listed(mods);
    // Horizon PE: in Vietnamese while the game is (hz_vi_waymap).
    crate::game::hz_vi_waymap::rows(&mut mods[vi_from..]);
}
