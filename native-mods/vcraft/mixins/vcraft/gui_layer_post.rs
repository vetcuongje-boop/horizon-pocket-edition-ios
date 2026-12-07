fn vcraft_gui_layer_post(
    game: &crate::game::Game<'_>,
    layer: &str,
    draw: &mut horizon_client::hud::HudBatch,
) {
    crate::game::vcraft_hud::on_gui_layer_post(game, layer, draw);
}
