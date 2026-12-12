// The mod's row in Options > Mods.
fn bm_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::bodymotion_glue::list(mods);
}
