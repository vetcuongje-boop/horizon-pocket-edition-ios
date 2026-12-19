fn star_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id == "shooting_star" && game.native_on(mod_id) {
        crate::game::shooting_star_mobile::queue(button);
    }
}
