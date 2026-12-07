// Hook helper: native_hud
fn block_counter_hud(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    crate::game::block_counter_glue::hud(game, batch, corners);
}
