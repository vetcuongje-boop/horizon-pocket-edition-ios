fn tween_controls(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id == "gui_tween" {
        for (key, label) in crate::game::gui_tween_mobile::CONTROLS {
            let enabled = crate::game::gui_tween_mobile::enabled(game, key);
            buttons.push(format!("{label}: {}", if enabled { "ON" } else { "OFF" }));
        }
        crate::game::gui_tween_mobile::sliders(game, buttons);
    }
}
