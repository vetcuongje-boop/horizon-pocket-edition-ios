// The frame's moving blocks: the pieces, moved on to now and drawn.
fn physics_draw(
    game: &crate::game::Game<'_>,
    camera: glam::DVec3,
    out: &mut Vec<horizon_client::mesher::Vertex>,
) {
    crate::game::physics_glue::draw(game, camera, out);
}
