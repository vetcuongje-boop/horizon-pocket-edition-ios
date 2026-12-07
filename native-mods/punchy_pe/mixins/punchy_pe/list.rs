// Punchy PE: the mod's row in Options > Mods.
fn punchy_pe_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::punchy_pe_glue::list(mods);
}
