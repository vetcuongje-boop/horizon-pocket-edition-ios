// The mod's row in Options > Mods.
fn low_health_alert_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::low_health_alert_glue::list(mods);
}
