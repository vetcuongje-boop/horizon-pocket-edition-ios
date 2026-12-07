fn vcraft_thrown_item(
    game: &crate::game::Game<'_>,
    a: &horizon_client::projectiles::Projectile,
    alpha: f64,
    at: [f64; 3],
    c: glam::Vec3,
    packed: u32,
    out: &mut Vec<horizon_client::mesher::Vertex>,
) -> std::ops::ControlFlow<bool> {
    if let Some(res) =
        crate::game::vcraft_world::thrown_projectile_geometry(game, a, alpha, at, c, packed, out)
    {
        std::ops::ControlFlow::Break(res)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
