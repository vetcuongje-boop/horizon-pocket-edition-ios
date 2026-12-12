// Track the override key (Left Alt) so a blocked trade can be pressed anyway.
// This fork's key hook names the key and what it did; the page in
// Options > Mods has the same override as a switch for touch screens.
fn fast_trading_keys(key: &str, action: mod_api::KeyAction) {
    crate::game::fast_trading::key(key, action)
}
