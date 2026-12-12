// At the head of the HUD's screen draw: build the world plane and
// re-project the cursor (the touch pointer, on a phone).
fn spatial_hud_head(game: &mut Game<'_>, size: [u32; 2]) {
    crate::game::spatial_gui::hud_head(game, size);
}
