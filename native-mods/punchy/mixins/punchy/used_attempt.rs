fn punchy_used_attempt(game: &crate::game::Game<'_>, hand: horizon_client::first_person::Hand) {
    crate::game::punchy::used(game, hand, true);
}
