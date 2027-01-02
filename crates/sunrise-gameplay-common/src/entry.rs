//! iOS: which mods compiled into this app this start left out.
//!
//! Pocket's app entry set this once, before the game starts, with the compiled-in mods
//! that were off at the start: one of those the player turns on since waits for the next
//! start instead of loading live. Sunrise has no such registry and nothing sets it yet,
//! so [`left_out`] is false until that entry wiring is ported; the reader (the iOS
//! inventory log in `start_mods`) already speaks for it.

static LEFT_OUT: std::sync::OnceLock<std::collections::BTreeSet<String>> =
    std::sync::OnceLock::new();

/// Says which compiled mods this start leaves out; set once, before the game starts.
pub fn leave_out(ids: std::collections::BTreeSet<String>) {
    let _ = LEFT_OUT.set(ids);
}

/// Whether mod `id` is in this app but not in the running game.
pub fn left_out(id: &str) -> bool {
    LEFT_OUT.get().is_some_and(|ids| ids.contains(id))
}

/// The compiled mods this start left out, once [`leave_out`] has said which.
pub fn left_out_ids() -> Option<&'static std::collections::BTreeSet<String>> {
    LEFT_OUT.get()
}
