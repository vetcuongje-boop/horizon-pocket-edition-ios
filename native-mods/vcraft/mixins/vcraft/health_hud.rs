fn vcraft_health_hud(
    game: &crate::game::Game<'_>,
    inputs: &mod_api::client::hud_layout::HealthInputs,
    wi: i32,
    hi: i32,
) {
    crate::game::vcraft_hud::on_health_hud(game, inputs, wi, hi);
}
