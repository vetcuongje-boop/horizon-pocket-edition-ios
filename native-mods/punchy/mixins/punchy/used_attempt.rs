// The HEAD hook runs before prediction mutably borrows Game again.
fn used_attempt(game: &mut crate::game::Game<'_>, hand: horizon_client::first_person::Hand) {
    crate::game::punchy::used(game, hand, true);
}
