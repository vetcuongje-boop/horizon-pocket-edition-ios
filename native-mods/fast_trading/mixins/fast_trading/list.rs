// The mod's row in Options > Mods.
fn fast_trading_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::fast_trading::list(mods);
}
