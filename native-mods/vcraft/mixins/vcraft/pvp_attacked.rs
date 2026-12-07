fn vcraft_pvp_attacked(game: &mut crate::game::Game<'_>, id: i32, distance: f64) {
    crate::game::vcraft_world::on_player_attack(game, id, distance);
}
