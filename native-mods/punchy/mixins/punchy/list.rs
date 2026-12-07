fn punchy_list(mods: &mut Vec<horizon_client::starling_mod_api::NativeMod>) {
    mods.push(horizon_client::starling_mod_api::NativeMod {
        id: crate::game::punchy::ID.into(),
        title: crate::game::punchy::title(),
        description: crate::game::punchy::description().into(),
        keys: vec![
            [
                "inspect".into(),
                "Inspect item".into(),
                "key.keyboard.f6".into(),
            ],
            [
                "reload".into(),
                "Reload animations".into(),
                "key.keyboard.f7".into(),
            ],
        ],
    });
}
