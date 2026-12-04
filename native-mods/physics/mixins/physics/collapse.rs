// A player broke a block: check the column above for unsupported blocks.
fn physics_collapse(game: &mut crate::game::Game<'_>, pos: [i32; 3]) {
    crate::game::physics_glue::collapse(game, pos);
}
