// The mod's row in Options > Mods.
fn bridgingmod_pe_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::bridgingmod_pe_glue::list(mods);
}
