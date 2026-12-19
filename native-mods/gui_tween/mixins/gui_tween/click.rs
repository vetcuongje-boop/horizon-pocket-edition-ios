fn tween_toggle(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id == "gui_tween" { crate::game::gui_tween_mobile::reset(game, button); }
    if mod_id == "gui_tween"
        && let Some(&(key, _)) = crate::game::gui_tween_mobile::CONTROLS.get(button)
    {
        let enabled = crate::game::gui_tween_mobile::enabled(game, key);
        game.native_set_setting(mod_id, key, if enabled { "false" } else { "true" });
    }
}
