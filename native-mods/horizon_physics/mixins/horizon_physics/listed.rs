fn horizon_physics_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use horizon_client::native_horizon_physics as hp;
    let from = mods.len();
    mods.push(crate::game::native_hooks::NativeMod {
        id: hp::ID.into(),
        title: format!("{} {}", hp::NAME, hp::VERSION),
        description: hp::DESCRIPTION.into(),
        keys: Vec::new(),
    });
    // Horizon PE: the row's own text in Vietnamese while the game is (hz_vi_horizon_physics).
    crate::game::hz_vi_horizon_physics::rows(&mut mods[from..]);
}
