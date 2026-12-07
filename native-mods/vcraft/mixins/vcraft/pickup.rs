fn vcraft_pickup(
    game: &mut crate::game::Game<'_>,
    taken: &Taken,
    collector: Collector,
) {
    if !matches!(collector, Collector::Player) {
        return;
    }
    match taken {
        Taken::Item(item) => {
            crate::game::vcraft_hud::on_player_pickup(game, Some(&item.stack), 0);
        }
        Taken::Orb(orb) => {
            let xp = orb.value.max(1) as u32;
            crate::game::vcraft_hud::on_player_pickup(game, None, xp);
        }
        _ => {}
    }
}
