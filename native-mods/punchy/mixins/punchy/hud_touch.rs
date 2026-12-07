fn punchy_hud_touch(
    game: &mut crate::game::Game<'_>,
    size: [f32; 2],
    point: [f32; 2],
) -> std::ops::ControlFlow<bool> {
    if crate::game::punchy::hud_touch(game, size, point) {
        std::ops::ControlFlow::Break(true)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
