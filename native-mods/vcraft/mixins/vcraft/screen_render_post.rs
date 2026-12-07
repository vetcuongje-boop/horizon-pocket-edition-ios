fn vcraft_screen_render_post(
    game: &crate::game::Game<'_>,
    draw: &mut horizon_client::hud::HudBatch,
) {
    crate::game::vcraft_hud::on_screen_render_post(game, draw);
}
