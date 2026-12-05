// native_hooks::Game::native_mods (a hook point): TreeFall's row in Options > Mods.
fn treefall_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::treefall as tf;
    let vi_from = mods.len();
    mods.push(crate::game::native_hooks::NativeMod {
        id: tf::ID.into(),
        title: format!("TreeFall {}", tf::VERSION),
        description: tf::DESCRIPTION.into(),
        keys: Vec::new(),
    });
    // Horizon PE: in Vietnamese while the game is (hz_vi_treefall).
    crate::game::hz_vi_treefall::rows(&mut mods[vi_from..]);
}
