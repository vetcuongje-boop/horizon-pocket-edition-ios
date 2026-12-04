// Off a server (the title screen, single player, a lost connection): the
// voice chat hangs up. And the menu closes when it asked to, and forgets a
// close the game did (Escape, another screen).
// Horizon PE: the sound is the game's own (sound.rs: an iPhone's microphone needs its
// audio session switched to recording), and the touch controls' microphone button talks
// or mutes while the voice chat is connected (a release that has it,
// game/pocket/mod_voice.rs).
fn voicechat_frame(game: &mut crate::game::Game<'_>) {
    use voicechat_engine as vc;
    vc::audio::use_game_devices(crate::game::voicechat_sound::open);
    crate::game::voicechat_sound::watch_output(game);
    let on = game.native_on(vc::ID);
    let on_server = game.remote.as_ref().is_some_and(|r| r.joined);
    if !on_server || !on {
        vc::tick(None, &|_| None);
    }
    if vc::menu_take_close() {
        game.native_mod_screen_close(vc::ID);
    }
    // `/vc menu` (a phone has no V key): the menu, once the chat has closed.
    if on && game.native_playing() && vc::menu_take_asked() {
        vc::menu_open(None);
        if !game.native_mod_screen_open(vc::ID) {
            vc::menu_sync(false);
        }
    }
    let ours = game.native_mod_screen() == Some(vc::ID);
    vc::menu_sync(ours);
    if ours {
        // A phone's keyboard, up while a field of the menu takes the typing.
        game.native_mod_screen_typing(vc::ID, vc::menu_typing());
    }
    let button = if on { vc::phone_button() } else { None };
    if crate::game::voicechat_sound::button(game, button) {
        {
            let game = &*game;
            vc::load(&|k| game.native_setting(vc::ID, k));
        }
        if let Some(line) = vc::phone_tap() {
            game.native_chat(&line);
        }
        for (k, v) in vc::take_store() {
            game.native_set_setting(vc::ID, &k, &v);
        }
    }
}
