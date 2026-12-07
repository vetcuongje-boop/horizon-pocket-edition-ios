fn vcraft_mouse_button(game: &mut crate::game::Game<'_>, button: i32, pressed: bool) {
    if pressed && (game.screen != crate::game::Screen::Playing || game.pause) {
        crate::game::vcraft_hud::on_screen_mouse_press(game, button);
    }
}
