// Hook helper: native_hud
fn low_health_alert_hud(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    crate::game::low_health_alert_glue::hud(game, batch, corners);
}
