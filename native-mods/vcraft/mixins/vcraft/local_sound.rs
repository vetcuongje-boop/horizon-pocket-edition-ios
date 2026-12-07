fn vcraft_local_sound(game: &mut crate::game::Game<'_>, sound: &LevelSound<'_>) {
    let at = match sound.emitter {
        Some(id) => game
            .remote_sound_entity_state(id as i32)
            .map_or(sound.at, |s| s.position),
        None => sound.at,
    };
    crate::game::vcraft_world::on_level_sound(game, sound.name, at, sound.volume);
}
