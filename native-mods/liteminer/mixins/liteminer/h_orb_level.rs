// Horizon PE: a vein block's experience pops at the block mined (drops together), level path:
// the orb `award_orbs` queues, its position moved.
fn liteminer_orb_level(value: ([f64; 3], u32, i32)) -> ([f64; 3], u32, i32) {
    (crate::game::liteminer::orb_at(value.0), value.1, value.2)
}
