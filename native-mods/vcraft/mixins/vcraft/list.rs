fn vcraft_list(mods: &mut Vec<horizon_client::starling_mod_api::NativeMod>) {
    mods.push(horizon_client::starling_mod_api::NativeMod {
        id: crate::game::vcraft::ID.into(),
        title: crate::game::vcraft::title(),
        description: crate::game::vcraft::description().into(),
        keys: vec![],
    });
}
