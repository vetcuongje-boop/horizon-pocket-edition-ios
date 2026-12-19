fn mobile_tween_begin(game: &Game<'_>, batch: &HudBatch) {
    crate::game::gui_tween_mobile::begin(game, batch.vertices.len());
}
