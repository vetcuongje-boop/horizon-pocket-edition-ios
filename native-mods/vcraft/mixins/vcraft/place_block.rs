fn vcraft_place_block(
    game: &mut crate::game::Game<'_>,
    pos: [i32; 3],
    state: horizon_world::registry::BlockStateId,
) {
    crate::game::vcraft_world::on_place_block(game, pos, state);
}
