// A dropped item landed on a block: give it a roll and a bounce.
fn physics_item(game: &mut crate::game::Game<'_>, entity: u32, block_pos: [i32; 3], item_pos: [f64; 3]) {
    crate::game::physics_glue::item(game, entity, block_pos, item_pos);
}
