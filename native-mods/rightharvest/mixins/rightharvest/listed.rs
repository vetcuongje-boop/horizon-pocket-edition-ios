// RightClickHarvest's row in Options > Mods: the player turns it off there.
fn rightharvest_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::native_rightharvest as m;
    let vi_from = mods.len();
    mods.push(crate::game::native_hooks::NativeMod {
        id: m::ID.into(),
        title: format!("{} {}", m::NAME, m::VERSION),
        description: m::DESCRIPTION.into(),
        keys: Vec::new(),
    });
    // Horizon PE: in Vietnamese while the game is (hz_vi_rightharvest).
    crate::game::hz_vi_rightharvest::rows(&mut mods[vi_from..]);
}
