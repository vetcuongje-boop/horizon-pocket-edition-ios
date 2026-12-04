// A block broke: its pieces start where its particles do.
fn physics_spawn(game: &crate::game::Game<'_>, pos: [i32; 3], state: horizon_world::registry::BlockStateId) {
    crate::game::physics_glue::spawn(game, pos, state);
}
