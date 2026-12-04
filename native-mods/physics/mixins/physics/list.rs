// The mod's row in Options > Mods.
fn physics_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::physics_glue::list(mods);
}
