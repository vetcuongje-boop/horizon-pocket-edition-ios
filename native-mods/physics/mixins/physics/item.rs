// A dropped item landed on a block: give it a roll and a bounce.
fn physics_item(
    game: &mut crate::game::Game<'_>,
    call: &crate::game::native_hooks::fire::ItemAfterVerticalCollisionCall<'_>,
) {
    crate::game::physics_glue::item(game, call.entity, call.block_pos, call.item_pos);
}
