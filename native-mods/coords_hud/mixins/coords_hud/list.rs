// The mod's row in Options > Mods.
fn official_coords_hud_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::official_coords_hud as m;
    let vi_from = mods.len();
    mods.push(crate::game::native_hooks::NativeMod {
        id: m::ID.into(),
        title: format!("{} {}", m::NAME, m::VERSION),
        description: m::DESCRIPTION.into(),
        keys: Vec::new(),
    });
    // Horizon PE: in Vietnamese while the game is (hz_vi_coords_hud).
    crate::game::hz_vi_coords_hud::rows(&mut mods[vi_from..]);
}
