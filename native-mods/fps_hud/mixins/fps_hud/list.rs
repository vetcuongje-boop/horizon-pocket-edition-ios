// The mod's row in Options > Mods.
fn fps_hud_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::fps_hud_glue::list(mods);
}
