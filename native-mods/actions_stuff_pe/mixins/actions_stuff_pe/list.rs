// Actions & Stuff PE: the mod's row in Options > Mods.
fn actions_stuff_pe_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::actions_stuff_glue::list(mods);
}
