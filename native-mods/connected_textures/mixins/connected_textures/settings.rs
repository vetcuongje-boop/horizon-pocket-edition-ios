// The settings page: one button per setting, each showing its value.
fn connected_textures_settings(mod_id: &str, buttons: &mut Vec<String>) {
    use horizon_client_render::native_connected_textures as ct;
    let vi_from = buttons.len();
    if mod_id != ct::ID {
        return;
    }
    if !ct::loaded() {
        ct::load(crate::game::Game::native_config_dir().ok());
    }
    buttons.extend(ct::setting_labels());
    // Horizon PE: in Vietnamese while the game is (hz_vi_connected_textures).
    crate::game::hz_vi_connected_textures::buttons(&mut buttons[vi_from..]);
}
