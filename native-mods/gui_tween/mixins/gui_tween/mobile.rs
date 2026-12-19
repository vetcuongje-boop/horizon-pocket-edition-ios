// GUI Tween 0.1.2, sivorytks/gui-tween-horizon 253a6dd (MIT).
// The upstream easing, zoom, name and window timelines run on real elapsed time.
use super::{Game, Screen};
use gui_tween_core::{hotbar::Hotbar, settings::Settings, window::WindowState};
use horizon_client::hud::{HudBatch, HudVertex};
use std::{cell::RefCell, time::Instant};

pub(super) const CONTROLS: [(&str, &str); 5] = [
    ("windows", "Inventory and windows"),
    ("chat", "Chat"),
    ("hotbar", "Hotbar selection"),
    ("items", "Item zoom and names"),
    ("hud", "HUD and boss bars"),
];

pub(super) fn enabled(game: &Game<'_>, key: &str) -> bool {
    game.native_setting("gui_tween", key).as_deref() != Some("false")
}

// The engine's old-button hint format produces native draggable sliders.
const RANGES: [(&str, &str, f32, f32, f32, f32); 13] = [
    ("slide_x", "Window • horizontal", -5., 5., 0.5, 0.),
    ("slide_y", "Window • vertical", -5., 5., 0.5, 5.),
    ("move_time", "Window • move ticks", 1., 20., 1., 6.),
    ("fade_time", "Window • fade ticks", 1., 20., 1., 8.),
    ("zoom", "Hotbar • zoom", 1., 2., 0.05, 1.4),
    ("zoom_in", "Hotbar • zoom in ticks", 1., 20., 1., 8.),
    ("zoom_out", "Hotbar • zoom out ticks", 1., 20., 1., 2.),
    ("attack", "Item • swing angle", 0., 45., 1., 15.),
    ("use", "Item • use strength", 0., 0.6, 0.05, 0.2),
    ("name_y", "Item name • offset", -15., 15., 1., 5.),
    ("name_time", "Item name • move ticks", 1., 20., 1., 4.),
    ("name_fade", "Item name • fade ticks", 1., 20., 1., 6.),
    ("selector", "Hotbar • selection speed", 0.1, 3., 0.1, 1.3),
];

pub(super) fn sliders(game: &Game<'_>, out: &mut Vec<String>) {
    for (key, label, min, max, step, default) in RANGES {
        let value = number(game, key, min, max, default);
        out.push(format!("{key}\x1f{min}\x1f{max}\x1f{step}\x1f{label}: {value}"));
    }
    out.push("Reset animation settings".into());
}

pub(super) fn reset(game: &Game<'_>, button: usize) {
    if button != CONTROLS.len() + RANGES.len() { return; }
    for (key, .., default) in RANGES {
        game.native_set_setting("gui_tween", key, &default.to_string());
    }
    for (key, _) in CONTROLS { game.native_set_setting("gui_tween", key, "true"); }
    STATE.with_borrow_mut(|s| s.loaded = None);
}

fn number(game: &Game<'_>, key: &str, min: f32, max: f32, default: f32) -> f32 {
    game.native_setting("gui_tween", key).and_then(|s| s.parse::<f32>().ok())
        .filter(|v| v.is_finite()).unwrap_or(default).clamp(min, max)
}

struct State {
    loaded: Option<Instant>,
    clock: Instant,
    window: WindowState,
    screen: Option<Screen>,
    key: u8,
    start: Option<(usize, f32, f32, f32)>,
    hotbar: Hotbar,
    last: Option<f32>,
    selection: f32,
    swings: u32,
    layers: [(f32, f32); 11],
    config: Settings,
}

impl State {
    fn reload(&mut self, game: &Game<'_>) {
        if self.loaded.is_some_and(|t| t.elapsed().as_secs() < 1) { return; }
        self.loaded = Some(Instant::now());
        let values = RANGES.map(|(key, _, min, max, _, default)| number(game, key, min, max, default));
        let c = &mut self.config;
        [c.window_move_x, c.window_move_y, c.window_move_duration, c.window_gradient_duration,
         c.hud.zoom_scale, c.hud.zoom_in_duration, c.hud.zoom_out_duration, c.hud.attack_max_angle,
         c.hud.use_strength, c.hud.name_move_y, c.hud.name_move_duration, c.hud.name_alpha_duration,
         c.hud.selector_speed] = values;
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        loaded: None, clock: Instant::now(), window: WindowState::default(), screen: None, key: 0,
        start: None, hotbar: Hotbar::default(), last: None, selection: 0., swings: 0,
        layers: [(-100., 0.); 11], config: Settings::default(),
    });
}

fn fade(vertices: &mut [HudVertex], opacity: f32, dy: f32) {
    for v in vertices {
        v.pos[1] += dy;
        let alpha = ((v.color >> 24) as f32 * opacity.clamp(0., 1.)).round() as u32;
        v.color = (v.color & 0x00ff_ffff) | (alpha << 24);
    }
}

pub(super) fn begin(game: &Game<'_>, index: usize) {
    STATE.with_borrow_mut(|s| {
        s.start = None;
        let chat = game.screen == Screen::Chat;
        if game.screen == Screen::Playing || !game.native_on("gui_tween")
            || !enabled(game, if chat { "chat" } else { "windows" })
        {
            s.screen = None;
            return;
        }
        s.reload(game);
        if s.screen.replace(game.screen) != Some(game.screen) {
            s.key = s.key.wrapping_add(1);
        }
        if let Some(frame) = s.window.frame(Some(s.key), s.clock.elapsed().as_secs_f64(), &s.config) {
            // Bound motion so the panel stays within a finger width of its hit targets.
            let dx = frame.dx.clamp(-5., 5.);
            let dy = if chat { 8. * (1. - frame.alpha) } else { frame.dy.clamp(-5., 5.) };
            s.start = Some((index, frame.alpha, dx, dy));
        }
    });
}

pub(super) fn end(batch: &mut HudBatch) {
    STATE.with_borrow_mut(|s| {
        if let Some((index, alpha, dx, dy)) = s.start.take()
            && let Some(vertices) = batch.vertices.get_mut(index..)
        {
            fade(vertices, alpha, dy);
            for v in vertices { v.pos[0] += dx; }
        }
    });
}

pub(super) fn hotbar(game: &Game<'_>, draws: &mut [horizon_client::hud_layout::GuiDraw]) {
    if !game.native_on("gui_tween") || game.selected >= 9 { return; }
    STATE.with_borrow_mut(|s| {
        let now = s.clock.elapsed().as_secs_f32() * 20.;
        s.reload(game);
        let dt = s.last.replace(now).map_or(20., |t| now - t);
        let target = game.selected as f32 * 20.;
        let full = game.inventory[game.selected].is_some();
        if dt > 10. {
            s.hotbar.reset_transient(game.selected, full);
            s.selection = target;
        }
        if s.swings != game.swings_started {
            s.swings = game.swings_started;
            if dt <= 10. { s.hotbar.attack(game.selected); }
        }
        s.hotbar.advance(dt.clamp(0., 2.), game.using.map(|(slot, _)| (slot, false)));
        s.hotbar.advance_zoom(dt, &s.config.hud);
        s.hotbar.select(game.selected, full, now, true);
        s.selection += (target - s.selection) * (1. - (-s.config.hud.selector_speed * dt).exp());
        if enabled(game, "hotbar") {
            let [dx, dy] = s.hotbar.lack(now, &s.config.hud);
            for draw in draws {
                if let horizon_client::hud_layout::GuiDraw::Sprite { sprite, x, y, .. } = draw
                    && sprite.as_ref() == "hud/hotbar_selection"
                {
                    *x += (s.selection - target + dx).round() as i32;
                    *y += dy.round() as i32;
                }
            }
        }
    });
}

pub(super) fn item(slot: usize, center: [f32; 2], vertices: &mut [HudVertex]) {
    if slot >= 9 { return; }
    STATE.with_borrow(|s| {
        let (scale, angle) = s.hotbar.item_motion(slot, &s.config.hud);
        let zoom = scale * s.hotbar.zoom(slot, &s.config.hud);
        let (sin, cos) = angle.to_radians().sin_cos();
        for v in vertices {
            let x = v.pos[0] - center[0];
            let y = v.pos[1] - center[1];
            v.pos[0] = center[0] + (x * cos - y * sin) * zoom;
            v.pos[1] = center[1] + (x * sin + y * cos) * zoom;
        }
    });
}

pub(super) fn layer(game: &Game<'_>, layer: &str, vertices: &mut [HudVertex]) {
    if vertices.is_empty() || !game.native_on("gui_tween") { return; }
    STATE.with_borrow_mut(|s| {
        let now = s.clock.elapsed().as_secs_f32() * 20.;
        let index = match layer {
            "minecraft:selected_item_name" if enabled(game, "items") => {
                let (dy, alpha) = s.hotbar.name(now, &s.config.hud);
                return fade(vertices, alpha, dy);
            }
            "minecraft:chat" if enabled(game, "chat") => 0,
            "minecraft:boss_overlay" => 1,
            "minecraft:effects" => 2,
            "minecraft:scoreboard_sidebar" => 3,
            "minecraft:vehicle_health" => 4,
            "minecraft:contextual_info_bar" => 5,
            "minecraft:player_health" => 6,
            "minecraft:overlay_message" => 7,
            "minecraft:title" => 8,
            "minecraft:subtitle_overlay" => 9,
            "minecraft:tab_list" => 10,
            _ => return,
        };
        if index != 0 && !enabled(game, "hud") { return; }
        let (last, start) = &mut s.layers[index];
        if now - *last > 12. { *start = now; }
        *last = now;
        let t = ((now - *start) / 4.).clamp(0., 1.);
        if t < 1. {
            let f = gui_tween_core::ease::Ease::OutCubic.apply(t);
            fade(vertices, 0.3 + 0.7 * f, (1. - f) * if matches!(index, 0 | 4..=7 | 9) { 6. } else { -6. });
        }
    });
}
