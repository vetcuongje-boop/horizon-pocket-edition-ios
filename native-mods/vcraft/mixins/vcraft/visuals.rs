fn vcraft_visuals(
    game: &crate::game::Game<'_>,
    lights: &mut Vec<mod_api::ColoredLight>,
) {
    crate::game::vcraft_world::append_lights(game, lights);
}
