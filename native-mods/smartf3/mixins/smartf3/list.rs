// native_hooks::Game::native_mods (a hook point): SmartF3's row in Options > Mods.
fn smartf3_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::smartf3 as sf;
    let vi_from = mods.len();
    mods.push(crate::game::native_hooks::NativeMod {
        id: sf::ID.into(),
        title: format!("{} {}", sf::NAME, sf::VERSION),
        description: sf::DESCRIPTION.into(),
        keys: Vec::new(),
    });
    // Horizon PE: in Vietnamese while the game is (hz_vi_smartf3).
    crate::game::hz_vi_smartf3::rows(&mut mods[vi_from..]);
}
