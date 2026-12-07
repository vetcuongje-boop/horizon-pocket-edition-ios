fn vcraft_pvp_hurt(
    game: &mut crate::game::Game<'_>,
    id: i32,
    own: bool,
    by_me: Option<bool>,
) {
    crate::game::vcraft_world::on_entity_hurt(game, id, own, by_me);
}
