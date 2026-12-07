// The mod's row in Options > Mods.
fn block_counter_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::block_counter_glue::list(mods);
}
