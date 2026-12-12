// Horizon PE: this mixin is cancellable (it replaces the game's `hand_geometry`), but it must
// not be: Punchy's hand geometry drew the held item without the arm behind it (a sword showed
// floating, no hand), and its own `arms()` drew a second, oversized pair of hands over the
// game's. The game's hands are kept, untouched, and this mod is the third-person camera
// framing and its settings only. `punchy::begin` still runs: it feeds the camera's action
// framing its clip state and writes nothing to the hands.
fn render_punchy(
    game: &mut crate::game::Game<'_>,
    alpha: f64,
) -> std::ops::ControlFlow<(Vec<Vertex>, Vec<(u32, i32)>)> {
    crate::game::punchy::begin(game, alpha);
    std::ops::ControlFlow::Continue(())
}
