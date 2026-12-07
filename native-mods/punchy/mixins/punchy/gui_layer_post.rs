fn punchy_gui_layer_post(
    game: &crate::game::Game<'_>,
    layer: &str,
    draw: &mut horizon_client::hud::HudBatch,
) {
    crate::game::punchy::gui_layer_post(game, layer, draw);
}
