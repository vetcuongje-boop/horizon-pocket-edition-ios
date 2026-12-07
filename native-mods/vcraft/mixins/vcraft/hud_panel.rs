fn vcraft_hud_panel(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
) {
    crate::game::vcraft_hud::draw_hud(game, batch);
}
