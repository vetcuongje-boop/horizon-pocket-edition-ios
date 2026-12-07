// Hook helper: native_hud
fn fps_hud_hud(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    crate::game::fps_hud_glue::hud(game, batch, corners);
}
