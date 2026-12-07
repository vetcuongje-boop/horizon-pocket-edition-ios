fn vcraft_cart_geometry(
    game: &crate::game::Game<'_>,
    camera: glam::DVec3,
    out: &mut Vec<horizon_client::mesher::Vertex>,
) {
    crate::game::vcraft_world::draw_world(game, camera, out);
}
