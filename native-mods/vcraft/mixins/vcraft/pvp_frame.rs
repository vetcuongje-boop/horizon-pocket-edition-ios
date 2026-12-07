fn vcraft_pvp_frame(game: &crate::game::Game<'_>, mut frame: Frame) -> Frame {
    frame.hurt_texel = crate::game::vcraft_world::hit_flash_texel(game, frame.hurt_texel);
    frame
}
