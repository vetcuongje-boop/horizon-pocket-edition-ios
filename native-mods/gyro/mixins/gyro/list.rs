// The mod's row in Options > Mods.
fn gyro_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::gyro::list(mods);
}
