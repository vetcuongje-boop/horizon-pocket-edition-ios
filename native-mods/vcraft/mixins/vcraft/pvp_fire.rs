fn vcraft_pvp_fire(game: &crate::game::Game<'_>) -> std::ops::ControlFlow<f32> {
    if let Some(offset) = crate::game::vcraft_hud::fire_lower_offset(game) {
        std::ops::ControlFlow::Break(offset)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
