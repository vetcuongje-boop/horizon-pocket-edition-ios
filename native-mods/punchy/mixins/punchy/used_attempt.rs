// Snapshot only booleans at the hook site: retaining `&Game` across the rest of
// remote_use_item conflicts with its mutable prediction path after staging.
fn used_attempt(
    native_window: bool,
    active: bool,
    hand: horizon_client::first_person::Hand,
) {
    crate::game::punchy::used_state(native_window, active, hand, true);
}
