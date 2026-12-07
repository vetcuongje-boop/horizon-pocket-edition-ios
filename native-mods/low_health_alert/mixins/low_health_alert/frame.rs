// Each frame.
fn low_health_alert_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    crate::game::low_health_alert_glue::frame(game, elapsed);
}
