fn used(
    native_window: bool,
    active: bool,
    hand: horizon_client::first_person::Hand,
    value: bool,
) -> bool {
    crate::game::punchy::used_state(native_window, active, hand, value);
    value
}
