//! Horizon PE: mods a player's build may add, said to the edition's own mods that do the same
//! work. Horizon Physics (an older-format mod of the Catalog) crumbles broken blocks, collapses
//! what lost its support and throws dropped items about; this edition's Physics and Block Debris,
//! in every build, do some of the same, so with both a block broke twice, a collapse came down
//! twice and the two mods fought over the same particles and items. Horizon Physics says each
//! frame whether it is at work (`set_horizon_physics`, from its world hook), and the edition's
//! two step aside meanwhile (`horizon_physics`). TreeFall fells a whole tree at once, before
//! Horizon Physics could see the cut: while Horizon Physics collapses things, TreeFall leaves it
//! the trees (`horizon_physics_collapse`).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static HORIZON_PHYSICS: AtomicBool = AtomicBool::new(false);
static HORIZON_PHYSICS_COLLAPSE: AtomicBool = AtomicBool::new(false);
static HORIZON_PHYSICS_BLOCKS: AtomicBool = AtomicBool::new(false);
static HORIZON_PHYSICS_ITEMS: AtomicBool = AtomicBool::new(false);
static HORIZON_PHYSICS_COLLAPSE_LIMIT: AtomicU32 = AtomicU32::new(0);

/// Horizon Physics is at work (true) or not, this frame.
pub fn set_horizon_physics(on: bool) {
    HORIZON_PHYSICS.store(on, Ordering::Relaxed);
}

/// Whether Horizon Physics is at work: the edition's Physics and Block Debris leave it the
/// blocks, the collapses and the items.
pub fn horizon_physics() -> bool {
    HORIZON_PHYSICS.load(Ordering::Relaxed)
}

/// Horizon Physics brings down what lost its support (its Collapse setting), this frame.
pub fn set_horizon_physics_collapse(on: bool) {
    HORIZON_PHYSICS_COLLAPSE.store(on, Ordering::Relaxed);
}

/// Whether Horizon Physics brings down what lost its support: TreeFall leaves it the trees, so a
/// cut tree tips over and falls as whole blocks instead of going all at once.
pub fn horizon_physics_collapse() -> bool {
    HORIZON_PHYSICS_COLLAPSE.load(Ordering::Relaxed)
}

/// Horizon PE (Horizon Physics 0.20.10): what of the work Horizon Physics does this frame, each
/// on its own: a mod that does the same steps aside only for that part, not for all of it. (With
/// `horizon_physics` alone, the edition's Physics and Block Debris stood aside whenever Horizon
/// Physics was on, even with its broken blocks or items switched off, and then nobody did it.)
/// Broken blocks burst into pieces (its Blocks setting).
pub fn set_horizon_physics_blocks(on: bool) {
    HORIZON_PHYSICS_BLOCKS.store(on, Ordering::Relaxed);
}

/// Whether Horizon Physics bursts broken blocks into pieces this frame.
pub fn horizon_physics_blocks() -> bool {
    HORIZON_PHYSICS_BLOCKS.load(Ordering::Relaxed)
}

/// Dropped items roll and bounce (its Items setting).
pub fn set_horizon_physics_items(on: bool) {
    HORIZON_PHYSICS_ITEMS.store(on, Ordering::Relaxed);
}

/// Whether Horizon Physics throws dropped items about this frame.
pub fn horizon_physics_items() -> bool {
    HORIZON_PHYSICS_ITEMS.load(Ordering::Relaxed)
}

/// The most blocks one collapse of Horizon Physics brings down (its Collapse Limit): a bigger
/// part is taken as held up and left standing. 0 when it doesn't say.
pub fn set_horizon_physics_collapse_limit(blocks: u32) {
    HORIZON_PHYSICS_COLLAPSE_LIMIT.store(blocks, Ordering::Relaxed);
}

/// Whether Horizon Physics brings down a part of `blocks` blocks that lost its support: its
/// collapse is at work and the part is within its limit. TreeFall fells a bigger tree itself, so
/// a tree too big for the collapse is not left standing.
pub fn horizon_physics_collapses(blocks: usize) -> bool {
    if !horizon_physics_collapse() {
        return false;
    }
    let limit = HORIZON_PHYSICS_COLLAPSE_LIMIT.load(Ordering::Relaxed);
    // An older Horizon Physics, which doesn't say its limit: its default.
    let limit = if limit == 0 { 100 } else { limit };
    blocks <= limit as usize
}

#[cfg(test)]
mod tests {
    #[test]
    fn horizon_physics_says_whether_it_is_at_work() {
        assert!(!super::horizon_physics());
        super::set_horizon_physics(true);
        assert!(super::horizon_physics());
        super::set_horizon_physics(false);
        assert!(!super::horizon_physics());
        assert!(!super::horizon_physics_collapse());
        super::set_horizon_physics_collapse(true);
        assert!(super::horizon_physics_collapse());
        super::set_horizon_physics_collapse(false);
        assert!(!super::horizon_physics_collapse());
        // Each part of its work on its own (one test: they share the switches).
        super::set_horizon_physics_blocks(true);
        assert!(super::horizon_physics_blocks());
        super::set_horizon_physics_blocks(false);
        assert!(!super::horizon_physics_blocks());
        super::set_horizon_physics_items(true);
        assert!(super::horizon_physics_items());
        super::set_horizon_physics_items(false);
        assert!(!super::horizon_physics_items());
        assert!(!super::horizon_physics_collapses(5));
        super::set_horizon_physics_collapse(true);
        super::set_horizon_physics_collapse_limit(0);
        assert!(super::horizon_physics_collapses(100) && !super::horizon_physics_collapses(101));
        super::set_horizon_physics_collapse_limit(20);
        assert!(super::horizon_physics_collapses(20) && !super::horizon_physics_collapses(21));
        super::set_horizon_physics_collapse(false);
        super::set_horizon_physics_collapse_limit(0);
    }
}
