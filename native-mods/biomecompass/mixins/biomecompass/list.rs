// native_hooks::Game::native_mods (a hook point): BiomeCompass's row in
// Options > Mods.
fn biomecompass_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use horizon_client::biomecompass as bc;
    let vi_from = mods.len();
    mods.push(crate::game::native_hooks::NativeMod {
        id: bc::ID.into(),
        title: format!("BiomeCompass {}", bc::VERSION),
        description: bc::DESCRIPTION.into(),
        keys: Vec::new(),
    });
    // Horizon PE: in Vietnamese while the game is (hz_vi_biomecompass).
    crate::game::hz_vi_biomecompass::rows(&mut mods[vi_from..]);
}
