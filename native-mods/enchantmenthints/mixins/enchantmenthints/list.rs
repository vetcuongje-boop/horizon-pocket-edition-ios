// native_hooks::Game::native_mods (a hook point): the row in Options > Mods.
fn enchantmenthints_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::enchantmenthints as eh;
    let vi_from = mods.len();
    mods.push(crate::game::native_hooks::NativeMod {
        id: eh::ID.into(),
        title: format!("{} {}", eh::NAME, eh::VERSION),
        description: eh::DESCRIPTION.into(),
        keys: Vec::new(),
    });
    // Horizon PE: in Vietnamese while the game is (hz_vi_enchantmenthints).
    crate::game::hz_vi_enchantmenthints::rows(&mut mods[vi_from..]);
}
