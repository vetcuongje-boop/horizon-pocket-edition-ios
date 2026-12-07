// The mod's row in Options > Mods.
fn accurate_block_placement_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::accurate_block_placement_glue::list(mods);
}
