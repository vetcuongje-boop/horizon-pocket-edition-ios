// Clean-room Rust 60–120fps HUD, HotbarGlide, PickupFeed, HeartDamagePop/HeartSparks,
// DamageVignette, LowFire/EmberOverlay, ScreenPopups & WidgetPress for VCraft Reborn.
use super::Game;
use horizon_client::{hud::{HudBatch, rgba}, items::ItemStack};
use mod_api::client::hud_layout::{HealthInputs, HeartKind};
use std::{cell::RefCell, time::Instant};

const HOTBAR_SLOTS: usize = 9;
const HOTBAR_STEP: f32 = 20.0;
const HOTBAR_BAR_W: f32 = 182.0;
const GLIDE_REF_MS: f32 = 50.0;
const MAX_FEED_ROWS: usize = 5;
const FEED_HOLD_SECS: f32 = 4.2;

#[derive(Clone)]
struct FeedRow {
    stack: Option<ItemStack>,
    xp: u32,
    count: u32,
    label: String,
    age: f32,
    pulse: f32,
}

#[derive(Clone, Copy)]
struct SlotGlow {
    slot: usize,
    age: f32,
}

#[derive(Clone, Copy)]
struct HeartSpark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    color: [u8; 4],
    age: f32,
    life: f32,
}

#[derive(Clone, Copy)]
struct HeartPop {
    x: f32,
    y: f32,
    color: [u8; 4],
    age: f32,
    life: f32,
}

#[derive(Clone, Copy)]
struct FireEmber {
    x_norm: f32,
    y_offset: f32,
    vx: f32,
    vy: f32,
    size: f32,
    soul: bool,
    age: f32,
    life: f32,
}

#[derive(Clone, Copy)]
struct ClickRipple {
    x: f32,
    y: f32,
    age: f32,
    life: f32,
}

struct HudState {
    last_frame: Option<Instant>,
    // HotbarGlide (`Glide.class` + `HotbarGlide.class`)
    glide_x: f32,
    glide_ready: bool,
    last_selected: usize,
    slot_bounce: f32,
    // PickupFeed + PickupEffectRenderer
    feed: Vec<FeedRow>,
    slot_glows: Vec<SlotGlow>,
    // DamageVignetteRenderer + HeartSparks + HeartDamagePop + Absorption shimmer
    vignette_age: f32,
    vignette_active: bool,
    last_vignette_at: Option<Instant>,
    last_health: Option<f32>,
    last_absorption: Option<f32>,
    heart_kind: HeartKind,
    heart_sparks: Vec<HeartSpark>,
    heart_pops: Vec<HeartPop>,
    heartbeat_phase: f32,
    // FireOverlayHudRenderer (`FADE_MS = 300`, `PULSE_MS = 1700`)
    fire_alpha: f32,
    fire_pulse: f32,
    fire_embers: Vec<FireEmber>,
    ember_accum: f32,
    // ScreenPopups (`PopupScale`) + WidgetPress
    was_menu_open: bool,
    popup_age: f32,
    click_ripples: Vec<ClickRipple>,
    seed: u64,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            last_frame: None,
            glide_x: 0.0,
            glide_ready: false,
            last_selected: 0,
            slot_bounce: 0.0,
            feed: Vec::new(),
            slot_glows: Vec::new(),
            vignette_age: 99.0,
            vignette_active: false,
            last_vignette_at: None,
            last_health: None,
            last_absorption: None,
            heart_kind: HeartKind::Normal,
            heart_sparks: Vec::new(),
            heart_pops: Vec::new(),
            heartbeat_phase: 0.0,
            fire_alpha: 0.0,
            fire_pulse: 0.0,
            fire_embers: Vec::new(),
            ember_accum: 0.0,
            was_menu_open: false,
            popup_age: 1.0,
            click_ripples: Vec::new(),
            seed: 0x517C_C1B7_2722_0A95,
        }
    }
}

thread_local! {
    static HUD: RefCell<HudState> = RefCell::new(HudState::default());
}

fn rand01(seed: &mut u64) -> f32 {
    let mut x = *seed;
    if x == 0 {
        x = 0xCAFE_BABE_1234_5678;
    }
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *seed = x;
    ((x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32) / ((1u64 << 24) as f32)
}

fn fill_rect(
    game: &Game<'_>,
    batch: &mut HudBatch,
    [x, y]: [f32; 2],
    [w, h]: [f32; 2],
    [r, g, b, a]: [u8; 4],
) {
    batch.fill(game.orbital_gui_atlas(), x, y, w, h, rgba(r, g, b, a));
}

pub(super) fn reset() {
    HUD.with(|h| *h.borrow_mut() = HudState::default());
}

/// VCraft `pvp_fire_lower` (`LowFire`): lowers obstructive 3D first-person fire by `0.42`.
pub(super) fn fire_lower_offset(game: &Game<'_>) -> Option<f32> {
    let cfg = super::vcraft::settings(game);
    if cfg.enabled && cfg.hud_fx && game.native_on(super::vcraft::ID) {
        Some(0.42)
    } else {
        None
    }
}

/// Trigger `DamageVignetteRenderer` on confirmed local player hurt (`COOLDOWN_MS = 500`).
pub(super) fn on_local_player_hurt(game: &Game<'_>) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !cfg.hud_fx || !game.native_on(super::vcraft::ID) {
        return;
    }
    HUD.with(|h| {
        let mut s = h.borrow_mut();
        let now = Instant::now();
        let ready = s
            .last_vignette_at
            .map_or(true, |t| now.duration_since(t).as_millis() >= 500);
        if ready {
            s.vignette_age = 0.0;
            s.vignette_active = true;
            s.last_vignette_at = Some(now);
        }
    });
}

/// Track `HealthInputs` from `native_health_hud` to drive `HeartDamagePop` & `HeartSparks`!
pub(super) fn on_health_hud(game: &Game<'_>, inputs: &HealthInputs, wi: i32, hi: i32) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !cfg.hud_fx || !game.native_on(super::vcraft::ID) {
        return;
    }
    HUD.with(|h| {
        let mut s = h.borrow_mut();
        s.heart_kind = inputs.kind;
        let prev_hp = s.last_health.replace(inputs.health);
        let prev_abs = s.last_absorption.replace(inputs.absorption);

        let palette: [[u8; 4]; 2] = match inputs.kind {
            HeartKind::Poisoned => [[148, 214, 48, 245], [96, 168, 28, 235]],
            HeartKind::Withered => [[92, 72, 98, 245], [168, 92, 185, 235]],
            HeartKind::Frozen => [[135, 228, 255, 245], [215, 248, 255, 240]],
            HeartKind::Normal => [[255, 68, 84, 250], [255, 178, 120, 240]],
        };

        let left_x = (wi as f32) * 0.5 - 91.0;
        let base_y = (hi as f32) - 39.0;

        if let Some(old_hp) = prev_hp
            && inputs.health < old_hp - 0.05
        {
            let old_hearts = (old_hp.ceil() as i32 / 2).clamp(0, 20);
            let new_hearts = (inputs.health.ceil() as i32 / 2).clamp(0, 20);
            let start_idx = new_hearts.min(old_hearts - 1).max(0);
            let end_idx = old_hearts.max(start_idx + 1).min(start_idx + 5);
            for idx in start_idx..end_idx {
                let col = idx % 10;
                let row = idx / 10;
                let hx = left_x + (col as f32) * 8.0 + 4.5;
                let hy = base_y - (row as f32) * 10.0 + 4.5;
                s.heart_pops.push(HeartPop {
                    x: hx,
                    y: hy,
                    color: palette[0],
                    age: 0.0,
                    life: 0.34,
                });
                for _ in 0..7 {
                    let ang = rand01(&mut s.seed) * std::f32::consts::TAU;
                    let spd = 28.0 + rand01(&mut s.seed) * 58.0;
                    let c = if rand01(&mut s.seed) > 0.4 {
                        palette[0]
                    } else {
                        palette[1]
                    };
                    let size = 1.8 + rand01(&mut s.seed) * 1.4;
                    let life = 0.38 + rand01(&mut s.seed) * 0.24;
                    s.heart_sparks.push(HeartSpark {
                        x: hx,
                        y: hy,
                        vx: ang.cos() * spd,
                        vy: ang.sin() * spd - 36.0,
                        size,
                        color: c,
                        age: 0.0,
                        life,
                    });
                }
            }
        }

        if let Some(old_abs) = prev_abs
            && (inputs.absorption - old_abs).abs() > 0.1
        {
            let gained = inputs.absorption > old_abs;
            let count = ((inputs.absorption.max(old_abs).ceil() as i32) / 2).clamp(1, 10);
            for idx in 0..count.min(4) {
                let hx = left_x + (idx as f32) * 8.0 + 4.5;
                let hy = base_y - 10.0 + 4.5;
                s.heart_pops.push(HeartPop {
                    x: hx,
                    y: hy,
                    color: [255, 216, 68, 245],
                    age: 0.0,
                    life: 0.38,
                });
                for _ in 0..5 {
                    let ang = rand01(&mut s.seed) * std::f32::consts::TAU;
                    let spd = if gained { 24.0 } else { 46.0 } + rand01(&mut s.seed) * 34.0;
                    s.heart_sparks.push(HeartSpark {
                        x: hx,
                        y: hy,
                        vx: ang.cos() * spd,
                        vy: ang.sin() * spd - 28.0,
                        size: 1.8,
                        color: [255, 226, 92, 245],
                        age: 0.0,
                        life: 0.42,
                    });
                }
            }
        }
    });
}

/// VCraft `PickupFeed` + `PickupEffectRenderer` (`add_pickup_toward` when `collector == Player`).
pub(super) fn on_player_pickup(game: &mut Game<'_>, item: Option<&ItemStack>, xp_count: u32) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    if cfg.sounds {
        super::vcraft_audio::play_ui(game, "pickup_chime", 0.24 * cfg.sound_gain(), 1.04);
    }
    if !cfg.pickup_feed {
        return;
    }
    if let Some(stack) = item {
        if stack.count == 0 || &*stack.item == "minecraft:air" {
            return;
        }
        let add_count = stack.count.max(1);
        let label = game.pack.names.display_item(&stack.item).to_string();
        let matching_slot = (0..HOTBAR_SLOTS).find(|&slot| {
            game.inventory
                .get(slot)
                .and_then(|s| s.as_ref())
                .is_some_and(|s| s.item == stack.item)
        });
        HUD.with(|h| {
            let mut s = h.borrow_mut();
            if let Some(slot) = matching_slot {
                s.slot_glows.retain(|g| g.slot != slot);
                s.slot_glows.push(SlotGlow { slot, age: 0.0 });
            }
            if let Some(existing) = s.feed.iter_mut().find(|r| {
                r.stack
                    .as_ref()
                    .is_some_and(|st| st.item == stack.item)
            }) {
                existing.count = existing.count.saturating_add(add_count);
                existing.age = existing.age.min(0.22);
                existing.pulse = 1.0;
                return;
            }
            if s.feed.len() >= MAX_FEED_ROWS {
                s.feed.remove(0);
            }
            let mut icon = stack.clone();
            icon.count = 1;
            s.feed.push(FeedRow {
                stack: Some(icon),
                xp: 0,
                count: add_count,
                label,
                age: 0.0,
                pulse: 1.0,
            });
        });
    } else if xp_count > 0 {
        let vi = super::vcraft::is_vi(game);
        let label = if vi {
            "Kinh nghiệm".to_string()
        } else {
            "Experience".to_string()
        };
        HUD.with(|h| {
            let mut s = h.borrow_mut();
            if let Some(existing) = s.feed.iter_mut().find(|r| r.stack.is_none() && r.xp > 0) {
                existing.xp = existing.xp.saturating_add(xp_count);
                existing.age = existing.age.min(0.22);
                existing.pulse = 1.0;
                return;
            }
            if s.feed.len() >= MAX_FEED_ROWS {
                s.feed.remove(0);
            }
            s.feed.push(FeedRow {
                stack: None,
                xp: xp_count,
                count: xp_count,
                label,
                age: 0.0,
                pulse: 1.0,
            });
        });
    }
}

/// VCraft `WidgetPress`: tactile click ripple + soft micro-click sound on GUI presses.
pub(super) fn on_screen_mouse_press(game: &mut Game<'_>, button: i32) {
    if button != 0 {
        return;
    }
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !cfg.ui_motion || !game.native_on(super::vcraft::ID) {
        return;
    }
    if cfg.sounds {
        super::vcraft_audio::play_ui(game, "ui_press", 0.22 * cfg.sound_gain(), 1.0);
    }
    let [cx, cy] = game.native_cursor();
    HUD.with(|h| {
        let mut s = h.borrow_mut();
        if s.click_ripples.len() >= 8 {
            s.click_ripples.remove(0);
        }
        s.click_ripples.push(ClickRipple {
            x: cx,
            y: cy,
            age: 0.0,
            life: 0.26,
        });
    });
}

/// Draw `ScreenPopups` spring frame + `WidgetPress` click ripples on open GUI screens.
pub(super) fn on_screen_render_post(game: &Game<'_>, draw: &mut HudBatch) {
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !cfg.ui_motion || !game.native_on(super::vcraft::ID) {
        return;
    }
    let [w, h] = game.native_size(draw);
    HUD.with(|st| {
        let s = st.borrow();
        // 1. `PopupScale` spring open card glow around center container area
        if s.popup_age < 0.26 {
            let u = (s.popup_age / 0.26).clamp(0.0, 1.0);
            let spring = 1.0 - (-7.0 * u).exp() * (10.0 * u).cos() * 0.14;
            let box_w = 186.0 * spring;
            let box_h = 172.0 * spring;
            let x0 = (w - box_w) * 0.5;
            let y0 = (h - box_h) * 0.5;
            let alpha = ((1.0 - u) * 145.0) as u8;
            if alpha > 4 {
                let c = [255, 224, 138, alpha];
                fill_rect(game, draw, [x0, y0], [box_w, 1.5], c);
                fill_rect(game, draw, [x0, y0 + box_h - 1.5], [box_w, 1.5], c);
                fill_rect(game, draw, [x0, y0], [1.5, box_h], c);
                fill_rect(game, draw, [x0 + box_w - 1.5, y0], [1.5, box_h], c);
            }
        }
        // 2. `WidgetPress` tactile click ripple
        for r in &s.click_ripples {
            let u = (r.age / r.life).clamp(0.0, 1.0);
            let rad = 3.0 + 15.0 * (1.0 - (1.0 - u).powi(3));
            let alpha = ((1.0 - u) * 165.0) as u8;
            if alpha > 4 {
                let c = [255, 232, 150, alpha];
                fill_rect(game, draw, [r.x - rad, r.y - rad], [rad * 2.0, 1.2], c);
                fill_rect(game, draw, [r.x - rad, r.y + rad - 1.2], [rad * 2.0, 1.2], c);
                fill_rect(game, draw, [r.x - rad, r.y - rad], [1.2, rad * 2.0], c);
                fill_rect(game, draw, [r.x + rad - 1.2, r.y - rad], [1.2, rad * 2.0], c);
            }
        }
    });
}

/// Draw `HotbarGlide` + `PickupEffectRenderer` right after `"minecraft:hotbar"`!
pub(super) fn on_gui_layer_post(game: &Game<'_>, layer: &str, draw: &mut HudBatch) {
    if layer != "minecraft:hotbar" || game.ui.hide_gui {
        return;
    }
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    let [w, h] = game.native_size(draw);
    let bar_x = (w - HOTBAR_BAR_W) * 0.5;
    let bar_y = h - 22.0;

    HUD.with(|st| {
        let s = st.borrow();
        // 1. `HotbarGlide`: smooth luminous gliding selector frame + slot bounce!
        if cfg.hotbar_glide && s.glide_ready {
            let bounce = (1.0 - s.slot_bounce / 0.16).clamp(0.0, 1.0);
            let pad = (1.0 - bounce) * 1.6;
            let sx = bar_x + s.glide_x - 1.0 - pad;
            let sy = bar_y - 1.0 - pad;
            let sw = 24.0 + pad * 2.0;
            let sh = 24.0 + pad * 2.0;
            let outer = [255, 225, 128, 215];
            let inner = [255, 250, 225, 95];
            fill_rect(game, draw, [sx, sy], [sw, 1.5], outer);
            fill_rect(game, draw, [sx, sy + sh - 1.5], [sw, 1.5], outer);
            fill_rect(game, draw, [sx, sy + 1.5], [1.5, sh - 3.0], outer);
            fill_rect(game, draw, [sx + sw - 1.5, sy + 1.5], [1.5, sh - 3.0], outer);
            fill_rect(game, draw, [sx + 1.5, sy + 1.5], [sw - 3.0, 1.0], inner);
        }

        // 2. `PickupEffectRenderer`: 450ms golden hotbar slot glow when picking up matching items!
        if cfg.pickup_feed {
            for g in &s.slot_glows {
                let u = (g.age / 0.45).clamp(0.0, 1.0);
                let alpha = ((1.0 - u * u) * 155.0) as u8;
                if alpha > 4 {
                    let gx = bar_x + 3.0 + (g.slot as f32) * HOTBAR_STEP;
                    let gy = bar_y + 3.0;
                    fill_rect(game, draw, [gx - 1.0, gy - 1.0], [18.0, 18.0], [255, 225, 96, alpha / 3]);
                    fill_rect(game, draw, [gx - 1.5, gy - 1.5], [19.0, 1.2], [255, 236, 132, alpha]);
                    fill_rect(game, draw, [gx - 1.5, gy + 16.3], [19.0, 1.2], [255, 236, 132, alpha]);
                }
            }
        }
    });
}

/// Per-frame update & full-screen HUD pass (`native_frame`): advances `HotbarGlide`, `ScreenPopups`,
/// `DamageVignette`, `HeartSparks`/`HeartDamagePop`, `FireOverlayHudRenderer`, and `PickupFeed`!
pub(super) fn frame(game: &mut Game<'_>) {
    if !game.native_window() {
        return;
    }
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }

    let selected = game.selected.min(HOTBAR_SLOTS - 1);
    let menu_open = game.screen != super::Screen::Playing || game.pause;
    let on_fire = game
        .player
        .as_ref()
        .is_some_and(|p| p.fire_ticks > 0 && game.screen == super::Screen::Playing);
    let soul_under = game.player.as_ref().is_some_and(|p| {
        let st = game.world.block(
            p.position.x.floor() as i32,
            (p.position.y - 0.2).floor() as i32,
            p.position.z.floor() as i32,
        );
        game.res.facts().get(st).name.contains("soul")
    });
    let low_hp_ratio = game.player.as_ref().map_or(0.0, |p| {
        let hp = p.health.health();
        if hp > 0.0 && hp <= 6.0 {
            ((6.0 - hp) / 5.0).clamp(0.15, 1.0)
        } else {
            0.0
        }
    });

    let mut play_glide_sound = false;
    let mut play_popup_sound = false;
    let mut play_heartbeat = false;

    HUD.with(|st| {
        let mut s = st.borrow_mut();
        let now = Instant::now();
        let dt = s
            .last_frame
            .map_or(0.016, |t| now.duration_since(t).as_secs_f32())
            .clamp(0.0005, 0.1);
        s.last_frame = Some(now);

        // 1. HotbarGlide (`Glide.class`: `1 - (1 - rate)^(dt_ms / 50.0)`)
        let target_x = (selected as f32) * HOTBAR_STEP;
        if !s.glide_ready {
            s.glide_x = target_x;
            s.last_selected = selected;
            s.glide_ready = true;
        } else {
            if selected != s.last_selected {
                s.last_selected = selected;
                s.slot_bounce = 0.0;
                play_glide_sound = true;
            }
            let factor = 1.0 - (1.0 - 0.34_f32).powf((dt * 1000.0) / GLIDE_REF_MS);
            s.glide_x += (target_x - s.glide_x) * factor.clamp(0.0, 1.0);
            s.slot_bounce = (s.slot_bounce + dt).min(1.0);
        }

        // 2. ScreenPopups (`PopupScale`)
        if menu_open && !s.was_menu_open {
            s.popup_age = 0.0;
            play_popup_sound = true;
        }
        s.was_menu_open = menu_open;
        s.popup_age = (s.popup_age + dt).min(2.0);
        for r in &mut s.click_ripples {
            r.age += dt;
        }
        s.click_ripples.retain(|r| r.age < r.life);

        // 3. PickupFeed & SlotGlows
        for row in &mut s.feed {
            row.age += dt;
            row.pulse = (row.pulse - dt * 3.8).max(0.0);
        }
        s.feed.retain(|r| r.age < FEED_HOLD_SECS);
        for g in &mut s.slot_glows {
            g.age += dt;
        }
        s.slot_glows.retain(|g| g.age < 0.45);

        // 4. DamageVignette + Low-HP Heartbeat + HeartSparks + HeartDamagePop
        if s.vignette_active {
            s.vignette_age += dt;
            if s.vignette_age >= 1.0 {
                s.vignette_active = false;
            }
        }
        if low_hp_ratio > 0.0 && !menu_open {
            let prev = s.heartbeat_phase;
            s.heartbeat_phase = (s.heartbeat_phase + dt * (1.15 + low_hp_ratio * 0.75)) % 1.0;
            if s.heartbeat_phase < prev {
                play_heartbeat = true;
            }
        }
        for sp in &mut s.heart_sparks {
            sp.vy += 165.0 * dt;
            sp.x += sp.vx * dt;
            sp.y += sp.vy * dt;
            sp.age += dt;
        }
        s.heart_sparks.retain(|sp| sp.age < sp.life);
        for pop in &mut s.heart_pops {
            pop.age += dt;
        }
        s.heart_pops.retain(|p| p.age < p.life);

        // 5. FireOverlayHudRenderer (`FADE_MS = 300`, `PULSE_MS = 1700`)
        let fire_step = dt / 0.30;
        if on_fire {
            s.fire_alpha = (s.fire_alpha + fire_step).min(1.0);
            s.fire_pulse = (s.fire_pulse + dt / 1.70) % 1.0;
            s.ember_accum += dt * 18.0;
            while s.ember_accum >= 1.0 {
                s.ember_accum -= 1.0;
                if s.fire_embers.len() < 36 {
                    let x_norm = rand01(&mut s.seed);
                    let vx = (rand01(&mut s.seed) - 0.5) * 24.0;
                    let vy = 32.0 + rand01(&mut s.seed) * 44.0;
                    let size = 1.6 + rand01(&mut s.seed) * 2.0;
                    let life = 0.55 + rand01(&mut s.seed) * 0.55;
                    s.fire_embers.push(FireEmber {
                        x_norm,
                        y_offset: 0.0,
                        vx,
                        vy,
                        size,
                        soul: soul_under,
                        age: 0.0,
                        life,
                    });
                }
            }
        } else {
            s.fire_alpha = (s.fire_alpha - fire_step).max(0.0);
        }
        for e in &mut s.fire_embers {
            e.x_norm += (e.vx * dt) / 480.0;
            e.y_offset += e.vy * dt;
            e.age += dt;
        }
        s.fire_embers.retain(|e| e.age < e.life);
    });

    if cfg.sounds {
        let gain = cfg.sound_gain();
        if play_glide_sound && cfg.hotbar_glide {
            super::vcraft_audio::play_ui(game, "hotbar_glide", 0.16 * gain, 1.0);
        }
        if play_popup_sound && cfg.ui_motion {
            super::vcraft_audio::play_ui(game, "ui_popup_open", 0.25 * gain, 1.0);
        }
        if play_heartbeat && cfg.hud_fx {
            super::vcraft_audio::play_ui(game, "low_hp_beat", 0.22 * low_hp_ratio * gain, 0.92);
        }
    }
}

/// Full-screen HUD pass (`native_hud`): draws `DamageVignette`, `FireOverlayHudRenderer`,
/// `HeartDamagePop`/`HeartSparks`, and `PickupFeed`!
pub(super) fn draw_hud(game: &mut Game<'_>, batch: &mut HudBatch) {
    let game: &Game<'_> = game;
    if !game.native_window() || game.ui.hide_gui || game.screen != super::Screen::Playing {
        return;
    }
    let cfg = super::vcraft::settings(game);
    if !cfg.enabled || !game.native_on(super::vcraft::ID) {
        return;
    }
    let soul_under = game.player.as_ref().is_some_and(|p| {
        let st = game.world.block(
            p.position.x.floor() as i32,
            (p.position.y - 0.2).floor() as i32,
            p.position.z.floor() as i32,
        );
        game.res.facts().get(st).name.contains("soul")
    });
    let low_hp_ratio = game.player.as_ref().map_or(0.0, |p| {
        let hp = p.health.health();
        if hp > 0.0 && hp <= 6.0 {
            ((6.0 - hp) / 5.0).clamp(0.15, 1.0)
        } else {
            0.0
        }
    });
    let [w, h] = game.native_size(batch);
    let atlas = game.orbital_gui_atlas();
    HUD.with(|st| {
        let s = st.borrow();

        // A. `DamageVignetteRenderer` + Low-HP Heartbeat Crimson Edge Glow
        if cfg.hud_fx {
            let hit_a = if s.vignette_active {
                (1.0 - s.vignette_age).powi(2) * 0.62
            } else {
                0.0
            };
            let low_a = if low_hp_ratio > 0.0 {
                let beat = (s.heartbeat_phase * std::f32::consts::TAU).sin() * 0.5 + 0.5;
                low_hp_ratio * (0.14 + 0.22 * beat)
            } else {
                0.0
            };
            let vig = (hit_a + low_a).clamp(0.0, 0.72);
            if vig > 0.01 {
                let bands = 6_usize;
                let max_t = (h.min(w) * 0.14).clamp(18.0, 44.0);
                for i in 0..bands {
                    let f0 = i as f32 / bands as f32;
                    let f1 = (i + 1) as f32 / bands as f32;
                    let t0 = f0 * max_t;
                    let thick = (f1 - f0) * max_t;
                    let a = ((1.0 - f0).powi(2) * vig * 150.0) as u8;
                    if a < 2 {
                        continue;
                    }
                    let c = [188, 16, 28, a];
                    fill_rect(game, batch, [0.0, t0], [w, thick], c);
                    fill_rect(game, batch, [0.0, h - t0 - thick], [w, thick], c);
                    fill_rect(game, batch, [t0, t0 + thick], [thick, (h - 2.0 * (t0 + thick)).max(0.0)], c);
                    fill_rect(game, batch, 
                        [w - t0 - thick, t0 + thick],
                        [thick, (h - 2.0 * (t0 + thick)).max(0.0)],
                        c,
                    );
                }
            }

            // B. `FireOverlayHudRenderer`: bottom ember gradient + rising sparks!
            if s.fire_alpha > 0.01 {
                let pulse = 0.82 + 0.18 * (s.fire_pulse * std::f32::consts::TAU).sin();
                let base_rgb = if soul_under {
                    [48, 210, 245]
                } else {
                    [255, 118, 24]
                };
                let bands = 6_usize;
                let max_h = (h * 0.16).clamp(24.0, 48.0);
                for i in 0..bands {
                    let f0 = i as f32 / bands as f32;
                    let band_h = max_h / bands as f32;
                    let y = h - (i as f32 + 1.0) * band_h;
                    let a = ((1.0 - f0).powi(2) * s.fire_alpha * pulse * 125.0) as u8;
                    if a > 2 {
                        fill_rect(game, batch, [0.0, y], [w, band_h], [base_rgb[0], base_rgb[1], base_rgb[2], a]);
                    }
                }
                for e in &s.fire_embers {
                    let u = (e.age / e.life).clamp(0.0, 1.0);
                    let a = ((1.0 - u) * s.fire_alpha * 235.0) as u8;
                    let c = if e.soul {
                        [115, 242, 255, a]
                    } else {
                        [255, (215.0 - 95.0 * u) as u8, 52, a]
                    };
                    let ex = (e.x_norm * w).clamp(4.0, w - 4.0);
                    let ey = h - 4.0 - e.y_offset;
                    fill_rect(game, batch, [ex, ey], [e.size, e.size], c);
                }
            }

            // C. `HeartDamagePopRenderer` + `HeartSparks`
            for p in &s.heart_pops {
                let u = (p.age / p.life).clamp(0.0, 1.0);
                let r = 3.5 + 4.5 * (1.0 - (1.0 - u).powi(2));
                let a = ((1.0 - u) * 195.0) as u8;
                let c = [p.color[0], p.color[1], p.color[2], a];
                fill_rect(game, batch, [p.x - r, p.y - r], [r * 2.0, 1.2], c);
                fill_rect(game, batch, [p.x - r, p.y + r - 1.2], [r * 2.0, 1.2], c);
                fill_rect(game, batch, [p.x - r, p.y - r], [1.2, r * 2.0], c);
                fill_rect(game, batch, [p.x + r - 1.2, p.y - r], [1.2, r * 2.0], c);
            }
            for sp in &s.heart_sparks {
                let u = (sp.age / sp.life).clamp(0.0, 1.0);
                let a = ((1.0 - u) * (sp.color[3] as f32)) as u8;
                if a > 4 {
                    fill_rect(game, batch, 
                        [sp.x - sp.size * 0.5, sp.y - sp.size * 0.5],
                        [sp.size, sp.size],
                        [sp.color[0], sp.color[1], sp.color[2], a],
                    );
                }
            }
        }

        // D. `PickupFeed` (`BOX_WIDTH = 132`, `ROW_H = 19`, `easeOutCubic` / `easeInCubic`)
        if cfg.pickup_feed && !s.feed.is_empty() {
            let row_h = 19.0_f32;
            let base_y = (h - 76.0).max(36.0);
            for (idx, row) in s.feed.iter().rev().enumerate() {
                let enter = (row.age / 0.22).clamp(0.0, 1.0);
                let enter_ease = 1.0 - (1.0 - enter).powi(3);
                let exit = ((row.age - (FEED_HOLD_SECS - 0.35)) / 0.35).clamp(0.0, 1.0);
                let exit_ease = exit.powi(3);
                let vis = (enter_ease * (1.0 - exit_ease)).clamp(0.0, 1.0);
                if vis <= 0.02 {
                    continue;
                }
                let count_str = if row.stack.is_none() {
                    format!("+{} XP", row.xp)
                } else {
                    format!("+{}", row.count)
                };
                let name_w = HudBatch::text_width(atlas, &row.label);
                let cnt_w = HudBatch::text_width(atlas, &count_str);
                let card_w = (24.0 + name_w + 10.0 + cnt_w + 8.0).clamp(96.0, 172.0);
                let slide = (1.0 - vis) * (card_w + 14.0);
                let rx = w - card_w - 8.0 + slide;
                let ry = base_y - (idx as f32) * (row_h + 3.0);
                let bg_a = (158.0 * vis) as u8;
                let accent = if row.stack.is_none() {
                    [142, 245, 96, (225.0 * vis) as u8]
                } else {
                    [255, 218, 108, (220.0 * vis) as u8]
                };
                fill_rect(game, batch, [rx, ry], [card_w, row_h], [12, 15, 22, bg_a]);
                fill_rect(game, batch, [rx, ry], [2.0, row_h], accent);
                if row.pulse > 0.02 {
                    let pa = (row.pulse * 65.0 * vis) as u8;
                    fill_rect(game, batch, [rx, ry], [card_w, row_h], [255, 240, 180, pa]);
                }
                if let Some(stack) = &row.stack {
                    let _ = game.native_item_stack(batch, stack, [rx + 4.0, ry + 2.5], 14.0);
                } else {
                    fill_rect(game, batch, 
                        [rx + 7.0, ry + 6.5],
                        [6.0, 6.0],
                        [148, 255, 96, (240.0 * vis) as u8],
                    );
                }
                let text_a = (245.0 * vis) as u8;
                batch.text(
                    atlas,
                    &row.label,
                    rx + 21.0,
                    ry + 5.5,
                    rgba(242, 245, 250, text_a),
                    true,
                );
                batch.text(
                    atlas,
                    &count_str,
                    rx + card_w - cnt_w - 5.0,
                    ry + 5.5,
                    rgba(accent[0], accent[1], accent[2], accent[3]),
                    true,
                );
            }
        }
    });
}
