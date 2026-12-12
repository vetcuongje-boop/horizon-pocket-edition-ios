// The mod's row in Options > Mods.
fn spatial_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::spatial_gui::list(mods);
}
