// The preview of where the block goes (into the view's custom geometry).
fn bridgingmod_pe_world(game: &crate::game::Game<'_>, draw: &mut horizon_client::world_geometry::WorldGeometry) {
    crate::game::bridgingmod_pe_glue::world(game, draw);
}
