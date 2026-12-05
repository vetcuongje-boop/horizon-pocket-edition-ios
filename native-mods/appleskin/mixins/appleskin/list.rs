fn official_appleskin_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::official_appleskin as m;
    let vi_from = mods.len();
    mods.push(crate::game::native_hooks::NativeMod {
        id: m::ID.into(),
        title: format!("{} {}", m::NAME, m::VERSION),
        description: m::DESCRIPTION.into(),
        keys: Vec::new(),
    });
    // Horizon PE: in Vietnamese while the game is (hz_vi_appleskin).
    crate::game::hz_vi_appleskin::rows(&mut mods[vi_from..]);
}
